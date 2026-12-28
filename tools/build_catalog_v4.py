#!/usr/bin/env python3
"""v0.4.0 目录扩充：200 -> 400 款，新增「桌面美化」分类。

选品：v0.3.0 已核实备选池（剔除配方不成立的 BallonsTranslator、
JPEGView 按 x64 包重核）全部启用 + 新候选核实后桌面美化优先、
其余按星标降序补足。现有桌面美化类 11 款归入「桌面美化」（不算新增）。
核实方式同 v2/v3（expanded_assets digest / HEAD 大小 / 仓库网页 stars /
zip 中央目录 / 官方头像图标）。
产出：src/catalog.json（version 4）、src/icons/*.png、CATALOG.md、
tools/v4_report.json。--validate 跑等效校验（含桌面美化分类，
原 validate_catalog.py 分类表未含新分类且文件不在本轮所有权内）。
"""
import glob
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
from candidates_v3 import CANDIDATES as CAND_V3
from candidates_v4 import CANDIDATES, TRENDING_CANDIDATES

ROOT = bc.ROOT
TODAY = "2026-12-28"
TARGET = 500
bc.MAX_DOWNLOAD = 800 * 1024 * 1024
bc.session.headers.update(
    {"User-Agent": "Mozilla/5.0 (X11; Linux x86_64) open-source-store-catalog/4.0"})

# 现有目录归入「桌面美化」（不算新增数）
RECLASSIFY = {
    "lively-wallpaper": "壁纸与主题",
    "translucenttb": "任务栏与Dock",
    "rainmeter": "小部件与启动器",
    "explorerpatcher": "任务栏与Dock",
    "everythingtoolbar": "任务栏与Dock",
    "glazewm": "窗口管理",
    "quicklook": "小部件与启动器",
    "open-shell": "任务栏与Dock",
    "windhawk": "壁纸与主题",
    "taskbarx": "任务栏与Dock",
    "elevenclock": "任务栏与Dock",
}
# 备选池归入桌面美化
POOL_DESKTOP = {"roundedtb": "任务栏与Dock", "lightbulb": "壁纸与主题"}
# 备选池剔除：zip 内只有 launch_win.bat 启动器 + 子目录 pythonw.exe，
# install.exe 无法指向可启动主程序，配方不成立。
POOL_EXCLUDE = {"ballons-translator": "zip 仅 bat 启动器+子目录 pythonw.exe，无可启动主程序 exe，配方不成立"}
# 新收桌面美化子组（报告构成用）
DESKTOP_GROUPS = {
    "atoll": "灵动岛", "dynamic-island": "灵动岛",
    "windows-dynamic-island": "灵动岛", "dynamic-island-kodali": "灵动岛",
    "pixel-perch": "灵动岛", "fluent-flyout": "灵动岛",
    "retrobar": "任务栏与Dock", "taskbar-groups": "任务栏与Dock",
    "system-tray-menu": "任务栏与Dock", "traffic-monitor": "任务栏与Dock",
    "sidebar-diagnostics": "小部件与启动器", "cairo-shell": "任务栏与Dock",
    "classic-shell": "任务栏与Dock", "winlaunch": "小部件与启动器",
    "opentaskbar": "任务栏与Dock", "deskglaze": "任务栏与Dock",
    "atelier": "壁纸与主题", "lume-desktop": "壁纸与主题",
    "muelle": "任务栏与Dock", "lucent": "任务栏与Dock",
    "azr": "壁纸与主题", "macdesk": "壁纸与主题",
    "smooth-shell": "任务栏与Dock", "winrust": "任务栏与Dock",
    "win-dynamic-desktop": "壁纸与主题", "auto-dark-mode": "壁纸与主题",
    "mica-for-everyone": "壁纸与主题", "secure-ux-theme": "壁纸与主题",
    "explorer-blur-mica": "壁纸与主题", "dwm-blur-glass": "壁纸与主题",
    "translucent-flyouts": "壁纸与主题", "winpaletter": "壁纸与主题",
    "screenplay": "壁纸与主题", "frame-rust": "壁纸与主题",
    "rectify11": "壁纸与主题",
    "folder-painter": "图标与文件夹", "iconger": "图标与文件夹",
    "icon-swapper-gui": "图标与文件夹",
    "komorebi": "窗口管理", "seelen-ui": "窗口管理", "altsnap": "窗口管理",
    "fancywm": "窗口管理", "whim": "窗口管理", "workspacer": "窗口管理",
    "bugn": "窗口管理",
    "gammy": "小部件与启动器", "monitorian": "小部件与启动器",
    "winquicklook": "小部件与启动器", "t-clock": "小部件与启动器",
    "character-map-uwp": "小部件与启动器", "hain": "小部件与启动器",
    "cat-cursor": "图标与文件夹", "phonebox": "小部件与启动器",
    "wireless-device-battery-monitor": "任务栏与Dock",
}

# 现有游戏相关归入「开源游戏」（不算新增数）
GAME_RECLASSIFY = {
    "godot": "引擎", "gdevelop": "引擎", "renpy": "引擎", "love2d": "引擎",
}
# 备选池归入开源游戏
POOL_GAME = {"defold": "引擎"}
# 新收开源游戏子组（报告构成用）
GAME_GROUPS = {
    "0ad": "游戏本体", "openrct2": "游戏本体", "supertuxkart": "游戏本体",
    "cataclysm-dda": "游戏本体", "gzdoom": "游戏本体", "veloren": "游戏本体",
    "endless-sky": "游戏本体", "unciv": "游戏本体", "openttd": "游戏本体",
    "mindustry": "游戏本体", "luanti": "游戏本体", "wesnoth": "游戏本体",
    "openra": "游戏本体",
    "pcsx2": "模拟器", "cemu": "模拟器", "ppsspp": "模拟器",
    "duckstation": "模拟器", "bizhawk": "模拟器", "mgba": "模拟器",
    "melonds": "模拟器", "desmume": "模拟器", "xenia": "模拟器",
    "shadps4": "模拟器", "flycast": "模拟器", "mame": "模拟器",
    "dosbox-staging": "模拟器", "scummvm": "模拟器", "retroarch": "模拟器",
    "dolphin-emu": "模拟器", "rpcs3": "模拟器", "ryujinx": "模拟器",
    "vita3k": "模拟器", "dosbox-x": "模拟器", "ares-emu": "模拟器",
    "sameboy": "模拟器",
    "prism-launcher": "启动器与工具", "multimc": "启动器与工具",
    "atlauncher": "启动器与工具", "gdlauncher": "启动器与工具",
    "hmcl": "启动器与工具", "playnite": "启动器与工具",
    "heroic": "启动器与工具", "modrinth-app": "启动器与工具",
    "vortex": "启动器与工具", "mod-organizer-2": "启动器与工具",
    "loot": "启动器与工具", "r2modman": "启动器与工具",
    "tmodloader": "启动器与工具", "smapi": "启动器与工具",
    "ckan": "启动器与工具", "ds4windows": "启动器与工具",
    "betterjoy": "启动器与工具", "antimicrox": "启动器与工具",
    "hidhide": "启动器与工具", "vigembus": "启动器与工具",
    "magpie": "启动器与工具", "ludusavi": "启动器与工具",
    "capframex": "启动器与工具", "special-k": "启动器与工具",
    "reshade": "启动器与工具",
    "tic80": "引擎", "solarus": "引擎", "openbor": "引擎",
    "horizon": "游戏本体", "lichii": "游戏本体",
}
RISK_SUFFIX = "（风险提示：修改/注入系统组件，系统更新后可能失效，请先建还原点）"


def cand_key(cand):
    raw = json.dumps([cand["repo"], cand["asset_patterns"], cand["install"]],
                     ensure_ascii=False)
    return hashlib.sha256(raw.encode()).hexdigest()[:16]


def verify(cand):
    cache = os.path.join(bc.CACHE, f"v4_{cand['id']}_{cand_key(cand)}.json")
    if os.path.exists(cache):
        cached = json.load(open(cache))
        # 分类以候选定义为准（分类改名/调整后缓存仍可用）
        if cached.get("ok"):
            cached["app"]["category"] = cand["category"]
            cached["app"]["desc"] = cand["desc"]
            cached["app"]["name"] = cand["name"]
            if cand.get("trending"):
                cached["app"]["trending"] = cand["trending"]
        return cached
    result = {"id": cand["id"], "ok": False}
    try:
        tag = bv2.latest_tag(cand["repo"])
        assets = bv2.expanded_assets(cand["repo"], tag)
        asset = bc.pick_asset({"assets": assets}, cand["asset_patterns"])
        if not asset:
            for pat in cand["asset_patterns"]:
                hits = [a for a in assets if re.search(pat, a["name"], re.I)
                        and not re.search(r"arm64|aarch64|\.sig$|\.asc$",
                                          a["name"], re.I)]
                if hits:
                    asset = hits[0]
                    break
        if not asset:
            raise RuntimeError("无匹配 Windows 资产，资产列表: " +
                               ", ".join(a["name"] for a in assets[:25]))
        ext = os.path.splitext(asset["name"])[1].lower()
        if ext not in (".zip", ".exe", ".msi"):
            raise RuntimeError(f"资产类型 {ext} 不支持（{asset['name']}）")
        low = asset["name"].lower()
        if "arm" in low and "x64" not in low and "win64" not in low:
            raise RuntimeError(f"疑似 ARM 包已排除（{asset['name']}）")
        if re.search(r"(win32|ia32|32bit|winxp)", low) and \
                not re.search(r"(x64|win64|64bit|x86_64|amd64)", low):
            raise RuntimeError(f"疑似 32 位包已排除（{asset['name']}）")
        asset["size"] = bv2.head_size(asset["browser_download_url"])
        if asset["size"] <= 0:
            raise RuntimeError("资产大小为 0")
        sha, sha_src = bc.asset_sha256(asset)
        if not sha:
            raise RuntimeError(sha_src)
        stars, lic = bc.repo_stars_license(cand["repo"], cand["license"])
        if stars <= 0:
            raise RuntimeError("仓库星标未取到（0）")
        if not lic or lic == "NOASSERTION":
            raise RuntimeError("许可证未确认")
        typ, args, exe, strip = cand["install"]
        if typ == "portable-zip" and ext != ".zip":
            raise RuntimeError(f"配方 portable-zip 但资产是 {ext}（{asset['name']}）")
        if typ == "msi-silent" and ext != ".msi":
            raise RuntimeError(f"配方 msi-silent 但资产是 {ext}（{asset['name']}）")
        if typ in ("exe-silent", "wizard", "portable-exe") and ext != ".exe":
            raise RuntimeError(f"配方 {typ} 但资产是 {ext}（{asset['name']}）")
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
            "install": {"type": typ, "args": args, "exe": exe,
                        "stripTopDir": strip},
            "icon": f"icons/{cand['id']}.png", "homepage": cand["homepage"],
        }
        if cand.get("trending"):
            app["trending"] = cand["trending"]
        result.update(ok=True, app=app, sha_src=sha_src, icon_src=icon_src,
                      zip_note=zip_note, note=cand["note"])
    except Exception as e:
        result["error"] = str(e)
    json.dump(result, open(cache, "w"), ensure_ascii=False)
    return result


def load_pool(current_ids):
    """v0.3.0 已核实未入选备选池（tools/v3_report.json 的 unselected_ok）。"""
    rep = json.load(open(os.path.join(ROOT, "tools", "v3_report.json")))
    want = {u["id"] for u in rep["unselected_ok"]}
    pool = {}
    for f in glob.glob(os.path.join(bc.CACHE, "v3_*.json")):
        try:
            r = json.load(open(f))
        except Exception:
            continue
        if not r.get("ok") or r["id"] not in want or r["id"] in current_ids:
            continue
        if r["id"] not in pool or r["app"]["stars"] > pool[r["id"]]["app"]["stars"]:
            pool[r["id"]] = r
    return pool


def fail_kind(err):
    for key, label in [("无 latest", "无 latest release"),
                       ("release 无资产", "release 无资产"),
                       ("无匹配 Windows 资产", "无匹配 Windows 资产"),
                       ("资产类型", "资产类型不支持(7z/msix等)"),
                       ("zip 内无 exe", "zip 内无 exe"),
                       ("配方", "配方与资产不一致"),
                       ("32 位", "仅32位包"), ("ARM", "疑似ARM包"),
                       ("图标", "图标获取失败"),
                       ("无 digest", "无digest且文件过大"),
                       ("星标", "星标未取到"), ("许可证", "许可证未确认")]:
        if key in err:
            return label
    return "其他/网络"


def main():
    only = sys.argv[1:] or None
    old = json.load(open(os.path.join(ROOT, "src", "catalog.json")))
    old_apps = old["apps"]
    current_ids = {a["id"] for a in old_apps}
    print(f"现有 {len(old_apps)} 款 version={old.get('version')}")
    if len(old_apps) != 200:
        print("警告：现有目录不是 200 款，请确认是否已扩充过")

    # 现有桌面美化类归入新分类 + 注入类风险提示
    reclassified = []
    for app in old_apps:
        if app["id"] in RECLASSIFY:
            app["category"] = "桌面美化"
            reclassified.append(app["id"])
            if app["id"] in ("explorerpatcher", "windhawk") and \
                    "风险提示" not in app["desc"]:
                app["desc"] += RISK_SUFFIX
    print(f"归入桌面美化 {len(reclassified)} 款: {reclassified}")
    game_reclassified = []
    for app in old_apps:
        if app["id"] in GAME_RECLASSIFY:
            app["category"] = "开源游戏"
            game_reclassified.append(app["id"])
    print(f"归入开源游戏 {len(game_reclassified)} 款: {game_reclassified}")

    pool = load_pool(current_ids)
    pool_excluded = {}
    for pid, reason in POOL_EXCLUDE.items():
        if pid in pool:
            pool_excluded[pid] = reason
            del pool[pid]
    # JPEGView 备选资产是 32 位 WinXP 包，按 x64 包重核
    cand_v3_by_id = {c["id"]: c for c in CAND_V3}
    if "jpegview" in pool:
        base = dict(cand_v3_by_id["jpegview"])
        base["asset_patterns"] = [r"JPEGView64_.*\.msi$"]
        base["install"] = ("msi-silent", '/qn INSTALLDIR="{dir}"',
                           "JPEGView.exe", False)
        r = verify(base)
        if r["ok"]:
            pool["jpegview"] = r
            print(f"  jpegview x64 重核通过: {r['app']['asset']['name']}")
        else:
            pool_excluded["jpegview"] = f"x64 包重核失败: {r['error'][:150]}"
            del pool["jpegview"]
    pool_list = sorted(pool.values(), key=lambda r: -r["app"]["stars"])
    for r in pool_list:
        if r["id"] in POOL_DESKTOP:
            r["app"]["category"] = "桌面美化"
        if r["id"] in POOL_GAME:
            r["app"]["category"] = "开源游戏"
    print(f"备选池启用 {len(pool_list)} 款，剔除 {pool_excluded}")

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
        print(f"  OK {a['stars']:>7,} {a['id']} {a['category']} "
              f"{a['install']['type']} {a['version']}")

    need_new = 400 - len(old_apps) - len(pool_list)  # 原计划200新增，增星100另选
    desktop_ok = [r for r in ok_sorted if r["app"]["category"] == "桌面美化"]
    game_ok = [r for r in ok_sorted if r["app"]["category"] == "开源游戏"]
    general_ok = [r for r in ok_sorted
                  if r["app"]["category"] not in ("桌面美化", "开源游戏")]
    selected_new = (desktop_ok + game_ok + general_ok)[:need_new] \
        if need_new > 0 else []
    selected_ids = {r["id"] for r in selected_new}
    unselected = [r for r in ok_sorted if r["id"] not in selected_ids]
    print(f"需新选 {need_new}（桌面通过 {len(desktop_ok)}，游戏通过 "
          f"{len(game_ok)}），实选 "
          f"{len(selected_new)}，未选备选 {len(unselected)}")

    # 近期增星热门：按增星量降序（候选表已排序）选通过的前 100
    trend_cands = [c for c in TRENDING_CANDIDATES
                   if c["id"] not in current_ids
                   and c["repo"].lower() not in
                   {a["repo"].lower() for a in old_apps}]
    print(f"增星候选核实 {len(trend_cands)} 款…")
    with ThreadPoolExecutor(max_workers=4) as ex:
        trend_results = list(ex.map(verify, trend_cands))
    trend_ok = [r for r in trend_results if r["ok"]]
    trend_fail = [r for r in trend_results if not r["ok"]]
    print(f"增星候选通过 {len(trend_ok)}，失败 {len(trend_fail)}")
    for r in trend_fail:
        print(f"  TREND FAIL {r['id']}: {r['error'][:130]}")
    trend_selected = trend_ok[:100]
    trend_unselected = trend_ok[100:]
    print(f"增星实选 {len(trend_selected)}，未选 {len(trend_unselected)}")

    # 备选池图标补抓（v0.3.0 时已清理）
    for r in pool_list:
        icon_path = os.path.join(ROOT, "src", r["app"]["icon"])
        if not os.path.exists(icon_path):
            src = bc.fetch_icon(cand_v3_by_id[r["id"]], None)
            r["icon_src"] = src
            print(f"  pool icon {r['id']}: {src}")
    # 清理未选新候选图标，避免打包膨胀
    for r in unselected + trend_unselected:
        p = os.path.join(ROOT, "src", "icons", r["id"] + ".png")
        if os.path.exists(p):
            os.remove(p)

    added = pool_list + selected_new + trend_selected
    apps = old_apps + [r["app"] for r in added]
    assert len({a["id"] for a in apps}) == len(apps), "id 重复"
    assert len({a["repo"].lower() for a in apps}) == len(apps), "repo 重复"
    catalog = {"version": 4, "generated": TODAY, "apps": apps}
    with open(os.path.join(ROOT, "src", "catalog.json"), "w",
              encoding="utf-8") as f:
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
    desktop_apps = [a for a in apps if a["category"] == "桌面美化"]
    group_of = {}
    group_of.update(RECLASSIFY)
    group_of.update(POOL_DESKTOP)
    group_of.update(DESKTOP_GROUPS)
    desktop_groups = {}
    for a in desktop_apps:
        desktop_groups.setdefault(group_of.get(a["id"], "其他"), []).append(a["id"])
    desktop_new = [r["id"] for r in added if r["app"]["category"] == "桌面美化"]
    game_apps = [a for a in apps if a["category"] == "开源游戏"]
    game_group_of = {}
    game_group_of.update(GAME_RECLASSIFY)
    game_group_of.update(POOL_GAME)
    game_group_of.update(GAME_GROUPS)
    game_groups = {}
    for a in game_apps:
        game_groups.setdefault(game_group_of.get(a["id"], "其他"),
                               []).append(a["id"])
    game_new = [r["id"] for r in added if r["app"]["category"] == "开源游戏"]
    def trend_vel(app):
        m = re.search(r"\+([\d,]+) 星", app.get("trending", ""))
        return int(m.group(1).replace(",", "")) if m else 0
    trend_vels = sorted(trend_vel(r["app"]) for r in trend_selected)
    trend_periods = Counter(
        re.match(r"(近\d+天|近24小时)", r["app"].get("trending", "")).group(1)
        if re.match(r"(近\d+天|近24小时)", r["app"].get("trending", ""))
        else "其他" for r in trend_selected)
    report = {
        "pool_used": [r["id"] for r in pool_list],
        "pool_excluded": pool_excluded,
        "reclassified": reclassified,
        "game_reclassified": game_reclassified,
        "selected_new": [r["id"] for r in selected_new],
        "unselected_ok": [{"id": r["id"], "stars": r["app"]["stars"],
                           "category": r["app"]["category"]}
                          for r in unselected],
        "failures": {r["id"]: r["error"] for r in fail},
        "failure_kinds": dict(Counter(fail_kind(r["error"]) for r in fail)),
        "stars_distribution_added": dist,
        "category_added": dict(Counter(r["app"]["category"] for r in added)),
        "category_total": dict(Counter(a["category"] for a in apps)),
        "install_types_total": dict(Counter(a["install"]["type"] for a in apps)),
        "desktop": {
            "total": len(desktop_apps),
            "reclassified": len(reclassified),
            "new": len(desktop_new),
            "new_ids": desktop_new,
            "groups": desktop_groups,
        },
        "game": {
            "total": len(game_apps),
            "reclassified": len(game_reclassified),
            "new": len(game_new),
            "new_ids": game_new,
            "groups": game_groups,
        },
        "trending": {
            "selected": len(trend_selected),
            "candidates": len(trend_cands),
            "passed": len(trend_ok),
            "failures": {r["id"]: r["error"] for r in trend_fail},
            "failure_kinds": dict(Counter(fail_kind(r["error"])
                                          for r in trend_fail)),
            "unselected_ok": [r["id"] for r in trend_unselected],
            "velocity_median": int(statistics.median(trend_vels))
            if trend_vels else 0,
            "velocity_min": trend_vels[0] if trend_vels else 0,
            "velocity_max": trend_vels[-1] if trend_vels else 0,
            "periods": dict(trend_periods),
            "source": "GitNova trends/top API（2026-12-28 查询，"
                      "past_month/past_90_days velocity 为窗口内增星量）",
            "head": [{"id": r["id"], "trending": r["app"].get("trending")}
                     for r in trend_selected[:15]],
            "ids": [r["id"] for r in trend_selected],
        },
        "details": {r["id"]: {k: r.get(k) for k in
                              ("sha_src", "icon_src", "zip_note", "note")}
                    for r in added},
    }
    json.dump(report, open(os.path.join(ROOT, "tools", "v4_report.json"), "w"),
              ensure_ascii=False, indent=2)
    write_catalog_md(apps, added, fail, dist, unselected, report)
    print(f"生成 {len(apps)} 款（旧 {len(old_apps)} + 备选池 {len(pool_list)} "
          f"+ 新选 {len(selected_new)} + 增星 {len(trend_selected)}）")
    print("增星分布:", report["trending"]["velocity_min"],
          report["trending"]["velocity_median"],
          report["trending"]["velocity_max"], report["trending"]["periods"])
    print("新增星标分布:", dist)
    print("类目总数:", report["category_total"])
    print("桌面美化:", report["desktop"]["total"],
          "归入", len(reclassified), "新收", len(desktop_new),
          {k: len(v) for k, v in desktop_groups.items()})
    print("开源游戏:", report["game"]["total"],
          "归入", len(game_reclassified), "新收", len(game_new),
          {k: len(v) for k, v in game_groups.items()})
    return 0 if len(apps) == TARGET else 2


def fmt_size(n):
    return f"{n/1e6:.1f} MB" if n >= 1e6 else f"{n/1e3:.0f} KB"


def write_catalog_md(apps, added, fail, dist, unselected, report):
    d = report["desktop"]
    lines = [f"# 开源宝库软件目录（{len(apps)} 款，v0.4.0）", "",
             f"生成日期：{TODAY}。v0.4.0 新增 {len(added)} 款：上一轮已核实备选池"
             f"启用 {len(report['pool_used'])} 款 + 新候选核实后桌面美化/开源游戏"
             "优先、其余按星标降序选入 163 款 + 近期增星热门 100 款"
             "（GitNova 增星证据，条目带 trending 字段）。新增「桌面美化」分类：现有桌面美化类 "
             f"{len(report['reclassified'])} 款归入（不算新增）+ 新收 {d['new']} 款，"
             f"桌面美化共 {d['total']} 款。核实方式：网页端 releases/expanded_assets "
             "核实资产与 sha256 digest（与 API digest 同源，缺失时实下载计算）、"
             "HEAD 取精确大小、仓库网页取 stars/license、zip 中央目录 Range 读取"
             "核实便携包 exe、真实图标（官方头像/仓库图标）。",
             f"新增款星标分布：最低 {dist['min']:,}，中位 {dist['median']:,}，"
             f"最高 {dist['max']:,}，万星以上 {dist['over_10k']} 款，"
             f"5 万星以上 {dist['over_50k']} 款，3 千星以下 {dist['under_3k']} 款。",
             "", "## 桌面美化构成", ""]
    name_of = {a["id"]: a["name"] for a in apps}
    for group, ids in d["groups"].items():
        lines.append(f"- **{group}（{len(ids)} 款）**：" +
                     "、".join(name_of.get(i, i) for i in ids))
    g = report["game"]
    lines += ["", "## 开源游戏构成", "",
              f"开源游戏共 {g['total']} 款：现有归入 {g['reclassified']} 款"
              f"（不算新增）+ 新收 {g['new']} 款。", ""]
    for group, ids in g["groups"].items():
        lines.append(f"- **{group}（{len(ids)} 款）**：" +
                     "、".join(name_of.get(i, i) for i in ids))
    lines += ["", "不收盗版启动器、外挂/作弊器、破解工具与闭源收费游戏；"
              "模拟器只收本体不带 ROM；注入类（Special K/ReShade）与"
              "第三方客户端类已在简介标注风险。", ""]
    t = report["trending"]
    lines += ["", "## 近期增星热门构成", "",
              f"增星款 {t['selected']} 款（候选 {t['candidates']}，核实通过 "
              f"{t['passed']}）。增星证据来源：{t['source']}。窗口构成："
              + "；".join(f"{k} {v} 款" for k, v in t["periods"].items())
              + f"。增星量最低 {t['velocity_min']:,}，中位 "
              f"{t['velocity_median']:,}，最高 {t['velocity_max']:,}。"
              "每款条目带 trending 字段（如「近30天 +12,345 星」）。",
              "头部：" + "、".join(
                  f"{name_of.get(h['id'], h['id'])}（{h['trending']}）"
                  for h in t["head"]), ""]
    lines += ["", "闭源收费美化软件不收：StartAllBack、Fences、Wallpaper Engine、"
              "IconPackager、DesktopOK、ReIcon、Iconoid、YoloMouse、FontBase 等。",
              "修改系统文件/注入类（SecureUxTheme、Rectify11、ExplorerPatcher、"
              "Windhawk、MicaForEveryone、DWMBlurGlass 等）已在简介标注风险提示。",
              ""]
    cats = {}
    for app in apps:
        cats.setdefault(app["category"], []).append(app)
    order = ["桌面美化", "开源游戏", "AI工具", "开发工具", "系统工具", "效率工具",
             "办公学习", "图片设计", "视频剪辑", "影音播放", "网络通讯"]
    for cat in order + [c for c in cats if c not in order]:
        items = cats.get(cat, [])
        if not items:
            continue
        lines += [f"## {cat}（{len(items)} 款）", "",
                  "| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |",
                  "|---|---|---|---|---|---|"]
        for app in sorted(items, key=lambda a: -a["stars"]):
            lines.append(
                f"| {app['name']} | {app['version']} | "
                f"{fmt_size(app['asset']['size'])} | {app['install']['type']} | "
                f"[{app['repo']}](https://github.com/{app['repo']}) | "
                f"{app['stars']:,} |")
        lines.append("")
    lines += ["## v0.4.0 新增款核实说明", ""]
    for r in sorted(added, key=lambda r: -r["app"]["stars"]):
        app = r["app"]
        inst = app["install"]
        lines.append(
            f"- **{app['name']}**（{app['stars']:,} 星，{app['category']}，"
            f"{inst['type']}）：资产 `{app['asset']['name']}`，主程序 "
            f"`{inst['exe']}`，stripTopDir={str(inst['stripTopDir']).lower()}，"
            f"sha256 来源 {r.get('sha_src')}，图标来源 {r.get('icon_src')}。"
            + (f" {r['zip_note']}。" if r.get("zip_note") else "")
            + (f" {r['note']}" if r.get("note") else ""))
    lines += ["", "## 已知风险（静默参数未逐款实测）", "",
              "- exe-silent/msi-silent 静默参数按安装器类型惯例填写，未逐款在 "
              "Windows 实测；Squirrel 类安装目录固定；WiX Burn 类不支持自选目录；"
              "wizard 类打开安装向导。",
              "- Audacity MSI 的 INSTALLDIR 属性名仍未直接确认（v0.2.0 记录）。",
              "- 桌面美化中注入/改系统文件类在系统更新后可能失效，简介已标注。", ""]
    if report["pool_excluded"]:
        lines += ["## 备选池剔除", ""]
        for pid, reason in report["pool_excluded"].items():
            lines.append(f"- **{pid}**：{reason}")
        lines.append("")
    if unselected:
        lines += ["## 已核实未入选备选（下次扩容可用）", ""]
        for r in unselected:
            lines.append(f"- {r['app']['name']}（{r['app']['stars']:,} 星，"
                         f"{r['app']['category']}）")
        lines.append("")
    lines += ["## 本轮淘汰候选与原因", "",
              "淘汰统计：" + "；".join(
                  f"{k} {v}" for k, v in report["failure_kinds"].items()), ""]
    for r in fail:
        lines.append(f"- **{r['id']}**：{r['error'][:200]}")
    lines.append("")
    with open(os.path.join(ROOT, "CATALOG.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines))


def validate(no_network=False):
    """等效校验：同 validate_catalog.py，分类表含桌面美化，期望 400 款/version 4。"""
    import requests
    from PIL import Image
    categories = {"AI工具", "视频剪辑", "图片设计", "效率工具", "办公学习",
                  "影音播放", "开发工具", "系统工具", "网络通讯", "桌面美化",
                  "开源游戏"}
    install_types = {"portable-zip", "portable-exe", "exe-silent",
                     "msi-silent", "wizard"}
    catalog = json.load(open(os.path.join(ROOT, "src", "catalog.json"),
                             encoding="utf-8"))
    apps = catalog.get("apps", [])
    errors = []
    if catalog.get("version") != 4:
        errors.append("catalog.version != 4")
    if len(apps) != TARGET:
        errors.append(f"apps 数量 {len(apps)} != {TARGET}")
    ids = [a.get("id") for a in apps]
    if len(set(ids)) != len(ids):
        errors.append("id 不唯一")
    cat_count = Counter(a.get("category") for a in apps)
    for cat in categories:
        if cat_count.get(cat, 0) < 3:
            errors.append(f"分类 {cat} 只有 {cat_count.get(cat, 0)} 款 (<3)")
    for cat in cat_count:
        if cat not in categories:
            errors.append(f"未知分类 {cat}")

    def check_url(url):
        last = ""
        for _ in range(3):
            try:
                r = requests.get(url, headers={
                    "Range": "bytes=0-0",
                    "User-Agent": "open-source-store-validate/4.0"},
                    timeout=60, stream=True)
                r.close()
                if r.status_code in (200, 206):
                    return True, f"HTTP {r.status_code}"
                last = f"HTTP {r.status_code}"
            except Exception as e:
                last = str(e)[:80]
        return False, last

    url_results = {}
    if not no_network:
        urls = [a.get("asset", {}).get("url") for a in apps]
        with ThreadPoolExecutor(max_workers=4) as ex:
            for url, res in zip(urls, ex.map(check_url, urls)):
                url_results[url] = res
    passed = 0
    icon_ok = 0
    for app in apps:
        problems = []
        for field in ("id", "name", "desc", "category", "repo", "license",
                      "stars", "starsDate", "version", "asset", "install",
                      "icon", "homepage"):
            if field not in app or app[field] in ("", None):
                problems.append(f"缺字段 {field}")
        asset = app.get("asset", {})
        for field in ("name", "url", "size", "sha256"):
            if field not in asset or asset[field] in ("", None):
                problems.append(f"缺 asset.{field}")
        if not re.fullmatch(r"[0-9a-f]{64}", str(asset.get("sha256", ""))):
            problems.append("sha256 不是 64 位小写十六进制")
        if not isinstance(asset.get("size"), int) or asset.get("size", 0) <= 0:
            problems.append("asset.size 非正整数")
        if not str(asset.get("url", "")).startswith("https://github.com/"):
            problems.append("asset.url 不是 GitHub 下载链接")
        inst = app.get("install", {})
        if inst.get("type") not in install_types:
            problems.append(f"install.type 非法: {inst.get('type')}")
        if inst.get("type") in ("portable-zip", "portable-exe", "wizard") \
                and inst.get("args"):
            problems.append("portable/wizard 的 args 应为空")
        if inst.get("type") in ("exe-silent", "msi-silent") and not inst.get("args"):
            problems.append("silent 安装 args 为空")
        if not str(inst.get("exe", "")).lower().endswith(".exe"):
            problems.append("install.exe 不是 .exe")
        if not isinstance(inst.get("stripTopDir"), bool):
            problems.append("install.stripTopDir 不是布尔")
        icon_path = os.path.join(ROOT, "src", app.get("icon", ""))
        if not os.path.isfile(icon_path) or os.path.getsize(icon_path) == 0:
            problems.append("图标文件缺失或为空")
        else:
            try:
                img = Image.open(icon_path)
                img.verify()
                img = Image.open(icon_path)
                if img.format != "PNG" or min(img.size) < 16:
                    problems.append(f"图标异常 format={img.format} size={img.size}")
                else:
                    icon_ok += 1
            except Exception as e:
                problems.append(f"图标不是有效图片: {e}")
        url_note = "skip"
        if not no_network and asset.get("url"):
            ok_url, url_note = url_results.get(asset["url"], (False, "未检"))
            if not ok_url:
                problems.append(f"资产 URL 不可达: {url_note}")
        if not problems:
            passed += 1
        print(f"[{'PASS' if not problems else 'FAIL'}] {app.get('id')} "
              f"{app.get('name')} {app.get('version')} {asset.get('name')} "
              f"url:{url_note}"
              + (f" -- {'; '.join(problems)}" if problems else ""))
    for e in errors:
        print(f"[FAIL] 全局: {e}")
    print(f"\n{passed}/{len(apps)} PASS，真实图标 {icon_ok}/{len(apps)}，"
          f"分类计数: {dict(cat_count)}")
    return 0 if passed == len(apps) == TARGET and not errors else 1


if __name__ == "__main__":
    if "--validate" in sys.argv:
        sys.exit(validate(no_network="--no-network" in sys.argv))
    sys.exit(main())
