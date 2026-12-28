# 开源宝库 · OpenVault

Windows 开源软件商店：200 款热门 GitHub 开源软件，中文分类、镜像加速、一键安装到自选目录。

不用再翻 GitHub 英文页找下载按钮。打开开源宝库，像逛应用商店一样浏览精选开源软件，点「一键安装」，选好目录，剩下的下载、校验、安装全自动。

![首页](screenshots/home.png)

![详情](screenshots/detail.png)

## 功能

- **200 款精选目录**：AI工具 14、视频剪辑 14、图片设计 19、效率工具 27、办公学习 23、影音播放 13、开发工具 44、系统工具 28、网络通讯 18。逐款核实 GitHub Release、Windows 安装包、大小与 SHA256，真实图标 200/200。
- **一键安装到自选目录**：自动匹配 Windows x64 安装包；便携版解压到所选目录，exe/msi 按逐款安装配方静默安装；不支持静默的软件如实标注「需向导」。
- **镜像加速**：内置官方源 + 多条 GitHub 镜像线路，自动测速选线、失败自动切换、断点续传，设置页可手动选线。不开 VPN 也能下载。
- **SHA256 校验**：下载后核对校验值（优先 GitHub 官方 digest），不一致拒绝执行，防止镜像包被篡改。
- **已安装与更新管理**：记录安装目录与版本，支持打开目录、卸载、检查更新。
- **液态玻璃 UI**：参考 Apple Liquid Glass 设计规范，玻璃只用于侧栏、工具栏、搜索、详情抽屉等功能层，内容卡片实色；暖橙背景 + 深暖棕玻璃，纯中文界面。
- 无登录、无广告、不捆绑。

## 下载安装

到 [Releases](https://github.com/SadLIU666/OpenVault/releases) 下载最新版：

- `开源宝库_0.3.0_x64-setup.exe`：安装版，可选安装目录，当前用户安装。
- `开源宝库_0.3.0_portable.zip`：免安装版，解压即用（exe 与 WebView2Loader.dll 不要分开）。

> 安装包未做代码签名，Windows SmartScreen 首次运行会提示「Windows 已保护你的电脑」，点「更多信息 → 仍要运行」即可。介意的话可以从源码自行构建。

系统要求：Windows 10/11 x64，需要 WebView2 运行时（Win11 自带，安装版内置引导）。

## 目录说明

完整 200 款清单、版本、安装配方与核实说明见 [CATALOG.md](CATALOG.md)。目录为固定版本快照（2026-12-28），应用内「检查更新」会查询各软件最新 Release 并提示。

## 从源码构建

技术栈：Tauri 2 + Rust 后端 + 原生 HTML/CSS/JS 前端。

```bash
npm install
npm run tauri build
```

在 Windows 上构建可直接生成 NSIS 安装包；在 Linux 上交叉编译 Windows 版需要 `x86_64-pc-windows-gnu` target、mingw 链接器与 NSIS。

目录核实脚本在 `tools/` 下（Python），用于核实候选软件的 Release 资产、SHA256 与图标。

## 已知限制

- 安装包未签名，有 SmartScreen 提示（见上）。
- 镜像线路为公开 GitHub 加速前缀，长期可用性不保证；已做多线测速、失败切换与官方源兜底。国内网络下的实际速度因运营商而异，欢迎反馈。
- 200 款的静默安装配方按安装器类型（NSIS/Inno/Squirrel/MSI/WiX Burn）填写并逐款核实资产，但未逐款在真机实装验证；Squirrel/WiX Burn 类软件目录固定，8 款需走向导，均已在应用内标注。
- 玻璃折射为近似效果，非 Apple 原生真折射。
- 目录是快照，软件更新后需等目录更新或用应用内检查更新提示。

## 许可证

本项目以 [MIT](LICENSE) 许可证开源。目录中各软件的版权归其原作者所有，许可证见应用内详情与 CATALOG.md；本项目只提供下载与安装入口，不重新分发各软件的安装包。
