# 待修专项第 328 轮：`stepIn` 落在 callee 入口用户断点同址双停（先 `step` 后 `breakpoint`）bug 修复 + `setBreakpoints` 会话中途更换覆盖（`dap` 81→83）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 328 轮 = 项目 **186/200**（窗口 29/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——① **单步落在断点上**：`stepIn` 进入被调函数时单步陷阱停在 callee 入口（fn 行，302 语义）；若该入口行设了用户断点，旧 `on_single_step` 先报 `reason=step`，随后 `continue` 才在同一地址命中 0xCC 再报 `reason=breakpoint` → **同址双停**；② `setBreakpoints` 会话中途更换断点无端到端（78 处 setBreakpoints 全为开局一次）。
> 范围：`crates/lanc/src/dap.rs`（`on_single_step` 单步落到用户断点地址 → 直接 `reason=breakpoint`，+13 行）、`crates/lanc/tests/dap.rs`（+2 测试）；提交 `f0c8904`（基于 `d9dfb74`）。

## 1. Bug 与修复（`dap.rs::on_single_step`）

- 旧行为（实测）：bp 在调用行 + callee 入口（`fn slow(n: i64) i64 {`）；`stepIn` → `stopped reason=step line=5`（callee 入口）；`continue` → 同一地址再 `reason=breakpoint`（双停；客户端看到 step 后又原地断点）。
- 原因：单步陷阱在 0xCC **执行前**到达（RIP 正指向断点地址、字节仍 0xCC）；`on_single_step` 只按「行/函数变化」报 step，未识别落点已有用户断点。
- 修复：在 `on_single_step` 的行变化判定**之前**加：若 `self.breakpoints.contains_key(&ctx.rip)` → `write_u8(ctx.rip, bp.original)` 恢复原字节、`set_tf(false)`、`step=None`、`stop_tid`、`stop_addr=Some(ctx.rip)`（resume 时走 `pending_reinsert` 单步越过再补回 0xCC），报 `reason=breakpoint`。

## 2. 新端到端（`dap` 81→**83**）

**① `dap_step_in_landing_on_callee_breakpoint_stops_at_bp`**（bug 修复）：bp 调用行 + callee 入口 fn 行；`stepIn` → 停 callee 入口行 **`reason=breakpoint`**、栈 2 帧 slow←main；`continue` → 直接退出 `exitCode=3`（不再同址双停）。
- **旧代码实测 FAILED**：`stepIn` 落在入口断点报 `reason=step`（0.73s）→ 修复后 **PASS（2.48s）**。

**② `dap_set_breakpoints_update_mid_session_replaces_old`**（纯补覆盖，旧代码通过 0.76s）：先停循环内断点 L1（会执行 5 次）→ 会话中途第二次 `setBreakpoints` 只保留 L2（循环后行）+ 一条**注释行**（无代码 → `verified=false` + `message: 这行没有可执行代码`）→ `continue` 不得再停已撤销的 L1，应停在 L2 一次（1 帧 main）→ 再 `continue` → `exitCode=5`。覆盖 `Debugger::set_breakpoints` 撤销旧断点→装新断点 与 handler 未验证断点应答。

## 3. 验证（快照 `C:\tmp\man-origin-328` = `d9dfb74` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 旧代码：`dap_step_in_landing_on_callee_breakpoint_stops_at_bp` **FAILED**（0.73s）；`dap_set_breakpoints_update_mid_session_replaces_old` PASS（0.76s，纯覆盖）。
- 修复后：两条 PASS（2.48s / 0.76s）；全量 `dap` **81→83（10.27s）**；`cli` 22/22（0.81s）；`bin` 63/63；fmt/clippy 0；无 `bpu`/`sib` 残留与 `man-dap-*` 目录。
- 过程：初版 callee bp 放 `let mut i: i64 = 0` 行 → `stepIn` 实停在 fn 行（302 语义），该行非断点；改放 fn 行后发现旧代码报 `reason=step`（真 bug）；首版无代码行用第 2 行（有 prologue 代码）→ verified=true，改用注释行。
- 落盘 `f0c8904`（`dap.rs` +13、`tests/dap.rs` +254；2 文件 +267；仅 own 2 文件；base=`d9dfb74`）。

## 4. CI / 发布（02:01 认证查询）

- dev-latest 仍 `17:56:39Z` 一致（5/5+3/3；= 324 `b2571cd` release success）；326 `3c63efe` release in_progress；327 `c366899` release pending；`d9dfb74`/`824de8b`/`c366899`/`9d89d99`/`66a4126` CI 仍在 windows runner 排队；328 `f0c8904` CI 触发 → **下轮（329）核 326/327 release 最终 dev-latest**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:01 复核」；§1 结论/开放项不变（328 为 DAP 支线修复/覆盖）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2 → **下一门预期 1510**（=1497+13；主线新轮另计）；`dap` **83**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`stepOut` 的 `!breakpoints.contains_key(&ret)` 守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
