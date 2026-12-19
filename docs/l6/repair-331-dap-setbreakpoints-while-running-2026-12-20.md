# 待修专项第 331 轮：运行中 `setBreakpoints` 立即应用并应答（旧代码排队/丢失 → 客户端 Disconnected）（`dap` 85→86）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 331 轮 = 项目 **189/200**（窗口 32/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——运行中请求排队：289 起 `resume` 期间只对 `pause` 立即处理；329 已把 `terminate`/`disconnect` 改为立即处理；**运行中 `setBreakpoints`（编辑器运行中加/改断点）仍排队到「停下后」**——目标运行中改断点无响应；目标自然跑完时请求被丢弃、DAP 退出 → 客户端 `Disconnected`、断点永不生效。
> 范围：`crates/lanc/src/dap.rs`（`PreemptRequest::SetBreakpoints`、`drain_pending_requests`、`Debugger::wait_more`、`Adapter::resume` 循环化，+147/−40）、`crates/lanc/tests/dap.rs`（+1 端到端）；提交 `f405298`（基于 `0c518c4`）。

## 1. 复现（旧代码，端到端）

`dap_set_breakpoints_while_running_applies_immediately`：`spin(1_500_000_000)`；launch + `process` + 200ms（在跑）→ `setBreakpoints` 在循环后一行 `let z = r & 255i64`。
- 旧代码：请求进 `deferred`，运行中无应答；目标 ~4s 跑完 → Exited → Adapter 直接 quit，deferred 的 setBreakpoints 永不处理 → `等 DAP 消息超时: Disconnected`（**4.59s FAILED**）；断点不生效。

## 2. 修复（`dap.rs`）

- `PreemptRequest` 增 `SetBreakpoints { seq, args }`；`drain_pending_requests`：运行中收到 `setBreakpoints` → 记 preempt（若已有 preempt 则入 deferred）；设置 preempt 后 `break`（剩余请求留通道下一轮）；terminate/disconnect 分支同样在 preempt 占用时入 deferred。
- `wait_loop` 见 `self.preempt` 立即返回 `StopOutcome::Preempted`（329 已有）。
- `Adapter::resume` 改为循环：`Preempted(SetBreakpoints{seq,args})` → 直接调用 `self.handle(out, "setBreakpoints", seq, &args)`（应用断点 + 应答 verified；`Adapter::breakpoints` 仅该 handler 写、无其它读者）→ 目标仍在运行，经 **`Debugger::wait_more`**（= 再入 `wait_loop`，不重发 `ContinueDebugEvent`、不碰 TF/停住状态）继续等调试事件；`terminate`/`disconnect`/`Stopped`/`Exited`/`Err` 分支语义不变。
- 范围说明：运行中 `threads`/`stackTrace`/`evaluate` 仍排队到停下（正常客户端只在停下时发；329/331 覆盖会话结束与断点更新两类运行中请求）。

## 3. 验证（快照 `C:\tmp\man-origin-331` = `0c518c4` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码 FAILED**：`等 DAP 消息超时: Disconnected`（4.59s）→ 修复后 **PASS（4.75s）**：运行中 setBreakpoints 5s 内 `success/verified` → 目标跑到 `let z = r & 255i64` 停住 `reason=breakpoint`（1 帧 main）→ `continue` → `exitCode = 1500000000 & 255 = 0`。
- 全量 `cargo test -p lanc --test dap` → **85→86（13.32s）**；`cli` 22/22（0.83s）；`bin` 63/63；fmt/clippy 0；无 `bpr` 残留与 `man-dap-*` 目录。
- 落盘 `f405298`（`dap.rs` +147/−40、`tests/dap.rs` +114；2 文件 +221/−40；仅 own 2 文件；base=`0c518c4`）。

## 4. CI / 发布（02:13 认证查询）

- dev-latest 仍 `18:09:41Z` 一致（5/5+3/3；= 326 `3c63efe` release success）；327 `c366899` release pending；329 `68b7dbc` release in_progress；330 `a8f70ed` release pending；`0c518c4`/`4629419`/`a8f70ed`/`0e33dcd`/`4dbc0d1`/`68b7dbc` CI 仍在 windows runner 排队；331 `f405298` CI 触发 → **下轮（332）核 327/329/330 release 最终 dev-latest**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:13 复核」；§1 结论/开放项不变（331 为 DAP 支线 bug 修复）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1 → **下一门预期 1514**（=1497+17；主线新轮另计）；`dap` **86**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：运行中 `pause`/`terminate`/`disconnect`/`setBreakpoints` 现均立即处理；运行中 `threads`/`stackTrace`/`evaluate` 仍排队到下次停下；`stepOut` 返回地址已有用户断点的 `!breakpoints.contains_key(&ret)` 守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
