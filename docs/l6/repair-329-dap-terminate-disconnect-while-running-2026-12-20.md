# 待修专项第 329 轮：运行中 `terminate` / `disconnect(terminateDebuggee=false)` 无响应（Stop 按钮卡死）——DAP 行为 bug 修复（`dap` 83→85）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 329 轮 = 项目 **187/200**（窗口 30/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——**运行中会话结束请求**：289 起 `resume` 期间只对 `pause` 立即处理，其它请求（含 `terminate`/`disconnect`）排队到「停下后」；目标运行中（死循环/长跑）时永远不会停 → `terminate`/`disconnect` **无应答、DAP 卡死**（客户端 Stop 按钮无反应；目标自然会退出时请求被丢弃且无响应）。
> 范围：`crates/lanc/src/dap.rs`（preempt 通道：`Debugger.preempt`、`drain_pending_requests`、`wait_loop`、`StopOutcome::Preempted`、`Adapter::resume`，+62 行）、`crates/lanc/tests/dap.rs`（+2 端到端）；提交 `68b7dbc`（基于 `16c5bfd`）。

## 1. 复现（旧代码，端到端）

**① `dap_terminate_while_running_responds_and_kills_target`**：死循环程序；launch + `process` 事件 + 200ms（确保在跑）→ `terminate`。
- 旧代码：请求进 `deferred`，`wait_loop` 永不返回 → `dap.response(seq)` **20s 超时**：`等 DAP 消息超时`（21.95s）FAILED；目标仍在跑（测试后手动清理 `tr.exe`）。

**② `dap_disconnect_keep_debuggee_while_running_runs_free`**：`spin(1_500_000_000)`；launch + 200ms → `disconnect {"terminateDebuggee":false}`。
- 旧代码：同样排队；目标自然跑完后 `wait_loop` 返回 Exited → Adapter 直接 `quit`，**deferred 中 disconnect 永不处理** → `等 DAP 消息超时: Disconnected`（4.71s）FAILED。

## 2. 修复（`dap.rs`）

- `Debugger` 新增 `preempt: Option<PreemptRequest>`；`PreemptRequest { Terminate(seq), Disconnect { seq, keep } }`；`StopOutcome::Preempted(PreemptRequest)`。
- `drain_pending_requests`（`resume` 期间轮询通道）：`terminate` → 立即 `self.kill()` 并记 `Preempted(Terminate)`；`disconnect` → 解析 `terminateDebuggee`（默认 true）：true → 立即 `kill()`；false → 不杀目标；均记 `Preempted(Disconnect{keep})`。仅首个 preempt 生效。
- `wait_loop`：`drain` 之后若 `self.preempt` 有值 → 立即 `return Ok(StopOutcome::Preempted(p))`（不等调试事件）。
- `Adapter::resume`：`Preempted` 分支 → `Terminate(seq)` 应答 `terminate` success；`Disconnect{seq,keep}` 应答 `disconnect` success（`keep` 时 `self.keep_debuggee = true` → Drop 走 `Debugger::detach` 放目标自由运行）；随后 `self.quit = true`。
- 语义：`terminate`/`disconnect(true)` 立即结束目标；`disconnect(false)` 保持目标运行并脱离调试（Drop detach：释放 pause 冻结、放行挂起事件、`DebugActiveProcessStop`）。

## 3. 验证（快照 `C:\tmp\man-origin-329` = `16c5bfd` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码两条均 FAILED**：terminate `等 DAP 消息超时`（21.95s）；disconnect(false) `等 DAP 消息超时: Disconnected`（4.71s）。
- **修复后**：terminate **PASS（2.10s）**（5s 内应答、DAP 退出、`tr.exe` ≤5s 消失、目录可删）；disconnect(false) **PASS（4.09s）**（5s 内应答、DAP 退出、目标仍存活并**自行跑完退出** ≤20s、目录可删）。
- 全量 `cargo test -p lanc --test dap` → **83→85（15.99s）**；`cli` 22/22（0.80s）；`bin` 63/63；fmt/clippy 0；无 `tr`/`dk329` 残留与 `man-dap-*` 目录。
- 落盘 `68b7dbc`（`dap.rs` +62、`tests/dap.rs` +253；2 文件 +315；仅 own 2 文件；base=`16c5bfd`）。

## 4. CI / 发布（02:05 认证查询）

- dev-latest 仍 `17:56:39Z` 一致（5/5+3/3；= 324 `b2571cd` release success）；326/327/328 release 仍在 windows runner 处理/排队（`c366899`/`f0c8904` pending；`3c63efe` 未见完成）；`16c5bfd`/`1eca594`/`f0c8904`/`d9dfb74`/`824de8b` CI in_progress；329 `68b7dbc` CI 触发 → **下轮（330）核 326–329 release 最终 dev-latest**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:05 复核」；§1 结论/开放项不变（329 为 DAP 支线 bug 修复）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2 → **下一门预期 1512**（=1497+15；主线新轮另计）；`dap` **85**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：运行中 `pause`（289）与 terminate/disconnect（329）现均立即处理；运行中 `setBreakpoints`/`threads`/`stackTrace`/`evaluate` 仍排队到下次停下（正常客户端只在停下时发）；`stepOut` 的 `!breakpoints.contains_key(&ret)` 守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
