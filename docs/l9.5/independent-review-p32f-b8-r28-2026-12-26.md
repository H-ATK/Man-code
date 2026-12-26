# 独立评审 P32f：B8 R28 单元复核——**R28 通过（元素接收者纯标量/字面量实参 Z3/Z4 FP 收口；无新 IR；D231 X3/X4 区分）**；array X3/X4 保守 FP→R29+；R29–R31 待；v49 不变（不预判 v50）（2026-12-26 20:2x–20:4x；D219–D231）

> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D231 R27 收口/v49（79/OPEN 7；B8 27/40）；R28 `298aac98`/回填 `ba536795`（门 941.6s/1860/0/6/146+QEMU 8/8；CI `51947287062` success 4/4；B8 28/40=70%）；P32 = B8 R22–R31（R22–R27 已复核 P32a–P32e；R28 本单元；R29–R31 待）；不预判 v50；不碰 R29+ WIP/锁。
> **结论（P32f；不代签/不发布/P0 不 waiver/L2）**：
> - **R28 复核通过**：`298aac98`（元素接收者 + 纯标量/字面量实参：Z3/Z4 保守 FP 收口；Vec/array X3/X4 区分；**无新 P0/IR**）；**VZ1–VZ7、AZ1–AZ3 R27 拒→R28 允**（10 gate 探针 1→0：vec/array literal/const/scalar local/多标量/标量后读 v/根/写根）；X1/X2/X5/X6/X7 保持拒；**Vec X3/X4 保持拒（非 FP；D231；Rust E0502/E0499）**；**array X3/X4 保持拒（保守 FP；Rust 允；→R29+）**；零实参/结构体保持；测试 10 允+11 拒；borrow 128/1860；R-12 11/11；B8 R1–R27 gate 探针仅 R25/R26 的 Z3/Z4 4 项 1→0（无其它变化）；范围仅 `l-mir/lower.rs`+borrow；回填 docs-only；CI `51947287062` success 4/4；门 941.6s/1860+QEMU 8/8；evidence 1864/1860/6/1858。
> - **无新 IR/残留**：array X3/X4 仍为已知保守 FP（Rust 允、Man 拒；非 P0；候选 R29+）；Z3/Z4 已收（Vec R25–R27、array R26–R27 → R28 允）；Vec X3/X4 非 FP（Rust 拒一致）；R28 无其它新 P0；IR-78/IR-79 保持 CLOSED；**v49 保持：79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 41/38 闭**；B8 28/40=70%；B7 归档 29/40；R29 WIP；R30–R31 待；不预判 v50；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R28**）；C+5=A；D193–D231 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91（R28 待补）；verify task-89（repair zip；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：R29–R31 到齐/收口后加入 P32 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选逐项；通过且 Lead 登记后按实际关闭/v50+；不预判）；array X3/X4 保守 FP→R29+；R29+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 1. R28 独立复核

| 用例 | R27 | R28 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| VZ1 `v[0].r.bump(1)`；VZ2 `bump(z1)`；VZ3 `bump(C1)`；VZ4 `add(1,2)`；VZ5/VZ6/VZ7；AZ1 `a[0].r.bump(1)`；AZ2 `bump(k2)`；AZ3 | 拒（FP） | **允** | 0 | R28 修 |
| X1 `v[0].r.bump(p.b)`；X2 `...q.b`；X5 `add_mut(&mut p)`；X6 `...&mut q`；X7 `...p.a`；array 同 | 拒 | 拒 | E0503/E0499 | 保持 |
| **Vec X3** `v[0].r.bump(v[0].r.b+1)`；**Vec X4** `v[0].r.add_mut(&mut *v[0].s)` | 拒 | 拒（**非 FP；D231**） | E0502/E0499 | 保持（非 FP） |
| **array X3/X4** `a[0].r.bump(a[0].r.b+1)`/`add_mut(&mut *a[0].s)` | 拒 | 拒（**保守 FP**） | 0 | **R29+** |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R28 gate 21 探针 R27→R28：10 项 FP 修复（`vec_literal_arg`/`vec_const_arg`/`vec_scalar_local_arg`/`vec_two_scalar_args`/`vec_scalar_arg_then_root`/`_then_v`/`_then_write_root`；`array_literal_arg`/`array_scalar_local_arg`/`array_scalar_arg_then_root` 1→0）；X1/X2/X5/X6/X7、Vec/array X3/X4 1→1；`%TEMP%\b8r28-probe` VZ1–VZ7/AZ1–AZ3 1→0、VX1–VX3/AX1–AX3 1→1、VX4（`v[0].s.bump(1)` 标量）/AX4（`a[0].r.add(1,2)` 标量）1→0、X3 保持；B8 R1–R27 gate 探针仅 R25/R26 Z3/Z4 4 项 1→0；R-12 11/11。
- 门/CI/回填/范围：门尝试1 941.6s/1860/0/6/146+QEMU 8/8；CI `51947287062` success 4/4（API 核验）；回填 `ba536795` docs-only；borrow 128；测试 1860（10+11 `elem_receiver_scalar_args_allowed`）；范围 `l-mir/lower.rs`+borrow；无其它 crates/C+4/C+3/C+2。
- 边界：R28 只放行元素接收者 + **纯标量字面量/常量/标量局部**实参（Z3/Z4 等）；其余实参（根读/字段读/二元/借用）仍保守拒；零实参/结构体保持；嵌套同；Vec X3/X4 非 FP；array X3/X4 保守 FP→R29+；X1/X2/X5/X6/X7 保持拒；IR-78/IR-79 保持 CLOSED；A10 按 D230；R24–R27 保持。

## 2. 判定 / 状态 / 待办

- **R28 复核通过**（FP 修复；无新 P0/IR）；array X3/X4 保守 FP→R29+；R29 未审/未触碰；R30–R31 待；v49 不变；不预判 v50。
- **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；B8 28/40；B7 归档 29/40；R29 WIP；R30–R31 待。
- **C+4/D219–D231/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R28）；C+5=A；C+3/C+2 不动；D193–D231 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91（R28 待补；R29–R31 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：R29–R31 到齐/收口 → P32 批次复核；array X3/X4 保守 FP→R29+；新 P0 候选逐项（待 Lead 登记后按实际关闭/v50+；不预判）；R29+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P32f；task-90）：B8 R28 复核**通过**；无新 P0/IR；array X3/X4 保守 FP 候选 R29+；v49 不变；不预判 v50；B8 28/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D231 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R28 独立 worktree/`%TEMP%`；CI 只读 API）；B8 R29+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
