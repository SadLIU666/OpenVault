# 平台推荐候选搜集 v0.5.0（2026-12-29，公开搜索，未登录任何账号）

目标：为「开源宝库」v0.5.0（500→700 款）从抖音/B站大家推荐的软件里搜集新候选。本文件只做搜集与去重，不改 catalog、不打包；入选仍须逐款核实开源许可证 + Windows x64 GitHub Release + SHA256 + 安装配方 + 真实图标。

配套文件：`tools/social_candidates_v5.json`（新候选 351 款）。

## 搜集方法与诚实口径

- 工具：`browser.search` 公开网页搜索 + `browser.open` 打开公开汇总页；`social.search` 只覆盖 Instagram/Facebook/Threads，不覆盖抖音/B站，本轮未用它冒充抖音/B站数据。
- 未登录抖音/B站账号，未点赞、评论、私信、关注；只看搜索引擎能索引到的公开标题、简介、章节要点与公开转载/汇总页。
- 实际跑过的关键词（节选）：「Windows 必装软件推荐 抖音 装机必备」「B站 装机必备软件推荐 Windows 新电脑」「桌面美化 灵动岛 任务栏美化 B站 Windows」「开源软件推荐 抖音 GitHub 神器」「效率神器 B站 Windows 软件推荐」「游戏工具 模拟器 B站推荐 开源」「AI工具推荐 抖音 本地AI 开源 Windows」「site:bilibili.com Windows 软件推荐 必装 / 灵动岛 / AI工具」「site:douyin.com Windows 软件推荐 神器 / 桌面美化 / AI工具 GitHub」「B站 视频剪辑 开源软件」「抖音 电脑软件推荐 Snipaste PixPin Quicker uTools Listary」「Windows 桌面整理 Fences 替代 开源 Dock」「B站 开源游戏 推荐 Mindustry OpenTTD」「抖音 游戏加速器 手柄工具 Steam工具 Watt Toolkit」「B站 模拟器推荐 RPCS3 Dolphin RetroArch」「抖音 办公软件推荐 Obsidian Notion Typora」「Windows 图标美化 IconPackager 替代」「Windows 系统工具推荐 CPU-Z GPU-Z CrystalDiskInfo」「B站 绘画软件推荐 Krita Inkscape Blender GIMP」等 20 余组。
- 打开过的公开汇总页：狐狸分享网《Windows 装机必备软件清单》、To Be Free《新电脑免费无广告装机清单》（73 款）；搜索结果里还引用了 CSDN/知乎/少数派等装机与效率汇总、Dock/模拟器/开源游戏/AI 绘图横评汇总。**抖音/B站原文能被搜索引擎索引到的只是少数**（如抖音的 GitHub 神器合集、图吧工具箱、Lume/Folia 桌面美化教程，B站的 Wisland/eIsland/BrimDeck 灵动岛视频、15 款必装清单、免费 AI 平替清单、ComfyUI 教程等）；搜不到原文的，用公开转载/汇总页补齐，并在候选 `note` 里写明是「公开汇总线索」。
- **频次口径**：`mentions` 是本轮公开搜索结果与汇总清单中同一软件出现的频次线索（分档计数：头部高频 5–6，常见 3–4，偶见 2，长尾 1），**不是**抖音/B站站内播放量、点赞数或 UP 主推荐次数的精确统计；不编造 UP 主名字和播放量。搜索结果里真实出现的作者/账号名才在个别 `note` 中提及（如星叙 README 自述 B站账号），其余一律不写人名。
- **平台口径**：`platform=抖音/B站` 表示本轮搜索中直接看到该平台公开标题/简介线索；`双平台` 表示抖音/B站向推荐与中文装机汇总中均常见（未逐条核到两个平台的原文）；`其他` 表示主要来自公开汇总/横评页，平台归属待核实。这一口径偏宽，核实阶段应优先处理 `抖音/B站/双平台` 且 `mentions` 高的。
- 去重：与现有 `src/catalog.json` 500 款按 `name`（归一化）与 `repo`（小写）双重比对，候选与目录零重叠（脚本校验通过）；候选内部亦无重名。

## 来源平台分布（候选 351 款）

| platform | 数量 | 说明 |
|---|---:|---|
| 双平台 | 191 | 抖音/B站向推荐与中文汇总均常见，未逐条核原文 |
| 其他 | 141 | 公开汇总/横评页线索，平台待核 |
| B站 | 14 | 直接看到 B站公开标题/简介（如 Wisland、eIsland、BrimDeck、星叙、ContextMenuManager、SmartTaskbar、WitchDrawer、Jackal Client、Windows Notch Overlay、HotPE、ToolKnit、MTools、DownKyi、BiliLive-tools） |
| 抖音 | 5 | 直接看到抖音公开标题/简介（Folia、GlassDesk、clackclack 小猫桌宠、Recordly、Light Recovery） |

类目分布：AI工具 118、开源游戏 82、桌面美化 37、系统工具 26、办公学习 18、效率工具 17、开发工具 16、网络通讯 16、图片设计 8、视频剪辑 7、影音播放 6。
开源猜测：`true` 241、`unknown` 76、`false` 34（false 为高频闭源/收费，保留作淘汰证据与余量，核实时应先淘汰）。
`repo=null` 的候选在 `note` 中注明待核实；有 repo 的也只是线索，许可证与 Release 资产未核实。

观察：效率工具类在平台推荐里被闭源软件统治（Snipaste/PixPin/Quicker/uTools/Listary/Everything），开源新候选很少；桌面美化与 AI 是本轮真正的增量来源，灵动岛/Dock 新项目在 B站/抖音出现密集（Wisland、eIsland、BrimDeck、DeskBox、Folia、GlassDesk、星叙、奶娃工作台、DeskMakeover 等）。

## 推荐频次头部名单（mentions 前 20，并列顺延）

| mentions | 软件 | 平台 | 类目 | 开源猜测 |
|---:|---|---|---|---|
| 6 | ComfyUI | 双平台 | AI工具 | true |
| 6 | LibreOffice | 双平台 | 办公学习 | true |
| 6 | Obsidian | 双平台 | 办公学习 | false（闭源） |
| 6 | VS Code | 双平台 | 开发工具 | true（源码开源，发行版含闭源组件） |
| 6 | PotPlayer | 双平台 | 影音播放 | false（闭源） |
| 6 | VLC | 双平台 | 影音播放 | true |
| 6 | Snipaste | 双平台 | 效率工具 | false（闭源） |
| 6 | Firefox | 双平台 | 网络通讯 | true |
| 6 | 剪映专业版 | 双平台 | 视频剪辑 | false（闭源） |
| 5 | AUTOMATIC1111 WebUI | 双平台 | AI工具 | true |
| 5 | Microsoft Office | 双平台 | 办公学习 | false（收费） |
| 5 | Notion | 双平台 | 办公学习 | false（闭源） |
| 5 | SumatraPDF | 双平台 | 办公学习 | true |
| 5 | Typora | 双平台 | 办公学习 | false（收费） |
| 5 | WPS Office | 双平台 | 办公学习 | false（闭源） |
| 5 | Blender | 双平台 | 图片设计 | true |
| 5 | GIMP | 双平台 | 图片设计 | true |
| 5 | Dolphin Emulator | 双平台 | 开源游戏 | true |
| 5 | Mindustry | 双平台 | 开源游戏 | true |
| 5 | OpenTTD | 双平台 | 开源游戏 | true |
| 5 | RetroArch | 双平台 | 开源游戏 | true |
| 5 | Geek Uninstaller / Listary / PixPin / Quicker / uTools | 双平台 | 效率工具 | false（闭源/收费） |
| 5 | CPU-Z / GPU-Z / HWiNFO | 双平台 | 系统工具 | false（闭源） |
| 5 | CrystalDiskInfo | 双平台 | 系统工具 | true |

桌面美化头部（优先核实）：Winstep Nexus（4，闭源）、DeskBox（3）、EarTrumpet（3）、Folia（3，抖音）、HaloDesk（3，上轮候选）、BongoCat（2）、BrimDeck（2，B站）、clackclack 小猫桌宠（2，抖音）、ContextMenuManager（2，B站）、eIsland（2，B站）、GlassDesk（2，抖音）、MicaForEveryone（2）、Snow Shot（2，上轮候选）、WinOrbit（2，上轮候选）、Wisland（2，B站）、星叙 XingXu（2，B站，CC BY-NC 需核是否可收）。

## 平台高频但已收录（现有 500 款内，不重复入候选）

以下在本轮搜索/汇总中高频出现，但已在 catalog 中（mentions 为本轮频次线索分档）：

- 桌面美化：TranslucentTB（6）、Rainmeter（5）、Lively Wallpaper（5）、Seelen UI（4）、Lumedesktop（5，抖音/B站美化教程高频）、DeskGlaze（3）、Lucent（3）、Windhawk（4）、ExplorerPatcher（4）、QuickLook（4）、TrafficMonitor（3）、Auto Dark Mode（3）、AltSnap（3）、EverythingToolbar（2）、RoundedTB（2）、TaskbarX（2）、FolderPainter（2）、Atoll 灵动岛（3）、Windows Dynamic Island（2）。
- 效率/系统：PowerToys（6）、ShareX（5）、Ditto（5）、Flow Launcher（4）、Espanso（3）、ScreenToGif（4）、7-Zip（6）、PeaZip（3）、Rufus（4）、Ventoy（4）、Dism++（5）、BleachBit（3）、Bulk Crap Uninstaller（3）、WinDirStat（3）、LibreHardwareMonitor（4）、FanControl（3）、UniGetUI（2）。
- AI/影音/办公：Ollama（5）、Cherry Studio（4）、Upscayl（3）、WhisperDesktop（3）、OBS Studio（6）、Audacity（5）、HandBrake（4）、Shotcut（4）、yt-dlp（4）、BBDown（3）、Joplin（4）、思源笔记（3）、Anki（3）、KeePassXC（4）、Bitwarden（4）、Notepad++（5）、ONLYOFFICE（3）、Stirling PDF（4，抖音 GitHub 神器合集）、LocalSend（5，同上）、RustDesk（5，同上）、Motrix（4，同上）、qBittorrent（4）、Pot（3）。
- 游戏：Playnite（4）、PCSX2（5）、PPSSPP（4）、Cemu（3）、melonDS（3）、DuckStation（4）、Magpie（3）、HMCL（3）、Prism Launcher（3）、Heroic Games Launcher（3）、Godot Engine（4）、Luanti（3）、SuperTuxKart（3）、Unciv（3）、Veloren（2）、shadPS4（2）、OpenRA（3）、Mod Organizer 2（2）、r2modman（2）。
- 网络/开发：Brave（4）、Zen Browser（3）、Telegram Desktop（3）、Windows Terminal（5）、AutoHotkey（4）、Git for Windows（4）、Neovim（3）、Zed（3）、VSCodium（3）、DBeaver（3）、Bruno（2）、Syncthing（3）、aria2（3）、gopeed（2）。

共约 70 款已收录高频款，说明现有 500 款已覆盖平台推荐的主流面；v0.5.0 的增量主要靠桌面美化新项目、AI 本地工具与开源游戏/模拟器长尾。

## 淘汰名单与原因（构成）

候选内 `open_source_guess=false` 共 34 款（高频闭源/收费，保留作证据）；另有以下在搜索中出现但未放入候选、或放入后应优先淘汰的，按原因分：

- **闭源免费（约 30 款）**：Everything、PotPlayer、Snipaste、Geek Uninstaller、CPU-Z、GPU-Z、HWiNFO、HWMonitor、Bandizip、Winstep Nexus、RocketDock、ObjectDock、火绒、搜狗/手心/百度/讯飞输入法、ToDesk、向日葵、AnyDesk、TeamViewer、图吧工具箱、微PE工具箱、优启通、DiskGenius、MSI Afterburner、BlueScreenView、Autoruns/Process Explorer（Sysinternals）、Windows Update Blocker、oCam、EV录屏、Honeyview、IrfanView、Paint.NET、foobar2000、MusicBee、AIMP、Discord、腾讯会议、钉钉、飞书、企业微信、Obsidian、Notion、WPS Office、剪映/必剪、DaVinci Resolve 免费版。
- **收费/订阅（约 25 款）**：StartAllBack、Fences、Wallpaper Engine、IconPackager、Typora、Microsoft Office、Adobe 全家桶、Listary Pro、Quicker 专业版、PixPin 高级版、uTools 会员、Total Commander、XYplorer、Directory Opus、Sublime Text、Cursor、Windsurf、Postman（团队版）、Navicat、TablePlus、AIDA64、3DMark、Bandicam、Snagit、FastStone Capture、DisplayFusion、MyDockFinder、Nexus Ultimate、Internet Download Manager（IDM）、EmEditor、Advanced Renamer、Revo Uninstaller Pro、GlassWire、Proxifier、Clip Studio Paint、SAI2。
- **破解/盗版线索（一律不收，约 10 类）**：Adobe 全家桶破解版、Typora 序列号/破解激活、AIDA64 注册机/绿色特别版、IDM 破解版、StartAllBack/Fences/Wallpaper Engine 破解包、盗版 Steam 下载站、游戏 ROM/盗版启动器、Switch 模拟器 Yuzu/Ryujinx 及其 fork（Eden/Ryubing，法律风险与密钥/固件问题）、各类「绿色特别版/增强版」网盘包。
- **翻墙/代理（约 8 款，需淘汰评估）**：Clash Verge Rev、v2rayN、NekoRay、Sing-box、Hiddify、Proxifier、WireGuard（协议本身中立，但商店定位下需谨慎）、各类机场/加速器（UU/雷神/小黑盒/Golink 等游戏加速器为闭源收费，亦不收）。
- **外挂/游戏自动化（约 8 款）**：MAA（明日方舟助手）、BetterGI（原神自动化）、March7thAssistant（星铁自动化）、Steam Achievement Manager（成就修改）、Jackal Client（自述含作弊端视觉）、各类键鼠宏/连点器用于游戏作弊的用法、MediaCrawler/social-auto-upload 等平台自动化（合规风险，核实时单独评估）、DeepLX（接口滥用风险）。

注：上轮审计已淘汰的 StartAllBack/Fences/Wallpaper Engine/HWiNFO/Everything/IconPackager 本轮仍高频出现，维持淘汰；HaloDesk/WinOrbit/Snow Shot 仍为候选（repo 待核实）。

## 给核实阶段的建议顺序

1. 先核桌面美化新项目：DeskBox、Wisland、eIsland、BrimDeck、星叙（许可证）、奶娃工作台、DeskMakeover、HaloDesk/WinOrbit/Snow Shot（先找 repo）、Folia/GlassDesk/clackclack（先找 repo 与许可证）、EarTrumpet/MicaForEveryone（资产形态）。
2. 再核头部开源：ComfyUI、LibreOffice、VLC、Firefox、AUTOMATIC1111、SumatraPDF、Blender、GIMP、Dolphin、Mindustry、OpenTTD、RetroArch、CrystalDiskInfo、Krita、Inkscape、Kdenlive、LosslessCut、Watt Toolkit、RPCS3、Azahar、mGBA、ScummVM、Ruffle。
3. AI 长尾（118 款）里有不少是模型/框架/插件而非独立 Windows 软件（如 LangChain、OpenCV、ControlNet 插件），核实时按「有无 Windows x64 可安装资产」快速淘汰。
4. 闭源 34 款与翻墙/外挂/破解类直接淘汰，不必逐款查 Release。
