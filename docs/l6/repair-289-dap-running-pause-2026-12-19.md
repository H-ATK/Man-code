# 待修专项第 289 轮：DAP 运行中 `pause`（读请求线程 + 事件轮询 + 停到目标主线程）（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 289 轮 = 项目 **147/160**（续期窗口 17/30）。
> 来源：待修清单 DAP 剩余项“**运行中的 `pause`**”（288 后 `dap` 52 测试；仍没做：CFI/多帧、`pause`、跨平台/裸机……）。
> 范围：`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本证据、待修清单；不改编译器/其他 crate（R24 WIP `l-hir/check.rs` 等未触碰）。

## 0. 起点（为什么之前不可用）

- 288 前 `pause` 只做了“半套”：handler 调 `Debugger::pause()` → `DebugBreakProcess`，`on_breakpoint` 也能报 `reason=pause`；但 `serve_windows` 同步读请求、`continue/next/…` 在 `resume` 里 `WaitForDebugEvent(INFINITE)` 阻塞，**运行中永远读不到 pause 请求**（请求只在程序停下/退出后才被读到）。文档把“运行中的 pause”列为没做。

## 1. 交付（`crates/lanc/src/dap.rs`）

**A. 读请求线程 + 通道（让 resume 期间也能收到请求）**
- `serve_windows`：独立线程 `read_message(stdin)` → `mpsc::channel<String>`；主循环从 `Adapter.deferred`（排队）或通道 `recv()` 取请求；`Adapter` 增 `pending: Option<Receiver<String>>`、`deferred: VecDeque<String>`。
- `Adapter::resume`：`take` 通道/排队交给 `Debugger::resume(mode, pending, deferred, pause_reqs)`；返回后恢复；**先应答 `pause` 请求，再发 `stopped`/`exited` 事件**（请求应答先于事件）；`deferred` 里的其它请求由主循环在停下后处理。
- `"pause"` handler（此时已停住/未运行）：只应答成功，不再 `DebugBreakProcess` 注入多余断点。

**B. 运行中轮询与暂停触发**
- `wait_raw(timeout)`：`WaitForDebugEvent(&mut ev, timeout)`；超时且 `GetLastError()==121`（ERROR_SEM_TIMEOUT）→ `Ok(None)`；`Debugger::new` 的加载器握手仍用 `INFINITE`。
- `wait_loop`：每轮先 `drain_pending_requests`（`try_recv`）：`pause` → 记 seq、调一次 `DebugBreakProcess`；**其它请求原样进 `deferred`**（`next`/`step`/`evaluate`/`terminate`/`disconnect` 运行中排队，停下后处理）；再 `wait_raw(20)`；超时继续轮询。
- `PROCESS_ALL_ACCESS` 加入 `OpenProcess` 权限：**`DebugBreakProcess` 要求该权限**；此前句柄只有 VM/QUERY/TERMINATE → 调用静默失败（手工驱动观察到：pause 应答直到程序自然退出才出现、随后 exited）。

**C. 停到目标主线程（关键修正）**
- 实测：`DebugBreakProcess` 的断点事件落在它**注入的辅助线程**上（`stopped.tid` 是辅助线程，行号是最后一个行表项/return 行，Locals/寄存器也取错线程）。
- `on_breakpoint` 的 pause 分支：对 `self.threads` 中除辅助线程外的目标线程 `SuspendThread`（新增 `THREAD_SUSPEND_RESUME`、`SuspendThread`/`ResumeThread` extern、`suspend_thread`/`resume_thread`）；把辅助线程从 `threads` 移除；`stop_tid = main_tid`；`stop_addr=None`；`stop_info("pause")` → 行号/寄存器/Locals 取目标主线程。
- `Debugger::paused_threads: Vec<u32>`：`resume` 在每次 `continue_event` 前 `release_paused()` 放行冻结线程；`kill` 清空。
- 实测：停点 `threadId`=主线程、`line=8`（循环体 `i = i + 1i64`），`evaluate i` 读到正在累加的值。

**D. 测试** `crates/lanc/tests/dap.rs::dap_pause_while_running_stops_with_pause_reason`（52→**53**）
- 程序：`let mut i: i64 = 0; while i >= 0i64 { i = i + 1i64 }`（永不退出；`i` 参与条件/递增不会被折叠；不用常量上界 `1e9`——实测 `-g` 下会被折叠/跑完导致误判）；无断点、`stopOnEntry=false`。
- 流程：initialize/launch/configurationDone → 等 `process` 事件 + 200ms（进入循环）→ `pause`：**pause 应答成功** → `stopped` `reason=pause` 且行号=循环行（7 或 8）→ `threads` 可用 → `evaluate i` 成功 → 停住后再 `pause` 仅应答成功 → `terminate` 应答成功结束。
- 验证：单独 3.29s；全量 `cargo test -p lanc --test dap` → **53 passed; 0 failed; 19.40s**。

## 2. 验证（快照 `C:\tmp\man-origin-288` = `git archive HEAD`@`55493fe` + 本轮 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R24 WIP）

- `cargo test -p lanc --test dap` → **53 passed; 0 failed; 0 ignored; 19.40s**（52→53，新增 1；旧 52 无回归）。
- `cargo clippy -p lanc --tests -- -D warnings` → exit 0；`cargo fmt --all --check` → exit 0（本轮一度因插入 `release_paused()` 缩进不合 rustfmt → 在快照 `cargo fmt` 后回拷，再 `--check` 0）。
- 手工 DAP 驱动（`C:\tmp\dbg289`）用于定位：① pause 应答+exited（程序自然结束/`DebugBreakProcess` 失败）；② 加 `PROCESS_ALL_ACCESS` 后停在辅助线程 `line=10`；③ 冻结目标线程+切主线程后 `line=8`、tid=主线程。
- 未跑全量门（协作规则；R24 WIP 在 `l-hir/check.rs` 等，未纳入）；R23 收口 `f15f7eb` 门 **1431**（=1430+288 dap 1）；本轮 +1 → **1432 预期**（待 R24 门确认）。
- 过程清理：手工驱动一度挂起（后台 job `pwsh-8381e7317c9b47be` 已 `job_kill`）；其 lanc/loop 子进程已随 job 终止；保留未动的是主线 R23 门的 `qemu-system-x86_64`。

## 3. 边界（诚实）

- `pause` 在 `next`/`step`/临时断点进行中到达：按 pause 分支停主线程并清/替代步进状态，未单独写测试（已知边界）。
- 运行中其它请求（`next`/`step`/`evaluate`/`terminate`/`disconnect` 等）排队到停下后处理；程序永不停止时 `terminate`/`disconnect` 需等其停止（`pause` 已可用）。
- 多线程目标：对已知线程逐个 `SuspendThread`/恢复；仅单线程目标实测（辅助线程不进 `threads`）。
- 外部 `DebugBreak`/异常断点也走 pause 分支（`initial_seen` 之后）。
- 仍没做（DAP）：CFI/多帧回溯、跨平台/裸机 DAP、`jmp` 链/优化尾调、已知调试信息限制（行表回跳，第 273 轮）、更复杂表达式（明确不做）、程序 `output` 不转发、词法块启发式边界。

## 4. 待修/文档更新

- `dap.rs` 头注释：完成项加“第 289 轮：运行中 `pause`（读请求线程 + 20ms 轮询；冻结目标线程、停点切主线程；应答先于事件；resume 放行）”；“明确没做”移除 `pause`，改为“运行中其它请求排队；永不停止时 terminate/disconnect 只能等停止”。
- 待修：轮次 289 = 147/160（窗口 17/30）；DAP 段 `52→53`、补第 289 轮条目、“仍没做”移除 `pause`；待修专项 ㉘；最近更新 26；R23 收口 1431、R24 WIP 未触碰。
- 证据：本文件。
