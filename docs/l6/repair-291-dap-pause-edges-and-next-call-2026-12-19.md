# 待修专项第 291 轮：DAP `next` 落在 `call` 上的 TF 缺陷 + `pause` 边界测试（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 291 轮 = 项目 **149/160**（续期窗口 19/30）。
> 来源：待修清单 DAP 剩余“**`pause` 于单步/临时断点期间的边界未单测**”（289 遗留）+ 289 后 DAP 边界。
> 范围：`crates/lanc/src/dap.rs`（1 处 TF 修复 + 头注释）、`crates/lanc/tests/dap.rs`（+4 测试）、本证据、待修清单；不改编译器/其它 crate（R26 WIP 未触碰）。

## 1. 发现并修复的缺陷：`next` 断点正好落在 `call` 上时未关 TF

- **现象**（手工 DAP 驱动 + 新测试）：断点停在 `let r = seven()` / `let r = slow()`（该行首指令即 `call`）后发 `next`，期望跳过被调函数停在下一源码行；实际 `stopped` 为 `reason:"step"`、**`line`=被调函数的 `fn` 行**（如 `fn slow() i64 {` 第 5 行）——`next` 退化成 `stepIn`。
- **根因**：`Debugger::resume` 的“断点停点”分支（`stop_addr=Some`）在 match 前**统一 `set_tf(tid, true)`**；`ResumeMode::Next` 里 `call_return(addr)` 命中时设了返回地址临时断点与 `StepState`，但**没有关 TF**。于是继续后主线程立刻单步进入 callee，`on_single_step` 看到函数/行变化就按 `step` 停住。
  - 对照：`on_single_step` 的 273 轮“单步走到 `call` 指令”分支是 `set_tf(tid, false)` + 返回地址临时断点，行为正确；只有“断点恰好落在 call 上”的分支漏关 TF。
- **修复**（`dap.rs` 断点分支 `Next` + `call_return(addr)` 命中处）：`self.set_tf(tid, false)?;`（一行 + 注释）；返回地址由临时断点接管，若返回地址仍在同一源码行则由 273 轮的行判断继续单步。
- **回归测试** `dap_next_at_breakpoint_on_call_skips_callee`：`fn seven() i64 { return 7i64 }`；bp 在 `let r = seven()`；`next` → 期望 `reason=step` 且 `line`=调用后的下一行（`return r + a`），`evaluate r`=7，`continue` → exit 8。修复前：`line`=5（`fn seven`）；修复后：通过。

## 2. 新增 DAP `pause` 边界测试（`dap` 53→**57**）

1. `dap_pause_then_next_continue_and_repause`（pause→next→continue→再 pause）：
   - pause（运行中）→ `reason=pause`；**pause 后 `next`** → `reason=step` 且 `line` 在循环行 7/8（验证 `release_paused` 放行主线程 + 主线程 TF 单步、辅助线程继续退出）；`continue` → 运行；**第二个 pause 周期** → `reason=pause`；`terminate`。
2. `dap_pause_during_next_call_stops_in_callee`（`next` 跨调用期间 pause）：
   - `fn slow()` 内是永续 `while i >= 0i64 { i = i + 1i64 }`；bp 在 `let r = slow()`；`next`（返回地址临时断点，TF 关，进入 slow 长跑）→ 250ms 后 `pause` → `reason=pause` 且 `line` 在 slow 循环行 7/8（**主线程**，非辅助线程）；`evaluate i` 成功；`terminate`。
3. `dap_pause_at_breakpoint_does_not_inject_break`（已停住时 pause）：
   - bp 停住 → `pause` 只应答成功 → `continue` → 逐条收消息断言**不出现 stopped**、直接 `exited` exitCode=3（验证 pause handler 不再注入 `DebugBreakProcess`）。
4. `dap_next_at_breakpoint_on_call_skips_callee`（§1 回归）。

既有 289 的 `dap_pause_while_running_stops_with_pause_reason` 保留；全量 `cargo test -p lanc --test dap` → **57 passed; 0 failed; 6.22s**。

## 3. 验证

- 快照 `C:\tmp\man-origin-291` = `git archive HEAD`@`969ccc9`（R25 收口）+ 本轮 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R26 WIP。
- `cargo test -p lanc --test dap` → **57/57**；`cargo clippy -p lanc --tests -- -D warnings` → 0；`cargo fmt --all --check` → 0（新测试 1 处 `assert!` 折行 → 快照 fmt 后回拷再验 0）。
- 手工 DAP 驱动（`C:\tmp\dbg291`）：修复前 `next` → `{"event":"stopped","reason":"step","line":5}`（callee `fn` 行）；修复后回归测试停在调用后下一行。
- **测试临时目录冲突（本轮自查）**：新测试最初复用 `man-dap-nextcall-{pid}` / `nextcall.man|exe`，与既有 `dap_next_steps_over_indirect_calls` 同名 → 并行跑时 `lld-link: failed to write output ... permission denied`（`56 passed; 1 failed`）；改名 `man-dap-nextcall-bp-{pid}` / `nextcall_bp.*` 后 57/57。**教训**：并行测试的临时目录/文件名必须唯一（同 `pid` 不区分测试）。
- **计数**：R25 门 **1438**；本轮 +4 → **1442 预期**（待 R26 门确认）；`dap` **57**、bin 62、`test_cmd` 20/20。

## 4. 边界（诚实）

- 未逐一单测：`pause` 于 `stepOut`/`stepIn` 运行中的边角（与 `next` 跨调用同类，但未单独加例）；`pause` 于多线程目标（仅单线程目标实测）；`next` 落在 `jmp`/优化尾调上的跳过（`call_return` 只识别 `call`，273 轮已知）；行表回跳（273 轮已知）。
- 本轮仅 1 行行为修复（TF 关闭）+ 4 测试 + 头注释；不改 MIR/借用/代码生成。
- 仍没做（DAP）：CFI/多帧、跨平台/裸机、`jmp` 链/尾调、`stepOut`/多线程 pause 边角、`evaluate` 明确不做项、不转发程序 `output`、词法块单行边界。
