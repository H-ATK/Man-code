# 待修专项第 343 轮：条件断点/命中次数/日志点不支持时不得静默当普通断点（`dap` 93→94）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 343 轮 = 项目 **201/240**（窗口 2/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——`capabilities()` 已声明 `supportsConditionalBreakpoints`/`supportsHitConditionalBreakpoints`/`supportsLogPoints` 均 false，但 `setBreakpoints` 之前**只取 `line`**：请求里带 `condition`/`hitCondition`/`logMessage` 时静默当普通行断点 → 用户以为条件/命中次数/日志点生效，实际每次都停（误导，且无任何提示）。
> 范围：`crates/lanc/src/dap.rs`（`setBreakpoints` 逐项校验与响应，+51/−4）、`crates/lanc/tests/dap.rs`（+1 端到端）、`crates/lanc/src/cli.rs`（`dap --help` 语义同步）、`crates/lanc/tests/cli.rs`（dap 帮助 needles +3）；提交 `dcf800f`（基于 `1b6694b`，含主线 R1 两个提交）。

## 1. 修复（`dap.rs::setBreakpoints`）

- 逐项检查 `condition` / `hitCondition` / `logMessage`（非空字符串）：
  - 不安装该断点（`self.breakpoints` 只存普通行；`set_breakpoints` 只下发普通行）；
  - 响应逐项：`verified=false` + `line` + `message`（`不支持条件断点（condition 被忽略；当前只支持普通行断点）` / `不支持命中次数断点（hitCondition 被忽略；…）` / `不支持日志点（logMessage 被忽略；…）`）；
- 普通行断点行为不变（解析行、排序去重、`verified`/`source`/无代码行 message 同旧）；
- 混合请求：普通项照装，条件/命中次数/日志点项仅报告不安装。
- `cli.rs` `dap --help` 语义行同步：`断点（setBreakpoints 仅普通行断点；带 condition/hitCondition/logMessage 的项**不支持**，返回 verified=false + 说明，不静默当普通断点）`。

## 2. 回归（`tests/dap.rs` +1；`dap` 93→**94**）

`dap_conditional_hit_and_log_breakpoints_are_rejected`：同一请求给三种不支持断点（循环体行 `condition:"i == 3"`、初始化行 `hitCondition:"2"`、`return 0` 行 `logMessage:"hit {i}"`）→ 响应 success 且三项均 `verified=false`、各含对应说明、**无 `verified=true`** → `configurationDone` 后直接 `exited exitCode=0`（不停在任何一行）。
`tests/cli.rs` dap needles +3：`仅普通行断点`、`condition/hitCondition/logMessage`、`verified=false`。

## 3. 验证（快照 `C:\tmp\man-origin-343` = `ba507ca` + 4 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`条件断点应 verified=false + 说明`（旧响应 `"verified":true`；1.11s）→ 新代码 **PASS（2.25s）**。
- **旧帮助 FAILED**：`lanc dap --help 应含 '仅普通行断点'` → 修复后通过（`cli` 23/23）。
- 全量 `cargo test -p lanc --test dap` → **93→94（18.23s）**；`cli` 23/23（1.58s）；`bin` 63/63；fmt/clippy 0；无 `cb` 残留与 `man-dap-*` 目录。
- 落盘 `dcf800f`（`dap.rs` +51/−4、`tests/dap.rs` +105、`cli.rs` +1/−1、`tests/cli.rs` +4；4 文件 +158/−5；仅 own 4 文件；base=`1b6694b`）。

## 4. 主线 / CI / 发布（08:34 认证查询）

- **主线新一批 R1/40 已开跑**：`f65c10a`（GAP-03 细化第一刀：owned enum match 静态 move 追踪 + 未绑定 owned 载荷析构；`enum_drop` +1）、`1b6694b`（收口：HANDOFF/manifest/交接/21 等）；R1 官方门 08:31:53 实测 **1523 passed / 0 failed / 6 ignored**（511.7s；= 基线 1521 + R1 enum_drop 1 + 342 dap 1）。mainline 08:17:13 持锁 → 约 08:33 释放；本轮在其后提交（base 含 R1），未触碰主线文件/WIP。
- **CI/发布**：342 `4cc8e73` CI `50558564258` success + release `50558564244` success；`ba507ca` CI `50558660509` success；**dev-latest 一致**（updated `00:31:45Z`：5/5+3/3 全 OK）= **342 release**（linux 00:26:36；windows 00:31:41）；343 `dcf800f` CI/release 触发 → 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「08:35 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1523**（主线 R1 官方门）；343 +1 `dap` → **下一门预期 1524**（=1523+1；主线新轮另计）；`dap` **94**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。
- 边界：`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等长期边界；`lanc test` 剩余/`Wrapping`/`Box` 等主线/1.x；§18.8 外部开放项不变。
- 下一步（344）：核 343 CI/release 与 dev-latest；待修回填 344（=202/240、窗口 3/40、最近更新 81）；继续待修；观察主线 R2 动向、不越界。
