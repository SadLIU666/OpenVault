#!/usr/bin/env python3
"""v0.2.0 目录扩充：30 -> 100 款。

核实方式（不用 GitHub API 配额）：
- GET /{repo}/releases/latest 重定向取 tag
- GET /{repo}/releases/expanded_assets/{tag} 解析资产名/URL/sha256 digest
  （与 API asset digest 同源）
- HEAD 资产 URL 取精确大小
- 仓库网页取 stars/license
- portable-zip 用 Range 读 zip 中央目录核实 exe/strip
- 图标：GitHub 组织/作者头像（官方账号 logo），字母占位不算
结果逐款缓存到 tools/cache/v2_*.json（key 含 patterns 哈希，改配方自动失效）。
产出：src/catalog.json（100 款）、src/icons/*.png、CATALOG.md、tools/v2_report.json
"""
import hashlib
import json
import os
import re
import sys
import time
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_catalog as bc
from candidates_v2 import CANDIDATES, QUOTA

ROOT = bc.ROOT
TODAY = "2026-12-28"
session = bc.session
bc.MAX_DOWNLOAD = 700 * 1024 * 1024  # 无 digest 时实下载算 sha 的上限
session.headers.update({"User-Agent": "Mozilla/5.0 (X11; Linux x86_64) open-source-store-catalog/2.0"})

# v0.1.0 已知问题修复（证据见 STATUS/CATALOG）
FIXES = {
    # HandBrake 安装器 manifest 实测 Nullsoft NSIS v3.13，配方不变仅确认
    # Jellyfin 实为 WiX Burn：/quiet /norestart，不支持自选目录；主程序无空格
    "jellyfin-media-player": {"repo": "jellyfin/jellyfin-desktop",
                              "install": {"type": "exe-silent", "args": "/quiet /norestart",
                                          "exe": "JellyfinMediaPlayer.exe", "stripTopDir": False}},
    # Lively 实测 Inno Setup 签名，配方不变；仓库已迁移
    "lively-wallpaper": {"repo": "lively-community/lively"},
    # Anki MSI 的 WIXUI_INSTALLDIR=INSTALLFOLDER，目录属性是 INSTALLFOLDER
    "anki": {"install_args": '/qn INSTALLFOLDER="{dir}"'},
}


def cand_key(cand):
    raw = json.dumps([cand["repo"], cand["asset_patterns"], cand["install"]], ensure_ascii=False)
    return hashlib.sha256(raw.encode()).hexdigest()[:16]


def latest_tag(repo):
    url = f"https://github.com/{repo}/releases/latest"
    for _ in range(5):
        r = session.get(url, allow_redirects=False, timeout=30)
        loc = r.headers.get("Location", "")
        if r.status_code in (301, 302, 307, 308) and "/releases/tag/" not in loc and loc:
            url = loc if loc.startswith("http") else "https://github.com" + loc
            continue
        break
    m = re.search(r"/releases/tag/(.+)$", loc)
    if not m:
        raise RuntimeError(f"无 latest release（HTTP {r.status_code} -> {loc or '无重定向'}）")
    return m.group(1)


def expanded_assets(repo, tag):
    url = f"https://github.com/{repo}/releases/expanded_assets/{tag}"
    r = session.get(url, timeout=60)
    if r.status_code != 200:
        raise RuntimeError(f"expanded_assets HTTP {r.status_code}")
    html = r.text
    assets = []
    # 每条资产：下载链接 + sha256 digest（可能缺失）
    for m in re.finditer(
            r'href="(/[^"]+/releases/download/[^"]+)"[^>]*>\s*<span class="text-bold">([^<]+)</span>',
            html):
        href = m.group(1); name = href.rsplit("/", 1)[-1]
        tail = html[m.end():m.end() + 4000]
        dm = re.search(r"sha256:([0-9a-f]{64})", tail)
        assets.append({"name": name,
                       "browser_download_url": "https://github.com" + href,
                       "digest": ("sha256:" + dm.group(1)) if dm else "",
                       "size": 0})
    if not assets:
        raise RuntimeError("release 无资产")
    return assets


def head_size(url):
    r = session.head(url, allow_redirects=True, timeout=60)
    if r.status_code != 200:
        # 部分资产 HEAD 不行，用 Range 0-0
        r = session.get(url, headers={"Range": "bytes=0-0"}, timeout=60)
        cr = r.headers.get("Content-Range", "")
        m = re.search(r"/(\d+)$", cr)
        if m:
            return int(m.group(1))
        raise RuntimeError(f"HEAD HTTP {r.status_code}")
    return int(r.headers.get("Content-Length", 0))


def verify(cand):
    cache = os.path.join(bc.CACHE, f"v2_{cand['id']}_{cand_key(cand)}.json")
    if os.path.exists(cache):
        return json.load(open(cache))
    result = {"id": cand["id"], "ok": False}
    try:
        tag = latest_tag(cand["repo"])
        assets = expanded_assets(cand["repo"], tag)
        asset = bc.pick_asset({"assets": assets}, cand["asset_patterns"])
        if not asset:
            raise RuntimeError("无匹配 Windows 资产，资产列表: " +
                               ", ".join(a["name"] for a in assets[:25]))
        ext = os.path.splitext(asset["name"])[1].lower()
        if ext not in (".zip", ".exe", ".msi"):
            raise RuntimeError(f"资产类型 {ext} 不支持（{asset['name']}）")
        asset["size"] = head_size(asset["browser_download_url"])
        if asset["size"] <= 0:
            raise RuntimeError("资产大小为 0")
        sha, sha_src = bc.asset_sha256(asset)
        if not sha:
            raise RuntimeError(sha_src)
        stars, lic = bc.repo_stars_license(cand["repo"], cand["license"])
        typ, args, exe, strip = cand["install"]
        # 类型与资产扩展名一致性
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


def main():
    only = sys.argv[1:] or None
    cands = [c for c in CANDIDATES if not only or c["id"] in only]
    print(f"核实 {len(cands)} 款候选…")
    with ThreadPoolExecutor(max_workers=4) as ex:
        results = list(ex.map(verify, cands))
    by_id = {r["id"]: r for r in results}
    ok = [r for r in results if r["ok"]]
    fail = [r for r in results if not r["ok"]]
    print(f"通过 {len(ok)}，失败 {len(fail)}")
    for r in fail:
        print(f"  FAIL {r['id']}: {r['error'][:160]}")

    # 按类目配额、候选顺序选 70
    selected, shortfall = [], {}
    for cat, quota in QUOTA.items():
        pool = [c for c in CANDIDATES if c["category"] == cat and by_id.get(c["id"], {}).get("ok")]
        chosen = pool[:quota]
        selected += [by_id[c["id"]] for c in chosen]
        if len(chosen) < quota:
            shortfall[cat] = (len(chosen), quota)
        print(f"{cat}: 选 {len(chosen)}/{quota}（通过池 {len(pool)}）"
              + (f" 未选备选: {[c['id'] for c in pool[quota:]]}" if len(pool) > quota else ""))
    if shortfall:
        print("缺口类目:", shortfall)

    # 合并既有 30 款 + 修复
    old = json.load(open(os.path.join(ROOT, "src", "catalog.json")))
    old_apps = old["apps"]
    for app in old_apps:
        fix = FIXES.get(app["id"])
        if fix:
            if "repo" in fix:
                app["repo"] = fix["repo"]
            if "install" in fix:
                app["install"] = fix["install"]
            if "install_args" in fix:
                app["install"]["args"] = fix["install_args"]
    new_apps = [r["app"] for r in selected]
    apps = old_apps + new_apps
    assert len({a["id"] for a in apps}) == len(apps), "id 重复"
    catalog = {"version": 2, "generated": TODAY, "apps": apps}
    with open(os.path.join(ROOT, "src", "catalog.json"), "w", encoding="utf-8") as f:
        json.dump(catalog, f, ensure_ascii=False, indent=2)

    report = {"selected": [r["id"] for r in selected],
              "failures": {r["id"]: r["error"] for r in fail},
              "shortfall": shortfall,
              "details": {r["id"]: {k: r.get(k) for k in ("sha_src", "icon_src", "zip_note", "note")}
                          for r in selected}}
    json.dump(report, open(os.path.join(ROOT, "tools", "v2_report.json"), "w"),
              ensure_ascii=False, indent=2)
    write_catalog_md(apps, selected, fail)
    print(f"生成 {len(apps)} 款（旧 {len(old_apps)} + 新 {len(new_apps)}）-> src/catalog.json")
    return 0 if len(apps) == 100 else 2


def fmt_size(n):
    return f"{n/1e6:.1f} MB" if n >= 1e6 else f"{n/1e3:.0f} KB"


def write_catalog_md(apps, selected, fail):
    lines = [f"# 开源宝库软件目录（{len(apps)} 款，v0.2.0）", "",
             f"生成日期：{TODAY}。v0.1.0 的 30 款经 GitHub API 核实；v0.2.0 新增 70 款经"
             "网页端 releases/expanded_assets 核实资产与 sha256 digest（与 API digest 同源）、"
             "HEAD 取精确大小、仓库网页取 stars/license、zip 中央目录 Range 读取核实便携包 exe。",
             "sha256 优先取官方 digest，缺失时实下载计算。", ""]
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
    lines += ["## v0.2.0 新增款核实说明", ""]
    for r in selected:
        app = r["app"]
        inst = app["install"]
        lines.append(f"- **{app['name']}**（{inst['type']}）：资产 `{app['asset']['name']}`，"
                     f"主程序 `{inst['exe']}`，stripTopDir={str(inst['stripTopDir']).lower()}，"
                     f"sha256 来源 {r['sha_src']}，图标来源 {r['icon_src']}。"
                     + (f" {r['zip_note']}。" if r.get("zip_note") else "")
                     + (f" {r['note']}" if r.get("note") else ""))
    lines += ["", "## v0.1.0 已知问题修复（v0.2.0）", "",
              "- HandBrake 安装器 manifest 实测为 Nullsoft NSIS v3.13，/S /D={dir} 配方确认。",
              "- Lively 安装器实测含 Inno Setup 签名，配方确认；仓库迁移至 lively-community/lively。",
              "- Jellyfin Media Player 实为 WiX Burn 安装器（非 NSIS），配方改为 /quiet /norestart，"
              "不支持自选目录；主程序确认为 JellyfinMediaPlayer.exe；仓库为 jellyfin/jellyfin-desktop。",
              "- Anki MSI 的 WIXUI_INSTALLDIR=INSTALLFOLDER，目录属性改为 INSTALLFOLDER。",
              "- Audacity MSI 含 WIXUI_INSTALLDIR，INSTALLDIR 属性名仍未直接确认，保持原配方并标注。", ""]
    lines += ["## 已知风险（静默参数未逐款实测）", "",
              "- exe-silent/msi-silent 静默参数按安装器类型惯例填写，未逐款在 Windows 实测；"
              "Squirrel 类（Flow Launcher/GitHub Desktop/Insomnia/Pulsar/Element/Mailspring/Wox）"
              "安装目录固定；WiX Burn 类（PowerToys/Jellyfin）不支持自选目录；wizard 类打开安装向导。",
              "- 部分主程序在子目录（OBS/Neovim/Git 等），后端启动时拼子路径。", ""]
    lines += ["## 本轮淘汰候选与原因", ""]
    for r in fail:
        lines.append(f"- **{r['id']}**：{r['error'][:200]}")
    lines.append("")
    with open(os.path.join(ROOT, "CATALOG.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines))


if __name__ == "__main__":
    sys.exit(main())
