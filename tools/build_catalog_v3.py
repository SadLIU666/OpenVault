#!/usr/bin/env python3
"""v0.3.0 目录扩充：100 -> 200 款。
选品：上一轮已核实备选池 41 款全部启用 + 新候选核实后按星标降序选 59 款。
核实方式同 v2（expanded_assets digest / HEAD 大小 / 仓库网页 stars / zip 中央目录 / 头像图标）。
产出：src/catalog.json（200 款）、src/icons/*.png、CATALOG.md、tools/v3_report.json
"""
import glob
import hashlib
import json
import os
import statistics
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_catalog as bc
import build_catalog_v2 as bv2
from candidates_v2 import CANDIDATES as CAND_V2
from candidates_v3 import CANDIDATES

ROOT = bc.ROOT
TODAY = "2026-12-28"
bc.MAX_DOWNLOAD = 800 * 1024 * 1024
bc.session.headers.update({"User-Agent": "Mozilla/5.0 (X11; Linux x86_64) open-source-store-catalog/3.0"})


def cand_key(cand):
    raw = json.dumps([cand["repo"], cand["asset_patterns"], cand["install"]], ensure_ascii=False)
    return hashlib.sha256(raw.encode()).hexdigest()[:16]


def verify(cand):
    cache = os.path.join(bc.CACHE, f"v3_{cand['id']}_{cand_key(cand)}.json")
    if os.path.exists(cache):
        return json.load(open(cache))
    result = {"id": cand["id"], "ok": False}
    try:
        tag = bv2.latest_tag(cand["repo"])
        assets = bv2.expanded_assets(cand["repo"], tag)
        asset = bc.pick_asset({"assets": assets}, cand["asset_patterns"])
        if not asset:
            # 个别 64 位包名含 win32（如 Defold-x86_64-win32.zip），pick_asset 会误排，兜底直配
            import re as _re
            for pat in cand["asset_patterns"]:
                hits = [a for a in assets if _re.search(pat, a["name"], _re.I)
                        and not _re.search(r"arm64|aarch64|\.sig$|\.asc$", a["name"], _re.I)]
                if hits:
                    asset = hits[0]
                    break
        if not asset:
            raise RuntimeError("无匹配 Windows 资产，资产列表: " +
                               ", ".join(a["name"] for a in assets[:25]))
        ext = os.path.splitext(asset["name"])[1].lower()
        if ext not in (".zip", ".exe", ".msi"):
            raise RuntimeError(f"资产类型 {ext} 不支持（{asset['name']}）")
        # 排除 ARM 包（pick_asset 只排 arm64/aarch64，补排 -arm / arm64 命名）
        low = asset["name"].lower()
        if "arm" in low and "x64" not in low and "win64" not in low:
            raise RuntimeError(f"疑似 ARM 包已排除（{asset['name']}）")
        asset["size"] = bv2.head_size(asset["browser_download_url"])
        if asset["size"] <= 0:
            raise RuntimeError("资产大小为 0")
        sha, sha_src = bc.asset_sha256(asset)
        if not sha:
            raise RuntimeError(sha_src)
        stars, lic = bc.repo_stars_license(cand["repo"], cand["license"])
        typ, args, exe, strip = cand["install"]
        if typ == "portable-zip" and ext != ".zip":
            raise RuntimeError(f"配方 portable-zip 但资产是 {ext}")
        if typ == "msi-silent" and ext != ".msi":
            raise RuntimeError(f"配方 msi-silent 但资产是 {ext}")
        if typ in ("exe-silent", "wizard", "portable-exe") and ext != ".exe":
            raise RuntimeError(f"配方 {typ} 但资产是 {ext}")
        zip_note = ""
        if typ == "portable-zip":
            exe, strip, zip_note = bc.verify_zip_install(cand, asset)
            if "无 exe" in zip_note:
                raise RuntimeError(zip_note)
        icon_src = bc.fetch_icon(cand, asset)
        if not icon_src:
            raise RuntimeError("图标获取失败")
        app = {
            "id": cand["id"], "name": cand["name"], "desc": cand["desc"],
            "category": cand["category"], "repo": cand["repo"],
            "license": lic, "stars": stars, "starsDate": TODAY,
            "version": tag,
            "asset": {"name": asset["name"], "url": asset["browser_download_url"],
                      "size": asset["size"], "sha256": sha},
            "install": {"type": typ, "args": args, "exe": exe, "stripTopDir": strip},
            "icon": f"icons/{cand['id']}.png", "homepage": cand["homepage"],
        }
        result.update(ok=True, app=app, sha_src=sha_src, icon_src=icon_src,
                      zip_note=zip_note, note=cand["note"])
    except Exception as e:
        result["error"] = str(e)
    json.dump(result, open(cache, "w"), ensure_ascii=False)
    return result


def load_pool(current_ids):
    """上一轮已核实通过、未入选的备选池（排除 GPT4All 的 ARM 包误选缓存）。"""
    pool = {}
    for f in glob.glob(os.path.join(bc.CACHE, "v2_*.json")):
        try:
            r = json.load(open(f))
        except Exception:
            continue
        if not r.get("ok") or r["id"] in current_ids or r["id"] == "gpt4all":
            continue
        app = r["app"]
        if "arm" in app["asset"]["name"].lower():
            continue
        if r["id"] not in pool or app["stars"] > pool[r["id"]]["app"]["stars"]:
            pool[r["id"]] = r
    return pool


def main():
    only = sys.argv[1:] or None
    old = json.load(open(os.path.join(ROOT, "src", "catalog.json")))
    old_apps = old["apps"]
    current_ids = {a["id"] for a in old_apps}
    print(f"现有 {len(old_apps)} 款")
    if len(old_apps) != 100:
        print("警告：现有目录不是 100 款，请确认是否已扩充过")

    pool = load_pool(current_ids)
    pool_list = sorted(pool.values(), key=lambda r: -r["app"]["stars"])
    print(f"备选池 {len(pool_list)} 款: {[r['id'] for r in pool_list]}")

    cands = [c for c in CANDIDATES if c["id"] not in current_ids
             and c["id"] not in pool and (not only or c["id"] in only)]
    print(f"新核实 {len(cands)} 款候选…")
    with ThreadPoolExecutor(max_workers=4) as ex:
        results = list(ex.map(verify, cands))
    ok = [r for r in results if r["ok"]]
    fail = [r for r in results if not r["ok"]]
    print(f"新候选通过 {len(ok)}，失败 {len(fail)}")
    for r in fail:
        print(f"  FAIL {r['id']}: {r['error'][:150]}")
    ok_sorted = sorted(ok, key=lambda r: -r["app"]["stars"])
    for r in ok_sorted:
        a = r["app"]
        print(f"  OK {a['stars']:>7,} {a['id']} {a['category']} {a['install']['type']} {a['version']}")

    need_new = 200 - len(old_apps) - len(pool_list)
    selected_new = ok_sorted[:need_new] if need_new > 0 else []
    unselected = ok_sorted[len(selected_new):]
    print(f"需新选 {need_new}，实选 {len(selected_new)}，未选备选 {len(unselected)}")

    # 备选池图标补抓（v2 时已清理）
    cand_v2_by_id = {c["id"]: c for c in CAND_V2}
    for r in pool_list:
        icon_path = os.path.join(ROOT, "src", r["app"]["icon"])
        if not os.path.exists(icon_path):
            src = bc.fetch_icon(cand_v2_by_id[r["id"]], None)
            r["icon_src"] = src
            print(f"  pool icon {r['id']}: {src}")
    # 清理未选新候选的图标，避免打包膨胀
    for r in unselected:
        p = os.path.join(ROOT, "src", "icons", r["id"] + ".png")
        if os.path.exists(p):
            os.remove(p)

    added = pool_list + selected_new
    apps = old_apps + [r["app"] for r in added]
    assert len({a["id"] for a in apps}) == len(apps), "id 重复"
    # 备份 v2 catalog（仅首次）
    backup = os.path.join(ROOT, "tools", "catalog_v2_backup.json")
    if not os.path.exists(backup):
        json.dump(old, open(backup, "w"), ensure_ascii=False, indent=2)
    catalog = {"version": 3, "generated": TODAY, "apps": apps}
    with open(os.path.join(ROOT, "src", "catalog.json"), "w", encoding="utf-8") as f:
        json.dump(catalog, f, ensure_ascii=False, indent=2)

    stars_added = sorted(r["app"]["stars"] for r in added)
    dist = {
        "count": len(stars_added),
        "min": stars_added[0] if stars_added else 0,
        "median": int(statistics.median(stars_added)) if stars_added else 0,
        "max": stars_added[-1] if stars_added else 0,
        "over_10k": sum(1 for s in stars_added if s >= 10000),
        "over_50k": sum(1 for s in stars_added if s >= 50000),
        "under_3k": sum(1 for s in stars_added if s < 3000),
    }
    report = {
        "pool": [r["id"] for r in pool_list],
        "selected_new": [r["id"] for r in selected_new],
        "unselected_ok": [{"id": r["id"], "stars": r["app"]["stars"]} for r in unselected],
        "failures": {r["id"]: r["error"] for r in fail},
        "stars_distribution_added": dist,
        "category_added": dict(Counter(r["app"]["category"] for r in added)),
        "category_total": dict(Counter(a["category"] for a in apps)),
        "install_types_total": dict(Counter(a["install"]["type"] for a in apps)),
        "details": {r["id"]: {k: r.get(k) for k in ("sha_src", "icon_src", "zip_note", "note")}
                    for r in added},
    }
    json.dump(report, open(os.path.join(ROOT, "tools", "v3_report.json"), "w"),
              ensure_ascii=False, indent=2)
    write_catalog_md(apps, added, fail, dist, unselected)
    print(f"生成 {len(apps)} 款（旧 {len(old_apps)} + 备选池 {len(pool_list)} + 新选 {len(selected_new)}）")
    print("新增星标分布:", dist)
    return 0 if len(apps) == 200 else 2


def fmt_size(n):
    return f"{n/1e6:.1f} MB" if n >= 1e6 else f"{n/1e3:.0f} KB"


def write_catalog_md(apps, added, fail, dist, unselected):
    lines = [f"# 开源宝库软件目录（{len(apps)} 款，v0.3.0）", "",
             f"生成日期：{TODAY}。v0.3.0 新增 {len(added)} 款：上一轮已核实备选池全部启用 + "
             "新候选核实后按星标降序选入。核实方式：网页端 releases/expanded_assets 核实资产与 "
             "sha256 digest（与 API digest 同源，缺失时实下载计算）、HEAD 取精确大小、仓库网页取 "
             "stars/license、zip 中央目录 Range 读取核实便携包 exe、真实图标（官方头像/仓库图标）。",
             f"新增款星标分布：最低 {dist['min']:,}，中位 {dist['median']:,}，最高 {dist['max']:,}，"
             f"万星以上 {dist['over_10k']} 款，5 万星以上 {dist['over_50k']} 款，3 千星以下 {dist['under_3k']} 款。", ""]
    cats = {}
    for app in apps:
        cats.setdefault(app["category"], []).append(app)
    for cat, items in cats.items():
        lines += [f"## {cat}（{len(items)} 款）", "",
                  "| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |",
                  "|---|---|---|---|---|---|"]
        for app in sorted(items, key=lambda a: -a["stars"]):
            lines.append(f"| {app['name']} | {app['version']} | {fmt_size(app['asset']['size'])} "
                         f"| {app['install']['type']} | [{app['repo']}](https://github.com/{app['repo']}) "
                         f"| {app['stars']:,} |")
        lines.append("")
    lines += ["## v0.3.0 新增款核实说明", ""]
    for r in sorted(added, key=lambda r: -r["app"]["stars"]):
        app = r["app"]
        inst = app["install"]
        lines.append(f"- **{app['name']}**（{app['stars']:,} 星，{inst['type']}）：资产 `{app['asset']['name']}`，"
                     f"主程序 `{inst['exe']}`，stripTopDir={str(inst['stripTopDir']).lower()}，"
                     f"sha256 来源 {r.get('sha_src')}，图标来源 {r.get('icon_src')}。"
                     + (f" {r['zip_note']}。" if r.get("zip_note") else "")
                     + (f" {r['note']}" if r.get("note") else ""))
    lines += ["", "## 已知风险（静默参数未逐款实测）", "",
              "- exe-silent/msi-silent 静默参数按安装器类型惯例填写，未逐款在 Windows 实测；"
              "Squirrel 类安装目录固定；WiX Burn 类不支持自选目录；wizard 类打开安装向导。",
              "- Audacity MSI 的 INSTALLDIR 属性名仍未直接确认（v0.2.0 记录）。", ""]
    if unselected:
        lines += ["## 已核实未入选备选（下次扩容可用）", ""]
        for r in unselected:
            lines.append(f"- {r['app']['name']}（{r['app']['stars']:,} 星，{r['app']['category']}）")
        lines.append("")
    lines += ["## 本轮淘汰候选与原因", ""]
    for r in fail:
        lines.append(f"- **{r['id']}**：{r['error'][:200]}")
    lines.append("")
    with open(os.path.join(ROOT, "CATALOG.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines))


if __name__ == "__main__":
    sys.exit(main())
