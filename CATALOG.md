# 开源宝库软件目录（500 款，v0.4.0）

生成日期：2026-12-28。v0.4.0 新增 300 款：上一轮已核实备选池启用 37 款 + 新候选核实后桌面美化/开源游戏优先、其余按星标降序选入 163 款 + 近期增星热门 100 款（GitNova 增星证据，条目带 trending 字段）。新增「桌面美化」分类：现有桌面美化类 11 款归入（不算新增）+ 新收 39 款，桌面美化共 50 款。核实方式：网页端 releases/expanded_assets 核实资产与 sha256 digest（与 API digest 同源，缺失时实下载计算）、HEAD 取精确大小、仓库网页取 stars/license、zip 中央目录 Range 读取核实便携包 exe、真实图标（官方头像/仓库图标）。
新增款星标分布：最低 1，中位 7,836，最高 219,458，万星以上 128 款，5 万星以上 28 款，3 千星以下 70 款。

## 桌面美化构成

- **壁纸与主题（13 款）**：Lively Wallpaper、Windhawk、LightBulb、Auto Dark Mode、WinDynamicDesktop、DWMBlurGlass、SecureUxTheme、Lumedesktop、Frame、WinPaletter、Azr、macdesk、Atelier
- **小部件与启动器（6 款）**：QuickLook、Rainmeter、Hain、SidebarDiagnostics、T-Clock、phonebox
- **任务栏与Dock（18 款）**：TranslucentTB、ExplorerPatcher、Open-Shell、ElevenClock、EverythingToolbar、TaskbarX、RoundedTB、TrafficMonitor、WinRust、smooth、RetroBar、Cairo Shell、Muelle、SystemTrayMenu、OpenTaskbar、DeskGlaze、Lucent、Wireless-Device-Battery-Monitor
- **窗口管理（5 款）**：GlazeWM、Seelen UI、komorebi、AltSnap、workspacer
- **灵动岛（4 款）**：PixelPerch、Atoll 灵动岛、Windows Dynamic Island、Dynamic Island (Kodali)
- **图标与文件夹（4 款）**：FolderPainter、Iconger、IconSwapperGui、cat-cursor

## 开源游戏构成

开源游戏共 51 款：现有归入 4 款（不算新增）+ 新收 47 款。

- **引擎（6 款）**：Godot Engine、GDevelop、LÖVE、Ren'Py、Defold、TIC-80
- **模拟器（14 款）**：shadPS4、PCSX2、PPSSPP、DuckStation、MAME、Cemu、Vita3K、melonDS、DOSBox-X、DeSmuME、BizHawk、Flycast、SameBoy、DOSBox Staging
- **游戏本体（11 款）**：OpenRA、OpenRCT2、Luanti、Cataclysm: DDA、Unciv、Endless Sky、Veloren、SuperTuxKart、GZDoom、horizon、Lichii
- **启动器与工具（20 款）**：Magpie、Playnite、Heroic Games Launcher、Prism Launcher、HMCL、Ludusavi、tModLoader、BetterJoy、AntiMicroX、Mod Organizer 2、SMAPI、CKAN、Modrinth App、r2modman、LOOT、HidHide、Vortex、CapFrameX、GDLauncher、ATLauncher

不收盗版启动器、外挂/作弊器、破解工具与闭源收费游戏；模拟器只收本体不带 ROM；注入类（Special K/ReShade）与第三方客户端类已在简介标注风险。


## 近期增星热门构成

增星款 100 款（候选 144，核实通过 125）。增星证据来源：GitNova trends/top API（2026-12-28 查询，past_month/past_90_days velocity 为窗口内增星量）。窗口构成：近30天 77 款；近90天 15 款；近24小时 2 款；近7天 6 款。增星量最低 305，中位 5,784，最高 76,287。每款条目带 trending 字段（如「近30天 +12,345 星」）。
头部：orca（近30天 +76,287 星）、freefall（近30天 +46,035 星）、sculta（近30天 +41,009 星）、Argus（近30天 +38,153 星）、t3code（近30天 +32,790 星）、Arke（近30天 +28,182 星）、Strata（近30天 +22,084 星）、tailremote（近30天 +19,201 星）、blood（近30天 +18,830 星）、magnitude（近30天 +16,746 星）、rscode（近30天 +16,676 星）、artcraft（近90天 +41,918 星）、cat-cursor（近24小时 +464 星）、NOCA（近30天 +13,918 星）、phonebox（近30天 +12,133 星）


闭源收费美化软件不收：StartAllBack、Fences、Wallpaper Engine、IconPackager、DesktopOK、ReIcon、Iconoid、YoloMouse、FontBase 等。
修改系统文件/注入类（SecureUxTheme、Rectify11、ExplorerPatcher、Windhawk、MicaForEveryone、DWMBlurGlass 等）已在简介标注风险提示。

## 桌面美化（50 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| TrafficMonitor | V1.86 | 1.5 MB | portable-zip | [zhongyang219/TrafficMonitor](https://github.com/zhongyang219/TrafficMonitor) | 47,516 |
| ExplorerPatcher | 26100.9711.71.3 | 12.3 MB | wizard | [valinet/ExplorerPatcher](https://github.com/valinet/ExplorerPatcher) | 34,641 |
| QuickLook | 4.6.0 | 134.1 MB | portable-zip | [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) | 26,526 |
| TranslucentTB | 2026.4 | 1.8 MB | portable-zip | [TranslucentTB/TranslucentTB](https://github.com/TranslucentTB/TranslucentTB) | 21,309 |
| Lively Wallpaper | v2.2.1.0 | 218.1 MB | exe-silent | [lively-community/lively](https://github.com/lively-community/lively) | 20,626 |
| phonebox | v0.13.5 | 53.6 MB | wizard | [ersinkoc/phonebox](https://github.com/ersinkoc/phonebox) | 20,555 |
| Seelen UI | v2.9.0 | 256.6 MB | exe-silent | [eythaann/Seelen-UI](https://github.com/eythaann/Seelen-UI) | 19,262 |
| WinRust | v0.9.0 | 49.4 MB | wizard | [HuhDept/WinRust](https://github.com/HuhDept/WinRust) | 18,843 |
| komorebi | v0.1.41 | 28.0 MB | portable-zip | [LGUG2Z/komorebi](https://github.com/LGUG2Z/komorebi) | 15,533 |
| EverythingToolbar | 3.6.0 | 19.0 MB | wizard | [stnkl/EverythingToolbar](https://github.com/stnkl/EverythingToolbar) | 15,318 |
| GlazeWM | v3.10.1 | 33.0 MB | exe-silent | [glzr-io/glazewm](https://github.com/glzr-io/glazewm) | 13,200 |
| Windhawk | v1.7.3 | 11.6 MB | exe-silent | [ramensoftware/windhawk](https://github.com/ramensoftware/windhawk) | 10,879 |
| smooth | v0.6.0 | 4.1 MB | wizard | [fursonek/smooth](https://github.com/fursonek/smooth) | 10,202 |
| Auto Dark Mode | 11.1.1.1 | 110.7 MB | wizard | [AutoDarkMode/Windows-Auto-Night-Mode](https://github.com/AutoDarkMode/Windows-Auto-Night-Mode) | 9,976 |
| Open-Shell | v4.4.198 | 9.9 MB | exe-silent | [Open-Shell/Open-Shell-Menu](https://github.com/Open-Shell/Open-Shell-Menu) | 9,583 |
| Wireless-Device-Battery-Monitor | v1.1.5 | 2.4 MB | portable-zip | [krisgfx9/Wireless-Device-Battery-Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor) | 8,914 |
| TaskbarX | 1.7.8.0 | 2.4 MB | portable-zip | [ChrisAnd1998/TaskbarX](https://github.com/ChrisAnd1998/TaskbarX) | 7,949 |
| Rainmeter | v5.0.2.5423 | 1.6 MB | exe-silent | [rainmeter/rainmeter](https://github.com/rainmeter/rainmeter) | 6,288 |
| AltSnap | 1.68 | 212 KB | portable-zip | [RamonUnch/AltSnap](https://github.com/RamonUnch/AltSnap) | 5,523 |
| WinDynamicDesktop | v5.7.0 | 75.1 MB | wizard | [t1m0thyj/WinDynamicDesktop](https://github.com/t1m0thyj/WinDynamicDesktop) | 5,094 |
| DWMBlurGlass | 2.3.1r | 3.7 MB | portable-zip | [Maplespe/DWMBlurGlass](https://github.com/Maplespe/DWMBlurGlass) | 4,754 |
| RetroBar | v1.22.122 | 13.0 MB | portable-zip | [dremin/RetroBar](https://github.com/dremin/RetroBar) | 4,531 |
| Cairo Shell | v0.4.434 | 83.0 MB | wizard | [cairoshell/cairoshell](https://github.com/cairoshell/cairoshell) | 3,432 |
| Hain | v0.7.0-beta.1 | 59.9 MB | exe-silent | [appetizermonster/hain](https://github.com/appetizermonster/hain) | 3,179 |
| SecureUxTheme | v4.0.0 | 500 KB | msi-silent | [namazso/SecureUxTheme](https://github.com/namazso/SecureUxTheme) | 3,171 |
| RoundedTB | R3.1 | 10.3 MB | portable-zip | [torchgm/RoundedTB](https://github.com/torchgm/RoundedTB) | 3,094 |
| Lumedesktop | v1.2.0 | 59.3 MB | wizard | [HloongDev/Lumedesktop](https://github.com/HloongDev/Lumedesktop) | 2,984 |
| LightBulb | 2.7.3 | 49.8 MB | portable-zip | [Tyrrrz/LightBulb](https://github.com/Tyrrrz/LightBulb) | 2,864 |
| SidebarDiagnostics | v3.6.3 | 3.9 MB | wizard | [ArcadeRenegade/SidebarDiagnostics](https://github.com/ArcadeRenegade/SidebarDiagnostics) | 2,583 |
| Frame | v3.5.0 | 53.9 MB | portable-zip | [aliumutidiz/frame-rust](https://github.com/aliumutidiz/frame-rust) | 2,545 |
| ElevenClock | 4.4.1.1 | 34.0 MB | exe-silent | [marticliment/ElevenClock](https://github.com/marticliment/ElevenClock) | 2,530 |
| PixelPerch | v1.4.2 | 3.0 MB | wizard | [Rover1218/PixelPerch](https://github.com/Rover1218/PixelPerch) | 2,366 |
| Muelle | v0.1.55 | 8.7 MB | wizard | [crafter-station/Muelle](https://github.com/crafter-station/Muelle) | 1,953 |
| WinPaletter | v1.1.0.0 | 13.6 MB | portable-exe | [Abdelrhman-AK/WinPaletter](https://github.com/Abdelrhman-AK/WinPaletter) | 1,942 |
| T-Clock | v2.1.0%2357 | 882 KB | portable-zip | [White-Tiger/T-Clock](https://github.com/White-Tiger/T-Clock) | 1,844 |
| workspacer | v0.9.11 | 72.8 MB | portable-zip | [workspacer/workspacer](https://github.com/workspacer/workspacer) | 1,796 |
| cat-cursor | v1.4 | 820 KB | portable-zip | [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor) | 1,432 |
| SystemTrayMenu | v1.3.5.0 | 74.1 MB | portable-zip | [Hofknecht/SystemTrayMenu](https://github.com/Hofknecht/SystemTrayMenu) | 888 |
| OpenTaskbar | v0.3.8-stable | 35.5 MB | wizard | [alztrk/opentaskbar](https://github.com/alztrk/opentaskbar) | 864 |
| DeskGlaze | v0.2.5 | 2.6 MB | portable-zip | [perfree/deskglaze](https://github.com/perfree/deskglaze) | 777 |
| Lucent | obsidian-3.0.0 | 8.0 MB | exe-silent | [Ayoub-Yone/Lucent](https://github.com/Ayoub-Yone/Lucent) | 487 |
| Azr | v0.1.11 | 4.4 MB | wizard | [Ericismee/Azr](https://github.com/Ericismee/Azr) | 333 |
| Atoll 灵动岛 | v2.6.0 | 84.0 MB | portable-zip | [Fuwni/dynamic-island-windows](https://github.com/Fuwni/dynamic-island-windows) | 222 |
| FolderPainter | v0.6.1 | 9.1 MB | wizard | [sizwinz/FolderPainter](https://github.com/sizwinz/FolderPainter) | 114 |
| macdesk | v1.8.8 | 2.4 MB | portable-zip | [ibi6/macdesk](https://github.com/ibi6/macdesk) | 105 |
| Iconger | v0.15.1 | 3.8 MB | portable-exe | [rs4t/iconger](https://github.com/rs4t/iconger) | 56 |
| IconSwapperGui | v2.1.2 | 7.9 MB | wizard | [aj-phillips/IconSwapperGui](https://github.com/aj-phillips/IconSwapperGui) | 22 |
| Windows Dynamic Island | v1.5.1 | 3.2 MB | wizard | [thimira20011/windows-dynamic-island](https://github.com/thimira20011/windows-dynamic-island) | 12 |
| Dynamic Island (Kodali) | v1.0 | 160.5 MB | portable-exe | [KODALIROSHAN2006/Dynamic_Island](https://github.com/KODALIROSHAN2006/Dynamic_Island) | 5 |
| Atelier | v0.2.0 | 19.8 MB | wizard | [polichdev/Atelier](https://github.com/polichdev/Atelier) | 1 |

## 开源游戏（51 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| Godot Engine | 4.8-stable | 70.0 MB | portable-zip | [godotengine/godot](https://github.com/godotengine/godot) | 123,059 |
| shadPS4 | v.0.22.0 | 34.0 MB | portable-zip | [shadps4-emu/shadPS4](https://github.com/shadps4-emu/shadPS4) | 34,586 |
| GDevelop | v5.7.290 | 164.4 MB | exe-silent | [4ian/GDevelop](https://github.com/4ian/GDevelop) | 30,655 |
| OpenRA | release-20250330 | 61.3 MB | wizard | [OpenRA/OpenRA](https://github.com/OpenRA/OpenRA) | 18,037 |
| Magpie | v0.13.1 | 10.1 MB | portable-zip | [Blinue/Magpie](https://github.com/Blinue/Magpie) | 17,070 |
| OpenRCT2 | v0.5.8 | 82.4 MB | portable-zip | [OpenRCT2/OpenRCT2](https://github.com/OpenRCT2/OpenRCT2) | 16,736 |
| PCSX2 | v2.8.2 | 46.7 MB | wizard | [PCSX2/pcsx2](https://github.com/PCSX2/pcsx2) | 16,337 |
| horizon | v0.2.97 | 31.8 MB | portable-zip | [horizon-rust/horizon](https://github.com/horizon-rust/horizon) | 16,248 |
| PPSSPP | v2.0.2 | 20.7 MB | portable-zip | [hrydgard/ppsspp](https://github.com/hrydgard/ppsspp) | 15,414 |
| Playnite | 10.68 | 163.3 MB | wizard | [JosefNemec/Playnite](https://github.com/JosefNemec/Playnite) | 14,860 |
| Luanti | 5.18.1 | 17.8 MB | portable-zip | [luanti-org/luanti](https://github.com/luanti-org/luanti) | 14,028 |
| Cataclysm: DDA | 0.I-1 | 335.6 MB | portable-zip | [CleverRaven/Cataclysm-DDA](https://github.com/CleverRaven/Cataclysm-DDA) | 13,714 |
| Heroic Games Launcher | v2.22.4 | 154.8 MB | exe-silent | [Heroic-Games-Launcher/HeroicGamesLauncher](https://github.com/Heroic-Games-Launcher/HeroicGamesLauncher) | 13,029 |
| Unciv | 5.0.11 | 105.4 MB | portable-zip | [yairm210/Unciv](https://github.com/yairm210/Unciv) | 11,783 |
| Prism Launcher | 12.0.0 | 24.2 MB | wizard | [PrismLauncher/PrismLauncher](https://github.com/PrismLauncher/PrismLauncher) | 11,511 |
| HMCL | v3.17.3 | 12.1 MB | portable-exe | [HMCL-dev/HMCL](https://github.com/HMCL-dev/HMCL) | 11,329 |
| DuckStation | latest | 78.2 MB | portable-zip | [stenzek/duckstation](https://github.com/stenzek/duckstation) | 11,198 |
| Lichii | build-817 | 113.2 MB | portable-zip | [zortos293/Lichii](https://github.com/zortos293/Lichii) | 11,095 |
| MAME | mame0289 | 87.6 MB | wizard | [mamedev/mame](https://github.com/mamedev/mame) | 10,851 |
| Cemu | v2.6 | 26.4 MB | portable-zip | [cemu-project/Cemu](https://github.com/cemu-project/Cemu) | 10,369 |
| LÖVE | 11.5 | 4.5 MB | portable-zip | [love2d/love](https://github.com/love2d/love) | 9,111 |
| Endless Sky | v0.11.4 | 371.0 MB | portable-zip | [endless-sky/endless-sky](https://github.com/endless-sky/endless-sky) | 7,831 |
| Veloren | nightly | 418.7 MB | portable-zip | [veloren/veloren](https://github.com/veloren/veloren) | 7,780 |
| Ren'Py | 8.6.2.26112614 | 164.6 MB | portable-zip | [renpy/renpy](https://github.com/renpy/renpy) | 7,198 |
| Ludusavi | v0.32.2 | 16.9 MB | portable-zip | [mtkennerly/ludusavi](https://github.com/mtkennerly/ludusavi) | 6,804 |
| Defold | 1.14.2 | 288.2 MB | portable-zip | [defold/defold](https://github.com/defold/defold) | 6,568 |
| TIC-80 | v1.4.1 | 4.4 MB | portable-zip | [nesbox/TIC-80](https://github.com/nesbox/TIC-80) | 6,254 |
| Vita3K | continuous | 38.4 MB | portable-zip | [Vita3K/Vita3K](https://github.com/Vita3K/Vita3K) | 6,123 |
| tModLoader | v2026.10.3.1 | 61.2 MB | portable-zip | [tModLoader/tModLoader](https://github.com/tModLoader/tModLoader) | 5,914 |
| SuperTuxKart | 1.5 | 723.2 MB | wizard | [supertuxkart/stk-code](https://github.com/supertuxkart/stk-code) | 5,554 |
| melonDS | 1.1 | 19.5 MB | portable-zip | [melonDS-emu/melonDS](https://github.com/melonDS-emu/melonDS) | 5,337 |
| BetterJoy | v7.1 | 4.4 MB | portable-zip | [Davidobot/BetterJoy](https://github.com/Davidobot/BetterJoy) | 4,856 |
| AntiMicroX | 3.6.2 | 20.5 MB | portable-zip | [AntiMicroX/antimicrox](https://github.com/AntiMicroX/antimicrox) | 4,223 |
| DOSBox-X | dosbox-x-v2026.12.01 | 44.4 MB | portable-zip | [joncampbell123/dosbox-x](https://github.com/joncampbell123/dosbox-x) | 3,865 |
| DeSmuME | release_0_9_13 | 6.1 MB | portable-zip | [TASEmulators/desmume](https://github.com/TASEmulators/desmume) | 3,722 |
| Mod Organizer 2 | v2.5.2 | 147.5 MB | wizard | [ModOrganizer2/modorganizer](https://github.com/ModOrganizer2/modorganizer) | 3,220 |
| GZDoom | g4.14.2 | 21.9 MB | portable-zip | [ZDoom/gzdoom](https://github.com/ZDoom/gzdoom) | 3,128 |
| BizHawk | 2.11.1 | 98.0 MB | portable-zip | [TASEmulators/BizHawk](https://github.com/TASEmulators/BizHawk) | 2,854 |
| SMAPI | 4.5.2 | 41.9 MB | portable-zip | [Pathoschild/SMAPI](https://github.com/Pathoschild/SMAPI) | 2,849 |
| Flycast | v2.7 | 9.9 MB | portable-zip | [flyinghead/flycast](https://github.com/flyinghead/flycast) | 2,751 |
| CKAN | v1.36.4 | 7.9 MB | portable-exe | [KSP-CKAN/CKAN](https://github.com/KSP-CKAN/CKAN) | 2,735 |
| Modrinth App | v0.25.1 | 34.4 MB | wizard | [modrinth/code](https://github.com/modrinth/code) | 2,643 |
| r2modman | v3.2.23 | 166.1 MB | exe-silent | [ebkr/r2modmanPlus](https://github.com/ebkr/r2modmanPlus) | 2,445 |
| SameBoy | v1.0.5 | 1.6 MB | portable-zip | [LIJI32/SameBoy](https://github.com/LIJI32/SameBoy) | 2,272 |
| DOSBox Staging | v0.83.1 | 37.7 MB | portable-zip | [dosbox-staging/dosbox-staging](https://github.com/dosbox-staging/dosbox-staging) | 1,864 |
| LOOT | 0.29.2 | 20.6 MB | wizard | [loot/loot](https://github.com/loot/loot) | 1,807 |
| HidHide | v1.5.230.0 | 8.1 MB | wizard | [nefarius/HidHide](https://github.com/nefarius/HidHide) | 1,650 |
| Vortex | v2.12.0 | 383.6 MB | wizard | [Nexus-Mods/Vortex](https://github.com/Nexus-Mods/Vortex) | 1,604 |
| CapFrameX | v1.9.3 | 80.0 MB | portable-zip | [CXWorld/CapFrameX](https://github.com/CXWorld/CapFrameX) | 1,470 |
| GDLauncher | v1.1.30 | 77.4 MB | wizard | [gorilla-devs/GDLauncher](https://github.com/gorilla-devs/GDLauncher) | 1,185 |
| ATLauncher | v3.4.43.1 | 29.0 MB | wizard | [ATLauncher/ATLauncher](https://github.com/ATLauncher/ATLauncher) | 870 |

## AI工具（44 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| orca | v1.4.325 | 278.1 MB | wizard | [stablyai/orca](https://github.com/stablyai/orca) | 219,458 |
| Ollama | v0.40.26 | 2109.4 MB | exe-silent | [ollama/ollama](https://github.com/ollama/ollama) | 191,700 |
| cc-switch | v4.0.64 | 21.4 MB | portable-zip | [farion1231/cc-switch](https://github.com/farion1231/cc-switch) | 164,675 |
| pi | v1.12.0 | 62.1 MB | portable-zip | [earendil-works/pi](https://github.com/earendil-works/pi) | 130,183 |
| t3code | v0.1.18 | 197.7 MB | portable-zip | [pingdotgg/t3code](https://github.com/pingdotgg/t3code) | 115,132 |
| OmniRoute | v3.8.56 | 387.3 MB | wizard | [cheaper-inference/OmniRoute](https://github.com/cheaper-inference/OmniRoute) | 97,238 |
| rtk | v1.4.0 | 6.2 MB | portable-zip | [rtk-ai/rtk](https://github.com/rtk-ai/rtk) | 91,496 |
| LobeHub | v2.3.12 | 172.3 MB | exe-silent | [lobehub/lobe-chat](https://github.com/lobehub/lobe-chat) | 86,983 |
| GPT4All | v3.10.0 | 744.5 MB | wizard | [nomic-ai/gpt4all](https://github.com/nomic-ai/gpt4all) | 77,337 |
| hindsight | v1.4.1 | 4.6 MB | portable-exe | [hindsightai/hindsight](https://github.com/hindsightai/hindsight) | 76,862 |
| Strata | v0.2.44 | 64.2 MB | portable-zip | [Niko1221/Strata](https://github.com/Niko1221/Strata) | 70,771 |
| freellmapi | v0.16.89 | 157.3 MB | portable-zip | [tashfeenahmed/freellmapi](https://github.com/tashfeenahmed/freellmapi) | 69,980 |
| AnythingLLM | v1.21.0 | 304.0 MB | exe-silent | [Mintplex-Labs/anything-llm](https://github.com/Mintplex-Labs/anything-llm) | 69,718 |
| DeepTutor | v1.7.7 | 557.0 MB | portable-zip | [HKUDS/DeepTutor](https://github.com/HKUDS/DeepTutor) | 69,655 |
| colibri | v2.5.0 | 151.3 MB | portable-zip | [JustVugg/colibri](https://github.com/JustVugg/colibri) | 57,869 |
| craft-anything | v0.7.0 | 73.7 MB | portable-zip | [storytold/craft-anything](https://github.com/storytold/craft-anything) | 56,625 |
| Upscayl | v2.15.0 | 260.9 MB | exe-silent | [upscayl/upscayl](https://github.com/upscayl/upscayl) | 55,113 |
| Cherry Studio | v2.2.12 | 324.7 MB | exe-silent | [CherryHQ/cherry-studio](https://github.com/CherryHQ/cherry-studio) | 54,886 |
| ChatGPT Desktop | v1.1.0 | 6.5 MB | msi-silent | [lencx/ChatGPT](https://github.com/lencx/ChatGPT) | 54,856 |
| Magpie Agent | v0.1.7924 | 136.3 MB | portable-exe | [yetone/magpie](https://github.com/yetone/magpie) | 53,060 |
| Umi-OCR | v2.1.5 | 134.3 MB | wizard | [hiroi-sora/Umi-OCR](https://github.com/hiroi-sora/Umi-OCR) | 49,756 |
| Jan | v0.8.8 | 571.7 MB | exe-silent | [janhq/jan](https://github.com/janhq/jan) | 46,930 |
| freefall | v0.3.2 | 31.1 MB | msi-silent | [walidboulanouar/freefall](https://github.com/walidboulanouar/freefall) | 46,059 |
| Handy | v0.10.3 | 17.2 MB | wizard | [cjpais/Handy](https://github.com/cjpais/Handy) | 44,159 |
| cua | cua-spaces-v0.46.21 | 225.6 MB | wizard | [trycua/cua](https://github.com/trycua/cua) | 37,286 |
| xerj | v1.0.0-rc.107 | 37.0 MB | portable-zip | [xerj-org/xerj](https://github.com/xerj-org/xerj) | 28,040 |
| magnitude | @magnitudedev/cli@0.3.56 | 389.9 MB | portable-exe | [magnitudedev/magnitude](https://github.com/magnitudedev/magnitude) | 25,843 |
| jcode | v1.12.0 | 169.5 MB | portable-exe | [1jehuang/jcode](https://github.com/1jehuang/jcode) | 24,207 |
| Buzz | v1.4.5 | 4.4 MB | wizard | [chidiwilliams/buzz](https://github.com/chidiwilliams/buzz) | 23,704 |
| dsh-desktop | v0.16.0 | 468.6 MB | portable-zip | [dataelement/dsh-desktop](https://github.com/dataelement/dsh-desktop) | 19,248 |
| KoboldCpp | v1.127.1 | 91.5 MB | portable-exe | [LostRuins/koboldcpp](https://github.com/LostRuins/koboldcpp) | 12,647 |
| hex | v3.9.1 | 35.0 MB | wizard | [anomalyco/hex](https://github.com/anomalyco/hex) | 12,271 |
| Piper | 2023.11.14-2 | 22.5 MB | portable-zip | [rhasspy/piper](https://github.com/rhasspy/piper) | 11,359 |
| WhisperDesktop | 1.12.0 | 477 KB | portable-zip | [Const-me/Whisper](https://github.com/Const-me/Whisper) | 10,720 |
| basalt | v0.11.0 | 106.4 MB | portable-zip | [jesdga95/basalt](https://github.com/jesdga95/basalt) | 10,676 |
| Easy Diffusion | v3.0.16 | 771.9 MB | wizard | [cmdr2/stable-diffusion-ui](https://github.com/cmdr2/stable-diffusion-ui) | 10,494 |
| opensky | v0.9.19 | 230.9 MB | portable-zip | [saadkamal/opensky](https://github.com/saadkamal/opensky) | 9,398 |
| Vibe | v3.4.0 | 45.0 MB | exe-silent | [thewh1teagle/vibe](https://github.com/thewh1teagle/vibe) | 8,560 |
| stable-diffusion.cpp | master-1352-400a530 | 21.1 MB | portable-zip | [leejet/stable-diffusion.cpp](https://github.com/leejet/stable-diffusion.cpp) | 8,517 |
| Pinokio | v8.4.1 | 156.5 MB | exe-silent | [pinokiocomputer/pinokio](https://github.com/pinokiocomputer/pinokio) | 8,516 |
| aidlc-workflows | v2.12.0 | 122.8 MB | portable-exe | [awslabs/aidlc-workflows](https://github.com/awslabs/aidlc-workflows) | 7,573 |
| DeskDive | v0.5.2 | 8.4 MB | portable-zip | [lymvista/DeskDive](https://github.com/lymvista/DeskDive) | 6,839 |
| NormCap | v0.6.0 | 118.9 MB | msi-silent | [dynobo/normcap](https://github.com/dynobo/normcap) | 2,813 |
| funes | v1.15.0 | 257.5 MB | portable-exe | [huggingface/funes](https://github.com/huggingface/funes) | 1,774 |

## 开发工具（95 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| codex | rust-v0.180.0 | 3.5 MB | portable-zip | [openai/codex](https://github.com/openai/codex) | 140,408 |
| Deno | v2.9.10 | 44.2 MB | portable-zip | [denoland/deno](https://github.com/denoland/deno) | 109,131 |
| Windows Terminal | v1.25.3551.0 | 12.1 MB | portable-zip | [microsoft/terminal](https://github.com/microsoft/terminal) | 105,800 |
| Neovim | v0.13.0 | 13.1 MB | portable-zip | [neovim/neovim](https://github.com/neovim/neovim) | 104,628 |
| Zed | v1.33.0 | 71.2 MB | exe-silent | [zed-industries/zed](https://github.com/zed-industries/zed) | 97,735 |
| Bun | bun-v1.5.0 | 81.7 MB | portable-zip | [oven-sh/bun](https://github.com/oven-sh/bun) | 97,616 |
| uv | 0.14.0 | 15.8 MB | portable-zip | [astral-sh/uv](https://github.com/astral-sh/uv) | 93,990 |
| lazygit | v0.69.0 | 8.5 MB | portable-zip | [jesseduffield/lazygit](https://github.com/jesseduffield/lazygit) | 84,766 |
| Caddy | v2.11.9 | 18.4 MB | portable-zip | [caddyserver/caddy](https://github.com/caddyserver/caddy) | 80,562 |
| Tabby | v1.0.238 | 169.7 MB | exe-silent | [Eugeny/tabby](https://github.com/Eugeny/tabby) | 75,999 |
| Alacritty | v0.17.0 | 6.0 MB | portable-exe | [alacritty/alacritty](https://github.com/alacritty/alacritty) | 66,722 |
| open-code-review | v1.15.4 | 64.4 MB | portable-exe | [alibaba/open-code-review](https://github.com/alibaba/open-code-review) | 62,208 |
| herdr | v0.9.5 | 10.0 MB | portable-zip | [herdrdev/herdr](https://github.com/herdrdev/herdr) | 56,729 |
| PowerShell | v7.7.1 | 115.5 MB | portable-zip | [PowerShell/PowerShell](https://github.com/PowerShell/PowerShell) | 56,692 |
| ImHex | v1.38.1 | 38.2 MB | msi-silent | [WerWolv/ImHex](https://github.com/WerWolv/ImHex) | 56,483 |
| Dive | v0.13.1 | 4.1 MB | portable-zip | [wagoodman/dive](https://github.com/wagoodman/dive) | 54,845 |
| Lazydocker | v0.25.2 | 5.1 MB | portable-zip | [jesseduffield/lazydocker](https://github.com/jesseduffield/lazydocker) | 53,677 |
| DBeaver | 26.3.1 | 133.9 MB | portable-zip | [dbeaver/dbeaver](https://github.com/dbeaver/dbeaver) | 52,830 |
| JADX | v1.5.7 | 74.8 MB | portable-zip | [skylot/jadx](https://github.com/skylot/jadx) | 52,501 |
| Ruff | 0.17.8 | 10.4 MB | portable-zip | [astral-sh/ruff](https://github.com/astral-sh/ruff) | 52,274 |
| x64dbg | 2026.05.27 | 31.5 MB | portable-zip | [x64dbg/x64dbg](https://github.com/x64dbg/x64dbg) | 50,723 |
| Bruno | v4.4.0 | 149.9 MB | exe-silent | [usebruno/bruno](https://github.com/usebruno/bruno) | 49,049 |
| NVM for Windows | v2.1.0 | 11.3 MB | wizard | [coreybutler/nvm-windows](https://github.com/coreybutler/nvm-windows) | 48,382 |
| Helix | 25.07.1 | 28.6 MB | portable-zip | [helix-editor/helix](https://github.com/helix-editor/helix) | 47,465 |
| Hyper | v3.4.1 | 73.8 MB | exe-silent | [vercel/hyper](https://github.com/vercel/hyper) | 44,707 |
| artcraft | artcraft-v0.41.1 | 42.0 MB | wizard | [storytold/artcraft](https://github.com/storytold/artcraft) | 44,436 |
| Insomnia | core@13.5.0 | 675.3 MB | exe-silent | [Kong/insomnia](https://github.com/Kong/insomnia) | 40,241 |
| Lapce | v0.4.6 | 19.7 MB | portable-zip | [lapce/lapce](https://github.com/lapce/lapce) | 39,298 |
| pnpm | v12.31.0 | 27.4 MB | portable-zip | [pnpm/pnpm](https://github.com/pnpm/pnpm) | 37,394 |
| K9s | v0.60.0 | 45.2 MB | portable-zip | [derailed/k9s](https://github.com/derailed/k9s) | 35,381 |
| Another Redis Desktop Manager | v1.7.6 | 62.0 MB | exe-silent | [qishibo/AnotherRedisDesktopManager](https://github.com/qishibo/AnotherRedisDesktopManager) | 34,882 |
| dbx | v0.6.85 | 48.7 MB | portable-zip | [t8y2/dbx](https://github.com/t8y2/dbx) | 34,835 |
| nginx | release-1.31.11 | 2.8 MB | portable-zip | [nginx/nginx](https://github.com/nginx/nginx) | 34,721 |
| VSCodium | 1.143.17232 | 164.4 MB | exe-silent | [VSCodium/vscodium](https://github.com/VSCodium/vscodium) | 34,637 |
| Brackets | release-1.14.2 | 80.9 MB | msi-silent | [adobe/brackets](https://github.com/adobe/brackets) | 32,939 |
| Minikube | v1.39.0 | 144.2 MB | portable-exe | [kubernetes/minikube](https://github.com/kubernetes/minikube) | 32,322 |
| Micro | v2.0.15 | 5.1 MB | portable-zip | [zyedidia/micro](https://github.com/zyedidia/micro) | 30,169 |
| WezTerm | 20240203-110809-5046fc22 | 42.3 MB | exe-silent | [wez/wezterm](https://github.com/wez/wezterm) | 30,129 |
| Void | v0.2.81 | 750.2 MB | wizard | [voideditor/void](https://github.com/voideditor/void) | 28,673 |
| fnm | v1.39.0 | 3.4 MB | portable-zip | [Schniz/fnm](https://github.com/Schniz/fnm) | 27,721 |
| Cmder | v1.3.26 | 167.7 MB | portable-zip | [cmderdev/cmder](https://github.com/cmderdev/cmder) | 27,036 |
| Pulumi | v3.283.0 | 88.0 MB | portable-zip | [pulumi/pulumi](https://github.com/pulumi/pulumi) | 26,065 |
| radare2 | 6.2.6 | 14.0 MB | portable-zip | [radareorg/radare2](https://github.com/radareorg/radare2) | 25,747 |
| DB Browser for SQLite | v3.13.1 | 19.9 MB | msi-silent | [sqlitebrowser/sqlitebrowser](https://github.com/sqlitebrowser/sqlitebrowser) | 24,951 |
| Beekeeper Studio | v6.3.7 | 282.4 MB | exe-silent | [beekeeper-studio/beekeeper-studio](https://github.com/beekeeper-studio/beekeeper-studio) | 24,015 |
| Wave Terminal | v0.14.5 | 163.8 MB | exe-silent | [wavetermdev/waveterm](https://github.com/wavetermdev/waveterm) | 22,884 |
| GitHub Desktop | release-4.0.1 | 289.2 MB | exe-silent | [desktop/desktop](https://github.com/desktop/desktop) | 22,305 |
| Cutter | v2.5.0 | 140.5 MB | portable-zip | [rizinorg/cutter](https://github.com/rizinorg/cutter) | 20,456 |
| Yaak | v2026.9.1 | 46.7 MB | exe-silent | [yaakapp/app](https://github.com/yaakapp/app) | 19,706 |
| kiri | v0.3.4 | 85.7 MB | msi-silent | [libracoder/kiri](https://github.com/libracoder/kiri) | 19,534 |
| blood | v0.0.25 | 123.8 MB | portable-zip | [anomalyco/blood](https://github.com/anomalyco/blood) | 18,939 |
| rust-anything | v6.4.1 | 14.2 MB | portable-zip | [erkamyaman/rust-anything](https://github.com/erkamyaman/rust-anything) | 18,634 |
| openidea | v0.1.63 | 131.6 MB | portable-zip | [l0ng-ai/openidea](https://github.com/l0ng-ai/openidea) | 17,560 |
| System Informer | v4.0.26241.138 | 30.4 MB | exe-silent | [winsiderss/systeminformer](https://github.com/winsiderss/systeminformer) | 16,863 |
| rscode | v1.151.0.6 | 179.8 MB | portable-zip | [rokartur/rscode](https://github.com/rokartur/rscode) | 16,682 |
| NotepadNext | v0.15 | 10.9 MB | exe-silent | [dail8859/NotepadNext](https://github.com/dail8859/NotepadNext) | 14,938 |
| AutoHotkey | v2.0.35 | 3.0 MB | portable-zip | [AutoHotkey/AutoHotkey](https://github.com/AutoHotkey/AutoHotkey) | 13,717 |
| Volta | v2.0.2 | 6.5 MB | portable-zip | [volta-cli/volta](https://github.com/volta-cli/volta) | 13,047 |
| dnSpyEx | v6.6.0 | 99.6 MB | portable-zip | [dnSpyEx/dnSpy](https://github.com/dnSpyEx/dnSpy) | 11,731 |
| Light Table | 0.8.1 | 58.3 MB | portable-zip | [LightTable/LightTable](https://github.com/LightTable/LightTable) | 11,679 |
| Redis for Windows | v5.0.14.1 | 12.6 MB | portable-zip | [tporadowski/redis](https://github.com/tporadowski/redis) | 10,297 |
| Git for Windows | v2.56.1.windows.2 | 75.2 MB | exe-silent | [git-for-windows/git](https://github.com/git-for-windows/git) | 9,604 |
| WinMerge | v2.16.60.2 | 18.7 MB | exe-silent | [WinMerge/winmerge](https://github.com/WinMerge/winmerge) | 9,560 |
| Spyder | v6.1.9 | 642.7 MB | wizard | [spyder-ide/spyder](https://github.com/spyder-ide/spyder) | 9,419 |
| Redis Insight | 3.12.0 | 134.7 MB | exe-silent | [redis/RedisInsight](https://github.com/redis/RedisInsight) | 8,989 |
| Git Extensions | v7.2.1 | 26.4 MB | msi-silent | [gitextensions/gitextensions](https://github.com/gitextensions/gitextensions) | 8,675 |
| Mockoon | v9.12.0 | 116.2 MB | exe-silent | [mockoon/mockoon](https://github.com/mockoon/mockoon) | 8,524 |
| fast-anything | v4.0.1 | 8.4 MB | portable-zip | [EL4CTEO/fast-anything](https://github.com/EL4CTEO/fast-anything) | 8,397 |
| Podman Desktop | v1.31.0 | 166.6 MB | exe-silent | [podman-desktop/podman-desktop](https://github.com/podman-desktop/podman-desktop) | 8,302 |
| Rio | v0.6.0 | 10.9 MB | msi-silent | [raphamorim/rio](https://github.com/raphamorim/rio) | 7,862 |
| Headlamp | v0.47.0 | 141.0 MB | exe-silent | [kubernetes-sigs/headlamp](https://github.com/kubernetes-sigs/headlamp) | 7,841 |
| Winc | v0.4.0 | 15.0 MB | portable-zip | [DEEIX-AI/Winc](https://github.com/DEEIX-AI/Winc) | 7,775 |
| Rancher Desktop | v1.25.0 | 710.9 MB | msi-silent | [rancher-sandbox/rancher-desktop](https://github.com/rancher-sandbox/rancher-desktop) | 7,452 |
| DbGate | v7.4.0 | 151.2 MB | exe-silent | [dbgate/dbgate](https://github.com/dbgate/dbgate) | 7,431 |
| zword | v0.2.6 | 42.6 MB | portable-zip | [sai2fast/zword](https://github.com/sai2fast/zword) | 7,081 |
| SourceGit | v2026.26 | 27.9 MB | portable-zip | [sourcegit-scm/sourcegit](https://github.com/sourcegit-scm/sourcegit) | 6,931 |
| Notepad3 | RELEASE_7.26.602.1 | 6.9 MB | portable-zip | [rizonesoft/Notepad3](https://github.com/rizonesoft/Notepad3) | 6,876 |
| Gephi | v0.11.4 | 134.0 MB | wizard | [gephi/gephi](https://github.com/gephi/gephi) | 6,743 |
| Lite XL | v2.1.8 | 2.6 MB | portable-zip | [lite-xl/lite-xl](https://github.com/lite-xl/lite-xl) | 6,627 |
| HeidiSQL | v12.23 | 30.5 MB | portable-zip | [HeidiSQL/HeidiSQL](https://github.com/HeidiSQL/HeidiSQL) | 6,366 |
| Panda3D | v1.10.16 | 172.5 MB | wizard | [panda3d/panda3d](https://github.com/panda3d/panda3d) | 5,303 |
| Cyberduck | release-9-7-0 | 177.0 MB | wizard | [iterate-ch/cyberduck](https://github.com/iterate-ch/cyberduck) | 4,975 |
| Rizin | v0.9.1 | 11.7 MB | portable-zip | [rizinorg/rizin](https://github.com/rizinorg/rizin) | 4,372 |
| Pulsar | v1.133.1 | 188.2 MB | exe-silent | [pulsar-edit/pulsar](https://github.com/pulsar-edit/pulsar) | 4,235 |
| PE-bear | v0.7.2 | 9.8 MB | portable-zip | [hasherezade/pe-bear](https://github.com/hasherezade/pe-bear) | 3,949 |
| Geany | 2.1.0 | 28.2 MB | exe-silent | [geany/geany](https://github.com/geany/geany) | 3,781 |
| Detect It Easy | 4.0.0 | 31.4 MB | portable-zip | [horsicq/DIE-engine](https://github.com/horsicq/DIE-engine) | 3,441 |
| Contour | v0.8.0.9335 | 114.1 MB | msi-silent | [contour-terminal/contour](https://github.com/contour-terminal/contour) | 3,131 |
| Dev-C++ | v6.3 | 8.5 MB | wizard | [Embarcadero/Dev-Cpp](https://github.com/Embarcadero/Dev-Cpp) | 3,070 |
| Gitnuro | 2.3.0 | 138.7 MB | wizard | [JetpackDuba/Gitnuro](https://github.com/JetpackDuba/Gitnuro) | 2,909 |
| fastsh | v2.0.3 | 21.1 MB | portable-exe | [QwinkleTee/fastsh](https://github.com/QwinkleTee/fastsh) | 2,908 |
| Antares SQL Client | v1.0.0 | 128.9 MB | exe-silent | [antares-sql/antares](https://github.com/antares-sql/antares) | 2,690 |
| Firecamp | v3.3.0-beta.3 | 84.6 MB | exe-silent | [firecamp-dev/firecamp](https://github.com/firecamp-dev/firecamp) | 2,654 |
| Vim | v9.2.1600 | 12.5 MB | wizard | [vim/vim-win32-installer](https://github.com/vim/vim-win32-installer) | 2,307 |
| MongoDB Compass | v1.55.0 | 202.5 MB | exe-silent | [mongodb-js/compass](https://github.com/mongodb-js/compass) | 1,517 |

## 系统工具（54 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| Syncthing | v2.2.0 | 14.6 MB | portable-zip | [syncthing/syncthing](https://github.com/syncthing/syncthing) | 92,265 |
| Ventoy | v1.1.19 | 16.6 MB | portable-zip | [ventoy/Ventoy](https://github.com/ventoy/Ventoy) | 82,630 |
| Rclone | v1.76.1 | 31.7 MB | portable-zip | [rclone/rclone](https://github.com/rclone/rclone) | 62,007 |
| Motrix | v2.7.2 | 133.6 MB | exe-silent | [agalwood/Motrix](https://github.com/agalwood/Motrix) | 60,218 |
| aria2 | release-1.37.0 | 2.5 MB | portable-zip | [aria2/aria2](https://github.com/aria2/aria2) | 43,921 |
| qBittorrent | release-5.3.2 | 43.7 MB | exe-silent | [qbittorrent/qBittorrent](https://github.com/qbittorrent/qBittorrent) | 43,205 |
| Argus | v0.10.0 | 13.8 MB | wizard | [Ray-lea/Argus](https://github.com/Ray-lea/Argus) | 41,366 |
| Rufus | v4.16 | 2.0 MB | portable-exe | [pbatard/rufus](https://github.com/pbatard/rufus) | 38,857 |
| Restic | v0.20.0 | 13.9 MB | portable-zip | [restic/restic](https://github.com/restic/restic) | 38,300 |
| balenaEtcher | v2.1.12 | 273.7 MB | exe-silent | [balena-io/etcher](https://github.com/balena-io/etcher) | 35,010 |
| Barrier | v2.4.0 | 9.3 MB | wizard | [debauchee/barrier](https://github.com/debauchee/barrier) | 30,973 |
| gopeed | v2.0.0 | 52.0 MB | portable-zip | [GopeedLab/gopeed](https://github.com/GopeedLab/gopeed) | 30,607 |
| UniGetUI | v2027.1.0 | 42.3 MB | exe-silent | [marticliment/UniGetUI](https://github.com/marticliment/UniGetUI) | 28,153 |
| Bulk Crap Uninstaller | v6.3 | 12.4 MB | portable-zip | [Klocman/Bulk-Crap-Uninstaller](https://github.com/Klocman/Bulk-Crap-Uninstaller) | 23,749 |
| FanControl | V291 | 21.6 MB | portable-zip | [Rem0o/FanControl.Releases](https://github.com/Rem0o/FanControl.Releases) | 21,900 |
| Dism++ | v10.1.1002.2 | 3.8 MB | portable-zip | [Chuyu-Team/Dism-Multi-language](https://github.com/Chuyu-Team/Dism-Multi-language) | 21,011 |
| Sandboxie Plus | v1.19.2 | 25.6 MB | exe-silent | [sandboxie-plus/Sandboxie](https://github.com/sandboxie-plus/Sandboxie) | 20,458 |
| Cryptomator | 1.20.0 | 54.4 MB | wizard | [cryptomator/cryptomator](https://github.com/cryptomator/cryptomator) | 16,792 |
| Transmission | 4.1.5 | 19.7 MB | msi-silent | [transmission/transmission](https://github.com/transmission/transmission) | 15,630 |
| Duplicati | v2.4.1.2_stable_2026-11-30 | 96.2 MB | msi-silent | [duplicati/duplicati](https://github.com/duplicati/duplicati) | 15,376 |
| Kopia | v0.23.1 | 16.9 MB | portable-zip | [kopia/kopia](https://github.com/kopia/kopia) | 15,212 |
| Dust | v1.2.8 | 1.1 MB | portable-zip | [bootandy/dust](https://github.com/bootandy/dust) | 12,899 |
| VeraCrypt | VeraCrypt_1.26.31 | 56.1 MB | msi-silent | [veracrypt/VeraCrypt](https://github.com/veracrypt/VeraCrypt) | 12,502 |
| Chocolatey | 2.8.0 | 6.7 MB | msi-silent | [chocolatey/choco](https://github.com/chocolatey/choco) | 11,596 |
| LibreHardwareMonitor | v0.9.6 | 6.6 MB | portable-zip | [LibreHardwareMonitor/LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) | 9,761 |
| lf | r42 | 2.4 MB | portable-zip | [gokcehan/lf](https://github.com/gokcehan/lf) | 9,653 |
| simplewall | v.3.8.7 | 1.2 MB | exe-silent | [henrypp/simplewall](https://github.com/henrypp/simplewall) | 9,568 |
| XDM | 9.0.13 | 67.4 MB | msi-silent | [subhra74/xdm](https://github.com/subhra74/xdm) | 9,471 |
| WSM | v0.2.9 | 121.5 MB | portable-zip | [mxhm11cr/WSM](https://github.com/mxhm11cr/WSM) | 8,725 |
| PeaZip | 11.5.0 | 16.8 MB | portable-zip | [peazip/PeaZip](https://github.com/peazip/PeaZip) | 8,369 |
| BleachBit | v6.0.6 | 20.4 MB | portable-zip | [bleachbit/bleachbit](https://github.com/bleachbit/bleachbit) | 7,915 |
| NVIDIA Profile Inspector | v3.0.2.1 | 433 KB | portable-zip | [Orbmu2k/nvidiaProfileInspector](https://github.com/Orbmu2k/nvidiaProfileInspector) | 7,896 |
| Persepolis | 5.2.0 | 124.7 MB | exe-silent | [persepolisdm/persepolis](https://github.com/persepolisdm/persepolis) | 7,502 |
| SharpKeys | v3.9.4 | 539 KB | msi-silent | [randyrants/sharpkeys](https://github.com/randyrants/sharpkeys) | 7,007 |
| LittleBigMouse | v5.6.0 | 26.7 MB | wizard | [mgth/LittleBigMouse](https://github.com/mgth/LittleBigMouse) | 6,839 |
| dua | v3.2.0 | 2.2 MB | portable-zip | [Byron/dua-cli](https://github.com/Byron/dua-cli) | 6,619 |
| Duplicacy | v3.3.1 | 40.3 MB | portable-exe | [gilbertchen/duplicacy](https://github.com/gilbertchen/duplicacy) | 5,712 |
| Tribler | v8.4.3 | 25.8 MB | exe-silent | [Tribler/tribler](https://github.com/Tribler/tribler) | 5,375 |
| Angry IP Scanner | 3.12.2 | 25.1 MB | exe-silent | [angryip/ipscan](https://github.com/angryip/ipscan) | 5,273 |
| KMonad | 0.4.5 | 30.5 MB | portable-exe | [kmonad/kmonad](https://github.com/kmonad/kmonad) | 5,112 |
| FxSound | latest | 78.0 MB | wizard | [fxsound2/fxsound-app](https://github.com/fxsound2/fxsound-app) | 4,950 |
| WinDirStat | release/v2.9.3 | 2.5 MB | msi-silent | [windirstat/windirstat](https://github.com/windirstat/windirstat) | 4,928 |
| 7-Zip | 26.06 | 1.7 MB | exe-silent | [ip7z/7zip](https://github.com/ip7z/7zip) | 4,918 |
| OpenRGB | release_1.1 | 22.0 MB | portable-zip | [CalcProgrammer1/OpenRGB](https://github.com/CalcProgrammer1/OpenRGB) | 4,873 |
| Fort Firewall | v3.22.7 | 9.4 MB | wizard | [tnodir/fort](https://github.com/tnodir/fort) | 3,894 |
| Privatezilla | 0.60.0 | 229 KB | portable-zip | [builtbybel/privatezilla](https://github.com/builtbybel/privatezilla) | 3,720 |
| SoundSwitch | v7.5.0 | 127.1 MB | portable-zip | [Belphemur/SoundSwitch](https://github.com/Belphemur/SoundSwitch) | 3,615 |
| tdl-next | v0.2.5 | 12.1 MB | portable-zip | [beautifulrem/tdl-next](https://github.com/beautifulrem/tdl-next) | 3,107 |
| PicoTorrent | v0.25.0 | 6.0 MB | wizard | [picotorrent/PicoTorrent](https://github.com/picotorrent/PicoTorrent) | 2,756 |
| Raspberry Pi Imager | v2.1.0 | 23.4 MB | exe-silent | [raspberrypi/rpi-imager](https://github.com/raspberrypi/rpi-imager) | 2,722 |
| UNetbootin | 702 | 4.9 MB | portable-exe | [unetbootin/unetbootin](https://github.com/unetbootin/unetbootin) | 2,469 |
| grepWin | 2.1.12 | 2.0 MB | msi-silent | [stefankueng/grepWin](https://github.com/stefankueng/grepWin) | 2,114 |
| Fedora Media Writer | 5.3.2 | 30.2 MB | exe-silent | [FedoraQt/MediaWriter](https://github.com/FedoraQt/MediaWriter) | 1,462 |
| Rustyrar | v0.3.16 | 4.0 MB | wizard | [Sujalx77/Rustyrar](https://github.com/Sujalx77/Rustyrar) | 1,145 |

## 效率工具（37 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| PowerToys | v0.103.3551 | 315.7 MB | wizard | [microsoft/PowerToys](https://github.com/microsoft/PowerToys) | 143,149 |
| LocalSend | v1.19.1 | 26.1 MB | portable-zip | [localsend/localsend](https://github.com/localsend/localsend) | 106,828 |
| worldmonitor | v2.11.12 | 46.4 MB | wizard | [koala73/worldmonitor](https://github.com/koala73/worldmonitor) | 96,329 |
| Yazi | v26.9.1 | 17.1 MB | portable-zip | [sxyazi/yazi](https://github.com/sxyazi/yazi) | 44,364 |
| ShareX | v22.5.0 | 168.2 MB | exe-silent | [ShareX/ShareX](https://github.com/ShareX/ShareX) | 42,771 |
| Filee | v2.8.0 | 180.3 MB | portable-zip | [KnifeLemon/Filee](https://github.com/KnifeLemon/Filee) | 40,368 |
| Flameshot | v15.0.0 | 19.1 MB | msi-silent | [flameshot-org/flameshot](https://github.com/flameshot-org/flameshot) | 32,030 |
| Arke | v0.15.2 | 21.8 MB | wizard | [Koimsurai/Arke](https://github.com/Koimsurai/Arke) | 29,681 |
| ScreenToGif | 2.43.2 | 73.0 MB | portable-zip | [NickeManarin/ScreenToGif](https://github.com/NickeManarin/ScreenToGif) | 28,137 |
| Wox | v2.5.4 | 65.4 MB | exe-silent | [Wox-launcher/Wox](https://github.com/Wox-launcher/Wox) | 27,874 |
| Super Productivity | v20.4.0 | 261.3 MB | exe-silent | [johannesjo/super-productivity](https://github.com/johannesjo/super-productivity) | 24,988 |
| Pot | 3.0.7 | 34.1 MB | exe-silent | [pot-app/pot-desktop](https://github.com/pot-app/pot-desktop) | 19,258 |
| Flow Launcher | v2.1.4 | 101.8 MB | exe-silent | [Flow-Launcher/Flow.Launcher](https://github.com/Flow-Launcher/Flow.Launcher) | 16,477 |
| Espanso | v2.4.1 | 7.3 MB | exe-silent | [espanso/espanso](https://github.com/espanso/espanso) | 15,031 |
| Bitwarden | desktop-v2026.11.2 | 734 KB | exe-silent | [bitwarden/clients](https://github.com/bitwarden/clients) | 14,557 |
| apkstart | v0.6.7 | 103.5 MB | portable-zip | [RoutineMiku/apkstart](https://github.com/RoutineMiku/apkstart) | 13,937 |
| KeeWeb | v1.18.7 | 63.0 MB | exe-silent | [keeweb/keeweb](https://github.com/keeweb/keeweb) | 13,061 |
| CopyQ | v17.0.0 | 19.2 MB | exe-silent | [hluk/CopyQ](https://github.com/hluk/CopyQ) | 12,907 |
| Twinkle Tray | v1.17.2 | 92.4 MB | exe-silent | [xanderfrangos/twinkle-tray](https://github.com/xanderfrangos/twinkle-tray) | 9,695 |
| Cerebro | v0.11.0 | 122.7 MB | exe-silent | [cerebroapp/cerebro](https://github.com/cerebroapp/cerebro) | 8,577 |
| TwinDesk | v3.6.3 | 115.7 MB | portable-exe | [InukaAsith/TwinDesk](https://github.com/InukaAsith/TwinDesk) | 8,192 |
| Ditto | 3.25.113.0 | 5.8 MB | exe-silent | [sabrogden/Ditto](https://github.com/sabrogden/Ditto) | 7,727 |
| Caesium Image Compressor | v2.8.5 | 30.1 MB | portable-zip | [Lymphatus/caesium-image-compressor](https://github.com/Lymphatus/caesium-image-compressor) | 6,601 |
| nekodrop | v3.7.4 | 25.1 MB | wizard | [zheznanohana/nekodrop](https://github.com/zheznanohana/nekodrop) | 5,927 |
| Reims-Go | v0.3.1 | 10.3 MB | portable-zip | [Nwflower/Reims-Go](https://github.com/Nwflower/Reims-Go) | 5,811 |
| Greenshot | v1.3.328 | 4.0 MB | exe-silent | [greenshot/greenshot](https://github.com/greenshot/greenshot) | 5,349 |
| Double Commander | v1.2.13 | 16.6 MB | portable-zip | [doublecmd/doublecmd](https://github.com/doublecmd/doublecmd) | 4,988 |
| ueli | v9.29.2 | 194.9 MB | exe-silent | [oliverschwendener/ueli](https://github.com/oliverschwendener/ueli) | 4,613 |
| Buttercup | v2.28.1 | 75.4 MB | exe-silent | [buttercup/buttercup-desktop](https://github.com/buttercup/buttercup-desktop) | 4,370 |
| Ksnip | v1.10.1 | 15.0 MB | portable-zip | [ksnip/ksnip](https://github.com/ksnip/ksnip) | 3,422 |
| Explorer++ | version-1.4.0 | 2.4 MB | portable-zip | [derceg/explorerplusplus](https://github.com/derceg/explorerplusplus) | 3,375 |
| wsa-next | latest | 3.8 MB | portable-zip | [wesmar/wsa-next](https://github.com/wesmar/wsa-next) | 2,645 |
| Tools3000 | v1.7.25 | 79.1 MB | portable-zip | [yuan278501381/Tools3000](https://github.com/yuan278501381/Tools3000) | 2,584 |
| dnGrep | v5.1.15.0 | 84.9 MB | portable-zip | [dnGrep/dnGrep](https://github.com/dnGrep/dnGrep) | 2,277 |
| rustyard | v0.55.0 | 5.9 MB | portable-zip | [rustyardorg/rustyard](https://github.com/rustyardorg/rustyard) | 1,894 |
| Beeftext | v16.0 | 12.6 MB | portable-zip | [xmichelo/Beeftext](https://github.com/xmichelo/Beeftext) | 1,339 |
| OpenBar | v0.20.11 | 15.4 MB | portable-zip | [margbug01/OpenBar](https://github.com/margbug01/OpenBar) | 1,151 |

## 办公学习（40 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| Stirling PDF | v3.6.3 | 255.3 MB | msi-silent | [Stirling-Tools/Stirling-PDF](https://github.com/Stirling-Tools/Stirling-PDF) | 100,101 |
| AFFiNE | v0.27.5 | 236.2 MB | exe-silent | [toeverything/AFFiNE](https://github.com/toeverything/AFFiNE) | 83,404 |
| AppFlowy | 0.16.0 | 150.4 MB | portable-zip | [AppFlowy-IO/AppFlowy](https://github.com/AppFlowy-IO/AppFlowy) | 81,011 |
| MarkText | v0.24.0 | 155.8 MB | exe-silent | [marktext/marktext](https://github.com/marktext/marktext) | 65,379 |
| draw.io | v33.0.9 | 146.5 MB | exe-silent | [jgraph/drawio-desktop](https://github.com/jgraph/drawio-desktop) | 64,648 |
| Joplin | v3.7.27 | 368.9 MB | exe-silent | [laurent22/joplin](https://github.com/laurent22/joplin) | 57,859 |
| 思源笔记 | v3.9.1 | 249.3 MB | exe-silent | [siyuan-note/siyuan](https://github.com/siyuan-note/siyuan) | 47,880 |
| Pandoc | 3.15 | 46.3 MB | portable-zip | [jgm/pandoc](https://github.com/jgm/pandoc) | 47,423 |
| Logseq | 2.0.4 | 156.9 MB | exe-silent | [logseq/logseq](https://github.com/logseq/logseq) | 46,111 |
| Trilium Notes | v0.109.0 | 230.4 MB | portable-zip | [TriliumNext/Trilium](https://github.com/TriliumNext/Trilium) | 39,732 |
| Anki | 26.11 | 202.2 MB | msi-silent | [ankitects/anki](https://github.com/ankitects/anki) | 33,776 |
| KeePassXC | 2.8.0 | 70.3 MB | portable-zip | [keepassxreboot/keepassxc](https://github.com/keepassxreboot/keepassxc) | 30,921 |
| Notepad++ | v8.9.9.1 | 8.4 MB | portable-zip | [notepad-plus-plus/notepad-plus-plus](https://github.com/notepad-plus-plus/notepad-plus-plus) | 30,281 |
| Koodo Reader | v2.5.1 | 118.3 MB | exe-silent | [koodo-reader/koodo-reader](https://github.com/koodo-reader/koodo-reader) | 29,320 |
| Readest | v0.12.26 | 98.8 MB | exe-silent | [readest/readest](https://github.com/readest/readest) | 27,875 |
| Calibre | v9.21.0 | 296.9 MB | msi-silent | [kovidgoyal/calibre](https://github.com/kovidgoyal/calibre) | 26,893 |
| pdfcraft | v0.23.2 | 165.7 MB | portable-zip | [storytold/pdfcraft](https://github.com/storytold/pdfcraft) | 24,766 |
| learnharness | v0.9.3 | 178.0 MB | wizard | [amosblomqvist/learnharness](https://github.com/amosblomqvist/learnharness) | 19,613 |
| genoffice | v0.15.893 | 182.8 MB | wizard | [genspark-ai/genoffice](https://github.com/genspark-ai/genoffice) | 16,103 |
| Notesnook | v3.4.15 | 99.2 MB | exe-silent | [streetwriters/notesnook](https://github.com/streetwriters/notesnook) | 15,125 |
| anarlog | desktop_v2.0.22 | 114.1 MB | wizard | [fastrepl/anarlog](https://github.com/fastrepl/anarlog) | 15,088 |
| Zettlr | v4.11.1 | 166.6 MB | exe-silent | [Zettlr/Zettlr](https://github.com/Zettlr/Zettlr) | 14,077 |
| Sioyek | v2.0.0 | 77.2 MB | portable-zip | [ahrm/sioyek](https://github.com/ahrm/sioyek) | 10,111 |
| Anytype | v0.58.0 | 269.9 MB | exe-silent | [anyproto/anytype-ts](https://github.com/anyproto/anytype-ts) | 9,243 |
| Suwayomi | v2.4.2373 | 343.9 MB | portable-zip | [Suwayomi/Suwayomi-Server](https://github.com/Suwayomi/Suwayomi-Server) | 8,262 |
| Sigil | 2.8.7 | 150.3 MB | wizard | [Sigil-Ebook/Sigil](https://github.com/Sigil-Ebook/Sigil) | 7,119 |
| Standard Notes | @standardnotes/desktop@3.203.0 | 241.5 MB | exe-silent | [standardnotes/app](https://github.com/standardnotes/app) | 6,788 |
| PDF Arranger | 1.14.0 | 60.9 MB | portable-zip | [pdfarranger/pdfarranger](https://github.com/pdfarranger/pdfarranger) | 6,182 |
| ONLYOFFICE | v10.0.0 | 299.9 MB | exe-silent | [ONLYOFFICE/DesktopEditors](https://github.com/ONLYOFFICE/DesktopEditors) | 6,077 |
| QOwnNotes | v26.12.11 | 57.9 MB | portable-zip | [pbek/QOwnNotes](https://github.com/pbek/QOwnNotes) | 6,020 |
| Simplenote | v2.27.3 | 114.3 MB | exe-silent | [Automattic/simplenote-electron](https://github.com/Automattic/simplenote-electron) | 5,312 |
| Ghostwriter | 2.1.6 | 164.5 MB | portable-zip | [wereturtle/ghostwriter](https://github.com/wereturtle/ghostwriter) | 5,086 |
| JabRef | v6.0 | 254.2 MB | msi-silent | [JabRef/jabref](https://github.com/JabRef/jabref) | 4,995 |
| PDFsam Basic | v6.0.11 | 96.9 MB | msi-silent | [torakiki/pdfsam](https://github.com/torakiki/pdfsam) | 4,721 |
| Freeplane | release-1.13.5 | 110.6 MB | exe-silent | [freeplane/freeplane](https://github.com/freeplane/freeplane) | 4,611 |
| CherryTree | v1.7.4 | 97.6 MB | exe-silent | [giuspen/cherrytree](https://github.com/giuspen/cherrytree) | 4,026 |
| TeXstudio | 4.9.10 | 155.2 MB | exe-silent | [texstudio-org/texstudio](https://github.com/texstudio-org/texstudio) | 3,761 |
| novelWriter | v26.3 | 101.9 MB | exe-silent | [vkbo/novelWriter](https://github.com/vkbo/novelWriter) | 3,300 |
| Thorium Reader | v3.5.1 | 123.5 MB | exe-silent | [edrlab/thorium-reader](https://github.com/edrlab/thorium-reader) | 3,010 |
| PDF4QT | v1.7.2.0 | 52.1 MB | portable-zip | [JakubMelka/PDF4QT](https://github.com/JakubMelka/PDF4QT) | 1,575 |

## 图片设计（36 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| photocraft | v0.24.6 | 216.4 MB | portable-zip | [storytold/photocraft](https://github.com/storytold/photocraft) | 86,482 |
| sculta | v0.5.1 | 7.1 MB | portable-zip | [wrong-nebula/sculta](https://github.com/wrong-nebula/sculta) | 41,031 |
| solidcraft | v0.76.0 | 252.9 MB | portable-zip | [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft) | 23,285 |
| ImageMagick | 7.1.2-39 | 23.2 MB | wizard | [ImageMagick/ImageMagick](https://github.com/ImageMagick/ImageMagick) | 18,172 |
| lightcraft | v0.24.0 | 174.7 MB | portable-zip | [storytold/lightcraft](https://github.com/storytold/lightcraft) | 17,392 |
| OrcaSlicer | v2.5.5 | 204.0 MB | portable-zip | [SoftFever/OrcaSlicer](https://github.com/SoftFever/OrcaSlicer) | 17,109 |
| ImageGlass | 10.1.0.1221 | 46.6 MB | portable-zip | [d2phap/ImageGlass](https://github.com/d2phap/ImageGlass) | 15,501 |
| darktable | release-5.8.0 | 150.7 MB | exe-silent | [darktable-org/darktable](https://github.com/darktable-org/darktable) | 13,862 |
| COLMAP | 4.2.1 | 414.7 MB | portable-zip | [colmap/colmap](https://github.com/colmap/colmap) | 13,564 |
| Meshroom | v2026.1.0 | 803.2 MB | portable-zip | [alicevision/meshroom](https://github.com/alicevision/meshroom) | 13,247 |
| Tiled | v1.12.2 | 23.4 MB | msi-silent | [mapeditor/tiled](https://github.com/mapeditor/tiled) | 13,215 |
| Pixelorama | v1.2.5 | 41.5 MB | portable-zip | [Orama-Interactive/Pixelorama](https://github.com/Orama-Interactive/Pixelorama) | 11,617 |
| nectarlink | v0.1.7 | 34.2 MB | wizard | [thtbee/nectarlink](https://github.com/thtbee/nectarlink) | 11,154 |
| OpenSCAD | openscad-2021.01 | 21.9 MB | portable-zip | [openscad/openscad](https://github.com/openscad/openscad) | 11,039 |
| PrusaSlicer | version_2.9.8 | 96.7 MB | wizard | [prusa3d/PrusaSlicer](https://github.com/prusa3d/PrusaSlicer) | 9,616 |
| cadcraft | v0.22.1 | 96.8 MB | portable-zip | [storytold/cadcraft](https://github.com/storytold/cadcraft) | 9,370 |
| LibreSprite | v1.3 | 43.6 MB | portable-zip | [LibreSprite/LibreSprite](https://github.com/LibreSprite/LibreSprite) | 9,117 |
| OpenToonz | v1.8.0 | 59.8 MB | exe-silent | [opentoonz/opentoonz](https://github.com/opentoonz/opentoonz) | 8,644 |
| FontForge | 20251009 | 31.7 MB | wizard | [fontforge/fontforge](https://github.com/fontforge/fontforge) | 8,166 |
| UltiMaker Cura | 5.14.1 | 193.9 MB | msi-silent | [Ultimaker/Cura](https://github.com/Ultimaker/Cura) | 7,118 |
| Material Maker | 1.8 | 109.6 MB | portable-zip | [RodZill4/material-maker](https://github.com/RodZill4/material-maker) | 6,818 |
| LibreCAD | v2.2.1.7 | 84.8 MB | wizard | [LibreCAD/LibreCAD](https://github.com/LibreCAD/LibreCAD) | 6,769 |
| MeshLab | MeshLab-2025.07 | 77.0 MB | exe-silent | [cnr-isti-vclab/meshlab](https://github.com/cnr-isti-vclab/meshlab) | 6,020 |
| Bambu Studio | v02.09.02.65 | 402.3 MB | exe-silent | [bambulab/BambuStudio](https://github.com/bambulab/BambuStudio) | 5,537 |
| LDtk | v1.5.3 | 167.3 MB | exe-silent | [deepnight/ldtk](https://github.com/deepnight/ldtk) | 5,241 |
| bob | v1.3.3 | 1.3 MB | portable-exe | [Bndrwe/bob](https://github.com/Bndrwe/bob) | 4,545 |
| RawTherapee | 5.13 | 47.3 MB | exe-silent | [Beep6581/RawTherapee](https://github.com/Beep6581/RawTherapee) | 4,365 |
| Pinta | 3.1.2 | 60.7 MB | exe-silent | [PintaProject/Pinta](https://github.com/PintaProject/Pinta) | 4,214 |
| qView | 7.1 | 38.0 MB | portable-zip | [jurplel/qView](https://github.com/jurplel/qView) | 3,860 |
| nomacs | 3.22.6 | 48.8 MB | portable-zip | [nomacs/nomacs](https://github.com/nomacs/nomacs) | 3,467 |
| JPEGView | v1.3.46 | 5.2 MB | msi-silent | [sylikc/jpegview](https://github.com/sylikc/jpegview) | 3,068 |
| MyPaint | v2.0.1 | 38.8 MB | exe-silent | [mypaint/mypaint](https://github.com/mypaint/mypaint) | 3,049 |
| TrenchBroom | v2026.2 | 54.8 MB | portable-zip | [TrenchBroom/TrenchBroom](https://github.com/TrenchBroom/TrenchBroom) | 2,960 |
| Synfig Studio | v1.5.5 | 111.5 MB | exe-silent | [synfig/synfig](https://github.com/synfig/synfig) | 2,586 |
| Pencil2D | v0.7.2 | 72.2 MB | portable-zip | [pencil2d/pencil](https://github.com/pencil2d/pencil) | 2,002 |
| LazPaint | v7.3 | 10.5 MB | portable-zip | [bgrabitmap/lazpaint](https://github.com/bgrabitmap/lazpaint) | 563 |

## 视频剪辑（27 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| MoneyPrinterTurbo | v1.3.14 | 552.9 MB | portable-zip | [harry0703/MoneyPrinterTurbo](https://github.com/harry0703/MoneyPrinterTurbo) | 151,149 |
| OBS Studio | 33.0.3 | 235.8 MB | portable-zip | [obsproject/obs-studio](https://github.com/obsproject/obs-studio) | 81,874 |
| Open-Generative-AI | v2.1.0 | 137.2 MB | wizard | [Anil-matcha/Open-Generative-AI](https://github.com/Anil-matcha/Open-Generative-AI) | 40,508 |
| Concat | v0.2.15 | 110.3 MB | wizard | [jub0t/Concat](https://github.com/jub0t/Concat) | 30,115 |
| HandBrake | 1.12.0 | 26.8 MB | exe-silent | [HandBrake/HandBrake](https://github.com/HandBrake/HandBrake) | 25,609 |
| autoclip | v1.8.3 | 228.0 MB | wizard | [zhouxiaoka/autoclip](https://github.com/zhouxiaoka/autoclip) | 25,502 |
| Video2X | 6.4.0 | 227.6 MB | portable-zip | [k4yt3x/video2x](https://github.com/k4yt3x/video2x) | 23,322 |
| Audacity | Audacity-4.0.2 | 49.8 MB | msi-silent | [audacity/audacity](https://github.com/audacity/audacity) | 19,489 |
| Shotcut | v26.11.15 | 196.1 MB | portable-zip | [mltframework/shotcut](https://github.com/mltframework/shotcut) | 16,077 |
| MuseScore | v4.7.8 | 134.9 MB | msi-silent | [musescore/MuseScore](https://github.com/musescore/MuseScore) | 15,705 |
| Subtitle Edit | v5.5.0 | 117.6 MB | portable-zip | [SubtitleEdit/subtitleedit](https://github.com/SubtitleEdit/subtitleedit) | 15,484 |
| FFmpeg | latest | 208.0 MB | portable-zip | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) | 12,220 |
| openfilm | v0.6.0 | 409.6 MB | wizard | [openfilm/openfilm](https://github.com/openfilm/openfilm) | 11,514 |
| Captura | v8.0.0 | 2.8 MB | portable-zip | [MathewSachin/Captura](https://github.com/MathewSachin/Captura) | 10,916 |
| LMMS | v1.2.2 | 36.8 MB | exe-silent | [LMMS/lmms](https://github.com/LMMS/lmms) | 10,903 |
| effectcraft | v0.27.0 | 121.5 MB | portable-zip | [storytold/effectcraft](https://github.com/storytold/effectcraft) | 10,249 |
| ACE-Music-V1-Flash | v0.4.3 | 5.5 MB | portable-zip | [ACE-Music/ACE-Music-V1-Flash](https://github.com/ACE-Music/ACE-Music-V1-Flash) | 8,472 |
| Parabolic | 2026.5.0 | 359.3 MB | portable-zip | [NickvisionApps/Parabolic](https://github.com/NickvisionApps/Parabolic) | 8,054 |
| OpenShot | v4.3.0 | 249.8 MB | exe-silent | [OpenShot/openshot-qt](https://github.com/OpenShot/openshot-qt) | 6,995 |
| Natron | v2.5.0 | 196.4 MB | portable-zip | [NatronGitHub/Natron](https://github.com/NatronGitHub/Natron) | 5,887 |
| Surge XT | v1.4.1 | 47.0 MB | portable-zip | [surge-synthesizer/surge](https://github.com/surge-synthesizer/surge) | 4,286 |
| Furnace | v0.6.8.3 | 36.1 MB | portable-zip | [tildearrow/furnace](https://github.com/tildearrow/furnace) | 4,019 |
| h3-ncnn-vulkan | 20261222 | 13.6 MB | portable-zip | [nihui/h3-ncnn-vulkan](https://github.com/nihui/h3-ncnn-vulkan) | 3,057 |
| opentv | v0.1.15 | 197.5 MB | wizard | [nexu-io/opentv](https://github.com/nexu-io/opentv) | 2,771 |
| TuxGuitar | 2.1.1 | 130.8 MB | portable-zip | [helge17/tuxguitar](https://github.com/helge17/tuxguitar) | 1,724 |
| FastFlix | 6.3.3 | 124.5 MB | portable-zip | [cdgriffith/FastFlix](https://github.com/cdgriffith/FastFlix) | 1,619 |
| VidCoder | v12.23 | 43.3 MB | portable-zip | [RandomEngy/VidCoder](https://github.com/RandomEngy/VidCoder) | 877 |

## 影音播放（19 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| yt-dlp | 2026.12.12 | 23.7 MB | portable-exe | [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) | 219,002 |
| Spotube | v6.3.0 | 57.5 MB | exe-silent | [KRTirtho/spotube](https://github.com/KRTirtho/spotube) | 51,612 |
| Pear Desktop | v3.12.1 | 238.0 MB | exe-silent | [th-ch/youtube-music](https://github.com/th-ch/youtube-music) | 34,314 |
| Lux | v0.24.1 | 8.5 MB | portable-zip | [iawia002/lux](https://github.com/iawia002/lux) | 31,928 |
| MPC-HC | 2.8.7 | 29.8 MB | portable-zip | [clsid2/mpc-hc](https://github.com/clsid2/mpc-hc) | 16,529 |
| BBDown | 1.6.3 | 8.0 MB | portable-zip | [nilaoda/BBDown](https://github.com/nilaoda/BBDown) | 13,797 |
| spotifast | v0.19.0 | 19.4 MB | portable-zip | [crmne/spotifast](https://github.com/crmne/spotifast) | 12,817 |
| Feishin | v1.17.0 | 187.0 MB | exe-silent | [jeffvli/feishin](https://github.com/jeffvli/feishin) | 10,756 |
| WebTorrent | v0.24.0 | 85.8 MB | exe-silent | [webtorrent/webtorrent-desktop](https://github.com/webtorrent/webtorrent-desktop) | 10,166 |
| Open Video Downloader | app-v3.2.1 | 4.5 MB | exe-silent | [jely2002/youtube-dl-gui](https://github.com/jely2002/youtube-dl-gui) | 9,965 |
| Jellyfin Media Player | v1.12.0 | 156.3 MB | exe-silent | [jellyfin/jellyfin-desktop](https://github.com/jellyfin/jellyfin-desktop) | 6,230 |
| mpv.net | v7.1.2.0 | 114.2 MB | portable-zip | [mpvnet-player/mpv.net](https://github.com/mpvnet-player/mpv.net) | 5,670 |
| MPC-BE | 1.9.3 | 20.2 MB | portable-zip | [Aleksoid1978/MPC-BE](https://github.com/Aleksoid1978/MPC-BE) | 4,898 |
| Clementine | 1.4.12 | 52.5 MB | exe-silent | [clementine-player/Clementine](https://github.com/clementine-player/Clementine) | 4,302 |
| Tauon | v15.2.0 | 144.9 MB | exe-silent | [Taiko2k/Tauon](https://github.com/Taiko2k/Tauon) | 3,095 |
| Universal Media Server | 15.11.0 | 200.1 MB | exe-silent | [UniversalMediaServer/UniversalMediaServer](https://github.com/UniversalMediaServer/UniversalMediaServer) | 2,690 |
| Supersonic | v0.22.1 | 68.2 MB | portable-zip | [dweymouth/supersonic](https://github.com/dweymouth/supersonic) | 2,458 |
| QMPlay2 | 26.12.21 | 30.5 MB | exe-silent | [zaps166/QMPlay2](https://github.com/zaps166/QMPlay2) | 1,215 |
| SMPlayer | v26.8.29 | 88.6 MB | exe-silent | [smplayer-dev/smplayer](https://github.com/smplayer-dev/smplayer) | 1,101 |

## 网络通讯（47 款）

| 名称 | 版本 | 大小 | 安装类型 | 仓库 | Stars |
|---|---|---|---|---|---|
| RustDesk | 1.5.5 | 26.9 MB | msi-silent | [rustdesk/rustdesk](https://github.com/rustdesk/rustdesk) | 138,092 |
| Zen Browser | 1.28b | 121.1 MB | exe-silent | [zen-browser/desktop](https://github.com/zen-browser/desktop) | 46,651 |
| Telegram Desktop | v7.5.4 | 92.5 MB | portable-zip | [telegramdesktop/tdesktop](https://github.com/telegramdesktop/tdesktop) | 34,057 |
| WindTerm | 2.7.0 | 32.7 MB | portable-zip | [kingToolbox/WindTerm](https://github.com/kingToolbox/WindTerm) | 32,948 |
| misterdownloadmanager | v0.6.1 | 37.4 MB | portable-zip | [anefzaoui/misterdownloadmanager](https://github.com/anefzaoui/misterdownloadmanager) | 27,744 |
| Ghost-Downloader-3 | v4.7.3 | 40.5 MB | portable-zip | [XiaoYouChR/Ghost-Downloader-3](https://github.com/XiaoYouChR/Ghost-Downloader-3) | 26,505 |
| Brave | v1.101.68 | 175.7 MB | exe-silent | [brave/brave-browser](https://github.com/brave/brave-browser) | 24,631 |
| Moonlight | v6.2.0 | 55.9 MB | exe-silent | [moonlight-stream/moonlight-qt](https://github.com/moonlight-stream/moonlight-qt) | 20,561 |
| filmcraft | v0.21.1 | 123.0 MB | portable-zip | [storytold/filmcraft](https://github.com/storytold/filmcraft) | 20,442 |
| SimpleX Chat | v7.1.10 | 224.7 MB | msi-silent | [simplex-chat/simplex-chat](https://github.com/simplex-chat/simplex-chat) | 19,970 |
| wordcraft | v0.22.0 | 178.7 MB | portable-zip | [storytold/wordcraft](https://github.com/storytold/wordcraft) | 19,792 |
| tailremote | v2.5.1 | 695 KB | portable-zip | [LewisOrton/tailremote](https://github.com/LewisOrton/tailremote) | 19,218 |
| Mailspring | 2.0.3 | 304.9 MB | exe-silent | [Foundry376/Mailspring](https://github.com/Foundry376/Mailspring) | 18,152 |
| electerm | v7.0.6 | 118.4 MB | exe-silent | [electerm/electerm](https://github.com/electerm/electerm) | 15,994 |
| crossdesk | v1.7.14-1-20261228 | 32.8 MB | portable-zip | [kunkundi/crossdesk](https://github.com/kunkundi/crossdesk) | 15,046 |
| NOCA | v0.0.2 | 82.6 MB | portable-zip | [NVIDIA/NOCA](https://github.com/NVIDIA/NOCA) | 13,926 |
| vectorcraft | v0.27.0 | 266.6 MB | portable-zip | [storytold/vectorcraft](https://github.com/storytold/vectorcraft) | 12,808 |
| qutebrowser | v3.7.0 | 152.5 MB | exe-silent | [qutebrowser/qutebrowser](https://github.com/qutebrowser/qutebrowser) | 11,820 |
| mRemoteNG | v1.76.20 | 39.1 MB | portable-zip | [mRemoteNG/mRemoteNG](https://github.com/mRemoteNG/mRemoteNG) | 11,292 |
| pi-web | v0.26.1 | 100.5 MB | portable-zip | [agegr/pi-web](https://github.com/agegr/pi-web) | 9,712 |
| Min | v1.35.8 | 164.1 MB | exe-silent | [minbrowser/min](https://github.com/minbrowser/min) | 9,305 |
| Floorp | v12.21.6 | 121.2 MB | exe-silent | [Floorp-Projects/Floorp](https://github.com/Floorp-Projects/Floorp) | 8,564 |
| Mumble | v1.5.939 | 49.4 MB | exe-silent | [mumble-voip/mumble](https://github.com/mumble-voip/mumble) | 8,501 |
| gridcraft | v0.20.0 | 63.1 MB | portable-zip | [storytold/gridcraft](https://github.com/storytold/gridcraft) | 8,429 |
| prism-download-manager | v1.4.4 | 21.6 MB | portable-zip | [FortoGraphy/prism-download-manager](https://github.com/FortoGraphy/prism-download-manager) | 7,552 |
| Caprine | v2.61.0 | 82.3 MB | exe-silent | [sindresorhus/caprine](https://github.com/sindresorhus/caprine) | 7,424 |
| aeri | v0.5.1 | 23.0 MB | portable-zip | [grapedjuice/aeri](https://github.com/grapedjuice/aeri) | 6,896 |
| mail | v0.1.0-beta.2 | 153.2 MB | portable-zip | [flectar/mail](https://github.com/flectar/mail) | 5,770 |
| Ferdium | v7.2.3 | 135.6 MB | exe-silent | [ferdium/ferdium-app](https://github.com/ferdium/ferdium-app) | 4,894 |
| Franz | v5.11.0 | 186.7 MB | exe-silent | [meetfranz/franz](https://github.com/meetfranz/franz) | 4,733 |
| rusty-teams | v0.12.0 | 201.8 MB | portable-exe | [danieldaeschle/rusty-teams](https://github.com/danieldaeschle/rusty-teams) | 4,084 |
| blood-browser | v0.1.12 | 39.1 MB | portable-exe | [context-dot-dev/blood-browser](https://github.com/context-dot-dev/blood-browser) | 3,990 |
| tern | v1.0.6 | 128.1 MB | portable-zip | [stencil-hq/tern](https://github.com/stencil-hq/tern) | 3,456 |
| OpenUU | v0.13.0 | 84.0 MB | portable-zip | [onekb/OpenUU](https://github.com/onekb/OpenUU) | 3,436 |
| Ungoogled Chromium | 159.0.8154.112-1.1 | 207.5 MB | portable-zip | [ungoogled-software/ungoogled-chromium-windows](https://github.com/ungoogled-software/ungoogled-chromium-windows) | 2,725 |
| hyperbox | v0.1.85 | 80.5 MB | portable-zip | [daedlock/hyperbox](https://github.com/daedlock/hyperbox) | 2,549 |
| Nheko | v0.12.1 | 72.3 MB | portable-zip | [Nheko-Reborn/nheko](https://github.com/Nheko-Reborn/nheko) | 2,545 |
| Mattermost | v6.4.3 | 132.7 MB | msi-silent | [mattermost/desktop](https://github.com/mattermost/desktop) | 2,296 |
| Rocket.Chat | 4.20.0 | 119.2 MB | exe-silent | [RocketChat/Rocket.Chat.Electron](https://github.com/RocketChat/Rocket.Chat.Electron) | 1,708 |
| Delta Chat | v2.73.1 | 144.4 MB | exe-silent | [deltachat/deltachat-desktop](https://github.com/deltachat/deltachat-desktop) | 1,672 |
| Jitsi Meet | v2026.12.1 | 238.9 MB | exe-silent | [jitsi/jitsi-meet-electron](https://github.com/jitsi/jitsi-meet-electron) | 1,642 |
| Session | v1.14.3 | 100.6 MB | exe-silent | [oxen-io/session-desktop](https://github.com/oxen-io/session-desktop) | 1,557 |
| ownCloud | v7.2.0 | 39.1 MB | msi-silent | [owncloud/client](https://github.com/owncloud/client) | 1,491 |
| Wire | windows/3.47.5383 | 178.0 MB | exe-silent | [wireapp/wire-desktop](https://github.com/wireapp/wire-desktop) | 1,132 |
| Zulip | v5.14.3 | 129.0 MB | msi-silent | [zulip/zulip-desktop](https://github.com/zulip/zulip-desktop) | 999 |
| Filen | v3.0.55 | 292.8 MB | exe-silent | [FilenCloudDienste/filen-desktop](https://github.com/FilenCloudDienste/filen-desktop) | 306 |
| Internxt Drive | v2.7.3 | 342.3 MB | exe-silent | [internxt/drive-desktop](https://github.com/internxt/drive-desktop) | 239 |

## v0.4.0 新增款核实说明

- **orca**（219,458 星，AI工具，wizard）：资产 `orca-windows-setup.exe`，主程序 `orca.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 stablyai。 增星证据 GitNova past_month velocity=76287（2026-12-28 查询）。
- **cc-switch**（164,675 星，AI工具，portable-zip）：资产 `CC-Switch-v4.0.64-Windows-Portable.zip`，主程序 `cc-switch.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 farion1231。 zip 内主程序路径 cc-switch.exe。 增星证据 GitNova past_month velocity=7627（2026-12-28 查询）。
- **MoneyPrinterTurbo**（151,149 星，视频剪辑，portable-zip）：资产 `MoneyPrinterTurbo-Desktop-ubuntu-x64.zip`，主程序 `gui-arm64.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 harry0703。 zip 内主程序路径 MoneyPrinterTurbo/lib/MoneyPrinterTurbo/python/lib/python3.11/site-packages/setuptools/gui-arm64.exe（解压后在子目录 lib/MoneyPrinterTurbo/python/lib/python3.11/site-packages/setuptools/）。 增星证据 GitNova past_month velocity=5328（2026-12-28 查询）。
- **codex**（140,408 星，开发工具，portable-zip）：资产 `codex-windows-sandbox-setup-x86_64-pc-windows-msvc.exe.zip`，主程序 `codex-windows-sandbox-setup-x86_64-pc-windows-msvc.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 openai。 zip 内主程序路径 codex-windows-sandbox-setup-x86_64-pc-windows-msvc.exe。 增星证据 GitNova past_month velocity=4222（2026-12-28 查询）。
- **pi**（130,183 星，AI工具，portable-zip）：资产 `pi-windows-x64.zip`，主程序 `pi.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 earendil-works。 zip 内主程序路径 pi.exe。 增星证据 GitNova past_month velocity=6034（2026-12-28 查询）。
- **t3code**（115,132 星，AI工具，portable-zip）：资产 `t3-0.1.18-win32-x64.zip`，主程序 `t3.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 pingdotgg。 zip 内主程序路径 t3-0.1.18-win32-x64/t3.exe。 增星证据 GitNova past_month velocity=32790（2026-12-28 查询）。
- **Deno**（109,131 星，开发工具，portable-zip）：资产 `deno-x86_64-pc-windows-msvc.zip`，主程序 `deno.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 denoland。 zip 内主程序路径 deno.exe。 官方便携 zip。
- **Bun**（97,616 星，开发工具，portable-zip）：资产 `bun-windows-x64.zip`，主程序 `bun.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 oven-sh。 zip 内主程序路径 bun-windows-x64/bun.exe。 官方便携 zip。
- **OmniRoute**（97,238 星，AI工具，wizard）：资产 `OmniRoute.Setup.3.8.56.exe`，主程序 `OmniRoute.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 cheaper-inference。 增星证据 GitNova past_month velocity=6693（2026-12-28 查询）。
- **worldmonitor**（96,329 星，效率工具，wizard）：资产 `World.Monitor_2.11.12_x64-setup.exe`，主程序 `worldmonitor.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 koala73。 增星证据 GitNova past_month velocity=5309（2026-12-28 查询）。
- **uv**（93,990 星，开发工具，portable-zip）：资产 `uv-x86_64-pc-windows-msvc.zip`，主程序 `uv.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 astral-sh。 zip 内主程序路径 uv.exe。 官方便携 zip。
- **rtk**（91,496 星，AI工具，portable-zip）：资产 `rtk-oss-x86_64-pc-windows-msvc.zip`，主程序 `rtk.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 rtk-ai。 zip 内主程序路径 rtk.exe。 增星证据 GitNova past_month velocity=3673（2026-12-28 查询）。
- **photocraft**（86,482 星，图片设计，portable-zip）：资产 `photocraft-0.24.6-windows-x64-portable.zip`，主程序 `photocraft.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 photocraft.exe。 增星证据 GitNova past_month velocity=4916（2026-12-28 查询）。
- **Caddy**（80,562 星，开发工具，portable-zip）：资产 `caddy_2.11.9_windows_amd64.zip`，主程序 `caddy.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 caddyserver。 zip 内主程序路径 caddy.exe。 官方便携 zip；服务型应用。
- **hindsight**（76,862 星，AI工具，portable-exe）：资产 `hindsight-windows-amd64.exe`，主程序 `hindsight.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 hindsightai。 增星证据 GitNova past_90_days velocity=32918（2026-12-28 查询）。
- **Strata**（70,771 星，AI工具，portable-zip）：资产 `strata-control-0.1.96-windows-x86_64.zip`，主程序 `pythonw.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Niko1221。 zip 内主程序路径 python/pythonw.exe（解压后在子目录 python/）。 增星证据 GitNova past_month velocity=22084（2026-12-28 查询）。
- **freellmapi**（69,980 星，AI工具，portable-zip）：资产 `FreeLLMAPI-0.16.89-win.zip`，主程序 `FreeLLMAPI.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 tashfeenahmed。 zip 内主程序路径 FreeLLMAPI.exe。 增星证据 GitNova past_month velocity=10480（2026-12-28 查询）。
- **DeepTutor**（69,655 星，AI工具，portable-zip）：资产 `Open-DeepTutor-Windows-Portable.zip`，主程序 `Open DeepTutor.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 HKUDS。 zip 内主程序路径 Open DeepTutor-win32-x64/Open DeepTutor.exe。 增星证据 GitNova past_month velocity=5781（2026-12-28 查询）。
- **open-code-review**（62,208 星，开发工具，portable-exe）：资产 `opencodereview-windows-amd64.exe`，主程序 `opencodereview.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 alibaba。 增星证据 GitNova past_month velocity=5348（2026-12-28 查询）。
- **Rclone**（62,007 星，系统工具，portable-zip）：资产 `rclone-v1.76.1-windows-amd64.zip`，主程序 `rclone.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 rclone。 zip 内主程序路径 rclone-v1.76.1-windows-amd64/rclone.exe。 官方便携 zip。
- **colibri**（57,869 星，AI工具，portable-zip）：资产 `colibri-engine-2.5.0-windows-x86_64-cuda-colibri.zip`，主程序 `colibri.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 JustVugg。 zip 内主程序路径 colibri-engine-2.5.0-windows-x86_64-cuda-colibri/colibri.exe。 增星证据 GitNova past_month velocity=4161（2026-12-28 查询）。
- **herdr**（56,729 星，开发工具，portable-zip）：资产 `herdr-windows-x86_64.zip`，主程序 `herdr.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 herdrdev。 zip 内主程序路径 herdr.exe。 增星证据 GitNova past_month velocity=3576（2026-12-28 查询）。
- **craft-anything**（56,625 星，AI工具，portable-zip）：资产 `craft-anything-0.7.0-windows-x64-portable.zip`，主程序 `craft-anything-cli.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 craft-anything-0.7.0-windows-x64-portable/craft-anything-cli.exe。 增星证据 GitNova past_month velocity=11575（2026-12-28 查询）。
- **ChatGPT Desktop**（54,856 星，AI工具，msi-silent）：资产 `ChatGPT_1.1.0_windows_x86_64.msi`，主程序 `ChatGPT.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 lencx。 Tauri MSI 推断；若资产为 exe 则配方不符淘汰。
- **Dive**（54,845 星，开发工具，portable-zip）：资产 `dive_0.13.1_windows_amd64.zip`，主程序 `dive.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 wagoodman。 zip 内主程序路径 dive.exe。 官方便携 zip。
- **Lazydocker**（53,677 星，开发工具，portable-zip）：资产 `lazydocker_0.25.2_Windows_x86_64.zip`，主程序 `lazydocker.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 jesseduffield。 zip 内主程序路径 lazydocker.exe。 官方便携 zip。
- **Magpie Agent**（53,060 星，AI工具，portable-exe）：资产 `magpie-windows-amd64.exe`，主程序 `magpie.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 yetone。 增星证据 GitNova past_month velocity=10451（2026-12-28 查询）。
- **Ruff**（52,274 星，开发工具，portable-zip）：资产 `ruff-x86_64-pc-windows-msvc.zip`，主程序 `ruff.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 astral-sh。 zip 内主程序路径 ruff.exe。 官方便携 zip。
- **NVM for Windows**（48,382 星，开发工具，wizard）：资产 `nvm-2.1.0-x64-setup.exe`，主程序 `nvm.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 coreybutler。 官方安装器。
- **TrafficMonitor**（47,516 星，桌面美化，portable-zip）：资产 `TrafficMonitor_V1.86_x64.zip`，主程序 `TrafficMonitor.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 zhongyang219。 zip 内主程序路径 TrafficMonitor/TrafficMonitor.exe。 便携 zip；排除 lite 版优先全功能版。
- **Pandoc**（47,423 星，办公学习，portable-zip）：资产 `pandoc-3.15-windows-x86_64.zip`，主程序 `pandoc.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 jgm。 zip 内主程序路径 pandoc-3.15/pandoc.exe。 便携 zip 优先。
- **freefall**（46,059 星，AI工具，msi-silent）：资产 `Freefall-windows-x64.msi`，主程序 `freefall.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 walidboulanouar。 增星证据 GitNova past_month velocity=46035（2026-12-28 查询）。
- **artcraft**（44,436 星，开发工具，wizard）：资产 `ArtCraft_0.41.1_x64-setup.exe`，主程序 `artcraft.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 增星证据 GitNova past_90_days velocity=41918（2026-12-28 查询）。
- **Handy**（44,159 星，AI工具，wizard）：资产 `Handy_0.10.3_x64-setup.exe`，主程序 `Handy.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 cjpais。 增星证据 GitNova past_month velocity=3604（2026-12-28 查询）。
- **aria2**（43,921 星，系统工具，portable-zip）：资产 `aria2-1.37.0-win-64bit-build1.zip`，主程序 `aria2c.exe`，stripTopDir=true，sha256 来源 downloaded，图标来源 GitHub 头像 aria2。 zip 内主程序路径 aria2-1.37.0-win-64bit-build1/aria2c.exe。 官方便携 zip。
- **Argus**（41,366 星，系统工具，wizard）：资产 `Argus_0.10.0_x64-setup.exe`，主程序 `Argus.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Ray-lea。 增星证据 GitNova past_month velocity=38153（2026-12-28 查询）。
- **sculta**（41,031 星，图片设计，portable-zip）：资产 `sculta-windows-x86_64.zip`，主程序 `sculta.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 wrong-nebula。 zip 内主程序路径 sculta.exe。 增星证据 GitNova past_month velocity=41009（2026-12-28 查询）。
- **Open-Generative-AI**（40,508 星，视频剪辑，wizard）：资产 `Open.Generative.AI.Setup.2.1.0.exe`，主程序 `OpenGenerativeAI.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Anil-matcha。 增星证据 GitNova past_month velocity=3858（2026-12-28 查询）。
- **Filee**（40,368 星，效率工具，portable-zip）：资产 `Filee-2.8.0-win-Portable.zip`，主程序 `Filee.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 KnifeLemon。 zip 内主程序路径 Filee.exe。 增星证据 GitNova past_month velocity=8188（2026-12-28 查询）。
- **Restic**（38,300 星，系统工具，portable-zip）：资产 `restic_0.20.0_windows_amd64.zip`，主程序 `restic_0.20.0_windows_amd64.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 restic。 zip 内主程序路径 restic_0.20.0_windows_amd64.exe。 官方便携 zip。
- **pnpm**（37,394 星，开发工具，portable-zip）：资产 `pnpm-win32-x64.zip`，主程序 `pnpm.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 pnpm。 zip 内主程序路径 pnpm.exe。 便携 zip（包名 win32 为平台名，x64 构建）。
- **cua**（37,286 星，AI工具，wizard）：资产 `cua-spaces-0.46.21-windows-x64-setup.exe`，主程序 `cua.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 trycua。 增星证据 GitNova past_month velocity=4179（2026-12-28 查询）。
- **K9s**（35,381 星，开发工具，portable-zip）：资产 `k9s_Windows_amd64.zip`，主程序 `k9s.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 derailed。 zip 内主程序路径 k9s.exe。 官方便携 zip。
- **dbx**（34,835 星，开发工具，portable-zip）：资产 `DBX_0.6.85_x64-portable.zip`，主程序 `DBX.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 t8y2。 zip 内主程序路径 DBX.exe。 增星证据 GitNova past_90_days velocity=11654（2026-12-28 查询）。
- **nginx**（34,721 星，开发工具，portable-zip）：资产 `nginx-1.31.11.zip`，主程序 `nginx.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 nginx。 zip 内主程序路径 nginx-1.31.11/nginx.exe。 便携 zip；服务型应用。
- **shadPS4**（34,586 星，开源游戏，portable-zip）：资产 `shadps4-win64-sdl-0.22.0.zip`，主程序 `shadPS4.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 shadps4-emu。 zip 内主程序路径 shadPS4.exe。 便携 zip。
- **Pear Desktop**（34,314 星，影音播放，exe-silent）：资产 `YouTube-Music-3.12.1.exe`，主程序 `YouTube Music.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 th-ch。 electron-builder NSIS 推断。
- **Brackets**（32,939 星，开发工具，msi-silent）：资产 `Brackets.Release.1.14.2.msi`，主程序 `Brackets.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 adobe。 MSI 安装。
- **Minikube**（32,322 星，开发工具，portable-exe）：资产 `minikube-windows-amd64.exe`，主程序 `minikube.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 kubernetes。 便携单 exe。
- **Lux**（31,928 星，影音播放，portable-zip）：资产 `lux_0.24.1_Windows_x86_64.zip`，主程序 `lux.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 iawia002。 zip 内主程序路径 lux.exe。 官方便携 zip。
- **Barrier**（30,973 星，系统工具，wizard）：资产 `BarrierSetup-2.4.0-release.exe`，主程序 `barrier.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 debauchee。 官方安装器。
- **gopeed**（30,607 星，系统工具，portable-zip）：资产 `Gopeed-v2.0.0-windows-amd64-portable.zip`，主程序 `gopeed.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 GopeedLab。 zip 内主程序路径 gopeed.exe。 增星证据 GitNova past_month velocity=2583（2026-12-28 查询）。
- **Micro**（30,169 星，开发工具，portable-zip）：资产 `micro-2.0.15-win64.zip`，主程序 `micro.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 zyedidia。 zip 内主程序路径 micro-2.0.15/micro.exe。 官方便携 zip。
- **Concat**（30,115 星，视频剪辑，wizard）：资产 `Concat-0.2.15-windows-x86_64-setup.exe`，主程序 `Concat.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 jub0t。 增星证据 GitNova past_month velocity=7252（2026-12-28 查询）。
- **Arke**（29,681 星，效率工具，wizard）：资产 `arke-0.15.2-setup.exe`，主程序 `Arke.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Koimsurai。 增星证据 GitNova past_month velocity=28182（2026-12-28 查询）。
- **Void**（28,673 星，开发工具，wizard）：资产 `Void-Setup.exe`，主程序 `Void.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 voideditor。 安装器类型未确认标 wizard。
- **UniGetUI**（28,153 星，系统工具，exe-silent）：资产 `UniGetUI.Installer.x64.exe`，主程序 `UniGetUI.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 marticliment。 Inno 推断。
- **xerj**（28,040 星，AI工具，portable-zip）：资产 `xerj-1.0.0-rc.107-x86_64-pc-windows-msvc.zip`，主程序 `xerj.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 xerj-org。 zip 内主程序路径 xerj-1.0.0-rc.107-x86_64-pc-windows-msvc/xerj.exe。 增星证据 GitNova past_90_days velocity=24933（2026-12-28 查询）。
- **misterdownloadmanager**（27,744 星，网络通讯，portable-zip）：资产 `MisterDownloadManager-0.6.1-portable-win7-x64.zip`，主程序 `misterdownloadmanager.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 anefzaoui。 zip 内主程序路径 MisterDownloadManager-0.6.1-portable-win7-x64/misterdownloadmanager.exe。 增星证据 GitNova past_month velocity=8618（2026-12-28 查询）。
- **fnm**（27,721 星，开发工具，portable-zip）：资产 `fnm-windows.zip`，主程序 `fnm.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Schniz。 zip 内主程序路径 fnm.exe。 官方便携 zip。
- **Cmder**（27,036 星，开发工具，portable-zip）：资产 `cmder.zip`，主程序 `Cmder.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 cmderdev。 zip 内主程序路径 Cmder.exe。 便携 zip。
- **Ghost-Downloader-3**（26,505 星，网络通讯，portable-zip）：资产 `Ghost-Downloader-v4.7.3-Windows-x86_64.zip`，主程序 `Ghost-Downloader-3.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 XiaoYouChR。 zip 内主程序路径 Ghost-Downloader-3.exe。 增星证据 GitNova past_month velocity=6001（2026-12-28 查询）。
- **Pulumi**（26,065 星，开发工具，portable-zip）：资产 `pulumi-v3.283.0-windows-x64.zip`，主程序 `pulumi.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 pulumi。 zip 内主程序路径 pulumi/bin/pulumi.exe（解压后在子目录 bin/）。 官方便携 zip。
- **magnitude**（25,843 星，AI工具，portable-exe）：资产 `magnitude-desktop-windows-x64-0.3.56.exe`，主程序 `magnitude.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 magnitudedev。 增星证据 GitNova past_month velocity=16746（2026-12-28 查询）。
- **radare2**（25,747 星，开发工具，portable-zip）：资产 `radare2-6.2.6-w64.zip`，主程序 `radare2.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 radareorg。 zip 内主程序路径 radare2-6.2.6-w64/bin/radare2.exe（解压后在子目录 bin/）。 官方便携 zip。
- **autoclip**（25,502 星，视频剪辑，wizard）：资产 `AutoClip.Desktop_1.8.3_x64-setup.exe`，主程序 `autoclip.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 zhouxiaoka。 增星证据 GitNova past_month velocity=7319（2026-12-28 查询）。
- **Super Productivity**（24,988 星，效率工具，exe-silent）：资产 `Super-Productivity-Setup-x64.exe`，主程序 `Super Productivity.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 johannesjo。 electron-builder NSIS 推断。
- **pdfcraft**（24,766 星，办公学习，portable-zip）：资产 `pdfcraft-0.23.2-windows-x64-portable.zip`，主程序 `pdfcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 pdfcraft-0.23.2-windows-x64-portable/pdfcraft.exe。 增星证据 GitNova past_month velocity=2873（2026-12-28 查询）。
- **jcode**（24,207 星，AI工具，portable-exe）：资产 `jcode-windows-x86_64.exe`，主程序 `jcode.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 1jehuang。 增星证据 GitNova past_week velocity=691（2026-12-28 查询）。
- **solidcraft**（23,285 星，图片设计，portable-zip）：资产 `solidcraft-0.76.0-windows-x64-portable.zip`，主程序 `solidcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 tangency-labs。 zip 内主程序路径 solidcraft-0.76.0-windows-x64-portable/solidcraft.exe。 增星证据 GitNova past_month velocity=4379（2026-12-28 查询）。
- **FanControl**（21,900 星，系统工具，portable-zip）：资产 `FanControl_291_net_10_0.zip`，主程序 `FanControl.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Rem0o。 zip 内主程序路径 FanControl.exe。 v0.2/v0.3 仓库名错误淘汰，本轮用 Releases 仓库重核。
- **Dism++**（21,011 星，系统工具，portable-zip）：资产 `Dism++10.1.1002.1B.zip`，主程序 `Dism++x64.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 Chuyu-Team。 zip 内主程序路径 Dism++x64.exe。 便携 zip；系统清理类慎用。
- **phonebox**（20,555 星，桌面美化，wizard）：资产 `PhoneBox-0.13.5-win-x64-setup.exe`，主程序 `phonebox.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 ersinkoc。 增星证据 GitNova past_month velocity=12133（2026-12-28 查询）。
- **filmcraft**（20,442 星，网络通讯，portable-zip）：资产 `filmcraft-0.21.1-windows-x64-portable.zip`，主程序 `filmcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 filmcraft-0.21.1-windows-x64-portable/filmcraft.exe。 增星证据 GitNova past_90_days velocity=20299（2026-12-28 查询）。
- **wordcraft**（19,792 星，网络通讯，portable-zip）：资产 `wordcraft-0.22.0-windows-x64-portable.zip`，主程序 `wordcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 wordcraft-0.22.0-windows-x64-portable/wordcraft.exe。 增星证据 GitNova past_90_days velocity=19550（2026-12-28 查询）。
- **learnharness**（19,613 星，办公学习，wizard）：资产 `LearnHarness-0.9.3-x64-setup.exe`，主程序 `learnharness.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 amosblomqvist。 增星证据 GitNova past_month velocity=6369（2026-12-28 查询）。
- **kiri**（19,534 星，开发工具，msi-silent）：资产 `Kiri-0.3.4-x86_64.msi`，主程序 `kiri.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 libracoder。 增星证据 GitNova past_month velocity=5386（2026-12-28 查询）。
- **Seelen UI**（19,262 星，桌面美化，exe-silent）：资产 `Seelen.UI_2.9.0_x64-setup-fixed.exe`，主程序 `Seelen UI.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 eythaann。 Tauri/NSIS 推断。
- **dsh-desktop**（19,248 星，AI工具，portable-zip）：资产 `dsh-desktop-mac-x64.zip`，主程序 `w64-arm.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 dataelement。 zip 内主程序路径 DSH Desktop.app/Contents/Resources/office-runtime/primary-runtime/dependencies/python/lib/python3.12/site-packages/pip/_vendor/distlib/w64-arm.exe（解压后在子目录 Contents/Resources/office-runtime/primary-runtime/dependencies/python/lib/python3.12/site-packages/pip/_vendor/distlib/）。 增星证据 GitNova past_month velocity=3187（2026-12-28 查询）。
- **tailremote**（19,218 星，网络通讯，portable-zip）：资产 `TailRemote-2.5.1-windows-x64.zip`，主程序 `TailRemote.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 LewisOrton。 zip 内主程序路径 TailRemote/TailRemote.exe。 增星证据 GitNova past_month velocity=19201（2026-12-28 查询）。
- **blood**（18,939 星，开发工具，portable-zip）：资产 `blood-0.0.25-windows-x86_64.zip`，主程序 `blood.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 anomalyco。 zip 内主程序路径 bin/blood.exe（解压后在子目录 bin/）。 增星证据 GitNova past_month velocity=18830（2026-12-28 查询）。
- **WinRust**（18,843 星，桌面美化，wizard）：资产 `WinRust.exe`，主程序 `WinRust.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 HuhDept。 官方称单安装 exe。
- **rust-anything**（18,634 星，开发工具，portable-zip）：资产 `rust-anything-v6.4.1-x86_64-pc-windows-msvc.zip`，主程序 `rust-anything.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 erkamyaman。 zip 内主程序路径 rust-anything-v6.4.1-x86_64-pc-windows-msvc/rust-anything.exe。 增星证据 GitNova past_month velocity=7454（2026-12-28 查询）。
- **ImageMagick**（18,172 星，图片设计，wizard）：资产 `ImageMagick-7.1.2-39-Q16-HDRI-x64-dll.exe`，主程序 `magick.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 ImageMagick。 官方安装器。
- **OpenRA**（18,037 星，开源游戏，wizard）：资产 `OpenRA-release-20250330-x64.exe`，主程序 `OpenRA.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 OpenRA。 官方安装器。
- **openidea**（17,560 星，开发工具，portable-zip）：资产 `OpenIDEA_0.1.63_windows_x64_portable.zip`，主程序 `openidea.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 l0ng-ai。 zip 内主程序路径 openidea.exe。 增星证据 GitNova past_month velocity=7112（2026-12-28 查询）。
- **lightcraft**（17,392 星，图片设计，portable-zip）：资产 `lightcraft-0.24.0-windows-x64-portable.zip`，主程序 `lightcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 lightcraft-0.24.0-windows-x64-portable/lightcraft.exe。 增星证据 GitNova past_90_days velocity=17265（2026-12-28 查询）。
- **Magpie**（17,070 星，开源游戏，portable-zip）：资产 `Magpie-v0.13.1-x64.zip`，主程序 `Magpie.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Blinue。 zip 内主程序路径 Magpie.exe。 便携 zip。
- **Cryptomator**（16,792 星，系统工具，wizard）：资产 `Cryptomator-1.20.0-x64.exe`，主程序 `Cryptomator.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 cryptomator。 官方安装器。
- **OpenRCT2**（16,736 星，开源游戏，portable-zip）：资产 `OpenRCT2-v0.5.8-windows-portable-x64.zip`，主程序 `openrct2.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 OpenRCT2。 zip 内主程序路径 openrct2.exe。 便携 zip 优先；需原版数据文件。
- **rscode**（16,682 星，开发工具，portable-zip）：资产 `RSCode-1.151.0.6-win32-x64.zip`，主程序 `rscode.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 rokartur。 zip 内主程序路径 rscode.exe。 增星证据 GitNova past_month velocity=16676（2026-12-28 查询）。
- **PCSX2**（16,337 星，开源游戏，wizard）：资产 `pcsx2-v2.8.2-windows-x64-installer.exe`，主程序 `pcsx2-qt.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 PCSX2。 官方安装器（便携版为 7z 不收）。
- **horizon**（16,248 星，开源游戏，portable-zip）：资产 `horizon-windows-x64.zip`，主程序 `horizon-prepare.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 horizon-rust。 zip 内主程序路径 horizon-windows-x64/horizon-prepare.exe。 增星证据 GitNova past_month velocity=4453（2026-12-28 查询）。
- **genoffice**（16,103 星，办公学习，wizard）：资产 `GenOfficeSetup-v0.15.893-x64.exe`，主程序 `genoffice.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 genspark-ai。 增星证据 GitNova past_month velocity=3070（2026-12-28 查询）。
- **komorebi**（15,533 星，桌面美化，portable-zip）：资产 `komorebi-0.1.41-x86_64-pc-windows-msvc.zip`，主程序 `komorebi.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 LGUG2Z。 zip 内主程序路径 komorebi.exe。 便携 zip。
- **PPSSPP**（15,414 星，开源游戏，portable-zip）：资产 `PPSSPP-v2.0.2-Windows-x64.zip`，主程序 `PPSSPPWindows64.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 hrydgard。 zip 内主程序路径 PPSSPPWindows64.exe。 便携 zip。
- **anarlog**（15,088 星，办公学习，wizard）：资产 `anarlog-windows-x86_64-setup.exe`，主程序 `anarlog.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 fastrepl。 增星证据 GitNova past_month velocity=5091（2026-12-28 查询）。
- **crossdesk**（15,046 星，网络通讯，portable-zip）：资产 `crossdesk-win-x64-portable-v1.7.14-1-20261228.zip`，主程序 `CrossDesk.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 kunkundi。 zip 内主程序路径 CrossDesk.exe。 增星证据 GitNova past_month velocity=6042（2026-12-28 查询）。
- **Playnite**（14,860 星，开源游戏，wizard）：资产 `Playnite1068.exe`，主程序 `Playnite.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 JosefNemec。 官方安装器。
- **Luanti**（14,028 星，开源游戏，portable-zip）：资产 `luanti-5.18.1-win64.zip`，主程序 `luanti.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 luanti-org。 zip 内主程序路径 luanti-5.18.1-win64/bin/luanti.exe（解压后在子目录 bin/）。 便携 zip。
- **apkstart**（13,937 星，效率工具，portable-zip）：资产 `ApkStart-v0.6.7-win64-portable.zip`，主程序 `ApkStart.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 RoutineMiku。 zip 内主程序路径 ApkStart.exe。 增星证据 GitNova past_month velocity=3791（2026-12-28 查询）。
- **NOCA**（13,926 星，网络通讯，portable-zip）：资产 `noca-controllers-windows-v0.0.2.zip`，主程序 `computer_controller.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 NVIDIA。 zip 内主程序路径 computer_controller.exe。 增星证据 GitNova past_month velocity=13918（2026-12-28 查询）。
- **BBDown**（13,797 星，影音播放，portable-zip）：资产 `BBDown_1.6.3_20240814_win-x64.zip`，主程序 `BBDown.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 nilaoda。 zip 内主程序路径 BBDown.exe。 官方便携 zip。
- **Cataclysm: DDA**（13,714 星，开源游戏，portable-zip）：资产 `cdda-windows-with-graphics-and-sounds-x64-2026-09-19-2324.zip`，主程序 `cataclysm-tiles.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 CleverRaven。 zip 内主程序路径 cataclysm-tiles.exe。 便携 zip。
- **Volta**（13,047 星，开发工具，portable-zip）：资产 `volta-2.0.2-windows.zip`，主程序 `volta.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 volta-cli。 zip 内主程序路径 volta.exe。 便携 zip 优先。
- **Heroic Games Launcher**（13,029 星，开源游戏，exe-silent）：资产 `Heroic-2.22.4-Setup-x64.exe`，主程序 `Heroic.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Heroic-Games-Launcher。 electron-builder NSIS 推断。
- **Dust**（12,899 星，系统工具，portable-zip）：资产 `dust-v1.2.8-x86_64-pc-windows-msvc.zip`，主程序 `dust.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 bootandy。 zip 内主程序路径 dust-v1.2.8-x86_64-pc-windows-msvc/dust.exe。 官方便携 zip。
- **spotifast**（12,817 星，影音播放，portable-zip）：资产 `spotifast-v0.19.0-x86_64-pc-windows-msvc.zip`，主程序 `spotifast.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 crmne。 zip 内主程序路径 spotifast-v0.19.0-x86_64-pc-windows-msvc/spotifast.exe。 增星证据 GitNova past_90_days velocity=8007（2026-12-28 查询）。
- **vectorcraft**（12,808 星，网络通讯，portable-zip）：资产 `vectorcraft-0.27.0-windows-x64-portable.zip`，主程序 `vectorcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 vectorcraft-0.27.0-windows-x64-portable/vectorcraft.exe。 增星证据 GitNova past_90_days velocity=12669（2026-12-28 查询）。
- **hex**（12,271 星，AI工具，wizard）：资产 `hex-setup-3.9.1-windows-x64.exe`，主程序 `hex.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 anomalyco。 增星证据 GitNova past_month velocity=3260（2026-12-28 查询）。
- **FFmpeg**（12,220 星，视频剪辑，portable-zip）：资产 `ffmpeg-master-latest-win64-gpl.zip`，主程序 `ffmpeg.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 BtbN。 zip 内主程序路径 ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe（解压后在子目录 bin/）。 BtbN 自动构建便携 zip。
- **Unciv**（11,783 星，开源游戏，portable-zip）：资产 `Unciv-Windows64.zip`，主程序 `Unciv.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 yairm210。 zip 内主程序路径 Unciv.exe。 便携 zip。
- **Light Table**（11,679 星，开发工具，portable-zip）：资产 `lighttable-0.8.1-windows.zip`，主程序 `LightTable.exe`，stripTopDir=true，sha256 来源 downloaded，图标来源 GitHub 头像 LightTable。 zip 内主程序路径 lighttable-0.8.1-windows/LightTable.exe。 便携 zip 待核实。
- **Chocolatey**（11,596 星，系统工具，msi-silent）：资产 `chocolatey-2.8.0.0.msi`，主程序 `choco.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 chocolatey。 MSI 推断；若无 MSI 则淘汰。
- **openfilm**（11,514 星，视频剪辑，wizard）：资产 `OpenFilm-Setup-x64.exe`，主程序 `openfilm.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 openfilm。 增星证据 GitNova past_90_days velocity=9678（2026-12-28 查询）。
- **Prism Launcher**（11,511 星，开源游戏，wizard）：资产 `PrismLauncher-Windows-MSVC-Setup-12.0.0.exe`，主程序 `prismlauncher.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 PrismLauncher。 官方安装器。
- **Piper**（11,359 星，AI工具，portable-zip）：资产 `piper_windows_amd64.zip`，主程序 `piper.exe`，stripTopDir=true，sha256 来源 downloaded，图标来源 GitHub 头像 rhasspy。 zip 内主程序路径 piper/piper.exe。 官方便携 zip。
- **HMCL**（11,329 星，开源游戏，portable-exe）：资产 `HMCL-3.17.3.exe`，主程序 `HMCL.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 HMCL-dev。 便携单 exe 推断。
- **DuckStation**（11,198 星，开源游戏，portable-zip）：资产 `duckstation-windows-x64-release.zip`，主程序 `duckstation-qt-x64-ReleaseLTCG.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 stenzek。 zip 内主程序路径 duckstation-qt-x64-ReleaseLTCG.exe。 便携 zip；许可证非商业再分发限制需注意。
- **nectarlink**（11,154 星，图片设计，wizard）：资产 `Nectarlink-0.1.7-x64-setup.exe`，主程序 `nectarlink.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 thtbee。 增星证据 GitNova past_month velocity=3654（2026-12-28 查询）。
- **Lichii**（11,095 星，开源游戏，portable-zip）：资产 `lichii-windows-x86_64-pgo.zip`，主程序 `lichii.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 zortos293。 zip 内主程序路径 lichii.exe。 增星证据 GitNova past_90_days velocity=10819（2026-12-28 查询）。
- **MAME**（10,851 星，开源游戏，wizard）：资产 `mame0289b_x64.exe`，主程序 `mame.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 mamedev。 自解压包标 wizard。
- **basalt**（10,676 星，AI工具，portable-zip）：资产 `basalt-v0.11.0-windows-x64.zip`，主程序 `basalt.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 jesdga95。 zip 内主程序路径 basalt-v0.11.0-windows-x64/bin/basalt.exe（解压后在子目录 bin/）。 增星证据 GitNova past_month velocity=8364（2026-12-28 查询）。
- **Cemu**（10,369 星，开源游戏，portable-zip）：资产 `cemu-2.6-windows-x64.zip`，主程序 `Cemu.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 cemu-project。 zip 内主程序路径 Cemu_2.6/Cemu.exe。 便携 zip。
- **Redis for Windows**（10,297 星，开发工具，portable-zip）：资产 `Redis-x64-5.0.14.1.zip`，主程序 `redis-server.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 tporadowski。 zip 列表读取失败，exe/strip 未核实。 便携 zip 优先。
- **effectcraft**（10,249 星，视频剪辑，portable-zip）：资产 `effectcraft-0.27.0-windows-x64-portable.zip`，主程序 `effectcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 effectcraft-0.27.0-windows-x64-portable/effectcraft.exe。 增星证据 GitNova past_90_days velocity=10148（2026-12-28 查询）。
- **smooth**（10,202 星，桌面美化，wizard）：资产 `smooth.exe`，主程序 `smooth.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 fursonek。 安装形态未确认标 wizard。
- **Sioyek**（10,111 星，办公学习，portable-zip）：资产 `sioyek-release-windows-portable.zip`，主程序 `sioyek.exe`，stripTopDir=true，sha256 来源 downloaded，图标来源 GitHub 头像 ahrm。 zip 内主程序路径 sioyek-release-windows/sioyek.exe。 便携 zip。
- **Auto Dark Mode**（9,976 星，桌面美化，wizard）：资产 `AutoDarkMode_Setup_11.1.1.1_x86.exe`，主程序 `AutoDarkModeApp.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 AutoDarkMode。 官方安装器。
- **Open Video Downloader**（9,965 星，影音播放，exe-silent）：资产 `Open.Video.Downloader_3.2.1_x64-setup.exe`，主程序 `Open Video Downloader.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 jely2002。 electron-builder NSIS 推断。
- **pi-web**（9,712 星，网络通讯，portable-zip）：资产 `Pi-Web-windows-x64.zip`，主程序 `Pi Web.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 agegr。 zip 内主程序路径 Pi Web/Pi Web.exe。 增星证据 GitNova past_24_hours velocity=305（2026-12-28 查询）。
- **lf**（9,653 星，系统工具，portable-zip）：资产 `lf-windows-amd64.zip`，主程序 `lf.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 gokcehan。 zip 内主程序路径 lf.exe。 官方便携 zip。
- **Spyder**（9,419 星，开发工具，wizard）：资产 `Spyder-Windows-x86_64.exe`，主程序 `Spyder.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 spyder-ide。 官方安装器。
- **opensky**（9,398 星，AI工具，portable-zip）：资产 `Opensky-0.9.19-win-x64.zip`，主程序 `Opensky.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 saadkamal。 zip 内主程序路径 Opensky.exe。 增星证据 GitNova past_month velocity=9392（2026-12-28 查询）。
- **cadcraft**（9,370 星，图片设计，portable-zip）：资产 `cadcraft-0.22.1-windows-x64-portable.zip`，主程序 `cadcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 cadcraft-0.22.1-windows-x64-portable/cadcraft.exe。 增星证据 GitNova past_90_days velocity=9173（2026-12-28 查询）。
- **Redis Insight**（8,989 星，开发工具，exe-silent）：资产 `Redis-Insight-win-installer.exe`，主程序 `Redis Insight.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 redis。 electron-builder NSIS 推断。
- **Wireless-Device-Battery-Monitor**（8,914 星，桌面美化，portable-zip）：资产 `BatteryHub-1.1.5-portable.zip`，主程序 `headsetcontrol.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 krisgfx9。 zip 内主程序路径 headsetcontrol.exe。 增星证据 GitNova past_month velocity=2903（2026-12-28 查询）。
- **WSM**（8,725 星，系统工具，portable-zip）：资产 `WSM-0.2.9-win64.zip`，主程序 `wsm.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 mxhm11cr。 zip 内主程序路径 WSM-0.2.9-win64/bin/wsm.exe（解压后在子目录 bin/）。 增星证据 GitNova past_month velocity=8724（2026-12-28 查询）。
- **Git Extensions**（8,675 星，开发工具，msi-silent）：资产 `GitExtensions-x64-7.2.1.7-0aea2d6df.msi`，主程序 `GitExtensions.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 gitextensions。 MSI 安装。
- **Mockoon**（8,524 星，开发工具，exe-silent）：资产 `mockoon.portable.9.12.0.exe`，主程序 `Mockoon.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 mockoon。 electron-builder NSIS 推断。
- **stable-diffusion.cpp**（8,517 星，AI工具，portable-zip）：资产 `sd-master-400a530-bin-win-cpu-x64.zip`，主程序 `sd-cli.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 leejet。 zip 内主程序路径 sd-cli.exe。 官方便携 zip。
- **Pinokio**（8,516 星，AI工具，exe-silent）：资产 `Pinokio.exe`，主程序 `Pinokio.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 pinokiocomputer。 electron-builder NSIS 推断。
- **ACE-Music-V1-Flash**（8,472 星，视频剪辑，portable-zip）：资产 `acemusic-cpp-windows-x64-cpu.zip`，主程序 `acemusic-audio.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 ACE-Music。 zip 内主程序路径 acemusic-audio.exe。 增星证据 GitNova past_month velocity=8469（2026-12-28 查询）。
- **gridcraft**（8,429 星，网络通讯，portable-zip）：资产 `gridcraft-0.20.0-windows-x64-portable.zip`，主程序 `gridcraft.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 storytold。 zip 内主程序路径 gridcraft-0.20.0-windows-x64-portable/gridcraft.exe。 增星证据 GitNova past_90_days velocity=8260（2026-12-28 查询）。
- **fast-anything**（8,397 星，开发工具，portable-zip）：资产 `fast-anything-x86_64-pc-windows-msvc.zip`，主程序 `fa-profiler.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 EL4CTEO。 zip 内主程序路径 fa-profiler.exe。 增星证据 GitNova past_month velocity=3679（2026-12-28 查询）。
- **Suwayomi**（8,262 星，办公学习，portable-zip）：资产 `Suwayomi-Server-v2.4.2373-windows-x64.zip`，主程序 `electron.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 Suwayomi。 zip 内主程序路径 Suwayomi-Server-v2.4.2373-windows-x64/electron/electron.exe（解压后在子目录 electron/）。 便携 zip 优先。
- **TwinDesk**（8,192 星，效率工具，portable-exe）：资产 `TwinDesk-Portable-3.6.3.exe`，主程序 `TwinDesk.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 InukaAsith。 增星证据 GitNova past_month velocity=3174（2026-12-28 查询）。
- **FontForge**（8,166 星，图片设计，wizard）：资产 `FontForge-2025-10-09-Windows-x64.exe`，主程序 `fontforge.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 fontforge。 官方安装器。
- **Rio**（7,862 星，开发工具，msi-silent）：资产 `rio-installer-x86_64.msi`，主程序 `rio.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 raphamorim。 MSI 推断；若资产为 exe 则配方不符淘汰。
- **Headlamp**（7,841 星，开发工具，exe-silent）：资产 `Headlamp-0.47.0-win-x64.exe`，主程序 `Headlamp.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 kubernetes-sigs。 electron-builder NSIS 推断。
- **Endless Sky**（7,831 星，开源游戏，portable-zip）：资产 `EndlessSky-win64-v0.11.4.zip`，主程序 `Endless Sky.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 endless-sky。 zip 内主程序路径 Endless Sky.exe。 便携 zip 优先。
- **Veloren**（7,780 星，开源游戏，portable-zip）：资产 `nightly-windows-x86_64-2024-08-21T17_04.zip`，主程序 `veloren-voxygen.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 veloren。 zip 内主程序路径 veloren-voxygen.exe。 便携 zip 待核实。
- **Winc**（7,775 星，开发工具，portable-zip）：资产 `Winc-0.4.0-windows-x64-portable.zip`，主程序 `winc.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 DEEIX-AI。 zip 内主程序路径 winc.exe。 增星证据 GitNova past_90_days velocity=7129（2026-12-28 查询）。
- **aidlc-workflows**（7,573 星，AI工具，portable-exe）：资产 `aidlc-windows-x64.exe`，主程序 `aidlcworkflows.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 awslabs。 增星证据 GitNova past_week velocity=906（2026-12-28 查询）。
- **prism-download-manager**（7,552 星，网络通讯，portable-zip）：资产 `Prism-1.4.4-windows-x64-portable.zip`，主程序 `prism-native-host.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 FortoGraphy。 zip 内主程序路径 prism-native-host.exe。 增星证据 GitNova past_month velocity=5100（2026-12-28 查询）。
- **Caprine**（7,424 星，网络通讯，exe-silent）：资产 `Caprine-Setup-2.61.0.exe`，主程序 `Caprine.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 sindresorhus。 electron-builder NSIS 推断。
- **Sigil**（7,119 星，办公学习，wizard）：资产 `Sigil-2.8.7-Windows-x64-Setup.exe`，主程序 `Sigil.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Sigil-Ebook。 官方安装器。
- **zword**（7,081 星，开发工具，portable-zip）：资产 `zword-v0.2.6-x86_64-pc-windows-msvc.zip`，主程序 `zword.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 sai2fast。 zip 内主程序路径 zword-v0.2.6-x86_64-pc-windows-msvc/zword.exe。 增星证据 GitNova past_month velocity=7067（2026-12-28 查询）。
- **SharpKeys**（7,007 星，系统工具，msi-silent）：资产 `sharpkeys394.msi`，主程序 `SharpKeys.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 randyrants。 MSI 推断；若资产为 exe 则配方不符淘汰。
- **aeri**（6,896 星，网络通讯，portable-zip）：资产 `aeri-portable-0.5.1.zip`，主程序 `ytm-rs.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 grapedjuice。 zip 内主程序路径 ytm-rs.exe。 增星证据 GitNova past_month velocity=5330（2026-12-28 查询）。
- **LittleBigMouse**（6,839 星，系统工具，wizard）：资产 `LittleBigMouse_5.6.0.exe`，主程序 `LittleBigMouse.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 mgth。 安装器类型未确认标 wizard。
- **DeskDive**（6,839 星，AI工具，portable-zip）：资产 `deskdive-x86_64-pc-windows-msvc.zip`，主程序 `deskdive.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 lymvista。 zip 内主程序路径 deskdive.exe。 增星证据 GitNova past_month velocity=6829（2026-12-28 查询）。
- **Ludusavi**（6,804 星，开源游戏，portable-zip）：资产 `ludusavi-v0.32.2-win64.zip`，主程序 `ludusavi.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 mtkennerly。 zip 内主程序路径 ludusavi.exe。 便携 zip。
- **LibreCAD**（6,769 星，图片设计，wizard）：资产 `LibreCAD-v2.2.1.7-win64-msvc.exe`，主程序 `LibreCAD.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 LibreCAD。 官方安装器。
- **Gephi**（6,743 星，开发工具，wizard）：资产 `gephi-0.11.4-windows-x64.exe`，主程序 `gephi.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 gephi。 官方安装器。
- **dua**（6,619 星，系统工具，portable-zip）：资产 `dua-v3.2.0-x86_64-pc-windows-msvc.zip`，主程序 `dua.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 Byron。 zip 内主程序路径 dua-v3.2.0-x86_64-pc-windows-msvc/dua.exe。 官方便携 zip。
- **Defold**（6,568 星，开源游戏，portable-zip）：资产 `Defold-x86_64-win32.zip`，主程序 `Defold.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 defold。 zip 内主程序路径 Defold/Defold.exe。 官方便携 zip。
- **TIC-80**（6,254 星，开源游戏，portable-zip）：资产 `tic80-v1.4-win.zip`，主程序 `tic80.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 nesbox。 zip 内主程序路径 tic80.exe。 便携 zip 优先。
- **Vita3K**（6,123 星，开源游戏，portable-zip）：资产 `windows-latest.zip`，主程序 `Vita3K.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Vita3K。 zip 内主程序路径 Vita3K.exe。 便携 zip。
- **MeshLab**（6,020 星，图片设计，exe-silent）：资产 `MeshLab2025.07-windows_x86_64.exe`，主程序 `MeshLab.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 cnr-isti-vclab。 Inno Setup 推断。
- **QOwnNotes**（6,020 星，办公学习，portable-zip）：资产 `QOwnNotes.zip`，主程序 `QOwnNotes.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 pbek。 zip 内主程序路径 QOwnNotes.exe。 便携 zip。
- **nekodrop**（5,927 星，效率工具，wizard）：资产 `nekodrop-3.7.4-setup.exe`，主程序 `nekodrop.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 zheznanohana。 增星证据 GitNova past_month velocity=5755（2026-12-28 查询）。
- **tModLoader**（5,914 星，开源游戏，portable-zip）：资产 `tModLoader.zip`，主程序 `QuickEditDisable.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 tModLoader。 zip 内主程序路径 LaunchUtils/QuickEditDisable.exe（解压后在子目录 LaunchUtils/）。 便携 zip；需自备泰拉瑞亚。
- **Reims-Go**（5,811 星，效率工具，portable-zip）：资产 `reims-go-v0.3.1-windows-amd64.zip`，主程序 `reims-go-v0.3.1-windows-amd64.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Nwflower。 zip 内主程序路径 reims-go-v0.3.1-windows-amd64.exe。 增星证据 GitNova past_month velocity=5788（2026-12-28 查询）。
- **mail**（5,770 星，网络通讯，portable-zip）：资产 `flectar-mail-0.1.0-beta.2-windows-x64.zip`，主程序 `flectar-mail.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 flectar。 zip 内主程序路径 flectar-mail.exe。 增星证据 GitNova past_month velocity=3727（2026-12-28 查询）。
- **Duplicacy**（5,712 星，系统工具，portable-exe）：资产 `duplicacy_win_x64_3.3.1.exe`，主程序 `duplicacy.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 gilbertchen。 便携单 exe。
- **SuperTuxKart**（5,554 星，开源游戏，wizard）：资产 `SuperTuxKart-1.5-installer-x86_64.exe`，主程序 `supertuxkart.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 supertuxkart。 官方安装器。
- **Bambu Studio**（5,537 星，图片设计，exe-silent）：资产 `Bambu_Studio_v02.09.02.65-20261207204539.exe`，主程序 `bambu-studio.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 bambulab。 NSIS 推断。
- **AltSnap**（5,523 星，桌面美化，portable-zip）：资产 `AltSnap1.68bin_x64.zip`，主程序 `AltSnap.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 RamonUnch。 zip 内主程序路径 AltSnap.exe。 v0.3.0 配方误标 exe-silent 淘汰，本轮按便携 zip 重核。
- **Tribler**（5,375 星，系统工具，exe-silent）：资产 `Tribler_8.4.3_x64.exe`，主程序 `Tribler.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Tribler。 NSIS 推断。
- **melonDS**（5,337 星，开源游戏，portable-zip）：资产 `melonDS-1.1-windows-x86_64.zip`，主程序 `melonDS.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 melonDS-emu。 zip 内主程序路径 melonDS.exe。 便携 zip。
- **Simplenote**（5,312 星，办公学习，exe-silent）：资产 `Simplenote-win-2.27.3-x64.exe`，主程序 `Simplenote.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Automattic。 electron-builder NSIS。
- **Panda3D**（5,303 星，开发工具，wizard）：资产 `Panda3D-SDK-1.10.16-x64.exe`，主程序 `panda3d.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 panda3d。 官方安装器。
- **Angry IP Scanner**（5,273 星，系统工具，exe-silent）：资产 `ipscan-3.12.2-setup.exe`，主程序 `ipscan.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 angryip。 Inno Setup 推断。
- **LDtk**（5,241 星，图片设计，exe-silent）：资产 `LDtk-1.5.3-installer.exe`，主程序 `LDtk.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 deepnight。 便携 zip 待核实。
- **KMonad**（5,112 星，系统工具，portable-exe）：资产 `kmonad.exe`，主程序 `kmonad.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 kmonad。 便携单 exe 推断。
- **WinDynamicDesktop**（5,094 星，桌面美化，wizard）：资产 `WinDynamicDesktop_5.7.0_x64_Portable.exe`，主程序 `WinDynamicDesktop.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 t1m0thyj。 若仅商店/msix 则淘汰。
- **Ghostwriter**（5,086 星，办公学习，portable-zip）：资产 `ghostwriter_2.1.6_win64_portable.zip`，主程序 `ghostwriter.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 wereturtle。 zip 内主程序路径 ghostwriter.exe。 v0.3.0 pattern 误配淘汰，本轮按便携包重核。
- **Cyberduck**（4,975 星，开发工具，wizard）：资产 `Cyberduck-Installer-9.7.0.46636.exe`，主程序 `Cyberduck.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 iterate-ch。 官方安装器。
- **FxSound**（4,950 星，系统工具，wizard）：资产 `fxsound_setup.exe`，主程序 `FxSound.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 fxsound2。 官方安装器。
- **MPC-BE**（4,898 星，影音播放，portable-zip）：资产 `MPC-BE.1.9.3.x64-installer.zip`，主程序 `MPC-BE.1.9.3.x64.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Aleksoid1978。 zip 内主程序路径 MPC-BE.1.9.3.x64.exe。 便携 zip 优先；若仅 7z 则淘汰。
- **Ferdium**（4,894 星，网络通讯，exe-silent）：资产 `Ferdium-win-AutoSetup-7.2.3-x64.exe`，主程序 `Ferdium.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 ferdium。 electron-builder NSIS 推断。
- **BetterJoy**（4,856 星，开源游戏，portable-zip）：资产 `BetterJoy_v7.1.zip`，主程序 `BetterJoyForCemu.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 Davidobot。 zip 内主程序路径 BetterJoyForCemu.exe。 便携 zip。
- **DWMBlurGlass**（4,754 星，桌面美化，portable-zip）：资产 `DWMBlurGlass_2.3.1_x64.zip`，主程序 `DWMBlurGlass.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 Maplespe。 zip 内主程序路径 Release/DWMBlurGlass.exe（解压后在子目录 Release/）。 修改 DWM 渲染类。
- **Franz**（4,733 星，网络通讯，exe-silent）：资产 `Franz-Setup-5.11.0.exe`，主程序 `Franz.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 meetfranz。 electron-builder NSIS 推断。
- **PDFsam Basic**（4,721 星，办公学习，msi-silent）：资产 `pdfsam-basic-6.0.11-windows-x64.msi`，主程序 `PDFsam Basic.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 torakiki。 MSI 推断；若资产为 exe 则配方不符淘汰。
- **Freeplane**（4,611 星，办公学习，exe-silent）：资产 `Freeplane-Setup-1.13.5.exe`，主程序 `Freeplane.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 freeplane。 Inno Setup 推断。
- **bob**（4,545 星，图片设计，portable-exe）：资产 `bob-windows-x86_64.exe`，主程序 `bob.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Bndrwe。 增星证据 GitNova past_month velocity=4537（2026-12-28 查询）。
- **RetroBar**（4,531 星，桌面美化，portable-zip）：资产 `RetroBar.Installer.zip`，主程序 `RetroBarInstaller.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 dremin。 zip 内主程序路径 RetroBarInstaller.exe。 便携 zip。
- **Rizin**（4,372 星，开发工具，portable-zip）：资产 `rizin-windows-shared64-v0.9.1.zip`，主程序 `rizin.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 rizinorg。 zip 内主程序路径 rizin-win-installer-clang_cl-64/bin/rizin.exe（解压后在子目录 bin/）。 官方便携 zip。
- **Buttercup**（4,370 星，效率工具，exe-silent）：资产 `Buttercup-win-x64-2.28.1-installer.exe`，主程序 `Buttercup.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 buttercup。 electron-builder NSIS。
- **Surge XT**（4,286 星，视频剪辑，portable-zip）：资产 `surge-xt-win64-1.4.1-pluginsonly.zip`，主程序 `Surge XT.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 surge-synthesizer。 zip 内主程序路径 Surge XT.exe。 便携 zip 待核实。
- **AntiMicroX**（4,223 星，开源游戏，portable-zip）：资产 `antimicrox-3.6.2-PortableWindows-AMD64.zip`，主程序 `antimicrox.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 AntiMicroX。 zip 内主程序路径 antimicrox-3.6.2-PortableWindows-AMD64/bin/antimicrox.exe（解压后在子目录 bin/）。 便携 zip 优先。
- **rusty-teams**（4,084 星，网络通讯，portable-exe）：资产 `rusty-teams-0.12.0-windows-amd64.exe`，主程序 `rustyteams.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 danieldaeschle。 增星证据 GitNova past_month velocity=3969（2026-12-28 查询）。
- **CherryTree**（4,026 星，办公学习，exe-silent）：资产 `cherrytree_1.7.4.0_win64_setup.exe`，主程序 `cherrytree.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 giuspen。 Inno Setup 推断。
- **Furnace**（4,019 星，视频剪辑，portable-zip）：资产 `furnace-0.6.8.3-win64.zip`，主程序 `furnace.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 tildearrow。 zip 内主程序路径 furnace.exe。 官方便携 zip。
- **blood-browser**（3,990 星，网络通讯，portable-exe）：资产 `blood-browser-windows-x64.exe`，主程序 `bloodbrowser.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 context-dot-dev。 增星证据 GitNova past_month velocity=3962（2026-12-28 查询）。
- **PE-bear**（3,949 星，开发工具，portable-zip）：资产 `PE-bear_0.7.2_qt5_x64_win_vs17.zip`，主程序 `PE-bear.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 hasherezade。 zip 内主程序路径 PE-bear.exe。 便携 zip。
- **Fort Firewall**（3,894 星，系统工具，wizard）：资产 `FortFirewall-3.22.7-windows10-x86_64.exe`，主程序 `FortFirewall.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 tnodir。 官方安装器含驱动。
- **DOSBox-X**（3,865 星，开源游戏，portable-zip）：资产 `dosbox-x-vsbuild-win64-2026.12.01-portable.zip`，主程序 `dosbox-x.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 joncampbell123。 zip 内主程序路径 bin/x64/Release/dosbox-x.exe（解压后在子目录 bin/x64/Release/）。 便携 zip。
- **DeSmuME**（3,722 星，开源游戏，portable-zip）：资产 `desmume-0.9.13-win64.zip`，主程序 `DeSmuME_0.9.13_x64.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 TASEmulators。 zip 内主程序路径 DeSmuME_0.9.13_x64.exe。 便携 zip。
- **Privatezilla**（3,720 星，系统工具，portable-zip）：资产 `privatezilla.zip`，主程序 `Privatezilla.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 builtbybel。 zip 内主程序路径 Privatezilla.exe。 便携 zip。
- **tern**（3,456 星，网络通讯，portable-zip）：资产 `Tern-1.0.6-windows-x86_64.zip`，主程序 `tern.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 stencil-hq。 zip 内主程序路径 tern/tern.exe。 增星证据 GitNova past_month velocity=3453（2026-12-28 查询）。
- **Detect It Easy**（3,441 星，开发工具，portable-zip）：资产 `die_win64_4.0.0.zip`，主程序 `die.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 horsicq。 zip 内主程序路径 die.exe。 便携 zip 待核实。
- **OpenUU**（3,436 星，网络通讯，portable-zip）：资产 `OpenUU-v0.13.0-Windows-x64.zip`，主程序 `OpenUU.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 onekb。 zip 内主程序路径 OpenUU.exe。 增星证据 GitNova past_month velocity=3291（2026-12-28 查询）。
- **Cairo Shell**（3,432 星，桌面美化，wizard）：资产 `CairoSetup_64bit.exe`，主程序 `CairoDesktop.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 cairoshell。 官方安装器。
- **Ksnip**（3,422 星，效率工具，portable-zip）：资产 `ksnip-1.10.1-windows.zip`，主程序 `ksnip.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 ksnip。 zip 内主程序路径 ksnip.exe。 便携 zip 优先。
- **novelWriter**（3,300 星，办公学习，exe-silent）：资产 `novelwriter-26.3-amd64-setup.exe`，主程序 `novelWriter.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 vkbo。 Inno Setup 推断。
- **Mod Organizer 2**（3,220 星，开源游戏，wizard）：资产 `Mod.Organizer-2.5.2.exe`，主程序 `ModOrganizer.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 ModOrganizer2。 官方安装器。
- **Hain**（3,179 星，桌面美化，exe-silent）：资产 `HainSetup-x64-v0.7.0-beta.1.exe`，主程序 `Hain.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 appetizermonster。 v0.3.0 pattern 误配淘汰，本轮按 x64 安装包重核；electron-builder NSIS。
- **SecureUxTheme**（3,171 星，桌面美化，msi-silent）：资产 `SecureUxTheme_x64.msi`，主程序 `SecureUxTheme.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 namazso。 修改主题签名校验，系统更新可能失效/蓝屏风险自担。
- **Contour**（3,131 星，开发工具，msi-silent）：资产 `contour-0.8.0.9335-win64.msi`，主程序 `contour.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 contour-terminal。 MSI 推断；若资产为 zip 则配方不符淘汰。
- **GZDoom**（3,128 星，开源游戏，portable-zip）：资产 `gzdoom-4-14-2-windows.zip`，主程序 `gzdoom.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 ZDoom。 zip 内主程序路径 gzdoom.exe。 便携 zip；需自备游戏 WAD。
- **tdl-next**（3,107 星，系统工具，portable-zip）：资产 `tdln_Windows_64bit.zip`，主程序 `tdln.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 beautifulrem。 zip 内主程序路径 tdln.exe。 增星证据 GitNova past_month velocity=2363（2026-12-28 查询）。
- **RoundedTB**（3,094 星，桌面美化，portable-zip）：资产 `RoundedTB_R3.1.zip`，主程序 `RoundedTB.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 torchgm。 zip 内主程序路径 RoundedTB.exe。 便携 zip 待核实。
- **Dev-C++**（3,070 星，开发工具，wizard）：资产 `Embarcadero_Dev-Cpp_6.3_No_Compiler_Setup.exe`，主程序 `devcpp.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 Embarcadero。 官方安装器。
- **JPEGView**（3,068 星，图片设计，msi-silent）：资产 `JPEGView64_en-us_1.3.46.msi`，主程序 `JPEGView.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 sylikc。 官方便携 zip。
- **h3-ncnn-vulkan**（3,057 星，视频剪辑，portable-zip）：资产 `h3-ncnn-vulkan-20261222-windows.zip`，主程序 `h3-ncnn-vulkan.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 nihui。 zip 内主程序路径 h3-ncnn-vulkan-20261222-windows/h3-ncnn-vulkan.exe。 增星证据 GitNova past_month velocity=2885（2026-12-28 查询）。
- **MyPaint**（3,049 星，图片设计，exe-silent）：资产 `mypaint-w64-2.0.1-installer.exe`，主程序 `mypaint.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 mypaint。 Inno Setup 推断。
- **Thorium Reader**（3,010 星，办公学习，exe-silent）：资产 `Thorium-3.5.1-x64.exe`，主程序 `Thorium.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 edrlab。 electron-builder NSIS。
- **Lumedesktop**（2,984 星，桌面美化，wizard）：资产 `LumeSetup-1.2.0.exe`，主程序 `Lumedesktop.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 HloongDev。 安装形态未确认标 wizard。
- **TrenchBroom**（2,960 星，图片设计，portable-zip）：资产 `TrenchBroom-Win64-AMD64-v2026.2-Release.zip`，主程序 `TrenchBroom.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 TrenchBroom。 zip 内主程序路径 TrenchBroom.exe。 官方便携 zip。
- **Gitnuro**（2,909 星，开发工具，wizard）：资产 `Gitnuro_Windows_Installer_2.3.0.exe`，主程序 `Gitnuro.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 JetpackDuba。 安装器类型未确认标 wizard。
- **fastsh**（2,908 星，开发工具，portable-exe）：资产 `fastsh-windows-x86_64.exe`，主程序 `fastsh.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 QwinkleTee。 增星证据 GitNova past_month velocity=2894（2026-12-28 查询）。
- **LightBulb**（2,864 星，桌面美化，portable-zip）：资产 `LightBulb.win-x64.zip`，主程序 `LightBulb.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Tyrrrz。 zip 内主程序路径 LightBulb.exe。 官方便携 zip。
- **BizHawk**（2,854 星，开源游戏，portable-zip）：资产 `BizHawk-2.11.1-win-x64.zip`，主程序 `EmuHawk.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 TASEmulators。 zip 内主程序路径 EmuHawk.exe。 便携 zip。
- **SMAPI**（2,849 星，开源游戏，portable-zip）：资产 `SMAPI-4.5.2-installer.zip`，主程序 `SMAPI.Installer.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 Pathoschild。 zip 内主程序路径 SMAPI 4.5.2 installer/internal/windows/SMAPI.Installer.exe（解压后在子目录 internal/windows/）。 便携 zip 内为安装器。
- **opentv**（2,771 星，视频剪辑，wizard）：资产 `OpenTV-0.1.15-win-x64-setup.exe`，主程序 `opentv.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 nexu-io。 增星证据 GitNova past_month velocity=2770（2026-12-28 查询）。
- **PicoTorrent**（2,756 星，系统工具，wizard）：资产 `PicoTorrent-0.25.0-x64.exe`，主程序 `PicoTorrent.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 picotorrent。 安装器类型未确认标 wizard。
- **Flycast**（2,751 星，开源游戏，portable-zip）：资产 `flycast-win64-2.7.zip`，主程序 `flycast.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 flyinghead。 zip 内主程序路径 flycast.exe。 便携 zip。
- **CKAN**（2,735 星，开源游戏，portable-exe）：资产 `ckan.exe`，主程序 `ckan.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 KSP-CKAN。 便携单 exe。
- **Ungoogled Chromium**（2,725 星，网络通讯，portable-zip）：资产 `ungoogled-chromium_159.0.8154.112-1.1_windows_x64.zip`，主程序 `chrome.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 ungoogled-software。 zip 内主程序路径 ungoogled-chromium_159.0.8154.112-1.1_windows_x64/chrome.exe。 官方便携 zip。
- **Raspberry Pi Imager**（2,722 星，系统工具，exe-silent）：资产 `imager_2.1.0.exe`，主程序 `rpi-imager.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 raspberrypi。 Inno Setup 推断。
- **Antares SQL Client**（2,690 星，开发工具，exe-silent）：资产 `Antares-1.0.0-win_x64.exe`，主程序 `Antares.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 antares-sql。 electron-builder NSIS。
- **Universal Media Server**（2,690 星，影音播放，exe-silent）：资产 `UMS-Windows-15.11.0-1-x86_64.exe`，主程序 `UMS.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 UniversalMediaServer。 Inno Setup 推断。
- **Firecamp**（2,654 星，开发工具，exe-silent）：资产 `Firecamp-3.3.0-beta.3.x64.exe`，主程序 `Firecamp.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 firecamp-dev。 electron-builder NSIS 推断。
- **wsa-next**（2,645 星，效率工具，portable-zip）：资产 `WSA-Next-Windows10.zip`，主程序 `WSA-Next.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 wesmar。 zip 内主程序路径 WSA-Next.exe。 增星证据 GitNova past_month velocity=2637（2026-12-28 查询）。
- **Modrinth App**（2,643 星，开源游戏，wizard）：资产 `Modrinth.App_0.25.1_x64-setup.exe`，主程序 `Modrinth App.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 modrinth。 安装器类型未确认标 wizard。
- **Tools3000**（2,584 星，效率工具，portable-zip）：资产 `Tools3000-v1.7.25-win-x64-portable.zip`，主程序 `Tools3000.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 yuan278501381。 zip 内主程序路径 Tools3000.exe。 增星证据 GitNova past_month velocity=2357（2026-12-28 查询）。
- **SidebarDiagnostics**（2,583 星，桌面美化，wizard）：资产 `Setup.exe`，主程序 `SidebarDiagnostics.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 ArcadeRenegade。 安装器类型未确认标 wizard。
- **hyperbox**（2,549 星，网络通讯，portable-zip）：资产 `Hyperbox-0.1.85-windows-x86_64-Portable.zip`，主程序 `Hyperbox.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 daedlock。 zip 内主程序路径 Hyperbox.exe。 增星证据 GitNova past_month velocity=2548（2026-12-28 查询）。
- **Nheko**（2,545 星，网络通讯，portable-zip）：资产 `nheko-v0.12.1-windows-no-installer.zip`，主程序 `nheko.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Nheko-Reborn。 zip 内主程序路径 nheko.exe。 便携 zip 待核实。
- **Frame**（2,545 星，桌面美化，portable-zip）：资产 `frame-rust-v3.5.0-win64-portable.zip`，主程序 `frame-rust.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 aliumutidiz。 zip 内主程序路径 frame-rust.exe。 便携 zip。
- **UNetbootin**（2,469 星，系统工具，portable-exe）：资产 `unetbootin-windows-702.exe`，主程序 `unetbootin.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 unetbootin。 便携单 exe。
- **r2modman**（2,445 星，开源游戏，exe-silent）：资产 `r2modman-Setup-3.2.23.exe`，主程序 `r2modman.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 ebkr。 electron-builder NSIS 推断。
- **PixelPerch**（2,366 星，桌面美化，wizard）：资产 `PixelPerch-Setup.exe`，主程序 `PixelPerch.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Rover1218。 安装形态未确认标 wizard。
- **Vim**（2,307 星，开发工具，wizard）：资产 `gvim_9.2.1600_x64.exe`，主程序 `gvim.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 vim。 官方安装器。
- **dnGrep**（2,277 星，效率工具，portable-zip）：资产 `dnGrep.5.1.15.0.x64.zip`，主程序 `dnGREP.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 dnGrep。 zip 内主程序路径 dnGREP.exe。 官方便携 zip。
- **SameBoy**（2,272 星，开源游戏，portable-zip）：资产 `sameboy_winsdl_v1.0.5.zip`，主程序 `sameboy.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 LIJI32。 zip 内主程序路径 sameboy.exe。 便携 zip。
- **Muelle**（1,953 星，桌面美化，wizard）：资产 `Muelle_0.1.55_x64-setup.exe`，主程序 `Muelle.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 crafter-station。 安装形态未确认标 wizard。
- **WinPaletter**（1,942 星，桌面美化，portable-exe）：资产 `WinPaletter-DEBUG.exe`，主程序 `WinPaletter.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Abdelrhman-AK。 便携单 exe 推断。
- **rustyard**（1,894 星，效率工具，portable-zip）：资产 `rustyard-v0.55.0-x86_64-pc-windows-msvc.zip`，主程序 `rustyard.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 rustyardorg。 zip 内主程序路径 rustyard-v0.55.0-x86_64-pc-windows-msvc/rustyard.exe。 增星证据 GitNova past_week velocity=786（2026-12-28 查询）。
- **DOSBox Staging**（1,864 星，开源游戏，portable-zip）：资产 `dosbox-staging-windows-x64-v0.83.1.zip`，主程序 `dosbox.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 dosbox-staging。 zip 内主程序路径 dosbox-staging-v0.83.1/dosbox.exe。 便携 zip。
- **T-Clock**（1,844 星，桌面美化，portable-zip）：资产 `T-Clock.zip`，主程序 `Clock.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 White-Tiger。 zip 内主程序路径 Win32/Clock.exe（解压后在子目录 Win32/）。 便携 zip 待核实。
- **LOOT**（1,807 星，开源游戏，wizard）：资产 `loot_0.29.2-win64.exe`，主程序 `LOOT.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 loot。 官方安装器（便携版为 7z 不收）。
- **workspacer**（1,796 星，桌面美化，portable-zip）：资产 `workspacer-0.9.11-stable.zip`，主程序 `workspacer.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 workspacer。 zip 内主程序路径 workspacer.exe。 便携 zip 待核实。
- **funes**（1,774 星，AI工具，portable-exe）：资产 `funes-x86_64-windows.exe`，主程序 `funes.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 huggingface。 增星证据 GitNova past_week velocity=909（2026-12-28 查询）。
- **TuxGuitar**（1,724 星，视频剪辑，portable-zip）：资产 `tuxguitar-2.1.1-windows-swt-x86_64.zip`，主程序 `tuxguitar.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 helge17。 zip 内主程序路径 tuxguitar-2.1.1-windows-swt-x86_64/tuxguitar.exe。 便携 zip 待核实。
- **Rocket.Chat**（1,708 星，网络通讯，exe-silent）：资产 `rocketchat-4.20.0-win-x64.exe`，主程序 `Rocket.Chat.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 RocketChat。 electron-builder NSIS。
- **HidHide**（1,650 星，开源游戏，wizard）：资产 `HidHide_1.5.230_x64.exe`，主程序 `HidHideClient.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 nefarius。 官方安装器含驱动。
- **Vortex**（1,604 星，开源游戏，wizard）：资产 `vortex-setup-2.12.0.exe`，主程序 `Vortex.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Nexus-Mods。 官方安装器。
- **PDF4QT**（1,575 星，办公学习，portable-zip）：资产 `PDF4QT-Windows-1.7.2.0.zip`，主程序 `Pdf4QtPageMaster.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 JakubMelka。 zip 内主程序路径 Pdf4QtPageMaster.exe。 便携 zip 待核实。
- **Session**（1,557 星，网络通讯，exe-silent）：资产 `session-desktop-win-x64-1.14.3.exe`，主程序 `Session.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 oxen-io。 electron-builder NSIS。
- **MongoDB Compass**（1,517 星，开发工具，exe-silent）：资产 `mongodb-compass-1.55.0-win32-x64.exe`，主程序 `MongoDB Compass.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 mongodb-js。 Squirrel 固定目录。
- **ownCloud**（1,491 星，网络通讯，msi-silent）：资产 `ownCloud-7.2.0.20063.x64.GPO.msi`，主程序 `owncloud.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 owncloud。 MSI 安装器。
- **CapFrameX**（1,470 星，开源游戏，portable-zip）：资产 `release_1.9.3_portable.zip`，主程序 `CapFrameX.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 CXWorld。 zip 内主程序路径 CapFrameX.exe。 便携 zip。
- **Fedora Media Writer**（1,462 星，系统工具，exe-silent）：资产 `FedoraMediaWriter-win64-5.3.2.exe`，主程序 `Fedora Media Writer.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 FedoraQt。 Inno Setup 推断。
- **cat-cursor**（1,432 星，桌面美化，portable-zip）：资产 `Cat-Cursor-Windows.zip`，主程序 `Cat Cursor.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 brocketdesign。 zip 内主程序路径 Cat Cursor.exe。 增星证据 GitNova past_24_hours velocity=464（2026-12-28 查询）。
- **Beeftext**（1,339 星，效率工具，portable-zip）：资产 `Beeftext-16.0-PortableEdition.zip`，主程序 `Beeftext.exe`，stripTopDir=true，sha256 来源 downloaded，图标来源 GitHub 头像 xmichelo。 zip 内主程序路径 BeeftextPortableEdition/Beeftext.exe。 官方便携 zip。
- **GDLauncher**（1,185 星，开源游戏，wizard）：资产 `GDLauncher-win-setup.exe`，主程序 `GDLauncher.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 gorilla-devs。 安装器类型未确认标 wizard。
- **OpenBar**（1,151 星，效率工具，portable-zip）：资产 `OpenBar-v0.20.11-windows-x64.zip`，主程序 `OpenBar.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 margbug01。 zip 内主程序路径 OpenBar/OpenBar.exe。 增星证据 GitNova past_week velocity=543（2026-12-28 查询）。
- **Rustyrar**（1,145 星，系统工具，wizard）：资产 `RustyRAR-v0.3.16-windows-x64-setup.exe`，主程序 `Rustyrar.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Sujalx77。 增星证据 GitNova past_week velocity=1127（2026-12-28 查询）。
- **Wire**（1,132 星，网络通讯，exe-silent）：资产 `Wire-Setup.exe`，主程序 `Wire.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 wireapp。 Squirrel 固定目录。
- **SystemTrayMenu**（888 星，桌面美化，portable-zip）：资产 `SystemTrayMenu-1.3.5.0.zip`，主程序 `SystemTrayMenu.exe`，stripTopDir=false，sha256 来源 downloaded，图标来源 GitHub 头像 Hofknecht。 zip 内主程序路径 SystemTrayMenu.exe。 便携 zip 待核实。
- **ATLauncher**（870 星，开源游戏，wizard）：资产 `ATLauncher-3.4.43.1.exe`，主程序 `ATLauncher.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 ATLauncher。 官方安装器。
- **OpenTaskbar**（864 星，桌面美化，wizard）：资产 `OpenTaskbar-x64.exe`，主程序 `OpenTaskbar.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 alztrk。 安装形态未确认标 wizard。
- **DeskGlaze**（777 星，桌面美化，portable-zip）：资产 `DeskGlaze-v0.2.5-x64.zip`，主程序 `deskglaze.exe`，stripTopDir=true，sha256 来源 api-digest，图标来源 GitHub 头像 perfree。 zip 内主程序路径 DeskGlaze/deskglaze.exe。 便携 zip。
- **LazPaint**（563 星，图片设计，portable-zip）：资产 `lazpaint7.3_win64_no_install.zip`，主程序 `lazpaint.exe`，stripTopDir=true，sha256 来源 downloaded，图标来源 GitHub 头像 bgrabitmap。 zip 内主程序路径 lazpaint64/lazpaint.exe。 便携 zip 待核实。
- **Lucent**（487 星，桌面美化，exe-silent）：资产 `LucentObsidian_3.0.0_x64-setup.exe`，主程序 `Lucent.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Ayoub-Yone。 Tauri/NSIS 推断。
- **Azr**（333 星，桌面美化，wizard）：资产 `Azr-Setup-Windows10-x64.exe`，主程序 `Azr.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Ericismee。 安装形态未确认标 wizard。
- **Filen**（306 星，网络通讯，exe-silent）：资产 `Filen_win_x64.exe`，主程序 `Filen.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 FilenCloudDienste。 electron-builder NSIS。
- **Internxt Drive**（239 星，网络通讯，exe-silent）：资产 `Internxt-Setup-2.7.3.exe`，主程序 `Internxt Drive.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 internxt。 electron-builder NSIS。
- **Atoll 灵动岛**（222 星，桌面美化，portable-zip）：资产 `Atoll-2.6.0-win-x64.zip`，主程序 `DynamicIsland.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 Fuwni。 zip 内主程序路径 DynamicIsland.exe。 便携 zip；另有 setup 版。
- **FolderPainter**（114 星，桌面美化，wizard）：资产 `FolderPainter_0.6.1_x64-setup.exe`，主程序 `FolderPainter.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 sizwinz。 Rust 原生；安装形态未确认标 wizard。
- **macdesk**（105 星，桌面美化，portable-zip）：资产 `MacDesk-1.8.8-x64-Portable.zip`，主程序 `macdesk.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 ibi6。 zip 内主程序路径 macdesk.exe。 便携 zip。
- **Iconger**（56 星，桌面美化，portable-exe）：资产 `iconger.exe`，主程序 `iconger.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 rs4t。 便携单 exe，不改应用本体。
- **IconSwapperGui**（22 星，桌面美化，wizard）：资产 `IconSwapperGui-win-Setup.exe`，主程序 `IconSwapperGui.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 aj-phillips。 Velopack 安装器。
- **Windows Dynamic Island**（12 星，桌面美化，wizard）：资产 `windows-dynamic-island-v1.5.1-x64-setup.exe`，主程序 `windows-dynamic-island.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 thimira20011。 安装器类型未确认标 wizard。
- **Dynamic Island (Kodali)**（5 星，桌面美化，portable-exe）：资产 `Dynamic-Island-v1.0.exe`，主程序 `DynamicIsland.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 KODALIROSHAN2006。 官方称单 exe 含全部文件、无需解压；未签名。
- **Atelier**（1 星，桌面美化，wizard）：资产 `Atelier-Setup.exe`，主程序 `Atelier.exe`，stripTopDir=false，sha256 来源 api-digest，图标来源 GitHub 头像 polichdev。 Rust+Tauri；安装器未确认标 wizard。

## 已知风险（静默参数未逐款实测）

- exe-silent/msi-silent 静默参数按安装器类型惯例填写，未逐款在 Windows 实测；Squirrel 类安装目录固定；WiX Burn 类不支持自选目录；wizard 类打开安装向导。
- Audacity MSI 的 INSTALLDIR 属性名仍未直接确认（v0.2.0 记录）。
- 桌面美化中注入/改系统文件类在系统更新后可能失效，简介已标注。

## 备选池剔除

- **ballons-translator**：zip 仅 bat 启动器+子目录 pythonw.exe，无可启动主程序 exe，配方不成立

## 已核实未入选备选（下次扩容可用）

- Far Manager（2,288 星，系统工具）
- Museeks（2,141 星，影音播放）
- HashCheck（2,124 星，系统工具）
- OpenComic（2,103 星，办公学习）
- gImageReader（2,031 星，AI工具）
- BiglyBT（2,005 星，系统工具）
- GitAhead（1,962 星，开发工具）
- Crow Translate（1,956 星，AI工具）
- Sonixd（1,900 星，影音播放）
- KiTTY（1,842 星，开发工具）
- Quod Libet（1,780 星，影音播放）
- 小熊猫C++（1,515 星，开发工具）
- YACReader（1,472 星，办公学习）
- muCommander（1,303 星，系统工具）
- JASP（1,035 星，办公学习）
- Revolt（1,028 星，网络通讯）
- Avidemux（1,021 星，视频剪辑）
- Hamsket（863 星，网络通讯）
- Cytoscape（753 星，开发工具）
- HTTP Toolkit（746 星，开发工具）
- Mnemosyne（609 星，办公学习）
- SchildiChat（462 星，网络通讯）

## 本轮淘汰候选与原因

淘汰统计：星标未取到 1；release 无资产 29；无 latest release 34；无匹配 Windows 资产 36；zip 内无 exe 6；资产类型不支持(7z/msix等) 5；配方与资产不一致 1；其他/网络 2

- **dynamic-island**：仓库星标未取到（0）
- **fluent-flyout**：release 无资产
- **taskbar-groups**：无 latest release（HTTP 406 -> 无重定向）
- **classic-shell**：无 latest release（HTTP 404 -> 无重定向）
- **winlaunch**：无 latest release（HTTP 404 -> 无重定向）
- **mica-for-everyone**：无匹配 Windows 资产，资产列表: bundle.msixbundle, MicaForEveryone.appinstaller, Microsoft.WindowsAppRuntime.2.arm64.msix, Microsoft.WindowsAppRuntime.2.x64.msix, Microsoft.WindowsAppRuntime.2.x86.msix
- **explorer-blur-mica**：zip 内无 exe！
- **translucent-flyouts**：无匹配 Windows 资产，资产列表: Scripts_For_StartAllBack_Users.rar, TranslucentFlyouts.Win32.V3.x64.rar, TranslucentFlyouts.Win32.V3.x86.optional.rar
- **screenplay**：release 无资产
- **rectify11**：release 无资产
- **fancywm**：无匹配 Windows 资产，资产列表: FancyWM.Debug.x64.zip, FancyWM.Debug.x64.zip.sha256sum, FancyWM.Package_2.19.0.0_x64.cer, FancyWM.Package_2.19.0.0_x64.msixbundle, FancyWM.Release.x64.zip, FancyWM.Release.x64.zip
- **whim**：无 latest release（HTTP 406 -> 无重定向）
- **bugn**：release 无资产
- **gammy**：无 latest release（HTTP 404 -> 无重定向）
- **monitorian**：zip 内无 exe！
- **winquicklook**：release 无资产
- **character-map-uwp**：无 latest release（HTTP 406 -> 无重定向）
- **llama-cpp**：无匹配 Windows 资产，资产列表: nightly-tag.txt
- **whisper-cpp**：release 无资产
- **comfyui**：无匹配 Windows 资产，资产列表: ComfyUI_windows_portable_amd.7z, ComfyUI_windows_portable_intel.7z, ComfyUI_windows_portable_nvidia.7z, ComfyUI_windows_portable_nvidia_arm64.7z, ComfyUI_windows_portable_nvidia_c
- **nodejs**：release 无资产
- **gitui**：资产类型 .gz 不支持（gitui-win.tar.gz）
- **openlens**：无 latest release（HTTP 404 -> 无重定向）
- **kind**：无匹配 Windows 资产，资产列表: kind-darwin-amd64, kind-darwin-amd64.sha256sum, kind-darwin-arm64, kind-darwin-arm64.sha256sum, kind-linux-amd64, kind-linux-amd64.sha256sum, kind-linux-arm64, kind-linux-arm64.sh
- **helm**：无匹配 Windows 资产，资产列表: helm-v4.3.3-darwin-amd64.tar.gz.asc, helm-v4.3.3-darwin-amd64.tar.gz.sha256.asc, helm-v4.3.3-darwin-amd64.tar.gz.sha256sum.asc, helm-v4.3.3-darwin-arm64.tar.gz.asc, helm-v4.3.3-da
- **terraform**：release 无资产
- **ilspy**：zip 内无 exe！
- **restfox**：无 latest release（HTTP 404 -> 无重定向）
- **requestly**：release 无资产
- **devtoys**：无匹配 Windows 资产，资产列表: 64360VelerSoftware.DevToys_1.0.13.0_neutral_._j80j2txgjg9dj.msixbundle
- **conemu**：资产类型 .7z 不支持（ConEmuPack.230724.7z）
- **fluent-terminal**：zip 内无 exe！
- **resp-app**：release 无资产
- **winscp**：无 latest release（HTTP 406 -> 无重定向）
- **pearai**：无匹配 Windows 资产，资产列表: PearAI-linux-beta.tar.gz, PearAI-linux.tar.gz
- **rstudio**：无 latest release（HTTP 406 -> 无重定向）
- **positron**：release 无资产
- **netbeans**：release 无资产
- **graphviz**：无 latest release（HTTP 406 -> 无重定向）
- **d2-diagram**：无匹配 Windows 资产，资产列表: d2-0.12.1-1.aarch64.rpm, d2-0.12.1-1.x86_64.rpm, d2-v0.12.1-linux-amd64.tar.gz, d2-v0.12.1-linux-arm64.tar.gz, d2-v0.12.1-macos-amd64.tar.gz, d2-v0.12.1-macos-arm64.tar.gz, d2-v0.
- **archi**：无 latest release（HTTP 406 -> 无重定向）
- **grafana**：无匹配 Windows 资产，资产列表: grafana-enterprise-rpi_13.4.1_50820429376_linux_arm-6.deb, grafana-enterprise_13.4.1_50820429376_linux_amd64.deb, grafana-enterprise_13.4.1_50820429376_linux_amd64.rpm, grafana-en
- **monogame**：配方 wizard 但资产是 .zip（MonoGame.3.8.6.1.zip）
- **stride-engine**：无匹配 Windows 资产，资产列表: Stride.AssetCompiler.4.4.5.nupkg, Stride.Assets.4.4.5.nupkg, Stride.Assets.Generators.4.4.5.nupkg, Stride.Assets.Models.4.4.5.nupkg, Stride.Assets.Presentation.4.4.5.nupkg, Stride
- **flax-engine**：release 无资产
- **o3de**：无匹配 Windows 资产，资产列表: o3de-2610.0-lfs.tar.gz, o3de-2610.0-lfs.zip, o3de_2610.0_lfs.tar.gz
- **armory3d**：release 无资产
- **raylib**：zip 内无 exe！
- **mindustry**：无匹配 Windows 资产，资产列表: assets.jar, dependencies.jar, Mindustry.jar, server-release.jar
- **thisiswin11**：无匹配 Windows 资产，资产列表: TIW11.zip, TIW11_updateonly.exe
- **gdu**：无匹配 Windows 资产，资产列表: gdu-6.0.0.tgz, gdu.1.tgz, gdu_android_arm64.tgz, gdu_darwin_amd64.tgz, gdu_darwin_arm64.tgz, gdu_freebsd_386.tgz, gdu_freebsd_amd64.tgz, gdu_freebsd_arm.tgz, gdu_linux_386.tgz, gd
- **openhashtab**：无匹配 Windows 资产，资产列表: OpenHashTab_Machine_ARM64.msi, OpenHashTab_Machine_x64.msi, OpenHashTab_Machine_x86.msi, OpenHashTab_User_ARM64.msi, OpenHashTab_User_x64.msi, OpenHashTab_User_x86.msi, portable.z
- **ds4windows**：无 latest release（HTTP 404 -> 无重定向）
- **vigembus**：无匹配 Windows 资产，资产列表: ViGEmBus_1.22.0_x64_x86_arm64.exe
- **sunshine**：无匹配 Windows 资产，资产列表: flathub.tar.gz, sunshine-2026.914.233613-1-x86_64.pkg.tar.zst, Sunshine-2026.914.233613-1.fc43.aarch64.rpm, Sunshine-2026.914.233613-1.fc43.x86_64.rpm, Sunshine-2026.914.233613-1.
- **input-leap**：无匹配 Windows 资产，资产列表: input-leap-debian-12-latest-libei-v3.0.3.tar.gz, input-leap-debian-12-v3.0.3.tar.gz, input-leap-rpms-fedora-v3.0.3.tar.gz, input-leap-rpms-suse_version-v3.0.3.tar.gz, input-leap-u
- **pulover-macro**：无 latest release（HTTP 404 -> 无重定向）
- **kanata**：无匹配 Windows 资产，资产列表: linux-binaries-arm64.zip, linux-binaries-x64.zip, macos-binaries-arm64.zip, macos-binaries-x64.zip, windows-binaries-arm64.zip, windows-binaries-x64.zip
- **broot**：无匹配 Windows 资产，资产列表: broot_1.63.0.zip
- **crystaldiskinfo**：无 latest release（HTTP 406 -> 无重定向）
- **crystaldiskmark**：无 latest release（HTTP 406 -> 无重定向）
- **openhardwaremonitor**：无 latest release（HTTP 406 -> 无重定向）
- **testdisk**：无 latest release（HTTP 406 -> 无重定向）
- **focalboard**：无匹配 Windows 资产，资产列表: mattermost-plugin-focalboard-v8.0.0-darwin-amd64.tar.gz, mattermost-plugin-focalboard-v8.0.0-darwin-amd64.tar.gz.asc, mattermost-plugin-focalboard-v8.0.0-darwin-amd64.tar.gz.sig, 
- **cap-recorder**：release 无资产
- **losslesscut**：无匹配 Windows 资产，资产列表: latest-linux.yml, latest-mac.yml, licenses.txt, LosslessCut-linux-arm64.tar.bz2, LosslessCut-linux-armv7l.tar.bz2, LosslessCut-linux-x64.tar.bz2, LosslessCut-linux-x86_64.AppImage
- **zotero**：无 latest release（HTTP 406 -> 无重定向）
- **zim-wiki**：无 latest release（HTTP 406 -> 无重定向）
- **miktex**：release 无资产
- **jamovi**：release 无资产
- **openoffice**：无 latest release（HTTP 406 -> 无重定向）
- **rambox**：无 latest release（HTTP 404 -> 无重定向）
- **quaternion**：无 latest release（HTTP 404 -> 无重定向）
- **ytmdesktop**：无匹配 Windows 资产，资产列表: RELEASES, youtube-music-desktop-app-2.1.0-1.arm64.rpm, youtube-music-desktop-app-2.1.0-1.x86_64.rpm, youtube-music-desktop-app_2.1.0_amd64.deb, youtube-music-desktop-app_2.1.0_arm
- **stremio**：release 无资产
- **strawberry**：无匹配 Windows 资产，资产列表: strawberry-1.2.31-1.fc43.src.rpm, strawberry-1.2.31-1.fc43.x86_64.rpm, strawberry-1.2.31-1.fc44.src.rpm, strawberry-1.2.31-1.fc44.x86_64.rpm, strawberry-1.2.31-1.fc45.src.rpm, str
- **cloudcompare**：无匹配 Windows 资产，资产列表: CloudCompare-v2.14.0-macOS-arm64.dmg, CloudCompare-v2.14.0-macOS-arm64.dmg.sha256, CloudCompare-v2.14.0.tar.gz, CloudCompare-v2.14.0.tar.gz.sha256sum
- **solvespace**：无匹配 Windows 资产，资产列表: solvespace-3.3.tar.xz, SolveSpace.dmg, solvespace_single_core_x64.exe, solvespace_single_core_x86.exe, solvespace_x64.exe, solvespace_x86.exe
- **brlcad**：无 latest release（HTTP 406 -> 无重定向）
- **birdfont**：无匹配 Windows 资产，资产列表: Birdfont-8eeace3-x86_64.AppImage, Birdfont-8eeace3-x86_64.AppImage.zsync
- **multimc**：release 无资产
- **wesnoth**：无 latest release（HTTP 406 -> 无重定向）
- **openttd**：release 无资产
- **mgba**：资产类型 .7z 不支持（mGBA-0.11.0-win64.7z）
- **xenia**：无 latest release（HTTP 404 -> 无重定向）
- **scummvm**：release 无资产
- **exiftool**：无 latest release（HTTP 406 -> 无重定向）
- **gallery-dl**：release 无资产
- **curl**：无匹配 Windows 资产，资产列表: curl-8.24.0.tar.bz2, curl-8.24.0.tar.bz2.asc, curl-8.24.0.tar.gz, curl-8.24.0.tar.gz.asc, curl-8.24.0.tar.xz, curl-8.24.0.tar.xz.asc, curl-8.24.0.zip, curl-8.24.0.zip.asc
- **duckdb**：无匹配 Windows 资产，资产列表: duckdb-cli-linux-amd64-musl.tar.gz, duckdb-cli-linux-amd64.tar.gz, duckdb-cli-linux-arm64-musl.tar.gz, duckdb-cli-linux-arm64.tar.gz, duckdb-cli-osx-amd64.tar.gz, duckdb-cli-osx-a
- **elasticsearch**：release 无资产
- **opensearch**：release 无资产
- **meilisearch**：HTTPSConnectionPool(host='github.com', port=443): Max retries exceeded with url: /meilisearch/meilisearch/releases/download/v1.60.2/meilisearch-windows-amd64.exe (Caused by ProxyError('Unable to conne
- **mariadb**：release 无资产
- **retroarch**：无匹配 Windows 资产，资产列表: retroarch-sourceonly-1.22.2.tar.xz
- **dolphin-emu**：无 latest release（HTTP 406 -> 无重定向）
- **rpcs3**：release 无资产
- **ryujinx**：无 latest release（HTTP 404 -> 无重定向）
- **cocos-engine**：release 无资产
- **sourcetree-alt**：资产类型 .war 不支持（gitbucket.war）
- **gitea**：无匹配 Windows 资产，资产列表: gitea-28.5.0-darwin-amd64, gitea-28.5.0-darwin-amd64.asc, gitea-28.5.0-darwin-amd64.sha256, gitea-28.5.0-darwin-amd64.sha256.asc, gitea-28.5.0-darwin-amd64.sha256.sigstore.json, g
- **forgejo**：无 latest release（HTTP 404 -> 无重定向）
- **minio**：release 无资产
- **syncthing-tray**：无匹配 Windows 资产，资产列表: syncthingctl-2.1.10-aarch64-w64-mingw32.exe.zip, syncthingctl-2.1.10-aarch64-w64-mingw32.exe.zip.sig, syncthingctl-2.1.10-x86_64-pc-linux-gnu.tar.xz, syncthingctl-2.1.10-x86_64-pc
- **keepass**：无 latest release（HTTP 404 -> 无重定向）
- **enpass-alt**：无 latest release（HTTP 406 -> 无重定向）
- **ente-auth-desktop**：无匹配 Windows 资产，资产列表: ente-photos-v1.3.73.apk, SHA256SUMS
- **authpass**：HTTPSConnectionPool(host='release-assets.githubusercontent.com', port=443): Read timed out. (read timeout=60)
- **0ad**：release 无资产
- **ares-emu**：zip 内无 exe！
- **special-k**：资产类型 .7z 不支持（SpecialK.7z）
- **reshade**：无 latest release（HTTP 406 -> 无重定向）
- **solarus**：无 latest release（HTTP 406 -> 无重定向）
- **openbor**：无匹配 Windows 资产，资产列表: OpenBOR-Android.v4.0.Build.7533.apk, OpenBOR-Linux-x64-v4.0.Build.7533.AppImage, OpenBOR-Linux-x86-v4.0.Build.7533.AppImage, OpenBOR.v4.0.Build.7533.rar
