#!/usr/bin/env python3
"""开源宝库 MVP 目录生成脚本。

逐款核实 30 款开源 Windows 软件：
- GitHub API releases/latest（每款 1 次，响应缓存到 tools/cache/，重跑不重复花配额）
- stars / license 从仓库网页抓（不占 API 配额）
- sha256 优先 API asset digest；缺失且文件 <=300MB 时实下载计算；>300MB 无 digest 则淘汰
- portable-zip 用 Range 请求读 zip 中央目录，核实主程序 exe 名与顶层目录
- 图标优先仓库内官方图标，其次 GitHub 头像；字母占位不算

产出：src/catalog.json、src/icons/{id}.png、CATALOG.md
"""
import hashlib
import io
import json
import os
import re
import struct
import sys
import time
import zipfile

import requests
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CACHE = os.path.join(ROOT, "tools", "cache")
ICON_DIR = os.path.join(ROOT, "src", "icons")
os.makedirs(CACHE, exist_ok=True)
os.makedirs(ICON_DIR, exist_ok=True)

TODAY = "2026-12-28"
MAX_DOWNLOAD = 300 * 1024 * 1024

NSIS = "/S /D={dir}"
INNO = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="{dir}"'
MSI = '/qn INSTALLDIR="{dir}"'

# ---------------------------------------------------------------- 候选清单
# asset_patterns: 按优先级匹配 release 资产名（正则，忽略大小写）
# install: (type, args, exe, stripTopDir)；portable-zip 的 exe/strip 会被 zip 列表核实修正
# icons: 仓库内官方图标候选路径（raw），失败后回退 GitHub 头像
CANDIDATES = [
    # ---------------- AI工具 ----------------
    dict(id="ollama", name="Ollama", category="AI工具", repo="ollama/ollama", spare=True,
         desc="本地运行大语言模型的极简工具，一条命令跑 Llama、Qwen 等模型",
         license="MIT", homepage="https://ollama.com",
         asset_patterns=[r"^OllamaSetup\.exe$"],
         install=("exe-silent", INNO, "ollama.exe", False),
         icons=["docs/ollama.png", "app/assets/app.png"],
         note="Inno Setup 安装器；主程序 ollama.exe，托盘程序为 ollama app.exe。安装包体积大（含 CUDA 库）。"),
    dict(id="whisper-desktop", name="WhisperDesktop", category="AI工具", repo="Const-me/Whisper",
         desc="Whisper 语音转文字桌面版，离线识别（需自备模型文件）",
         license="MIT", homepage="https://github.com/Const-me/Whisper",
         asset_patterns=[r"WhisperDesktop.*\.zip$", r"Whisper.*Desktop.*\.zip$"],
         install=("portable-zip", "", "WhisperDesktop.exe", False),
         icons=["exe-icon"],
         note="官方便携 zip；需另行下载 ggml 模型。"),
    dict(id="jan", name="Jan", category="AI工具", repo="janhq/jan",
         desc="离线运行开源大模型的桌面聊天应用，界面清爽、数据不出本机",
         license="Apache-2.0", homepage="https://jan.ai",
         asset_patterns=[r"Jan.*x64.*setup\.exe$", r"Jan.*setup\.exe$", r"Jan.*\.exe$"],
         install=("exe-silent", NSIS, "Jan.exe", False),
         icons=["web-app/public/images/Jan-logo.png", "src-tauri/icons/icon.png"],
         note="Tauri NSIS 安装器，/S /D={dir} 静默；默认装到用户目录，/D 覆盖。"),
    dict(id="upscayl", name="Upscayl", category="AI工具", repo="upscayl/upscayl",
         desc="AI 图片放大增强工具，本地运行、免费无水印",
         license="AGPL-3.0", homepage="https://upscayl.org",
         asset_patterns=[r"Upscayl.*\.exe$"],
         install=("exe-silent", NSIS, "Upscayl.exe", False),
         icons=["resources/icon.png", "build/icon.png"],
         note="electron-builder NSIS 安装器。"),
    dict(id="buzz", name="Buzz", category="AI工具", repo="chidiwilliams/buzz",
         desc="基于 Whisper 的离线语音转文字工具，支持中文识别与字幕导出",
         license="MIT", homepage="https://github.com/chidiwilliams/buzz",
         asset_patterns=[r"Buzz.*windows.*\.exe$", r"Buzz.*\.exe$"],
         install=("wizard", "", "Buzz.exe", False),
         icons=["buzz/assets/buzz.ico"],
         note="安装器类型（NSIS/Inno）未确认，暂标 wizard，待 VM 实测静默参数后升级。"),
    # ---------------- 视频剪辑 ----------------
    dict(id="losslesscut", name="LosslessCut", category="视频剪辑", repo="mifi/lossless-cut", spare=True,
         desc="无损快速剪切合并视频，不重新编码、秒级导出",
         license="GPL-2.0", homepage="https://github.com/mifi/lossless-cut",
         asset_patterns=[r"LosslessCut-win-x64\.zip$", r"LosslessCut.*win.*\.zip$"],
         install=("portable-zip", "", "LosslessCut.exe", False),
         icons=["src/renderer/src/icon.png", "icon.png", "build/icon.png"],
         note="官方便携 zip。"),
    dict(id="handbrake", name="HandBrake", category="视频剪辑", repo="HandBrake/HandBrake",
         desc="开源视频转码压制利器，预设丰富、画质口碑好",
         license="GPL-2.0", homepage="https://handbrake.fr",
         asset_patterns=[r"HandBrake-.*-x86_64-Win_GUI\.exe$"],
         install=("exe-silent", NSIS, "HandBrake.exe", False),
         icons=["win/CS/HandBrakeWPF/Resources/HandBrake.png"],
         note="NSIS 安装器（待 VM 实测确认）。"),
    dict(id="obs-studio", name="OBS Studio", category="视频剪辑", repo="obsproject/obs-studio",
         desc="直播推流与录屏的事实标准，场景混音全免费",
         license="GPL-2.0", homepage="https://obsproject.com",
         asset_patterns=[r"OBS-Studio-.*-Windows\.zip$", r"OBS-Studio-.*-Windows-x64\.zip$"],
         install=("portable-zip", "", "obs64.exe", False),
         icons=["frontend/data/images/obs.png", "UI/data/images/obs.png"],
         note="便携 zip，主程序在 bin/64bit/obs64.exe 子目录；配置默认写 AppData。"),
    dict(id="shotcut", name="Shotcut", category="视频剪辑", repo="mltframework/shotcut",
         desc="免费开源非线性视频编辑器，滤镜与格式支持全面",
         license="GPL-3.0", homepage="https://shotcut.org",
         asset_patterns=[r"shotcut-win64-.*\.zip$"],
         install=("portable-zip", "", "shotcut.exe", True),
         icons=["https://commons.wikimedia.org/wiki/Special:FilePath/Shotcut%20logo.svg?width=256"],
         note="官方便携 zip。"),
    # ---------------- 效率工具 ----------------
    dict(id="localsend", name="LocalSend", category="效率工具", repo="localsend/localsend",
         desc="局域网跨平台文件互传，手机电脑免流量秒传",
         license="Apache-2.0", homepage="https://localsend.org",
         asset_patterns=[r"LocalSend-.*-windows-x86-64\.zip$", r"LocalSend.*windows.*\.zip$"],
         install=("portable-zip", "", "localsend_app.exe", False),
         icons=["app/windows/runner/resources/app_icon.ico"],
         note="官方便携 zip。"),
    dict(id="sharex", name="ShareX", category="效率工具", repo="ShareX/ShareX",
         desc="截图、录屏、OCR、图床上传一站式效率神器",
         license="GPL-3.0", homepage="https://getsharex.com",
         asset_patterns=[r"ShareX-.*-setup\.exe$", r"ShareX.*setup.*\.exe$"],
         install=("exe-silent", INNO, "ShareX.exe", False),
         icons=["ShareX/Resources/ShareX_Icon.png", "ShareX/Resources/Logo.png"],
         note="Inno Setup 安装器。"),
    dict(id="screentogif", name="ScreenToGif", category="效率工具", repo="NickeManarin/ScreenToGif",
         desc="录制屏幕并编辑导出 GIF 动图，小巧好用",
         license="MIT", homepage="https://www.screentogif.com",
         asset_patterns=[r"ScreenToGif.*Portable.*\.zip$", r"ScreenToGif.*\.zip$"],
         install=("portable-zip", "", "ScreenToGif.exe", False),
         icons=["exe-icon"],
         note="官方便携 zip。"),
    dict(id="flow-launcher", name="Flow Launcher", category="效率工具", repo="Flow-Launcher/Flow.Launcher",
         desc="键盘流快速启动器，Alt+空格秒开应用与文件",
         license="MIT", homepage="https://www.flowlauncher.com",
         asset_patterns=[r"Flow-Launcher-Setup\.exe$", r"Flow.*Setup.*\.exe$"],
         install=("exe-silent", "--silent", "Flow.Launcher.exe", False),
         icons=["Flow.Launcher/Images/app.png", "Assets/app.png"],
         note="Squirrel 安装器：--silent 静默，但安装目录固定在 %LocalAppData%\\FlowLauncher，不支持自选目录。"),
    # ---------------- 办公学习 ----------------
    dict(id="joplin", name="Joplin", category="办公学习", repo="laurent22/joplin",
         desc="开源笔记应用，Markdown 写作、多端同步、支持端到端加密",
         license="AGPL-3.0", homepage="https://joplinapp.org",
         asset_patterns=[r"Joplin-Setup-.*\.exe$"],
         install=("exe-silent", NSIS, "Joplin.exe", False),
         icons=["Assets/LinuxIcons/512x512.png", "packages/app-desktop/build/icons/512x512.png", "Assets/512x512.png"],
         note="electron-builder NSIS 安装器。"),
    dict(id="notepad-plus-plus", name="Notepad++", category="办公学习", repo="notepad-plus-plus/notepad-plus-plus",
         desc="Windows 经典文本/代码编辑器，轻快、插件丰富",
         license="GPL-3.0", homepage="https://notepad-plus-plus.org",
         asset_patterns=[r"npp\..*\.portable\.x64\.zip$", r"npp\..*portable.*\.zip$"],
         install=("portable-zip", "", "notepad++.exe", False),
         icons=["PowerEditor/src/icons/notepad-plus-plus.png"],
         note="官方便携 zip。"),
    dict(id="sumatrapdf", name="SumatraPDF", category="办公学习", repo="sumatrapdfreader/sumatrapdf", spare=True,
         desc="极速轻量 PDF/EPUB 阅读器，秒开大文件",
         license="GPL-3.0", homepage="https://www.sumatrapdfreader.org",
         asset_patterns=[r"SumatraPDF-.*-64\.zip$"],
         install=("portable-zip", "", "SumatraPDF.exe", False),
         icons=["gfx/SumatraPDF.png", "gfx/sumatrapdf-512.png", "gfx/SumatraPDF-512.png"],
         note="官方便携 zip；zip 内 exe 名以列表核实为准（可能带版本号，需后端改名）。"),
    dict(id="anki", name="Anki", category="办公学习", repo="ankitects/anki",
         desc="间隔重复记忆卡片，背单词/备考神器",
         license="AGPL-3.0", homepage="https://apps.ankiweb.net",
         asset_patterns=[r"anki-.*-win-x64\.msi$"],
         install=("msi-silent", MSI, "anki.exe", False),
         icons=["qt/aqt/data/imgs/anki-logo.png", "docs/logo.png"],
         note="新版只发 MSI；/qn INSTALLDIR={dir}，目录属性名待 VM 实测确认。"),
    dict(id="keepassxc", name="KeePassXC", category="办公学习", repo="keepassxreboot/keepassxc",
         desc="本地密码管理器，数据库自己保管、跨平台",
         license="GPL-2.0", homepage="https://keepassxc.org",
         asset_patterns=[r"KeePassXC-.*-x64\.zip$", r"KeePassXC-.*-Win64\.zip$"],
         install=("portable-zip", "", "KeePassXC.exe", False),
         icons=["share/icons/application/256x256/apps/keepassxc.png",
                "share/icons/application/512x512/apps/keepassxc.png"],
         note="官方便携 zip。"),
    # ---------------- 影音播放 ----------------
    dict(id="mpc-hc", name="MPC-HC", category="影音播放", repo="clsid2/mpc-hc",
         desc="经典轻量视频播放器，解码强、占用低",
         license="GPL-3.0", homepage="https://github.com/clsid2/mpc-hc",
         asset_patterns=[r"MPC-HC\..*\.x64\.zip$"],
         install=("portable-zip", "", "mpc-hc64.exe", False),
         icons=["src/mpc-hc/res/mpc-hc.png", "docs/mpc-hc.png"],
         note="官方便携 zip。"),
    dict(id="jellyfin-media-player", name="Jellyfin Media Player", category="影音播放",
         repo="jellyfin/jellyfin-media-player",
         desc="Jellyfin 媒体服务器的桌面播放客户端",
         license="GPL-2.0", homepage="https://jellyfin.org",
         asset_patterns=[r"JellyfinMediaPlayer-.*-windows-x64\.exe$", r"Jellyfin.*windows.*\.exe$"],
         install=("exe-silent", NSIS, "Jellyfin Media Player.exe", False),
         icons=["resources/images/icon.png", "src/images/icon.png"],
         note="NSIS 安装器；主程序 exe 名待 VM 验证。"),
    dict(id="lively-wallpaper", name="Lively Wallpaper", category="影音播放",
         repo="rocksdanister/lively",
         desc="免费开源动态壁纸，视频/网页都能做桌面背景",
         license="GPL-3.0", homepage="https://rocksdanister.github.io/lively/",
         asset_patterns=[r"lively_setup_x86_full_v.*\.exe$", r"lively.*setup.*\.exe$"],
         install=("exe-silent", INNO, "Lively.exe", False),
         icons=["exe-icon"],
         note="Inno Setup 安装器；主程序 exe 名待 VM 验证。"),
    dict(id="yt-dlp", name="yt-dlp", category="影音播放", repo="yt-dlp/yt-dlp",
         desc="命令行视频下载工具，支持上千个站点",
         license="Unlicense", homepage="https://github.com/yt-dlp/yt-dlp",
         asset_patterns=[r"^yt-dlp\.exe$"],
         install=("portable-exe", "", "yt-dlp.exe", False),
         icons=[".github/logo.png"],
         note="单文件 exe，命令行工具。"),
    # ---------------- 开发工具 ----------------
    dict(id="git-for-windows", name="Git for Windows", category="开发工具", repo="git-for-windows/git",
         desc="Windows 版 Git，含 Git Bash 与图形界面",
         license="GPL-2.0", homepage="https://gitforwindows.org",
         asset_patterns=[r"Git-.*-64-bit\.exe$"],
         install=("exe-silent", INNO, "git-bash.exe", False),
         icons=["git-extra/git.ico"],
         note="Inno Setup 安装器，官方支持 /VERYSILENT /DIR= 静默；主入口 git-bash.exe（git.exe 在 cmd 子目录）。"),
    dict(id="powershell", name="PowerShell", category="开发工具", repo="PowerShell/PowerShell",
         desc="微软开源跨平台命令行与脚本语言（pwsh 7）",
         license="MIT", homepage="https://github.com/PowerShell/PowerShell",
         asset_patterns=[r"PowerShell-.*-win-x64\.zip$"],
         install=("portable-zip", "", "pwsh.exe", False),
         icons=[],
         note="官方便携 zip。"),
    dict(id="neovim", name="Neovim", category="开发工具", repo="neovim/neovim",
         desc="现代化的 Vim 文本编辑器，插件生态活跃",
         license="Apache-2.0", homepage="https://neovim.io",
         asset_patterns=[r"nvim-win64\.zip$"],
         install=("portable-zip", "", "nvim.exe", True),
         icons=["runtime/neovim.ico"],
         note="便携 zip，主程序在 bin/nvim.exe 子目录。"),
    dict(id="winscp", name="WinSCP", category="开发工具", repo="winscp/winscp", spare=True,
         desc="SFTP/FTP 文件传输客户端，站长运维必备",
         license="GPL-3.0", homepage="https://winscp.net",
         asset_patterns=[r"WinSCP-.*-Portable\.zip$"],
         install=("portable-zip", "", "WinSCP.exe", False),
         icons=[],
         note="官方便携 zip。"),
    # ---------------- 系统工具 ----------------
    dict(id="rufus", name="Rufus", category="系统工具", repo="pbatard/rufus",
         desc="制作 Windows/Linux 启动 U 盘，小巧可靠",
         license="GPL-3.0", homepage="https://rufus.ie",
         asset_patterns=[r"rufus-[\d.]+\.exe$", r"rufus-[\d.]+_p\.exe$"],
         install=("portable-exe", "", "Rufus.exe", False),
         icons=["res/icons/rufus-128.png", "res/icons/rufus-256.png", "res/icons/rufus-64.png"],
         note="单文件 exe（便携版）；后端落盘改名为 Rufus.exe。"),
    dict(id="ventoy", name="Ventoy", category="系统工具", repo="ventoy/Ventoy",
         desc="U 盘多系统启动神器，ISO 直接拷进去就能启动",
         license="GPL-3.0", homepage="https://www.ventoy.net",
         asset_patterns=[r"ventoy-.*-windows\.zip$"],
         install=("portable-zip", "", "Ventoy2Disk.exe", True),
         icons=["IMG/ventoy.png", "doc/ventoy.png"],
         note="官方便携 zip。"),
    dict(id="peazip", name="PeaZip", category="系统工具", repo="peazip/PeaZip",
         desc="开源压缩解压工具，支持 200+ 格式",
         license="LGPL-3.0", homepage="https://peazip.github.io",
         asset_patterns=[r"peazip_portable-.*\.WIN64\.zip$", r"peazip-.*\.WIN64\.zip$"],
         install=("portable-zip", "", "peazip.exe", True),
         icons=["peazip-sources/dev/icon_peazip.png"],
         note="官方便携 zip。"),
    dict(id="7-zip", name="7-Zip", category="系统工具", repo="ip7z/7zip",
         desc="高压缩比的经典压缩软件，格式支持全面",
         license="LGPL-2.1", homepage="https://www.7-zip.org",
         asset_patterns=[r"7z[\d]+-x64\.exe$"],
         install=("exe-silent", NSIS, "7zFM.exe", False),
         icons=[],
         note="NSIS 安装器，/S /D={dir}（/D 必须为最后一个参数且不加引号，模板已满足）。"),
    dict(id="librehardwaremonitor", name="LibreHardwareMonitor", category="系统工具",
         repo="LibreHardwareMonitor/LibreHardwareMonitor",
         desc="硬件温度/风扇/电压监控，装机烤机必备",
         license="MPL-2.0", homepage="https://github.com/LibreHardwareMonitor/LibreHardwareMonitor",
         asset_patterns=[r"^LibreHardwareMonitor\.zip$"],
         install=("portable-zip", "", "LibreHardwareMonitor.exe", False),
         icons=["LibreHardwareMonitor/Resources/icon.png"],
         note="官方便携 zip（.NET 版）；另有 .NET472 版未选。"),
    dict(id="siyuan", name="思源笔记", category="办公学习", repo="siyuan-note/siyuan",
         desc="本地优先的双向链接知识管理，块级引用、中文友好",
         license="AGPL-3.0", homepage="https://b3log.org/siyuan/",
         asset_patterns=[r"siyuan-.*-win\.exe$"],
         install=("exe-silent", NSIS, "SiYuan.exe", False),
         icons=["app/electron/icon.png", "app/icon.png"],
         note="electron-builder NSIS 安装器。"),
    # ---------------- 备选（未入选时不抓取） ----------------
    dict(id="audacity", name="Audacity", category="视频剪辑", repo="audacity/audacity",
         desc="开源音频录制与编辑软件", license="GPL-3.0", homepage="https://www.audacityteam.org",
         asset_patterns=[r"audacity-win-.*-x86_64\.msi$"],
         install=("msi-silent", MSI, "Audacity.exe", False), icons=["images/Audacity_Logo.png"],
         note="新版 Windows 只发 MSI/7z；/qn INSTALLDIR={dir}，目录属性名待 VM 实测确认。"),
    dict(id="ditto", name="Ditto", category="效率工具", repo="sabrogden/Ditto", spare=True,
         desc="剪贴板历史管理工具", license="GPL-3.0", homepage="https://ditto-cp.sourceforge.io",
         asset_patterns=[r"DittoSetup_64bit.*\.exe$"],
         install=("exe-silent", NSIS, "Ditto.exe", False), icons=[], note="备选。"),
    dict(id="quicklook", name="QuickLook", category="效率工具", repo="QL-Win/QuickLook", spare=True,
         desc="空格键快速预览文件（类 macOS）", license="GPL-3.0",
         homepage="https://github.com/QL-Win/QuickLook",
         asset_patterns=[r"QuickLook-.*\.zip$"],
         install=("portable-zip", "", "QuickLook.exe", False), icons=[], note="备选。"),
    dict(id="bitwarden", name="Bitwarden", category="效率工具", repo="bitwarden/clients", spare=True,
         desc="开源密码管理器，云同步", license="GPL-3.0", homepage="https://bitwarden.com",
         asset_patterns=[r"Bitwarden-Installer-.*\.exe$"],
         install=("exe-silent", NSIS, "Bitwarden.exe", False), icons=[], note="备选。"),
    dict(id="autohotkey", name="AutoHotkey", category="开发工具", repo="AutoHotkey/AutoHotkey",
         desc="Windows 自动化脚本语言，热键与键鼠宏神器", license="GPL-2.0", homepage="https://www.autohotkey.com",
         asset_patterns=[r"AutoHotkey_.*\.zip$"],
         install=("portable-zip", "", "AutoHotkey64.exe", False), icons=[], note="官方便携 zip。"),
    dict(id="bleachbit", name="BleachBit", category="系统工具", repo="bleachbit/bleachbit", spare=True,
         desc="系统清理与隐私擦除工具", license="GPL-3.0", homepage="https://www.bleachbit.org",
         asset_patterns=[r"BleachBit-.*-portable\.zip$"],
         install=("portable-zip", "", "bleachbit.exe", False), icons=[], note="备选。"),
    dict(id="fancontrol", name="FanControl", category="系统工具", repo="Rem0o/FanControl", spare=True,
         desc="机箱/CPU 风扇曲线调速工具", license="MIT",
         homepage="https://github.com/Rem0o/FanControl",
         asset_patterns=[r"FanControl_.*\.zip$"],
         install=("portable-zip", "", "FanControl.exe", False), icons=[], note="备选。"),
    dict(id="qbittorrent", name="qBittorrent", category="系统工具", repo="qbittorrent/qBittorrent", spare=True,
         desc="开源 BT 下载客户端，无广告", license="GPL-2.0", homepage="https://www.qbittorrent.org",
         asset_patterns=[r"qbittorrent_.*_x64_setup\.exe$"],
         install=("exe-silent", NSIS, "qbittorrent.exe", False), icons=[], note="备选。"),
    dict(id="motrix", name="Motrix", category="系统工具", repo="agalwood/Motrix", spare=True,
         desc="全能下载管理器（HTTP/BT/磁力）", license="MIT", homepage="https://motrix.app",
         asset_patterns=[r"Motrix-Setup-.*\.exe$"],
         install=("exe-silent", NSIS, "Motrix.exe", False), icons=[], note="备选。"),
    dict(id="subtitle-edit", name="Subtitle Edit", category="视频剪辑", repo="SubtitleEdit/subtitleedit", spare=True,
         desc="字幕编辑与 OCR 工具", license="GPL-3.0",
         homepage="https://github.com/SubtitleEdit/subtitleedit",
         asset_patterns=[r"SE.*\.zip$"],
         install=("portable-zip", "", "SubtitleEdit.exe", False), icons=[], note="备选。"),
    dict(id="balena-etcher", name="balenaEtcher", category="系统工具", repo="balena-io/etcher", spare=True,
         desc="镜像烧录到 U 盘/SD 卡", license="Apache-2.0", homepage="https://etcher.balena.io",
         asset_patterns=[r"balenaEtcher-Setup-.*\.exe$"],
         install=("exe-silent", NSIS, "balenaEtcher.exe", False), icons=[], note="备选。"),
    dict(id="powertoys", name="PowerToys", category="系统工具", repo="microsoft/PowerToys", spare=True,
         desc="微软官方 Windows 效率工具集", license="MIT",
         homepage="https://github.com/microsoft/PowerToys",
         asset_patterns=[r"PowerToysSetup-.*-x64\.exe$"],
         install=("wizard", "", "PowerToys.exe", False), icons=[],
         note="备选。WiX burn 安装器，不支持自选目录，标 wizard。"),
    dict(id="whisper-cpp", name="whisper.cpp", category="AI工具", repo="ggml-org/whisper.cpp",
         desc="Whisper 语音识别的 C++ 本地实现，离线转写（命令行，需自备模型）", license="MIT",
         homepage="https://github.com/ggml-org/whisper.cpp",
         asset_patterns=[r"whisper-bin-x64\.zip$"],
         install=("portable-zip", "", "whisper-cli.exe", False), icons=[], note="官方便携 zip；需另行下载 ggml 模型文件。"),
]

# 入选顺序（恰好 30 款）；某款核实失败时从备选中同类替换并记录到 ELIMINATED
SELECTION = [
    "whisper-desktop", "jan", "upscayl", "buzz",
    "audacity", "handbrake", "obs-studio", "shotcut",
    "localsend", "sharex", "screentogif", "flow-launcher",
    "joplin", "notepad-plus-plus", "siyuan", "anki", "keepassxc",
    "mpc-hc", "jellyfin-media-player", "lively-wallpaper", "yt-dlp",
    "git-for-windows", "powershell", "neovim", "autohotkey",
    "rufus", "ventoy", "peazip", "7-zip", "librehardwaremonitor",
]

# 被淘汰候选与原因（核实后填写，写入 CATALOG.md）
ELIMINATED = [
    ("Ollama", "OllamaSetup.exe 实测 2.1GB（含 CUDA/MLX 库），体积过大不适合商店 MVP；AI 类换 WhisperDesktop。"),
    ("LosslessCut", "最新版 Windows 资产只有 .7z 与 appx，无 zip/常规安装器，不符合安装类型；换 Audacity。"),
    ("SumatraPDF", "GitHub 最新 release 无任何资产（安装包在官网分发）；换思源笔记。"),
    ("whisper.cpp", "最新 release 无 Windows 资产（旧版 whisper-bin-x64.zip 已停发）；换 WhisperDesktop。"),
    ("WinSCP", "winscp/winscp 仓库无 GitHub Release（官网分发）；换 AutoHotkey。"),
    ("PowerToys", "WiX burn 安装器不支持自选安装目录，未入选（备选）。"),
    ("Bitwarden / Ditto / QuickLook / BleachBit / FanControl / qBittorrent / Motrix / Subtitle Edit / balenaEtcher",
     "备选池未启用：同类名额已满，保留配方待扩容。"),
]

session = requests.Session()
session.headers.update({"User-Agent": "open-source-store-catalog/1.0",
                        "Accept": "application/vnd.github+json"})


def cache_path(key, ext):
    return os.path.join(CACHE, hashlib.sha256(key.encode()).hexdigest()[:24] + ext)


def fetch(url, ext=".bin", api=False, binary=False):
    """带缓存的 GET。api=True 时走 GitHub API（限额 60/小时，务必缓存）。"""
    p = cache_path(url, ext)
    if os.path.exists(p) and os.path.getsize(p) > 0:
        with open(p, "rb") as f:
            data = f.read()
        return data if binary else data.decode("utf-8", "replace")
    r = session.get(url, timeout=60)
    if api:
        print(f"  [api] {url} -> {r.status_code} "
              f"remaining={r.headers.get('X-RateLimit-Remaining')}")
        time.sleep(1.0)
    else:
        time.sleep(0.3)
    if r.status_code != 200:
        raise RuntimeError(f"GET {url} -> {r.status_code}")
    with open(p, "wb") as f:
        f.write(r.content)
    return r.content if binary else r.text


def latest_release(repo):
    txt = fetch(f"https://api.github.com/repos/{repo}/releases/latest", ".json", api=True)
    return json.loads(txt)


def repo_stars_license(repo, fallback_license):
    try:
        html = fetch(f"https://github.com/{repo}", ".html")
    except Exception:
        # 仓库网页抓取失败（如代理异常）时回退 GitHub API（响应带缓存）
        try:
            data = json.loads(fetch(f"https://api.github.com/repos/{repo}", ".json", api=True))
            lic = (data.get("license") or {}).get("spdx_id") or fallback_license
            return int(data.get("stargazers_count") or 0), lic
        except Exception:
            time.sleep(5)
            html = fetch(f"https://github.com/{repo}", ".html")
    m = re.search(r'"stargazerCount":(\d+)', html)
    stars = int(m.group(1)) if m else 0
    m = re.search(r'"spdxId":"([^"]+)"', html)
    lic = m.group(1) if m and m.group(1) not in ("NOASSERTION", "") else fallback_license
    return stars, lic


def pick_asset(release, patterns):
    assets = release.get("assets", [])
    for pat in patterns:
        hits = [a for a in assets if re.search(pat, a["name"], re.I)]
        # 排除明显非 x64 / 签名 / 校验文件
        hits = [a for a in hits if not re.search(
            r"arm64|aarch64|\.sig$|\.asc$|\.sha256|\.blockmap$|\.yml$|ia32|win32(?!.*64)",
            a["name"], re.I)]
        if hits:
            hits.sort(key=lambda a: (0 if re.search(r"x64|64|win64", a["name"], re.I) else 1,
                                     -a["size"]))
            return hits[0]
    return None


def asset_sha256(asset):
    """返回 (sha256, 来源)；无 digest 且 >300MB 返回 (None, 原因)。"""
    digest = asset.get("digest") or ""
    if digest.startswith("sha256:") and re.fullmatch(r"[0-9a-f]{64}", digest[7:]):
        return digest[7:], "api-digest"
    if asset["size"] > MAX_DOWNLOAD:
        return None, f"无 digest 且文件 {asset['size']/1e6:.0f}MB >300MB"
    url = asset["browser_download_url"]
    p = cache_path(url, ".asset")
    if not os.path.exists(p):
        print(f"  [download] {asset['name']} ({asset['size']/1e6:.1f}MB) 计算 sha256…")
        with session.get(url, stream=True, timeout=300) as r:
            r.raise_for_status()
            with open(p, "wb") as f:
                for chunk in r.iter_content(1 << 20):
                    f.write(chunk)
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest(), "downloaded"


def zip_listing(url, size):
    """Range 请求读 zip 中央目录，返回文件名列表；失败返回 None。"""
    p = cache_path(url, ".ziplist.json")
    if os.path.exists(p):
        return json.load(open(p))
    try:
        tail_len = min(size, 66000)
        r = session.get(url, headers={"Range": f"bytes={size-tail_len}-{size-1}"},
                        timeout=60)
        r.raise_for_status()
        tail = r.content
        eocd = tail.rfind(b"PK\x05\x06")
        if eocd < 0:
            return None
        cd_size, cd_off = struct.unpack_from("<II", tail, eocd + 12)
        if cd_off >= size - tail_len:
            cd = tail[cd_off - (size - tail_len):cd_off - (size - tail_len) + cd_size]
        else:
            r = session.get(url, headers={"Range": f"bytes={cd_off}-{cd_off+cd_size-1}"},
                            timeout=60)
            r.raise_for_status()
            cd = r.content
        names, i = [], 0
        while i + 46 <= len(cd) and cd[i:i+4] == b"PK\x01\x02":
            nlen, elen, clen = struct.unpack_from("<HHH", cd, i + 28)
            names.append(cd[i+46:i+46+nlen].decode("utf-8", "replace"))
            i += 46 + nlen + elen + clen
        json.dump(names, open(p, "w"))
        return names
    except Exception as e:
        print(f"  [zip-list fail] {e}")
        return None


def verify_zip_install(cand, asset):
    """用 zip 列表核实 exe 名与 stripTopDir，返回 (exe, strip, 说明)。"""
    typ, args, exe, strip = cand["install"]
    names = zip_listing(asset["browser_download_url"], asset["size"])
    if not names:
        return exe, strip, "zip 列表读取失败，exe/strip 未核实"
    files = [n for n in names if not n.endswith("/")]
    tops = {n.split("/")[0] for n in files}
    single_top = len(tops) == 1 and all("/" in n for n in files)
    exes = [n for n in files if n.lower().endswith(".exe")]
    # 找与预期 exe 同名的（忽略大小写）；找不到则取最浅层的 exe
    match = [n for n in exes if os.path.basename(n).lower() == exe.lower()]
    if match:
        chosen = min(match, key=lambda n: n.count("/"))
    elif exes:
        chosen = min(exes, key=lambda n: (n.count("/"), -len(n)))
    else:
        return exe, strip, "zip 内无 exe！"
    real_exe = os.path.basename(chosen)
    rel = chosen.split("/", 1)[1] if single_top else chosen
    note = f"zip 内主程序路径 {chosen}"
    if "/" in rel:
        note += f"（解压后在子目录 {os.path.dirname(rel)}/）"
    return real_exe, single_top, note


def fetch_icon(cand, asset=None):
    """返回来源说明。优先仓库官方图标，其次 GitHub 头像。
    icons 条目可为仓库内路径、完整 URL，或 "exe-icon"（从资产 exe 本体提取图标，
    需 wrestool；资产文件缓存到 tools/cache/）。"""
    dest = os.path.join(ICON_DIR, cand["id"] + ".png")
    owner = cand["repo"].split("/")[0]
    urls = []
    for path in cand.get("icons", []):
        if path == "exe-icon":
            urls.append(("exe-icon", "exe 本体图标"))
        elif path.startswith("http"):
            urls.append((path, f"官方站点图标 {path}"))
        else:
            for branch in ("main", "master"):
                urls.append((f"https://raw.githubusercontent.com/{cand['repo']}/{branch}/{path}",
                             f"仓库官方图标 {path}"))
    urls.append((f"https://github.com/{owner}.png?size=128", f"GitHub 头像 {owner}"))
    for url, src in urls:
        try:
            data = extract_exe_icon(cand, asset) if url == "exe-icon" else fetch(url, ".img", binary=True)
            if not data:
                continue
            img = Image.open(io.BytesIO(data))
            img.load()
            if img.format == "ICO":
                # 取最大帧
                sizes = img.ico.sizes()
                img.size = max(sizes)
                img.load()
            img = img.convert("RGBA")
            if max(img.size) > 256:
                img.thumbnail((256, 256))
            if min(img.size) < 16:
                continue
            img.save(dest, "PNG")
            return src
        except Exception:
            continue
    return None


def extract_exe_icon(cand, asset):
    """下载资产（缓存），从主程序 exe 的 PE 资源提取图标，返回 ico 字节。"""
    import subprocess
    import tempfile
    if not asset:
        return None
    url = asset["browser_download_url"]
    p = cache_path(url, ".asset")
    if not os.path.exists(p):
        print(f"  [download] {asset['name']} ({asset['size']/1e6:.1f}MB) 提取图标…")
        with session.get(url, stream=True, timeout=600) as r:
            r.raise_for_status()
            with open(p, "wb") as f:
                for chunk in r.iter_content(1 << 20):
                    f.write(chunk)
    exe_name = cand["install"][2]
    with tempfile.TemporaryDirectory() as td:
        exe_path = os.path.join(td, exe_name)
        if asset["name"].lower().endswith(".zip"):
            with zipfile.ZipFile(p) as z:
                member = next((n for n in z.namelist()
                               if os.path.basename(n).lower() == exe_name.lower()), None)
                if not member:
                    return None
                open(exe_path, "wb").write(z.read(member))
        else:
            exe_path = p
        ico_path = os.path.join(td, "icon.ico")
        r = subprocess.run(["wrestool", "-x", "-t14", exe_path, "-o", ico_path],
                           capture_output=True, timeout=120)
        if r.returncode != 0 or not os.path.exists(ico_path):
            return None
        return open(ico_path, "rb").read()


def main():
    by_id = {c["id"]: c for c in CANDIDATES}
    apps, failures, report = [], [], []
    for cid in SELECTION:
        cand = by_id[cid]
        print(f"== {cand['name']} ({cand['repo']})")
        try:
            rel = latest_release(cand["repo"])
            asset = pick_asset(rel, cand["asset_patterns"])
            if not asset:
                names = [a["name"] for a in rel.get("assets", [])]
                raise RuntimeError(f"无匹配 Windows 资产，release 资产: {names}")
            sha, sha_src = asset_sha256(asset)
            if not sha:
                raise RuntimeError(sha_src)
            stars, lic = repo_stars_license(cand["repo"], cand["license"])
            typ, args, exe, strip = cand["install"]
            zip_note = ""
            if typ == "portable-zip":
                exe, strip, zip_note = verify_zip_install(cand, asset)
            icon_src = fetch_icon(cand, asset)
            if not icon_src:
                raise RuntimeError("图标获取失败")
            app = {
                "id": cand["id"], "name": cand["name"], "desc": cand["desc"],
                "category": cand["category"], "repo": cand["repo"],
                "license": lic, "stars": stars, "starsDate": TODAY,
                "version": rel["tag_name"],
                "asset": {"name": asset["name"], "url": asset["browser_download_url"],
                          "size": asset["size"], "sha256": sha},
                "install": {"type": typ, "args": args, "exe": exe, "stripTopDir": strip},
                "icon": f"icons/{cand['id']}.png", "homepage": cand["homepage"],
            }
            apps.append(app)
            report.append((cand, app, sha_src, icon_src, zip_note))
            print(f"   OK {rel['tag_name']} {asset['name']} "
                  f"{asset['size']/1e6:.1f}MB sha:{sha_src} icon:{icon_src} {zip_note}")
        except Exception as e:
            failures.append((cid, str(e)))
            print(f"   FAIL {e}")
    if failures:
        print("\n失败款（需换备选并记入 ELIMINATED 后重跑）:")
        for cid, err in failures:
            print(f"  {cid}: {err}")
        # 仍写出已成功的部分供检查，但退出码非 0
    catalog = {"version": 1, "generated": TODAY, "apps": apps}
    with open(os.path.join(ROOT, "src", "catalog.json"), "w", encoding="utf-8") as f:
        json.dump(catalog, f, ensure_ascii=False, indent=2)
    write_catalog_md(report)
    print(f"\n生成 {len(apps)} 款 -> src/catalog.json / CATALOG.md")
    return 1 if failures or len(apps) != 30 else 0


def fmt_size(n):
    return f"{n/1e6:.1f} MB" if n >= 1e6 else f"{n/1e3:.0f} KB"


def write_catalog_md(report):
    lines = ["# 开源宝库 MVP 软件目录（30 款）", "",
             f"生成日期：{TODAY}。数据来源：GitHub API releases/latest（资产/digest）、"
             "仓库网页（stars/license）、zip 中央目录 Range 读取（便携包 exe 核实）。",
             "sha256 优先取 API asset digest，缺失时实下载计算。", ""]
    cats = {}
    for cand, app, *_ in report:
        cats.setdefault(app["category"], []).append((cand, app))
    for cat, items in cats.items():
        lines += [f"## {cat}（{len(items)} 款）", "",
                  "| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |",
                  "|---|---|---|---|---|---|"]
        for cand, app in items:
            lines.append(f"| {app['name']} | {app['version']} | {fmt_size(app['asset']['size'])} "
                         f"| {app['install']['type']} | [{app['repo']}](https://github.com/{app['repo']}) "
                         f"| {app['stars']:,} |")
        lines.append("")
    lines += ["## 安装配方与核实说明", ""]
    for cand, app, sha_src, icon_src, zip_note in report:
        inst = app["install"]
        lines.append(f"- **{app['name']}**（{inst['type']}）：资产 `{app['asset']['name']}`，"
                     f"主程序 `{inst['exe']}`，stripTopDir={str(inst['stripTopDir']).lower()}，"
                     f"sha256 来源 {sha_src}，图标来源 {icon_src}。"
                     + (f" {zip_note}。" if zip_note else "") + f" {cand['note']}")
    lines += ["", "## 已知风险（静默参数未实测）", "",
              "- 所有 exe-silent/msi-silent 的静默参数按安装器类型（NSIS/Inno/Squirrel/MSI）惯例填写，"
              "尚未在 Windows VM 实测；HandBrake 的 NSIS 类型为推断，Audacity/Anki 的 MSI 目录属性名"
              "INSTALLDIR 待确认，Jellyfin/Lively 主程序 exe 名待验证，Buzz 安装器类型未确认暂标 wizard。",
              "- Flow Launcher 为 Squirrel 安装器，安装目录固定，不支持自选目录。",
              "- OBS Studio / Neovim / Git for Windows 主程序在子目录（见上），后端启动时需拼子路径。",
              "- portable-exe（Rufus）落盘时需改名为 install.exe 字段名。", ""]
    lines += ["## 被淘汰候选与原因", ""]
    if ELIMINATED:
        for name, reason in ELIMINATED:
            lines.append(f"- **{name}**：{reason}")
    else:
        lines.append("- （无）")
    lines.append("")
    with open(os.path.join(ROOT, "CATALOG.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(lines))


if __name__ == "__main__":
    sys.exit(main())
