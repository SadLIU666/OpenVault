# 目录自动刷新机器人 · 首跑报告（2026-12-30）

## 新建文件

| 文件 | 说明 |
|---|---|
| `tools/refresh_catalog.py` | 刷新脚本（仅标准库）。仓库导出 `open-source-store-repo/tools/` 下同步了一份，否则 CI 里无脚本可跑 |
| `.github/workflows/catalog-refresh.yml` | 每天 19:23 UTC（次日 03:23 北京时间）cron + workflow_dispatch（可填 dry_run / limit）。项目与仓库导出各一份，内容一致 |
| `tools/refresh_report.json` | 首跑机器可读报告（脚本每次运行覆写；CI 中作为 artifact 上传，不提交） |
| `tools/refresh_first_run_report.md` | 本报告 |

未改任何现有 app/catalog 代码，未推送 GitHub。首跑为 dry-run，
`src/catalog.json` 跑前跑后 sha256 一致（`d0fc019c…`，未写回）。
注意：跑时项目 catalog 的 `generated` 已被并行任务更新为 2026-12-30，
与仓库导出（2026-12-29，`038d0c17…`）暂时不一致，非本任务改动。

## 首跑方式与结果

本机无 `GITHUB_TOKEN`，走 REST 逐款（2 次/款，未认证限额 60 次/小时）：

```
python3 tools/refresh_catalog.py --limit 30 --dry-run --dead-check-all --workers 8
```

耗时 5 分 51 秒（绝大部分是 813 款死链巡检的网络等待）。结果：

- **检查 30 款** GitHub 源（catalog 前 30 款），API 成功 30/30，
  共 60 次调用，限额剩余 51（该 IP 限额池比预期宽裕）。
- **版本更新 5 款**，全部精确模式匹配（score 1.0），digest 齐全：
  - opencode v2.6.7 → v2.7.0
  - orca v1.4.326 → v1.4.327
  - cc-switch v4.0.64 → v4.0.65
  - powertoys v0.103.3551 → v0.103.3622
  - photocraft v0.24.6 → v0.25.0
- **stars 更新 30/30 款**（一天之内全变，属预期；这意味着每日任务
  几乎每天都会有 catalog 变化并提交一次，属设计内行为）。
- **跳过 0、待核实 0**（本批无无-digest、无匹配歧义、无已是最新之外的异常）。
- **死链巡检 813 款**（含 8 款 official，只巡检不改版本）：
  首轮报 8 个「死链」，全部是读超时（volta / heroic / copyq / dust /
  escrcpy / spotifast / vectorcraft / koboldcpp），无 404/410。
  低并发（workers=2）复检 8/8 全部 HTTP 206 存活——是本机高并发
  网络抖动误报，真实死链 **0**。据此已给脚本加上「失败项低并发复检
  一轮，仍失败才判死」的第二遍逻辑（补丁后只跑了 `--self-test`，
  未再全量复跑，以免重复耗限额与时间）。
- **校验门通过**，dry-run 未写回（`written: false`）。

## 设计要点

- **限额**：805 款逐款 REST 需 1610 次调用，超过 Actions
  `GITHUB_TOKEN` 的 1000 次/小时。有 token 时改走 GraphQL 批量
  （每批 40 仓，`stargazerCount + latestRelease + releaseAssets(first:30)`
  含 `digest`），全量约 21 次请求；资产超 30 且无精确匹配、或 digest
  为空时，才对单款用 REST 补查。报告记录 GraphQL cost 与限额剩余。
  无 token 时自动退回 REST（本地 `--limit` 首跑即此通道）。
- **资产匹配**：同扩展名硬性要求；排除 arm64/aarch64、32 位
  （x86/ia32/win32 等，`x86_64` 不误杀）、其它平台、源码/校验/符号包。
  名称去掉版本号后比对：精确模式直接采用；模糊匹配需分数 ≥0.62 且
  与次佳拉开 ≥0.08，否则判歧义跳过（无人值守宁漏更不错误更）。
  同版本滚动资产（tag 不变、digest 变）也会刷新 asset。
  latest 比 catalog 还旧（钉了预发布版等）则跳过不降级。
- **无 digest 不更新**：新资产无 API digest 时整款不更新、保留旧哈希，
  进报告 `pending_verify` 待人工核实，避免 version 与 asset 脱节。
- **死链**：Range `bytes=0-0`，403/405 退 HEAD，404/410 判死，
  失败低并发复检。死链只进报告并在 workflow 里打 `::warning::`，
  不删款、不阻断推送；但**新更新资产本身死链时回滚该款**版本/资产
  （stars 保留）。
- **校验门**（写回前，任一失败退出码 2 不写回）：款数不变、id 集合与
  顺序不变、必填字段齐（official 款免 repo）、`asset.url` 为 https、
  `sha256` 为 64 位小写十六进制、`size` 为正整数、stars 为非负整数。
  API 一款都没查成功时退出码 4 不写回；部分限额则已查部分照常处理、
  其余记跳过原因。
- **写回**：保持既有格式（indent=1、非 ASCII 直出、无尾换行），原子写；
  根目录 `catalog.json` 与 `src/catalog.json` 互为副本时自动同步另一份，
  并重算根目录 `catalog.sha256`（`<hash>  catalog.json` 格式）。
  无变化不触碰文件。`generated`/`starsDate` 按北京时间。
- **workflow**：自检 → 刷新（`--dead-check-all`）→ 上传报告 artifact →
  独立校验（813 款、id 唯一、https、`sha256sum -c`、两份 catalog 一致）→
  死链 warning → 仅当 `catalog.json`/`catalog.sha256`/`src/catalog.json`
  有变化时以 `github-actions[bot]` 身份 commit 并 push 回触发分支。
  任一步失败整条流水线失败、不推送。`contents: write` 权限，
  concurrency 防重叠。

## 离线验证（/tmp 临时副本，未碰真 catalog）

- `--self-test` 通过：资产匹配（排除 arm64/x86/linux/source、
  `x86_64` 不误杀、setup/portable 歧义跳过）、版本比较、校验门、digest 解析。
- 写回路径：故意让副本过期、sha 文件写错，脚本同步副本并重算 sha，
  `sha256sum -c` 通过。
- 校验门拦截：把一条 URL 改成 http，脚本退出码 2 且文件未被触碰。

## 未验证项

1. **GraphQL 通道未实测**：本机无 token，首跑走的是 REST。
   GraphQL 查询（含 `ReleaseAsset.digest` 字段、批量别名、部分错误处理、
   digest 字段被拒时自动降级）只做了代码审查与字段存在性核查，
   需在 Actions 首次手动 `workflow_dispatch`（建议先 dry_run=true、
   limit=30）时验证，并看报告里的 GraphQL cost 是否在限额内。
2. **workflow 未在 GitHub 上跑过**：YAML 已本地解析校验，推送与
   bot 提交逻辑未经真实 Actions 验证（本任务不推送）。
3. **全量 805 款刷新未跑**：只验证了前 30 款；其余款的匹配歧义率、
   无 digest 比例、资产超 30 款的 REST 补查量未知，首次全量跑后
   应看报告 `skip_reasons` / `pending_verify` 再调阈值。
4. **死链第二遍复检逻辑**为首跑后补丁，未全量复跑验证
   （逻辑与手动复检一致，`--self-test` 通过）。
5. stars 每日全变会导致每日一次 bot 提交；若嫌提交太频，可后续
   改为 stars 变化超阈值才更新（当前按任务要求全量更新）。
