#!/usr/bin/env python3
"""校验 src/catalog.json：200 款唯一、字段齐全、图标有效、资产 URL 可达（Range bytes=0-0）、
sha256 为 64 位十六进制。逐款输出 PASS/FAIL，全部通过退出码 0。
用法：python3 tools/validate_catalog.py [--no-network]
"""
import io
import json
import os
import re
import sys
from collections import Counter

import requests
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CATEGORIES = {"AI工具", "视频剪辑", "图片设计", "效率工具", "办公学习", "影音播放", "开发工具", "桌面美化", "开源游戏", "系统工具", "网络通讯"}
INSTALL_TYPES = {"portable-zip", "portable-exe", "portable-7z", "exe-silent", "msi-silent", "wizard"}


def check_url(url):
    """Range bytes=0-0 验证可达；网络偶发失败重试一次。返回 (ok, 说明)。"""
    last = ""
    for attempt in range(3):
        try:
            r = requests.get(url, headers={"Range": "bytes=0-0",
                                           "User-Agent": "open-source-store-validate/1.0"},
                             timeout=60, stream=True)
            r.close()
            if r.status_code in (200, 206):
                return True, f"HTTP {r.status_code}"
            last = f"HTTP {r.status_code}"
        except Exception as e:
            last = str(e)[:80]
    return False, last


def main():
    no_network = "--no-network" in sys.argv
    expected = 200
    expected_version = 3
    for a in sys.argv:
        if a.startswith("--count="):
            expected = int(a.split("=")[1])
        if a.startswith("--version="):
            expected_version = int(a.split("=")[1])
    catalog = json.load(open(os.path.join(ROOT, "src", "catalog.json"), encoding="utf-8"))
    apps = catalog.get("apps", [])
    errors = []
    if catalog.get("version") != expected_version:
        errors.append(f"catalog.version != {expected_version}")
    if len(apps) != expected:
        errors.append(f"apps 数量 {len(apps)} != {expected}")
    ids = [a.get("id") for a in apps]
    if len(set(ids)) != len(ids):
        errors.append("id 不唯一")
    cat_count = Counter(a.get("category") for a in apps)
    for cat in CATEGORIES:
        if cat_count.get(cat, 0) < 3:
            errors.append(f"分类 {cat} 只有 {cat_count.get(cat, 0)} 款 (<3)")
    for cat in cat_count:
        if cat not in CATEGORIES:
            errors.append(f"未知分类 {cat}")

    url_results = {}
    if not no_network:
        from concurrent.futures import ThreadPoolExecutor
        urls = [a.get("asset", {}).get("url") for a in apps]
        with ThreadPoolExecutor(max_workers=4) as ex:
            for url, res in zip(urls, ex.map(check_url, urls)):
                url_results[url] = res
    passed = 0
    for app in apps:
        problems = []
        for field in ("id", "name", "desc", "category", "repo", "license", "stars",
                      "starsDate", "version", "asset", "install", "icon", "homepage"):
            if field not in app or app[field] in ("", None):
                # 官网直链款无 GitHub 仓库，repo 允许为空（须有 official 字段）
                if field == "repo" and app.get("sourceType") == "official" and app.get("official"):
                    continue
                problems.append(f"缺字段 {field}")
        asset = app.get("asset", {})
        for field in ("name", "url", "size", "sha256"):
            if field not in asset or asset[field] in ("", None):
                problems.append(f"缺 asset.{field}")
        if not re.fullmatch(r"[0-9a-f]{64}", str(asset.get("sha256", ""))):
            problems.append("sha256 不是 64 位小写十六进制")
        if not isinstance(asset.get("size"), int) or asset.get("size", 0) <= 0:
            problems.append("asset.size 非正整数")
        url = str(asset.get("url", ""))
        if app.get("sourceType") == "official":
            hosts = ("download.mozilla.org", "ftp.mozilla.org", "download-installer.cdn.mozilla.net",
                     "get.videolan.org", "download.videolan.org", "www.videolan.org",
                     "download.blender.org", "www.blender.org", "mirrors.ocf.berkeley.edu",
                     "download.gimp.org", "www.gimp.org", "download.documentfoundation.org",
                     "www.libreoffice.org", "download.kde.org", "krita.org",
                     "media.inkscape.org", "inkscape.org", "dl.dolphin-emu.org", "dolphin-emu.org")
            if not url.startswith("https://") or url.split("/")[2] not in hosts:
                problems.append("官网直链 asset.url 域名不在白名单")
            off = app.get("official", {})
            for f in ("kind", "domain", "versionProbe", "checksumSource"):
                if not off.get(f):
                    problems.append(f"缺 official.{f}")
        elif not url.startswith("https://github.com/"):
            problems.append("asset.url 不是 GitHub 下载链接")
        inst = app.get("install", {})
        if inst.get("type") not in INSTALL_TYPES:
            problems.append(f"install.type 非法: {inst.get('type')}")
        if inst.get("type") in ("portable-zip", "portable-exe", "portable-7z", "wizard") and inst.get("args"):
            problems.append("portable/wizard 的 args 应为空")
        if inst.get("type") in ("exe-silent", "msi-silent") and not inst.get("args"):
            problems.append("silent 安装 args 为空")
        if not str(inst.get("exe", "")).lower().endswith(".exe"):
            problems.append("install.exe 不是 .exe")
        if not isinstance(inst.get("stripTopDir"), bool):
            problems.append("install.stripTopDir 不是布尔")
        # 图标：存在、非空、有效图片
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
            except Exception as e:
                problems.append(f"图标不是有效图片: {e}")
        # URL 可达
        url_note = "skip"
        if not no_network and asset.get("url"):
            ok, url_note = url_results.get(asset["url"], (False, "未检"))
            if not ok:
                problems.append(f"资产 URL 不可达: {url_note}")
        status = "PASS" if not problems else "FAIL"
        if not problems:
            passed += 1
        print(f"[{status}] {app.get('id')} {app.get('name')} "
              f"{app.get('version')} {asset.get('name')} url:{url_note}"
              + (f" -- {'; '.join(problems)}" if problems else ""))

    for e in errors:
        print(f"[FAIL] 全局: {e}")
    print(f"\n{passed}/{len(apps)} PASS，分类计数: {dict(cat_count)}")
    return 0 if passed == len(apps) == expected and not errors else 1


if __name__ == "__main__":
    sys.exit(main())
