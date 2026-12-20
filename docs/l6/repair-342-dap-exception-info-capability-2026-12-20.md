# 待修专项第 342 轮（新窗口 342–381 首轮）：DAP 能力位 `supportsExceptionInfoRequest` 与已实现请求一致（`dap` 92→93）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 342 轮 = 项目 **200/240**（窗口 1/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——334 已实现 `exceptionInfo`（异常停住时 success；错误路径 335 已测），但 `capabilities()` 里 `supportsExceptionInfoRequest` 仍为 **false**：按 DAP 规范，客户端（VS Code 等）先看能力位，为 false 时**不会发** `exceptionInfo` → 该请求对合规客户端形同虚设。属「能力位与已实现请求不一致」的真实缺陷。
> 范围：`crates/lanc/src/dap.rs`（`capabilities()` 1 项 + 注释）、`crates/lanc/tests/dap.rs`（+1 端到端）；提交 `4cc8e73`（基于 `51d4e13`）。

## 1. 修复（`dap.rs::capabilities()`）

- `("supportsExceptionInfoRequest", Json::Bool(false))` → **`true`**（334 已实现 `exceptionInfo`）；其余能力位逐一核对保持：`supportsConfigurationDoneRequest`/`supportsTerminateRequest`/`supportTerminateDebuggee` true；未实现请求（条件/命中条件断点、stepBack、setVariable、restart、goto、completions、modules、exceptionOptions、valueFormatting、delayedStackTrace、loadedSources、logPoints、dataBreakpoints、read/writeMemory、disassemble、steppingGranularity 等）保持 false；`supportsEvaluateForHovers` false（evaluate 仅 watch/repl）。

## 2. 回归（`tests/dap.rs` +1；`dap` 92→**93**）

`dap_initialize_advertises_exception_info_capability`：`initialize` 响应含 `supportsExceptionInfoRequest=true`、`supportsTerminateRequest=true`、`supportTerminateDebuggee=true`、`supportsConfigurationDoneRequest=true`；`supportsConditionalBreakpoints`/`supportsHitConditionalBreakpoints`/`supportsStepBack`/`supportsExceptionOptions` 保持 false；`initialized` 事件后 `disconnect` 正常退出。

## 3. 验证（快照 `C:\tmp\man-origin-342` = `51d4e13` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`initialize 能力位应含 "supportsExceptionInfoRequest":true`（旧响应为 false；0.75s）→ 新代码 **PASS（1.18s）**。
- 全量 `cargo test -p lanc --test dap` → **92→93（16.50s）**；`bin` 63/63；fmt/clippy 0；无 `lanc` 残留与 `man-dap-*` 目录。
- 落盘 `4cc8e73`（`dap.rs` +3/−1、`tests/dap.rs` +41；2 文件 +44/−1；仅 own 2 文件；base=`51d4e13`）。

## 4. CI / 发布 / 主线（08:18 认证查询；5h 间隔后）

- **无新主线提交**（HEAD=`51d4e13` 起）；但 **mainline 于 08:17:13 重新取得 `ai-write.lock`**（owner「mainline R1 08:17:13」）→ 主线新轮开始；本轮待修回填等待锁释放，不触碰主线 WIP/共享文件。
- **dev-latest 一致**（updated `19:08:14Z`）：5/5 + 3/3 OK = **340 `991f3f4` release `50526067588` success**（linux sums 19:03:41；windows full 19:08:10；`SHA256SUMS` 19:08:14）。
- 340 CI `50526067557` success；341 `2857fdb`/`51d4e13` CI success（docs-only，未触发新 release）；342 `4cc8e73` CI/release 触发 → 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「08:18 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1521**（341 最终全量稳定树门）；342 再 +1 `dap` → **下一门预期 1522**（=1521+1；主线新轮另计）；`dap` **93**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- 边界：`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等长期边界；`lanc test` 剩余/`Wrapping`/`Box` 等主线/1.x；§18.8 外部开放项不变。
- 下一步（343）：核 342 CI/release 与 dev-latest；观察主线 R1（新轮）动向、不覆盖不越界；待修回填 343（=201/240、窗口 2/40、最近更新 80）；继续待修。
