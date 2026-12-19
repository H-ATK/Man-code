# 待修专项第 326 轮：`next` 越过调用途中命中 callee 断点后 `continue` 在返回地址假停（`reason=step`）——DAP 行为 bug 修复（`dap` 78→79）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 326 轮 = 项目 **184/200**（窗口 27/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——**步进与用户断点交互**：`next` 越过调用时会设返回地址临时断点（`temp_break`）；若途中命中 **callee 内的用户断点**，旧 `on_breakpoint` 用户断点分支只恢复断点原字节/RIP，**未清 `temp_break`/`StepState`/TF** → 随后 `continue` 返回时撞上残留 0xCC → 假停 `reason=step`（同址多停一次、continue 不跑到退出/客户端卡住）。
> 范围：`crates/lanc/src/dap.rs`（`on_breakpoint` 用户断点分支清理未决步进，+10 行）、`crates/lanc/tests/dap.rs`（+1 端到端）；提交 `3c63efe`（基于 `675df38`）。

## 1. 复现（旧代码，端到端）

`dap_next_over_call_hitting_callee_breakpoint_then_continue_runs_to_exit`：
- 程序：`slow(1000)`（`let mut i = 0; while i < n { i = i + 1 }`）+ `main`：`let r = slow(1000i64)` / `let z = r & 255i64` / `return z`；
- 断点：**调用行** + **callee 首行 `let mut i: i64 = 0`**（只执行一次）；
- launch → 停在调用行（`breakpoint`）→ `next` 越过调用（`temp_break` 在返回地址、TF 关）→ 途中命中 callee 断点 → `stopped reason=breakpoint`（旧代码正确）；
- `continue`：**旧代码** → 目标回到返回地址撞残留 0xCC → 收到 `stopped reason=step`（非 `exited`）→ 测试等 `exited` **20s 超时 FAILED**（`等 DAP 消息超时`，21.91s）；
- 期望：`continue` 应直接跑完退出（`exitCode = 1000 & 255 = 232`）。

## 2. 修复（`dap.rs::on_breakpoint` 用户断点分支）

在恢复用户断点原字节、把 RIP 指回断点地址之后、报告停住之前，清理「步进被断点打断」的未决状态：
```rust
// 第 326 轮：若此用户断点是在 next/stepOut 越过调用或单步途中命中的（temp_break/StepState/TF 未决），
// 步进已被断点打断：恢复 temp_break 原字节、清 StepState 与 TF。否则随后 continue 回到返回地址时会
// 撞上残留临时断点 0xCC → 假停 reason=step（旧 bug：continue 后多一次 stopped、不直接跑到退出）。
if let Some(temp) = self.temp_break.take() {
    if temp.addr != addr {
        self.write_u8(temp.addr, temp.original)?;
    }
}
self.step = None;
self.set_tf(tid, false)?;
```
（`temp.addr != addr` 防同址覆盖；`next` 已有 `!breakpoints.contains_key(&ret)` 守护不设临时断点，但 callee 断点路径与该守护正交，必须清。）

## 3. 验证（快照 `C:\tmp\man-origin-326` = `675df38` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`等 DAP 消息超时`（`continue` 后停在假停 `reason=step`，等 `exited` 20s 超时；21.91s）→ 修复后 **PASS（1.02s）**；
- 全量 `cargo test -p lanc --test dap` → **79 passed / 0 failed（11.69s）**（78→79）；`cli` 22/22（0.79s）；`bin` 63/63；fmt/clippy 0；无 `nhb`/`sob` 进程或 `man-dap-*` 残留。
- 过程记录：初版测试期望「stepOut 落到 after_line 用户断点」不成立（返回地址映射到调用行 13，`reason=step` 属正常语义，旧代码未 FAILED）→ 改为「next 越过调用途中命中 callee 断点」场景（真实 bug）；又修正 callee 断点不能放循环内（否则 continue 再命中循环断点属正常）；`exitCode` 期望由 0 修正为 1000&255=232。
- 落盘 `3c63efe`（`dap.rs` +10、`tests/dap.rs` +109；2 文件 +119；仅 own 2 文件；base=`675df38`）。

## 4. CI / 发布（01:55 认证查询）

- 324 `b2571cd` CI `50518895378` **success**、release `50518895434` in_progress → dev-latest **中间态**（updated `17:51:53Z`：linux/`SHA256SUMS-linux` 17:51:53 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:44:32/36 = 322）；325 `faf98f7` CI in_progress/release pending；`5e773b8`/`fe69fea`/`675df38`/`92d1542` CI 排队；326 `3c63efe` CI 触发 → **下轮（327）核 324 release 最终 5/5、3/3**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「01:55 复核」；§1 结论/开放项不变（326 为 DAP 支线 bug 修复，不改安装判据/产品版本）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1 → **下一门预期 1506**（=1497+9；主线新轮另计）；`dap` **79**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：同类未决状态清理在 `pause`（298）、用户断点（326）已做；`stepOut` 在断点分支/非断点分支仍**未加** `!breakpoints.contains_key(&ret)` 守护（现有代码生成下返回地址映射调用行，未复现危害；留待后续若可达再修）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等既有边界不变；§18.8 开放项不变。
