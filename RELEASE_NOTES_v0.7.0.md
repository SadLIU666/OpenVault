# 开源宝库 OpenVault v0.7.0

目录 802 → **813 款**，十项整包优化。下载 `OpenVault_0.7.0_x64-setup.exe` 安装，或 `OpenVault_0.7.0_portable.zip` 解压即用（exe 与 WebView2Loader.dll 不要分开）。安装包未签名，SmartScreen 首次运行点「更多信息 → 仍要运行」。

## 十项优化

1. **目录热更新**：启动时拉远程目录（GitHub raw + 镜像双源，SHA-256 校验，失败回退内置目录），新软件/新版本不用升商店；设置页显示目录版本、款数、更新时间，可手动刷新。
2. **死链巡检**：全目录巡检完成，修复 1 条真死链（FFmpeg-Builds 仓库迁移，改 yt-dlp/FFmpeg-Builds），813/813 资产可达；商店内已安装页可一键巡检，失效标灰。
3. **自动构建发布**：GitHub Actions 流水线，打 `v*` tag 自动构建 Windows setup + portable + 完整源码包并发 Release。
4. **官网直连扩至 8 款**：新增 Blender 5.3.1、GIMP 3.2.8、LibreOffice 26.8.4、Krita 6.0.5、Inkscape 1.4.4、Dolphin 2612（加原有 Firefox/VLC）。安装前探测官网最新版 + 官方 SHA256 校验；Dolphin 官网无校验和，为首次下载自算钉版；GIMP 静默参数按 Inno 配方（/S 说法不适用，已标注）；Blender/Sniffnet 的 MSI 不支持自选目录，已标注。
5. **中文标注补全**：813 款逐款核实，中文界面 **591/813 = 72.7%**（原生 120 / 官方 468 / 社区汉化 3），无中文 201，未确认 21，如实标注不猜测。
6. **详情真截图**：头部 100 款中 74 款带 README/官网真实界面截图并标注来源；无真截图的保留 GitHub 社交预览卡并明确标注非界面截图。
7. **已装批量更新**：一键检查全部更新、一键排队更新全部，失败跳过汇总、可取消。
8. **收藏与已装导出/导入**：导出 JSON 清单，换电脑导入恢复收藏并排队安装。
9. **托盘常驻 + 更新提醒**：关窗口最小化到托盘，已装有新版系统通知，均可设置关闭。
10. **镜像线路远程更新**：线路表随目录热更新下发，异常自动回退内置表。

## 抖音「天一电脑笔记 18 款电脑软件」补收

18 款对比：已有 12 款（Arke、RustyFiles、Argus、岛仔、Seelen UI、Tools3000、RustDesk、Zed、WezTerm、Codex、cc-switch、Rust Archive 对应 Rustyrar 原已收录）；**新增 5 款**：RID Uninstaller v0.3.9（MIT，卸载残留隔离还原）、FluxDown v0.6.14（AGPL-3.0，多协议下载替代 IDM）、清风输入法 WindInput v0.136.0（GPL-3.0，纯本地 Rust 输入法）、PecoFence v0.5.7（Apache-2.0，毛玻璃桌面分区）、Sniffnet v1.6.0（Apache-2.0，网络流量监控，需另装 Npcap）；淘汰 1 款：LightC 为 Source Available 许可（禁止商用与再分发），非真开源，不收。

## 校验

目录校验 813/813（资产 URL 可达）、真实图标 813/813、core 单测 28 passed、Windows cargo check 通过。

## 未真机验证（如实标注）

官网 8 款（含 Firefox/VLC）静默安装/卸载、目录热更新全链路、托盘/通知、批量更新队列、国内镜像与官网直连速度均未真机验证，欢迎反馈。静默配方未逐款真机验证。
