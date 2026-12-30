# OpenVault v0.8.0 详情真截图扩围报告（子任务A）

- 头部300（catalog 813款按 stars 降序前300）：原有真截图 **74** 款，本轮新增 **147** 款，合计覆盖 **221/300（73.7%）**。
- 新增构成：README真截图 129 款、官网真截图 18 款。注：仓库 docs/screenshots 等目录内的官方界面截图文件归入「README真截图」类（来源为项目仓库本身）。
- 前300中仍无真截图：**79** 款（见下分类），未用 logo/banner/社交预览卡/OpenGraph/架构图凑数。
- 交付文件：`tools/screenshots_v8.json`，格式 `{appId: {screenshot, screenshotSource, verified:true}}`，仅含本轮新增款（不含原有74款，整合时直接合并进 catalog 对应 app 的 screenshot/screenshotSource 字段即可）。未改动 catalog.json/app.js 等任何现有文件。

## 核实方法

1. 抓取每款 raw README（及中文/子目录 README 变体）解析图片，按文件名/alt/章节关键词打分，硬排除徽章、logo、banner、OpenGraph/社交预览、架构/流程图、赞助商图、二维码、SVG。
2. 候选图逐张下载并拼成带标签的联系表人工目检（共四轮：README首选、README备选+官网首页、翻译版README+官网子页、仓库文件树 docs/screenshots 目录），只保留真实软件界面（含 GUI/WebUI/TUI/终端界面）；图标拼贴、吉祥物、宣传卡、视频封面、游戏纯画面、手机端商店图、生成图等一律剔除后换备选或放弃。
3. 尺寸门槛：宽≥380、高≥200、宽高比 0.35–3.6（个别小窗口工具除外，如 buzz 383px、ScreenToGif 516px 本身窗口就小）。
4. 全部147个URL在写入前做了最终 Range 请求复验，147/147 返回 200/206；已排除 private-user-images 等签名过期链接。GitHub API 几乎未用（配额保护），以 raw 抓取与 blobless 浅克隆列文件树为主。

## 采不到的79款与原因

### A. 纯 CLI / 运行时 / 服务器 / SDK，本身无图形界面（28款）
README 只有 logo+徽章，无界面图可采；给这类软件配图只能用终端输出渲染图冒充，故不采。
yt-dlp（#3）、Deno（#15）、Bun（#21）、uv（#26）、Caddy（#37）、Rclone（#51）、PowerShell（#60）、Ruff（#72）、NVM for Windows（#79）、Pandoc（#84）、aria2（#95）、Restic（#112）、pnpm（#113）、nginx（#121）、Lux（#136）、annie（#137）、composio（#138）、fnm（#159）、Pulumi（#168）、FunASR（#197）、Auto-claude-code-research-in-sleep（#198）、blood（#222）、rust-anything（#224）、ImageMagick（#225）、BBDown（#272）、Volta（#284）、Dust（#287）、FFmpeg（#297）

### B. 有 GUI/TUI/Web 界面，但本轮未采到合格桌面真截图（51款）
原因包括：README/官网只有 logo、banner、宣传卡或功能示意图；只有手机端/商店宣传图；只有游戏画面无界面；截图藏在需 JS 渲染的官网/文档深层页面，本轮抓取未命中。这些款后续可从官方文档手册页、应用商店桌面端截图或实机截图补采。
PowerToys（#8）、pi（#11）、Syncthing（#27）、lazygit（#32）、hindsight（#40）、open-code-review（#50）、CLIProxyAPI（#52）、Goose AI Agent（#54）、Project AIRI（#70）、Hyper（#90）、Yazi（#93）、Handy（#94）、Open-Generative-AI（#103）、Folo（#108）、balenaEtcher（#118）、ExplorerPatcher（#122）、shadPS4（#124）、Atuin（#130）、Deskflow 键鼠共享（#131）、Barrier（#140）、Void（#151）、Calibre（#163）、rembg（#166）、OpenList（#167）、Spicetify（#169）、magnitude（#170）、Brave（#181）、Oh My Posh 终端美化（#185）、Deskreen（#194）、Sandboxie Plus（#205）、SimpleX Chat（#209）、dsh-desktop（#218）、tailremote（#220）、Optimizer（#221）、OpenRA（#227）、openidea（#229）、OrcaSlicer（#231）、Cryptomator（#236）、OpenRCT2（#237）、MPC-HC（#239）、horizon（#243）、electerm（#247）、PPSSPP（#254）、anarlog（#260）、Espanso（#262）、Playnite（#264）、Bitwarden（#265）、NOCA（#270）、AutoHotkey（#273）、COLMAP（#276）、MacType（#299）

## 已知瑕疵（整合时可留意）

- rufus 截图为俄文界面（仓库 appstore listing 图，英文版在官网未抓到）；windows-terminal 为仓库内终端截图、画面较空；xerj 为超长仪表盘截图（2880×5574）；veracrypt 为中文密码输入对话框截图；moonlight 为平板端界面图；luanti/cataclysm-dda 为游戏内界面（含 HUD/物品栏）；minikube/cmder/jcode 等为真实终端界面截图。以上均为真界面，但观感弱于主界面大图，后续有更好来源可替换。
- 部分截图为 macOS/Linux 界面（项目官方图如此），与 Windows 版界面基本一致。
- URL 多为 raw.githubusercontent.com/HEAD 形式，仓库改名/删图会失效；官网图为官网直链。
