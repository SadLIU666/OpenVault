#!/usr/bin/env python3
"""OpenVault 目录自动刷新机器人（v0.8.0 子任务 B）。

对 catalog 中 GitHub 源款（非 official）查 stars 与 latest release：
- 有新版且能匹配同类 Windows x64 资产（同扩展名、名称模式相近，
  排除 arm64/32 位/源码包/其它平台）时，更新 version/asset
  （name/url/size/sha256 取 API digest；无 digest 则不更新该款，
  保留旧哈希并在报告中标注待核实）。
- 同版本滚动资产（tag 不变但 digest 变了）同样刷新 asset。
- official 款只做资产 URL 死链巡检，不改版本。
- 资产 URL 死链巡检（Range bytes=0-0，失败重试一次，404/410 直接判死）：
  死链只进报告、不删款、不阻断写回；但新资产本身死链时回滚该款更新。
- 校验门：款数不变、id 集合/顺序不变、必填字段齐、URL 为 https、
  sha256 为 64 位十六进制、size 为正整数。校验失败不写回并以退出码 2 结束。
- 校验通过且有变化才写回 catalog（原子写、保持 indent=1 格式），
  同步另一份 catalog 副本（根目录与 src/ 互为副本时），并重算 catalog.sha256。

API 通道与限额：
- 有 GITHUB_TOKEN/GH_TOKEN 时走 GraphQL 批量查询（每批 40 个仓库，
  releaseAssets first:30；资产超 30 且无精确匹配时用 REST 单查补全）。
  全量 805 款约 21 次 GraphQL 请求，避免逐款 2 次 REST 共 1610 次
  超过 Actions GITHUB_TOKEN 的 1000 次/小时限额。
- 无 token 时走 REST 逐款查询（repo + releases/latest 共 2 次/款），
  未认证限额 60 次/小时，本地首跑请配合 --limit 30。
- 触发限额时停止后续 API 检查，已查部分照常处理，跳过原因记入报告；
  若一款都没查成功则退出码 4 且不写回（workflow 失败不推）。

用法：
  python3 tools/refresh_catalog.py [--dry-run] [--limit N] [--offset N]
      [--catalog PATH] [--report PATH] [--workers N]
      [--dead-check-all] [--no-dead-check] [--rest] [--self-test]

退出码：0 正常（含部分跳过/有死链）；2 校验门失败不写回；
        3 catalog 读取失败；4 API 全部失败不写回。
仅用标准库，GitHub Actions 上无需 pip install。
"""
import argparse
import copy
import difflib
import hashlib
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timedelta, timezone

CST = timezone(timedelta(hours=8))  # catalog 日期按北京时间，与既有 generated/starsDate 一致
UA = "openvault-catalog-refresh/1.0"
API = "https://api.github.com"
REQUIRED_FIELDS = ("id", "name", "version", "asset", "install")
ASSET_FIELDS = ("name", "url", "size", "sha256")
COMPOUND_EXTS = (".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst")
# 候选资产排除词：其它平台 / 源码与校验文件 / 调试符号
PLATFORM_TOKENS = ("linux", "macos", "darwin", "osx", "apple", "android",
                   "freebsd", "openbsd", "netbsd", "solaris", "aix")
JUNK_TOKENS = ("source", "src", "checksum", "checksums", "sha256", "sha512",
               "md5", "symbols", "symbol", "debug", "pdb", "sbom", "provenance")
ARM_TOKENS = ("arm64", "aarch64", "armv7", "armv6", "armhf", "armel")
BIT32_TOKENS = ("ia32", "i386", "i686", "win32", "32bit", "32-bit", "x32")
MATCH_THRESHOLD = 0.62
MATCH_MARGIN = 0.08  # 最佳与次佳分差小于此判歧义跳过（无人值守宁可漏更不可错更）


# ---------------------------------------------------------------- 资产匹配
def ext_of(name):
    low = name.lower()
    for ext in COMPOUND_EXTS:
        if low.endswith(ext):
            return ext
    return os.path.splitext(low)[1]


def normalize_name(name, versions=()):
    """去掉扩展名与版本号，统一分隔符，用于新旧资产名模式比对。"""
    base = name[: -len(ext_of(name))] if ext_of(name) else name
    low = base.lower()
    for ver in versions:
        v = str(ver or "").strip().lstrip("vV")
        if v:
            low = low.replace(v.lower(), "V")
            low = low.replace(v.lower().replace(".", "_"), "V")
            low = low.replace(v.lower().replace(".", "-"), "V")
    low = re.sub(r"\d+(?:[._-]\d+){1,}", "V", low)   # 残余版本样数字串
    low = re.sub(r"[^a-z0-9]+", "-", low).strip("-")
    return low


def tokens_of(normalized):
    return [t for t in normalized.split("-") if t]


def _has_token(name_low, token):
    return re.search(r"(?<![a-z0-9])" + re.escape(token) + r"(?![a-z0-9])",
                     name_low) is not None


def candidate_reject_reason(old_name, cand_name):
    """返回排除原因或 None。同扩展名之外的硬排除规则。"""
    old_low, cand_low = old_name.lower(), cand_name.lower()
    if ext_of(cand_name) != ext_of(old_name):
        return "ext_mismatch"
    if cand_low.endswith((".sig", ".asc", ".txt", ".json", ".yml", ".yaml")):
        return "not_installable"
    for tok in PLATFORM_TOKENS:
        if _has_token(cand_low, tok) and not _has_token(old_low, tok):
            return f"other_platform:{tok}"
    for tok in JUNK_TOKENS:
        if _has_token(cand_low, tok) and not _has_token(old_low, tok):
            return f"junk:{tok}"
    for tok in ARM_TOKENS:
        if tok in cand_low and tok not in old_low:
            return f"arm:{tok}"
    # 32 位判断前先抹掉 64 位写法，避免 x86_64 被误判为 x86
    cand_scrubbed = re.sub(r"x86[-_]64|amd64|x64|win64|64bit|64-bit", "", cand_low)
    old_scrubbed = re.sub(r"x86[-_]64|amd64|x64|win64|64bit|64-bit", "", old_low)
    for tok in BIT32_TOKENS:
        if tok in cand_scrubbed and tok not in old_scrubbed:
            return f"bit32:{tok}"
    if _has_token(cand_scrubbed, "x86") and not _has_token(old_scrubbed, "x86"):
        return "bit32:x86"
    return None


def match_asset(old_asset, candidates, old_version, new_tag):
    """在新 release 资产中找与旧资产同类的 Windows x64 资产。

    返回 (asset 或 None, score, reason)。精确模式命中直接采用；
    模糊匹配要求分数达阈值且与第二名拉开差距，否则判歧义跳过。
    """
    old_norm = normalize_name(old_asset["name"], (old_version, new_tag))
    old_tokens = set(tokens_of(old_norm))
    scored = []
    for cand in candidates:
        if candidate_reject_reason(old_asset["name"], cand["name"]):
            continue
        cand_norm = normalize_name(cand["name"], (old_version, new_tag))
        if cand_norm == old_norm:
            return cand, 1.0, "exact_pattern"
        cand_tokens = set(tokens_of(cand_norm))
        if not (old_tokens & cand_tokens):
            continue
        jaccard = len(old_tokens & cand_tokens) / max(1, len(old_tokens | cand_tokens))
        ratio = difflib.SequenceMatcher(None, old_norm, cand_norm).ratio()
        scored.append((0.5 * jaccard + 0.5 * ratio, cand))
    if not scored:
        return None, 0.0, "no_candidate"
    scored.sort(key=lambda x: -x[0])
    best_score, best = scored[0]
    if best_score < MATCH_THRESHOLD:
        return None, best_score, "below_threshold"
    if len(scored) > 1 and best_score - scored[1][0] < MATCH_MARGIN:
        return None, best_score, "ambiguous"
    return best, best_score, "fuzzy"


def parse_version(tag):
    """提取版本数值元组，如 v1.2.3-beta -> (1,2,3)；解析不了返回 None。"""
    m = re.match(r"^[vV]?(\d+(?:\.\d+)*)", str(tag or "").strip())
    if not m:
        return None
    return tuple(int(x) for x in m.group(1).split("."))


def version_relation(old, new):
    """返回 'newer' / 'same' / 'older' / 'unknown'。"""
    if str(old).strip().lstrip("vV") == str(new).strip().lstrip("vV"):
        return "same"
    po, pn = parse_version(old), parse_version(new)
    if po is None or pn is None:
        return "unknown"
    width = max(len(po), len(pn))
    po += (0,) * (width - len(po))
    pn += (0,) * (width - len(pn))
    if pn > po:
        return "newer"
    if pn < po:
        return "older"
    return "same"


# ---------------------------------------------------------------- GitHub API
class RateLimited(Exception):
    pass


class ApiError(Exception):
    def __init__(self, status, message):
        super().__init__(f"HTTP {status}: {message}")
        self.status = status


class GitHub:
    def __init__(self, token):
        self.token = token or ""
        self.calls = 0
        self.rate_remaining = None
        self.graphql_cost = 0

    def _request(self, url, payload=None):
        headers = {"User-Agent": UA, "Accept": "application/vnd.github+json",
                   "X-GitHub-Api-Version": "2022-11-28"}
        if self.token:
            headers["Authorization"] = f"Bearer {self.token}"
        data = None
        if payload is not None:
            data = json.dumps(payload).encode()
            headers["Content-Type"] = "application/json"
        req = urllib.request.Request(url, data=data, headers=headers,
                                     method="POST" if data else "GET")
        self.calls += 1
        try:
            with urllib.request.urlopen(req, timeout=30) as resp:
                remaining = resp.headers.get("X-RateLimit-Remaining")
                if remaining is not None:
                    self.rate_remaining = int(remaining)
                return json.loads(resp.read().decode("utf-8"))
        except urllib.error.HTTPError as e:
            body = e.read().decode("utf-8", "replace")[:300]
            remaining = e.headers.get("X-RateLimit-Remaining")
            if remaining is not None:
                self.rate_remaining = int(remaining)
            if e.code in (403, 429) and (remaining == "0"
                                         or e.headers.get("Retry-After")
                                         or "rate limit" in body.lower()):
                raise RateLimited(f"HTTP {e.code} {body}") from e
            raise ApiError(e.code, body) from e
        except (urllib.error.URLError, TimeoutError, OSError) as e:
            raise ApiError(0, str(e)[:200]) from e

    def rest_app(self, repo):
        """REST 逐款：repo（stars）+ releases/latest。返回统一结构。"""
        info = self._request(f"{API}/repos/{repo}")
        result = {"stars": info.get("stargazers_count"), "tag": None,
                  "assets": [], "assets_total": 0, "error": None}
        try:
            rel = self._request(f"{API}/repos/{repo}/releases/latest")
        except ApiError as e:
            if e.status == 404:
                result["error"] = "no_release"
                return result
            raise
        result["tag"] = rel.get("tag_name")
        result["assets"] = [{"name": a["name"], "url": a["browser_download_url"],
                             "size": a["size"], "digest": a.get("digest")}
                            for a in rel.get("assets", [])]
        result["assets_total"] = len(result["assets"])
        return result

    def graphql_batch(self, repos, with_digest=True):
        """GraphQL 一批仓库：stars + latestRelease + 资产（含 digest）。

        返回 {repo: 统一结构}；单仓错误（仓库不存在等）记在该仓 error 里，
        不拖垮整批。digest 字段若被服务端拒绝，自动降级为无 digest 重查，
        之后由 REST 补查 digest（仅对真正要更新的款）。
        """
        digest_field = "digest" if with_digest else ""
        parts = ["rateLimit { cost remaining resetAt }"]
        for i, repo in enumerate(repos):
            owner, name = repo.split("/", 1)
            parts.append(
                f'r{i}: repository(owner: {json.dumps(owner)}, name: {json.dumps(name)}) {{'
                f' stargazerCount latestRelease {{ tagName isPrerelease'
                f' releaseAssets(first: 30) {{ totalCount nodes {{'
                f' name downloadUrl size {digest_field} }} }} }} }}')
        payload = {"query": "query { " + " ".join(parts) + " }"}
        data = self._request(f"{API}/graphql", payload)
        errors = data.get("errors") or []
        if errors and with_digest and any("digest" in str(e.get("message", ""))
                                          for e in errors):
            return self.graphql_batch(repos, with_digest=False)
        body = data.get("data") or {}
        rl = body.get("rateLimit") or {}
        if rl.get("cost") is not None:
            self.graphql_cost += rl["cost"]
            self.rate_remaining = rl.get("remaining", self.rate_remaining)
        err_by_alias = {}
        for e in errors:
            path = e.get("path") or []
            if path:
                err_by_alias[str(path[0])] = str(e.get("message", ""))[:200]
        out = {}
        for i, repo in enumerate(repos):
            node = body.get(f"r{i}")
            if not node:
                msg = err_by_alias.get(f"r{i}", "graphql_no_data")
                out[repo] = {"stars": None, "tag": None, "assets": [],
                             "assets_total": 0,
                             "error": "repo_not_found" if "Could not resolve" in msg
                             else f"graphql_error:{msg}"}
                continue
            rel = node.get("latestRelease")
            if not rel:
                out[repo] = {"stars": node.get("stargazerCount"), "tag": None,
                             "assets": [], "assets_total": 0, "error": "no_release"}
                continue
            assets = rel.get("releaseAssets") or {}
            out[repo] = {
                "stars": node.get("stargazerCount"),
                "tag": rel.get("tagName"),
                "assets": [{"name": a["name"], "url": a["downloadUrl"],
                            "size": a["size"], "digest": a.get("digest")}
                           for a in (assets.get("nodes") or [])],
                "assets_total": assets.get("totalCount", 0),
                "error": None,
            }
        return out


def fetch_apps(gh, apps, use_graphql, batch_size=40):
    """批量/逐款拉取，返回 ({id: 结构}, 跳过清单)。限额时整批后续跳过。"""
    results, skipped = {}, []
    if use_graphql:
        for start in range(0, len(apps), batch_size):
            chunk = apps[start:start + batch_size]
            try:
                got = gh.graphql_batch([a["repo"] for a in chunk])
            except RateLimited:
                for a in apps[start:]:
                    skipped.append({"id": a["id"], "reason": "rate_limited"})
                break
            except ApiError as e:
                for a in chunk:
                    skipped.append({"id": a["id"], "reason": "api_error",
                                    "detail": str(e)[:200]})
                continue
            for a in chunk:
                results[a["id"]] = got[a["repo"]]
    else:
        for idx, a in enumerate(apps):
            try:
                results[a["id"]] = gh.rest_app(a["repo"])
            except RateLimited:
                for rest in apps[idx:]:
                    skipped.append({"id": rest["id"], "reason": "rate_limited"})
                break
            except ApiError as e:
                if e.status == 404:
                    skipped.append({"id": a["id"], "reason": "repo_not_found"})
                else:
                    skipped.append({"id": a["id"], "reason": "api_error",
                                    "detail": str(e)[:200]})
    return results, skipped


# ---------------------------------------------------------------- 死链巡检
def check_url(url):
    """Range bytes=0-0 可达检查；403/405 时退 HEAD；404/410 直接判死。"""
    last = ""
    for attempt in range(2):
        for method, headers in (("GET", {"Range": "bytes=0-0"}), ("HEAD", {})):
            try:
                req = urllib.request.Request(
                    url, method=method,
                    headers={"User-Agent": UA, **headers})
                with urllib.request.urlopen(req, timeout=25) as resp:
                    resp.read(1)
                    if resp.status in (200, 206):
                        return True, f"HTTP {resp.status}"
                    last = f"HTTP {resp.status}"
            except urllib.error.HTTPError as e:
                last = f"HTTP {e.code}"
                if e.code in (404, 410):
                    return False, last
                if e.code in (403, 405) and method == "GET":
                    continue  # 换 HEAD 再试
                break
            except Exception as e:  # 超时/DNS/TLS 等
                last = str(e)[:120]
                break
        if attempt == 0:
            time.sleep(1)
    return False, last


# ---------------------------------------------------------------- 校验门
def validate_catalog(catalog, original_ids):
    errors = []
    apps = catalog.get("apps")
    if not isinstance(apps, list):
        return ["catalog.apps 不是数组"]
    if len(apps) != len(original_ids):
        errors.append(f"款数变化 {len(original_ids)} -> {len(apps)}")
    if [a.get("id") for a in apps] != original_ids:
        errors.append("id 集合或顺序变化")
    for app in apps:
        aid = app.get("id", "?")
        for field in REQUIRED_FIELDS:
            if app.get(field) in ("", None):
                errors.append(f"{aid} 缺字段 {field}")
        if app.get("sourceType") != "official" and not app.get("repo"):
            errors.append(f"{aid} 缺字段 repo")
        asset = app.get("asset") or {}
        for field in ASSET_FIELDS:
            if asset.get(field) in ("", None):
                errors.append(f"{aid} 缺 asset.{field}")
        if not str(asset.get("url", "")).startswith("https://"):
            errors.append(f"{aid} asset.url 不是 https")
        if not re.fullmatch(r"[0-9a-f]{64}", str(asset.get("sha256", ""))):
            errors.append(f"{aid} asset.sha256 不是 64 位小写十六进制")
        if not isinstance(asset.get("size"), int) or asset.get("size", 0) <= 0:
            errors.append(f"{aid} asset.size 非正整数")
        if not isinstance(app.get("stars"), int) or app.get("stars", -1) < 0:
            errors.append(f"{aid} stars 非非负整数")
    return errors


# ---------------------------------------------------------------- 路径与写回
def locate_catalog(explicit):
    """返回 (主 catalog 路径, 副本路径列表, sha256 文件路径, 仓库根)。"""
    script_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    if explicit:
        primary = os.path.abspath(explicit)
        root = os.path.dirname(primary)
        if os.path.basename(root) == "src":
            root = os.path.dirname(root)
    else:
        root = script_root
        if os.path.isfile(os.path.join(root, "catalog.json")):
            primary = os.path.join(root, "catalog.json")
        else:
            primary = os.path.join(root, "src", "catalog.json")
    copies = []
    for cand in (os.path.join(root, "catalog.json"),
                 os.path.join(root, "src", "catalog.json")):
        if os.path.abspath(cand) != os.path.abspath(primary) \
                and os.path.isfile(cand):
            copies.append(cand)
    sha_path = os.path.join(root, "catalog.sha256")
    return primary, copies, sha_path, root


def atomic_write(path, data_bytes):
    tmp = path + ".tmp-refresh"
    with open(tmp, "wb") as f:
        f.write(data_bytes)
    os.replace(tmp, path)


def serialize(catalog):
    # 与既有 catalog.json 完全一致的格式：indent=1、非 ASCII 直出、无尾换行
    return json.dumps(catalog, ensure_ascii=False, indent=1).encode("utf-8")


# ---------------------------------------------------------------- 主流程
def digest_sha256(digest):
    if digest and re.fullmatch(r"sha256:[0-9a-f]{64}", str(digest)):
        return str(digest).split(":", 1)[1]
    return None


def main(argv=None):
    ap = argparse.ArgumentParser(description="OpenVault 目录自动刷新")
    ap.add_argument("--dry-run", action="store_true", help="只检查出报告，不写回")
    ap.add_argument("--limit", type=int, default=0,
                    help="只查前 N 款 GitHub 源（0=全部）")
    ap.add_argument("--offset", type=int, default=0, help="从第 N 款 GitHub 源开始")
    ap.add_argument("--catalog", default="", help="catalog.json 路径（默认自动探测）")
    ap.add_argument("--report", default="", help="报告 JSON 路径")
    ap.add_argument("--workers", type=int, default=8, help="死链巡检并发")
    ap.add_argument("--dead-check-all", action="store_true",
                    help="死链巡检全部款（默认只巡检本次检查款+official 款）")
    ap.add_argument("--no-dead-check", action="store_true", help="跳过死链巡检")
    ap.add_argument("--rest", action="store_true",
                    help="强制 REST 逐款（默认有 token 走 GraphQL）")
    ap.add_argument("--self-test", action="store_true", help="离线自检后退出")
    args = ap.parse_args(argv)

    if args.self_test:
        return self_test()

    primary, copies, sha_path, root = locate_catalog(args.catalog)
    report_path = args.report or os.path.join(root, "tools", "refresh_report.json")
    try:
        with open(primary, encoding="utf-8") as f:
            catalog = json.load(f)
    except Exception as e:
        print(f"catalog 读取失败 {primary}: {e}", file=sys.stderr)
        return 3
    apps = catalog.get("apps", [])
    original_ids = [a.get("id") for a in apps]
    today = datetime.now(CST).strftime("%Y-%m-%d")

    official = [a for a in apps if a.get("sourceType") == "official"]
    github_apps = [a for a in apps if a.get("sourceType") != "official"]
    selected = github_apps[args.offset:]
    if args.limit:
        selected = selected[:args.limit]

    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN") or ""
    use_graphql = bool(token) and not args.rest
    gh = GitHub(token)
    print(f"catalog {primary}：共 {len(apps)} 款（GitHub 源 {len(github_apps)}，"
          f"official {len(official)}），本次检查 {len(selected)} 款，"
          f"通道 {'GraphQL 批量' if use_graphql else 'REST 逐款'}"
          f"{'（dry-run）' if args.dry_run else ''}")

    fetched, skipped = fetch_apps(gh, selected, use_graphql)
    api_ok = sum(1 for v in fetched.values() if v.get("stars") is not None)

    work = copy.deepcopy(catalog)
    by_id = {a["id"]: a for a in work["apps"]}
    updates, stars_updates, pending_verify = [], [], []
    # 先算每款的更新意图，digest 缺失时尝试 REST 补查（仅对要更新的款）
    for app in selected:
        info = fetched.get(app["id"])
        if info is None:
            continue  # 已在 skipped 中
        target = by_id[app["id"]]
        if info.get("stars") is not None and info["stars"] != app.get("stars"):
            stars_updates.append({"id": app["id"], "from": app.get("stars"),
                                  "to": info["stars"]})
            target["stars"] = info["stars"]
            target["starsDate"] = today
        if info.get("error"):
            skipped.append({"id": app["id"], "reason": info["error"]})
            continue
        tag = info.get("tag")
        if not tag:
            skipped.append({"id": app["id"], "reason": "no_release"})
            continue
        relation = version_relation(app.get("version"), tag)
        if relation == "older":
            skipped.append({"id": app["id"], "reason": "latest_not_newer",
                            "detail": f"catalog {app.get('version')} > latest {tag}"})
            continue
        cand, score, how = match_asset(app["asset"], info["assets"],
                                       app.get("version"), tag)
        # GraphQL 只取前 30 个资产：无精确匹配且资产更多时 REST 补全再匹配
        if use_graphql and info.get("assets_total", 0) > len(info["assets"]) \
                and how != "exact_pattern":
            try:
                full = gh.rest_app(app["repo"])
                cand, score, how = match_asset(app["asset"], full["assets"],
                                               app.get("version"), tag)
                info = full
            except (RateLimited, ApiError) as e:
                skipped.append({"id": app["id"], "reason": "asset_backfill_failed",
                                "detail": str(e)[:160]})
                continue
        if cand is None:
            skipped.append({"id": app["id"], "reason": f"asset_match:{how}",
                            "detail": f"latest {tag}，最佳分 {score:.2f}"})
            continue
        sha = digest_sha256(cand.get("digest"))
        if sha is None and use_graphql:
            # GraphQL digest 为空时 REST 再确认一次（旧资产可能两边都无）
            try:
                full = gh.rest_app(app["repo"])
                for a in full["assets"]:
                    if a["name"] == cand["name"]:
                        sha = digest_sha256(a.get("digest"))
                        cand = a
                        break
            except (RateLimited, ApiError):
                pass
        same_asset = (cand["name"] == app["asset"]["name"]
                      and cand["url"] == app["asset"]["url"]
                      and cand["size"] == app["asset"]["size"]
                      and (sha is None or sha == app["asset"]["sha256"]))
        if relation == "same" and same_asset:
            continue  # 已是最新
        if sha is None:
            pending_verify.append({"id": app["id"], "from": app.get("version"),
                                   "to": tag, "asset": cand["name"],
                                   "reason": "no_digest"})
            skipped.append({"id": app["id"], "reason": "pending_verify_no_digest",
                            "detail": f"{app.get('version')} -> {tag} "
                                      f"{cand['name']} 无 digest，保留旧哈希不更新"})
            continue
        updates.append({"id": app["id"], "from": app.get("version"), "to": tag,
                        "asset_from": app["asset"]["name"],
                        "asset_to": cand["name"], "match": how,
                        "score": round(score, 3),
                        "kind": "rolling_asset" if relation == "same"
                        else "new_version"})
        if relation != "same":
            # v0.8.0 回滚：更新前把旧版配方存入 prev（近两版）
            target["prev"] = {"version": app.get("version"),
                              "asset": copy.deepcopy(app["asset"]),
                              "install": copy.deepcopy(app.get("install"))}
        target["version"] = tag
        target["asset"] = {"name": cand["name"], "url": cand["url"],
                           "size": cand["size"], "sha256": sha}

    # 死链巡检（更新后的 URL；official 款永远巡检）
    dead, dead_checked = [], 0
    if not args.no_dead_check:
        if args.dead_check_all:
            patrol = work["apps"]
        else:
            patrol_ids = {a["id"] for a in selected} | {a["id"] for a in official}
            patrol = [a for a in work["apps"] if a["id"] in patrol_ids]
        dead_checked = len(patrol)
        with ThreadPoolExecutor(max_workers=max(1, args.workers)) as ex:
            results = list(ex.map(
                lambda a: (a, *check_url(a["asset"]["url"])), patrol))
        # 高并发下超时多为网络抖动误报（首跑 813 款 8 个超时、低并发复检全活）：
        # 失败项以低并发再复检一轮，仍失败才判死链。
        failed = [a for a, ok, _ in results if not ok]
        if failed:
            with ThreadPoolExecutor(max_workers=2) as ex:
                recheck = {a["id"]: res for a, res in zip(
                    failed, ex.map(lambda a: check_url(a["asset"]["url"]),
                                   failed))}
            results = [(a, *recheck[a["id"]]) if not ok else (a, ok, status)
                       for a, ok, status in results]
        updated_ids = {u["id"] for u in updates}
        for app, ok, status in results:
            if ok:
                continue
            dead.append({"id": app["id"], "status": status,
                         "url": app["asset"]["url"],
                         "official": app.get("sourceType") == "official"})
            if app["id"] in updated_ids:
                # 新资产死链：回滚该款 version/asset（stars 保留）
                orig = next(a for a in apps if a["id"] == app["id"])
                by_id[app["id"]]["version"] = orig["version"]
                by_id[app["id"]]["asset"] = copy.deepcopy(orig["asset"])
                if "prev" in orig:
                    by_id[app["id"]]["prev"] = copy.deepcopy(orig["prev"])
                else:
                    by_id[app["id"]].pop("prev", None)
                updates = [u for u in updates if u["id"] != app["id"]]
                skipped.append({"id": app["id"],
                                "reason": "new_asset_dead_link_rolled_back",
                                "detail": status})

    changed = bool(updates or stars_updates)
    if changed:
        work["generated"] = today
    errors = validate_catalog(work, original_ids)

    written, sha_rewritten = False, False
    api_total_failure = bool(selected) and api_ok == 0
    if not args.dry_run and not errors and not api_total_failure:
        blob = serialize(work)
        digest = hashlib.sha256(blob).hexdigest()
        sha_blob = f"{digest}  catalog.json\n".encode()
        current = open(primary, "rb").read() if os.path.isfile(primary) else b""
        if changed or current != blob:
            atomic_write(primary, blob)
            written = True
        for cp in copies:
            if not os.path.isfile(cp) or open(cp, "rb").read() != blob:
                atomic_write(cp, blob)
                written = True
        if not os.path.isfile(sha_path) or open(sha_path, "rb").read() != sha_blob:
            atomic_write(sha_path, sha_blob)
            sha_rewritten = True
            written = True

    report = {
        "generated_at": datetime.now(CST).isoformat(timespec="seconds"),
        "catalog": primary,
        "dry_run": args.dry_run,
        "limit": args.limit or None,
        "offset": args.offset,
        "total": len(apps),
        "checked": len(selected),
        "official_patrolled": len(official),
        "api": {"mode": "graphql" if use_graphql else "rest",
                "calls": gh.calls, "graphql_cost": gh.graphql_cost,
                "rate_remaining": gh.rate_remaining,
                "apps_ok": api_ok},
        "updated": len(updates),
        "updates": updates,
        "stars_updated": len(stars_updates),
        "stars_updates": stars_updates,
        "pending_verify": pending_verify,
        "dead_checked": dead_checked,
        "dead": len(dead),
        "dead_links": dead,
        "skipped": len(skipped),
        "skip_reasons": dict(Counter(s["reason"].split(":")[0]
                                     for s in skipped)),
        "skipped_detail": skipped,
        "validation": {"ok": not errors, "errors": errors},
        "written": written,
        "sha256_rewritten": sha_rewritten,
    }
    os.makedirs(os.path.dirname(os.path.abspath(report_path)), exist_ok=True)
    with open(report_path, "w", encoding="utf-8") as f:
        json.dump(report, f, ensure_ascii=False, indent=1)

    print(f"检查 {len(selected)} 款（API 成功 {api_ok}，调用 {gh.calls} 次"
          f"{f'，GraphQL cost {gh.graphql_cost}' if use_graphql else ''}，"
          f"限额剩余 {gh.rate_remaining}）：版本/资产更新 {len(updates)}，"
          f"stars 更新 {len(stars_updates)}，待核实 {len(pending_verify)}，"
          f"跳过 {len(skipped)} {report['skip_reasons']}")
    for u in updates:
        print(f"  UPDATE {u['id']} {u['from']} -> {u['to']} "
              f"({u['asset_to']}, {u['match']} {u['score']})")
    print(f"死链巡检 {dead_checked} 款：死链 {len(dead)}")
    for d in dead:
        print(f"  DEAD {d['id']} {d['status']} {d['url']}")
    print(f"校验门：{'通过' if not errors else '失败 ' + str(errors[:5])}；"
          f"{'dry-run 未写回' if args.dry_run else ('已写回' if written else '无变化未写回')}"
          f"；报告 {report_path}")
    if errors:
        return 2
    if api_total_failure:
        print("API 全部失败，不写回", file=sys.stderr)
        return 4
    return 0


# ---------------------------------------------------------------- 离线自检
def self_test():
    old = {"name": "App-v1.2.3-windows-x64-setup.exe",
           "url": "https://github.com/x/y/releases/download/v1.2.3/a.exe",
           "size": 10, "sha256": "0" * 64}
    cands = [
        {"name": "App-v1.3.0-windows-arm64-setup.exe", "url": "u", "size": 1},
        {"name": "App-v1.3.0-windows-x86-setup.exe", "url": "u", "size": 1},
        {"name": "App-v1.3.0-linux-x64.tar.gz", "url": "u", "size": 1},
        {"name": "App-v1.3.0-windows-x64-setup.exe", "url": "u", "size": 1},
        {"name": "App-v1.3.0-source.zip", "url": "u", "size": 1},
    ]
    cand, score, how = match_asset(old, cands, "v1.2.3", "v1.3.0")
    assert cand and cand["name"].endswith("x64-setup.exe") and how == "exact_pattern", cand
    # x86_64 不得被 32 位规则误杀
    old2 = dict(old, name="tool-1.0-x86_64-pc-windows-msvc.zip")
    cand, _, _ = match_asset(old2, [{"name": "tool-2.0-x86_64-pc-windows-msvc.zip",
                                     "url": "u", "size": 1}], "1.0", "2.0")
    assert cand, "x86_64 被误排除"
    # 歧义（setup 与 portable 同分）应跳过
    old3 = dict(old, name="app-windows.zip")
    cand, _, how = match_asset(old3, [
        {"name": "app-windows-setup.zip", "url": "u", "size": 1},
        {"name": "app-windows-portable.zip", "url": "u", "size": 1}], "1", "2")
    assert cand is None and how in ("ambiguous", "below_threshold"), (cand, how)
    assert version_relation("v1.2.3", "1.2.3") == "same"
    assert version_relation("2026.12.12", "2027.01.01") == "newer"
    assert version_relation("v2.0", "v1.9") == "older"
    assert version_relation("release-9", "release-10") == "unknown"
    good = {"apps": [{"id": "a", "name": "A", "repo": "x/y", "version": "1",
                      "stars": 1, "asset": dict(old), "install": {"type": "wizard"}}]}
    assert validate_catalog(good, ["a"]) == []
    bad = copy.deepcopy(good)
    bad["apps"][0]["asset"]["url"] = "http://insecure.example/a.exe"
    assert validate_catalog(bad, ["a"]), "http URL 应被校验门拦下"
    assert digest_sha256("sha256:" + "a" * 64) == "a" * 64
    assert digest_sha256(None) is None
    print("self-test PASS：资产匹配/版本比较/校验门/digest 解析")
    return 0


if __name__ == "__main__":
    sys.exit(main())
