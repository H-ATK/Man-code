# 待修专项第 298 轮：DAP 运行中 `pause` 清理未决步进状态（`next`/`stepOut` 越过调用/单步期间暂停）（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 298 轮 = 项目 **156/160**（续期窗口 26/30）。
> 来源：待修 §3.2 `lanc dap` 剩余边界——`stepIn`/`next`/`stepOut` 运行中 `pause` 边角、暂停后继续行为未覆盖（289/291/293 的 pause 测试均以 `terminate` 结束，**未测暂停后 resume**）。
> 范围：`crates/lanc/src/dap.rs`（`on_breakpoint` 运行中 pause 分支 + 文档头）、`crates/lanc/tests/dap.rs`（+2 端到端）；不改其它 crate。提交 `4705db6`。

## 1. 问题（修复前复现）

运行中 `pause` 落在 `next`/`stepOut` 的「越过调用」期间时，`on_breakpoint` 的 pause 分支只冻结线程并切停点，**没有清理未决步进状态**：
- `temp_break`（返回地址的临时 0xCC）仍挂着、`step = Some(StepState)` 仍在：暂停后 `continue` 跑到被调返回地址会命中残留临时断点 → **假停 `reason=step`**；
- 若暂停后 `stepOut`：`resume` 的 StepOut 重新设 `temp_break = Some(make_temp(ret))`，**覆盖旧 temp_break**——旧地址的 0xCC 从未恢复；`make_temp` 又把已是 0xCC 的字节当 "original" 读入 → 命中后恢复成 0xCC 留在代码里；随后 `continue` 撞 0xCC → 未知断点被当成运行中 pause（或进程异常/断连）；
- `stepIn`/`next` 的单步期间（TF 开）暂停也不关 TF。

**复现（未修 dap，`man-origin-298` 换回 HEAD dap.rs + 新测试）**：
- `dap_pause_during_next_over_long_call_then_continue`：FAILED——`暂停后 continue 应跑到真实断点（reason=breakpoint），不得在返回地址假停：{..."reason":"step",...,"line":13}`；
- `dap_pause_during_next_over_long_call_then_step_out_then_continue`：FAILED——`等 DAP 消息超时: Disconnected`（残留 int3 导致目标异常/断连）。

## 2. 修复（`dap.rs::on_breakpoint` 运行中 pause 分支）

在冻结目标线程、切停点前清理未决步进：
1. `temp_break.take()` → `write_u8(addr, original)` **恢复原字节**（不再残留 0xCC；也不让下一次 step 覆盖丢失原字节）；
2. `self.step = None`（清 `StepState`）；
3. `pending_reinsert.take()`：若该地址仍是断点，立即 `write_u8(addr, 0xCC)` **补回断点**（刚越过断点、单步事件未到的极小竞态：宁可多停一次断点也不丢断点；随后 `continue` 从断点正常续跑）；
4. 对 `paused_threads` 逐个 `set_tf(t, false)`（暂停时关 TF；resume 各模式再按需重设）。
另在模块文档头补 298 边界说明。

**语义**：pause 后的状态等价于「在当前位置停下、无未决步进」：
- `pause → continue`：从暂停处继续，直到真实断点/退出（不再假停）；
- `pause → stepOut`：从暂停处步出到调用者（临时断点按当前帧重新计算；旧临时断点已清理）；
- `pause → next/stepIn`：从暂停处重新单步（`resume` 重设 `step`/TF）；`stepOut → continue` 正常退出。

## 3. 新增端到端（`crates/lanc/tests/dap.rs`，`dap` 62→64）

共用程序：`slow(n)` 有限长循环（`n=200000000`，`-g` 实测约 2.4s）+ `main { let r = slow(...); let z = r & 255i64; return z }`；`-g` 编译，DAP stdio。
1. **`dap_pause_during_next_over_long_call_then_continue`**：断点 `let r = slow(...)` 与 `let z = r & 255i64`；`next` 越过调用 → 250ms 后 `pause` → 停 `reason=pause` 在 slow 循环（`i = i + 1i64`/`while i < n {`，2 帧）；`continue` → 必须 `reason=breakpoint` 且 `line=let z` 行（不得 `reason=step` 假停）。
2. **`dap_pause_during_next_over_long_call_then_step_out_then_continue`**：断点调用行；`next` → `pause` 在 slow；`stepOut` → `reason=step`、回到 main 调用行、`stackTrace` 1 帧 main；`continue` → `exited` `exitCode=0`（`200000000 & 255 = 0`；若无残留 int3 不会误判 pause/断连）。

**验证**：
- 快照 `C:\tmp\man-origin-298` = `git archive HEAD`@`0759155`（R31+A2 收口）+ dap 修复 + 2 测试；`CARGO_TARGET_DIR=C:\tmp\target-283`：
  - 定向：`cargo test -p lanc --test dap dap_pause_during_next_over_long_call` → **2 passed（9.40s）**；
  - 全量：`cargo test -p lanc --test dap` → **64 passed; 0 failed（23.12s）**；
  - 修复前复现：未修 dap + 新测试 → **2 failed（7.22s）**（`reason=step` 假停 / `Disconnected`）；
  - `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0。
- 落盘 `4705db6`：只 `git add` `crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`（+284 行）；提交前两文件在 repo clean；R32 WIP（`lanc/src/audit.rs`、`lanc/src/main.rs`、untracked `audit_cap.rs`、docs）未触碰。

## 4. 诚实边界

- 运行中 pause 的**多线程目标**（多目标线程 TF 清理、暂停时其它线程位置）仍未单测（当前 DAP 仅单线程目标验证）；`stepIn` 进入长调用期间暂停只随 `pause → stepOut/continue` 覆盖，未单独断言 stop 行/帧。
- `pending_reinsert` 的 pause 竞态（刚越过断点、单步事件未到）为防御性处理，**未构造确定性端到端**（窗口极小）；行为：断点补回 → 可能多停一次断点，不丢断点。
- **测试稳健观察**：全量 `dap` 并行跑时曾出现一次与本修复无关的偶发失败（2 例，含 `dap_shows_pointer_local_address`；重跑全过；当时同进程还跑着未修复的新测试）；记入下轮测试稳健候选（若再复现再定位）。
- 多线程 `pause`、DWARF CFI/内联帧、跨平台/裸机 DAP、行表回跳、`jmp`/尾调识别、词法块启发式边界、`scopes`/`variables` 越界 `frameId` 返回空等仍在待修 `lanc dap` “仍未做”边界（不改）。
- 计数：R31 门 1461；A2 +1 → 1462 预期（R32 门）；`dap` **64**（62→64）、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 62。

## 5. CI / 发布（回填见待修“最近更新 35”）

- 297 轮验证：`5d02d93` CI `50491085341` **success**（windows/ubuntu/arm）；release `50491085313`（A2）in progress；R31 release `50490777331` **success**（`3203e52`）；dev-latest 已为 R31 轮资产（`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行，逐行与 API 摘要 **5/5、3/3 OK**；updated 13:16:50Z）。
- 298 轮：`4705db6` CI/release 触发；A2 release 先完成（将覆盖 dev-latest 为 A2 资产）→ 下轮核对。
