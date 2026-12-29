#!/usr/bin/env python3
"""v0.5.0 目录扩充：500 -> 700 款，新增 200 以抖音/B站平台推荐为主要来源。

候选：tools/social_candidates_v5.json（平台推荐）优先，
tools/candidates_v5_github.json（GitHub 高星补足）补缺，如实标注构成。
核实同 v2/v4：latest tag / expanded_assets digest / HEAD 大小 /
仓库网页 stars+license / zip 中央目录 / 官方头像图标。
资产与配方自动推断：便携 zip > msi 静默 > exe（setup 类=向导，
非 setup 单文件=便携 exe）；不冒充静默配方。
产出：src/catalog.json（version 5）、src/icons/*.png、CATALOG.md、
tools/v5_report.json。--verify-only 只核实不写 catalog。
"""
import hashlib
import json
import os
import re
import statistics
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_catalog as bc
import build_catalog_v2 as bv2

ROOT = bc.ROOT
TODAY = "2026-12-29"
TARGET = 700
bc.MAX_DOWNLOAD = 800 * 1024 * 1024
bc.session.headers.update(
    {"User-Agent": "Mozilla/5.0 (X11; Linux x86_64) open-source-store-catalog/5.0"})

# 新增分类软上限（均衡；桌面美化/开源游戏继续补强，开发类已有 95 款压低）
CAT_CAP = {"桌面美化": 30, "开源游戏": 30, "AI工具": 30, "效率工具": 24,
           "办公学习": 24, "影音播放": 24, "视频剪辑": 24, "图片设计": 24,
           "系统工具": 20, "网络通讯": 16, "开发工具": 12}
# 红线排除：翻墙/代理/VPN、纯库/框架（平台推荐里出现也不收）
BLOCK_REPOS = {
    "clash-verge-rev/clash-verge-rev", "2dust/v2rayN", "beyondDimension/SteamTools",
    "opencv/opencv", "beyondDimension/SteamTools", "docmirror/dev-sidecar", "tesseract-ocr/tesseract", "pytorch/pytorch",
    "tensorflow/tensorflow", "huggingface/transformers", "ollama/ollama",
}
BLOCK_WORDS = re.compile(r"clash|v2ray|sing-box|shadowsocks|trojan|加速器|翻墙", re.I)
BAD_LICENSE = re.compile(r"NOASSERTION|CC-BY-NC|proprietary|unlicense-none", re.I)
BAD_ASSET = re.compile(
    r"arm64|aarch64|armv|linux|macos|darwin|osx|\.dmg$|\.deb$|\.rpm$|\.appimage$|"
    r"\.sig$|\.asc$|\.sha256|\.blockmap$|\.yml$|\.yaml$|checksums?|source|symbols|"
    r"debug|pdb|\.7z$|\.tar\.|\.msix|\.appx|ia32|win32(?!.*64)|32bit|winxp|x86(?!_64)|"
    r"-mac[-.]|mac-x64|mac-arm|i386|_386|windows_386|cuda|rocm|vulkan.*sdk|whl$|nupkg$|snupkg$", re.I)


# 已知官方带简体中文界面的大软件（仓库页未必写明，人工确认）
ZH_OFFICIAL_KNOWN = {
    "LibreOffice/core", "videolan/vlc", "mozilla/firefox", "blender/blender",
    "GNOME/gimp", "KDE/krita", "inkscape/inkscape", "audacity/audacity",
    "HandBrake/HandBrake", "obsproject/obs-studio", "telegramdesktop/tdesktop",
    "signalapp/Signal-Desktop", "element-hq/element-desktop",
    "keepassxreboot/keepassxc", "bitwarden/clients", "nextcloud/desktop",
    "syncthing/syncthing", "qbittorrent/qBittorrent", "deluge-torrent/deluge",
    "transmission/transmission", "FreeTubeApp/FreeTube", "mpv-player/mpv",
    "smplayer-dev/smplayer", "strawberrymusicplayer/strawberry",
    "clementine-player/Clementine", "KDE/kdenlive", "mltframework/shotcut",
    "OpenShot/openshot-qt", "olive-editor/olive", "NatronGitHub/Natron",
    "darktable-org/darktable", "Beep6581/RawTherapee", "digiKam/digikam",
    "FreeCAD/FreeCAD", "KiCad/kicad-source-mirror", "Prusa3D/PrusaSlicer",
    "Ultimaker/Cura", "OrcaSlicer/OrcaSlicer", "Bambulab/BambuStudio",
    "GodotEngine/godot", "dolphin-emu/dolphin", "PCSX2/pcsx2",
    "hrydgard/ppsspp", "libretro/RetroArch", "scummvm/scummvm",
    "musescore/MuseScore", "LMMS/lmms", "ardour/ardour",
    "calibre-ebook/calibre", "SumatraPDF/sumatrapdf", "siyuan-note/siyuan",
    "laurent22/joplin", "logseq/logseq", "AppFlowy-IO/AppFlowy",
    "anyproto/anytype-ts", "obsidianmd/obsidian-releases",
}


def zh_detect(repo, name="", desc=""):
    # 候选简介里的中文线索（搜集阶段人工标注）优先
    if re.search(r"原生中文|中文界面|国产", desc):
        return "原生中文"
    if re.search(r"官方.*(简体中文|中文)|含简体中文|支持中文|多语言.*中文|中文语言包", desc):
        return "官方中文"
    if "汉化" in desc:
        return "社区汉化"
    """判定中文界面支持：原生中文/官方中文/社区汉化/未确认中文。
    证据：仓库页 README 文本（repo_stars_license 已缓存）+ 已知名单。
    只有中文简介不算；无证据标未确认，不冒充。"""
    if repo in ZH_OFFICIAL_KNOWN:
        return "官方中文"
    try:
        html = bc.fetch(f"https://github.com/{repo}", ".html")
    except Exception:
        return "未确认中文"
    text = re.sub(r"<[^>]+>", " ", html)
    if re.search(r"简体中文|zh[-_]CN|Chinese \(Simplified\)|Simplified Chinese", text):
        # README 本身以中文为主 → 原生中文；英文 README 列语言支持 → 官方中文
        zh_chars = len(re.findall(r"[\u4e00-\u9fff]", text))
        return "原生中文" if zh_chars > 1500 else "官方中文"
    zh_chars = len(re.findall(r"[\u4e00-\u9fff]", text))
    if zh_chars > 1500:
        return "原生中文"
    if "汉化" in text:
        return "社区汉化"
    return "未确认中文"


def slug(name, repo):
    base = re.sub(r"[^a-z0-9]+", "-", (repo.split("/")[-1] if repo else name).lower()).strip("-")
    return base or hashlib.sha256(name.encode()).hexdigest()[:10]


def asset_score(name):
    low = name.lower()
    if BAD_ASSET.search(low):
        return None
    ext = os.path.splitext(low)[1]
    if ext not in (".zip", ".exe", ".msi"):
        return None
    score = 0
    if re.search(r"win(dows)?|x64|amd64|x86_64|64bit|win64", low):
        score += 40
    if "portable" in low:
        score += 30
    if ext == ".zip":
        score += 20
    elif ext == ".msi":
        score += 12
    if re.search(r"setup|installer|install", low):
        score += 8
    if re.search(r"full|standalone", low):
        score += 5
    if re.search(r"lite|mini|web|online|stub", low):
        score -= 10
    if re.search(r"cli|cmd|console|server|daemon|headless", low):
        score -= 15
    return score


def pick_windows_asset(assets):
    scored = []
    for a in assets:
        sc = asset_score(a["name"])
        if sc is not None:
            scored.append((sc, a))
    if not scored:
        return None
    scored.sort(key=lambda x: -x[0])
    # 无任何 Windows 标识且多资产时仍取最高分（单资产仓库常见）
    return scored[0][1]


def infer_install(cand, asset):
    name = asset["name"]
    ext = os.path.splitext(name)[1].lower()
    exe_guess = re.sub(r"[^A-Za-z0-9_.-]", "", cand["name"].split()[0]) + ".exe"
    if ext == ".zip":
        return ("portable-zip", "", exe_guess, False)
    if ext == ".msi":
        return ("msi-silent", '/qn INSTALLDIR="{dir}"', exe_guess, False)
    if re.search(r"setup|installer|install|_x64\.exe$|-win.*\.exe$", name, re.I):
        return ("wizard", "", exe_guess, False)
    return ("portable-exe", "", name, False)


def verify(cand):
    cache = os.path.join(bc.CACHE, f"v5_{cand['id']}.json")
    if os.path.exists(cache):
        cached = json.load(open(cache))
        if cached.get("ok"):
            cached["app"]["category"] = cand["category"]
            cached["app"]["desc"] = cand["desc"]
            cached["app"]["name"] = cand["name"]
            if cand.get("source"):
                cached["app"]["source"] = cand["source"]
            else:
                cached["app"].pop("source", None)
            cached["app"]["zh"] = zh_detect(cand["repo"], cand["name"], cand.get("desc", ""))
        return cached
    result = {"id": cand["id"], "ok": False, "origin": cand.get("origin", "")}
    try:
        if not cand.get("repo") or "/" not in cand["repo"]:
            raise RuntimeError("无 GitHub 仓库（平台推荐但未定位开源仓库）")
        tag = bv2.latest_tag(cand["repo"])
        assets = bv2.expanded_assets(cand["repo"], tag)
        asset = pick_windows_asset(assets)
        if not asset:
            raise RuntimeError("无匹配 Windows 资产，资产列表: " +
                               ", ".join(a["name"] for a in assets[:20]))
        asset["size"] = bv2.head_size(asset["browser_download_url"])
        if asset["size"] <= 0:
            raise RuntimeError("资产大小为 0")
        if asset["size"] > 1536 * 1024 * 1024:
            raise RuntimeError(f"资产过大 {asset['size']/1e9:.1f}GB")
        sha, sha_src = bc.asset_sha256(asset)
        if not sha:
            raise RuntimeError(sha_src)
        stars, lic = bc.repo_stars_license(cand["repo"], cand.get("license") or "")
        if stars <= 0:
            raise RuntimeError("仓库星标未取到（0）")
        if not lic or BAD_LICENSE.search(lic):
            raise RuntimeError(f"许可证未确认或非开源（{lic or '无'}）")
        typ, args, exe, strip = infer_install(cand, asset)
        zip_note = ""
        if typ == "portable-zip":
            probe = dict(cand, install=(typ, args, exe, strip))
            exe, strip, zip_note = bc.verify_zip_install(probe, asset)
            if "无 exe" in zip_note:
                raise RuntimeError(zip_note)
        icon_cand = dict(cand, install=(typ, args, exe, strip), icons=[])
        icon_src = bc.fetch_icon(icon_cand, asset)
        if not icon_src:
            raise RuntimeError("图标获取失败")
        app = {
            "id": cand["id"], "name": cand["name"], "desc": cand["desc"],
            "category": cand["category"], "repo": cand["repo"],
            "license": lic, "stars": stars, "starsDate": TODAY,
            "version": tag,
            "asset": {"name": asset["name"], "url": asset["browser_download_url"],
                      "size": asset["size"], "sha256": sha},
            "install": {"type": typ, "args": args, "exe": exe,
                        "stripTopDir": strip},
            "icon": f"icons/{cand['id']}.png",
            "homepage": f"https://github.com/{cand['repo']}",
        }
        if cand.get("source"):
            app["source"] = cand["source"]
        app["zh"] = zh_detect(cand["repo"], cand["name"], cand.get("desc", ""))
        result.update(ok=True, app=app, sha_src=sha_src, icon_src=icon_src,
                      zip_note=zip_note)
    except Exception as e:
        result["error"] = str(e)
    json.dump(result, open(cache, "w"), ensure_ascii=False)
    return result


def load_candidates(current_ids, current_repos):
    cands = []
    social = json.load(open(os.path.join(ROOT, "tools", "social_candidates_v5.json")))
    src_label = {"抖音": "抖音推荐", "B站": "B站推荐", "双平台": "抖音/B站推荐",
                 "其他": "平台推荐汇总"}
    for x in social:
        if x.get("open_source_guess") is False:
            continue
        repo = x.get("repo")
        if repo and repo.lower() in current_repos:
            continue
        if (repo or "").lower() in {b.lower() for b in BLOCK_REPOS} or BLOCK_WORDS.search(x["name"]):
            continue
        cid = slug(x["name"], repo)
        if cid in current_ids:
            cid = cid + "-2"
        cands.append({
            "id": cid, "name": x["name"], "category": x["category"],
            "repo": repo, "desc": x["desc"], "license": "",
            "origin": "social", "platform": x.get("platform", ""),
            "mentions": x.get("mentions", 1),
            "source": src_label.get(x.get("platform", ""), "平台推荐"),
        })
    gh_path = os.path.join(ROOT, "tools", "candidates_v5_github.json")
    if os.path.exists(gh_path):
        gh_list = sorted(json.load(open(gh_path)),
                         key=lambda x: -(x.get("stars_guess") or 0))[:1000]
        for x in gh_list:
            repo = x.get("repo")
            if not repo or repo.lower() in current_repos:
                continue
            if (repo or "").lower() in {b.lower() for b in BLOCK_REPOS} or BLOCK_WORDS.search(x["name"]):
                continue
            cid = slug(x["name"], repo)
            if cid in current_ids:
                cid = cid + "-2"
            cands.append({
                "id": cid, "name": x["name"], "category": x["category"],
                "repo": repo, "desc": x["desc"],
                "license": x.get("license_guess") or "",
                "origin": "github", "platform": "",
                "mentions": 0, "stars_guess": x.get("stars_guess") or 0,
                "source": "",
            })
    # 去重 id/repo，平台优先
    seen_id, seen_repo, out = set(), set(), []
    for c in sorted(cands, key=lambda c: (c["origin"] != "social", -c.get("mentions", 0))):
        if c["id"] in seen_id:
            continue
        if c["repo"] and c["repo"].lower() in seen_repo:
            continue
        seen_id.add(c["id"])
        if c["repo"]:
            seen_repo.add(c["repo"].lower())
        out.append(c)
    return out


def fail_kind(err):
    for key, label in [("无 GitHub 仓库", "未定位开源仓库"),
                       ("无 latest", "无 latest release"),
                       ("release 无资产", "release 无资产"),
                       ("无匹配 Windows", "无匹配 Windows 资产"),
                       ("许可证", "许可证未确认/非开源"),
                       ("图标", "图标获取失败"),
                       ("无 digest", "无digest且文件过大"),
                       ("资产过大", "资产过大"),
                       ("zip 内无 exe", "zip 内无 exe"),
                       ("星标", "星标未取到")]:
        if key in err:
            return label
    return "其他/网络"


def main():
    verify_only = "--verify-only" in sys.argv
    old = json.load(open(os.path.join(ROOT, "src", "catalog.json")))
    old_apps = old["apps"]
    print(f"现有 {len(old_apps)} 款 version={old.get('version')}")
    current_ids = {a["id"] for a in old_apps}
    current_repos = {a["repo"].lower() for a in old_apps if a.get("repo")}
    cands = load_candidates(current_ids, current_repos)
    print(f"候选 {len(cands)}（平台 {sum(c['origin']=='social' for c in cands)} / "
          f"GitHub补足 {sum(c['origin']=='github' for c in cands)}）")
    with ThreadPoolExecutor(max_workers=6) as ex:
        results = list(ex.map(verify, cands))
    ok = [r for r in results if r.get("ok")]
    fail = [r for r in results if not r.get("ok")]
    cand_by_id = {c["id"]: c for c in cands}
    print(f"核实通过 {len(ok)}（平台 {sum(r['origin']=='social' for r in ok)} / "
          f"GitHub {sum(r['origin']=='github' for r in ok)}），失败 {len(fail)}")
    print("失败构成:", dict(Counter(fail_kind(r.get("error", "")) for r in fail)))

    need = TARGET - len(old_apps)
    # 选择：平台优先（mentions 降序、星标降序），分类软上限；不足再 GitHub 补足
    def sort_key(r):
        c = cand_by_id[r["id"]]
        zh_boost = 0 if r["app"].get("zh") in ("原生中文", "官方中文", "社区汉化") else 1
        return (zh_boost, -c.get("mentions", 0), -r["app"]["stars"])
    selected, cat_n = [], Counter()
    for origin in ("social", "github"):
        pool = sorted([r for r in ok if r["origin"] == origin], key=sort_key)
        for r in pool:
            if len(selected) >= need:
                break
            cat = r["app"]["category"]
            if cat_n[cat] >= CAT_CAP.get(cat, 20):
                continue
            selected.append(r)
            cat_n[cat] += 1
    if len(selected) < need:  # 放宽上限补满
        chosen = {r["id"] for r in selected}
        rest = sorted([r for r in ok if r["id"] not in chosen],
                      key=lambda r: (r["origin"] != "social",) + sort_key(r))
        for r in rest:
            if len(selected) >= need:
                break
            selected.append(r)
            cat_n[r["app"]["category"]] += 1
    sel_social = sum(r["origin"] == "social" for r in selected)
    zh_n = sum(r["app"].get("zh") in ("原生中文", "官方中文", "社区汉化")
               for r in selected)
    print(f"入选 {len(selected)}/{need}（平台推荐 {sel_social} + GitHub补足 "
          f"{len(selected)-sel_social}），分类 {dict(cat_n)}，"
          f"中文界面 {zh_n}（{zh_n/max(len(selected),1):.0%}）"
          f"{dict(Counter(r['app'].get('zh','') for r in selected))}")
    report = {
        "target": TARGET, "existing": len(old_apps), "need": need,
        "candidates": len(cands), "verified_ok": len(ok),
        "selected": len(selected), "selected_social": sel_social,
        "selected_github": len(selected) - sel_social,
        "selected_categories": dict(cat_n),
        "selected_zh": dict(Counter(r["app"].get("zh", "未确认中文") for r in selected)),
        "selected_zh_ratio": round(
            sum(r["app"].get("zh") in ("原生中文", "官方中文", "社区汉化")
                for r in selected) / max(len(selected), 1), 3),
        "fail_kinds": dict(Counter(fail_kind(r.get("error", "")) for r in fail)),
        "failures": [{"id": r["id"], "origin": r["origin"],
                      "error": r.get("error", "")} for r in fail],
        "unselected_ok": [{"id": r["id"], "origin": r["origin"],
                           "stars": r["app"]["stars"]} for r in ok
                          if r not in selected],
        "added": [{"id": r["id"], "origin": r["origin"],
                   "platform": cand_by_id[r["id"]].get("platform", ""),
                   "mentions": cand_by_id[r["id"]].get("mentions", 0),
                   "stars": r["app"]["stars"],
                   "category": r["app"]["category"],
                   "zh": r["app"].get("zh", "")} for r in selected],
    }
    json.dump(report, open(os.path.join(ROOT, "tools", "v5_report.json"), "w"),
              ensure_ascii=False, indent=1)
    if verify_only:
        print("verify-only：未写 catalog")
        return
    if len(selected) < need:
        print(f"警告：入选不足 {len(selected)}/{need}，不写 catalog")
        return
    for a in old_apps:
        if "zh" not in a and a.get("repo") in ZH_OFFICIAL_KNOWN:
            a["zh"] = "官方中文"
    apps = old_apps + [r["app"] for r in selected]
    apps.sort(key=lambda a: -a.get("stars", 0))
    catalog = {"version": 5, "generated": TODAY, "apps": apps}
    json.dump(catalog, open(os.path.join(ROOT, "src", "catalog.json"), "w"),
              ensure_ascii=False, indent=1)
    write_catalog_md(apps, selected, report)
    print(f"catalog 已写 {len(apps)} 款 version=5")


def fmt_size(n):
    return f"{n/1048576:.1f} MiB" if n >= 1048576 else f"{n/1024:.0f} KiB"


def write_catalog_md(apps, selected, report):
    lines = [f"# 开源宝库目录清单（{len(apps)} 款，{TODAY} 快照）", "",
             f"v0.5.0 新增 {report['selected']} 款：平台推荐入选 "
             f"{report['selected_social']} 款 + GitHub 热门补足 "
             f"{report['selected_github']} 款。", ""]
    by_cat = {}
    for a in apps:
        by_cat.setdefault(a["category"], []).append(a)
    for cat, items in sorted(by_cat.items(), key=lambda kv: -len(kv[1])):
        lines += [f"## {cat}（{len(items)}）", "",
                  "| 软件 | 版本 | 大小 | 星标 | 许可证 | 来源 | 中文界面 | 安装类型 |",
                  "|---|---|---|---|---|---|---|---|"]
        for a in sorted(items, key=lambda x: -x.get("stars", 0)):
            lines.append(
                f"| [{a['name']}]({a['homepage']}) | {a['version']} | "
                f"{fmt_size(a['asset']['size'])} | {a['stars']:,} | "
                f"{a['license']} | {a.get('source','')} | {a['install']['type']} |")
        lines.append("")
    open(os.path.join(ROOT, "CATALOG.md"), "w").write("\n".join(lines))


if __name__ == "__main__":
    main()
