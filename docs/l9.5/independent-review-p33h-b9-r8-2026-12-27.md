# 独立评审 P33h：B9-R8 单元复核——**B9-R8 通过（动态下标 RB4 FP 收口；无新 IR；字段下标 D13 仍 FP→B9-R9+）**；Vec X3/X4 仍拒；B9 8/40；R9 WIP；v55（不预判 v56）（2026-12-27 00:5x–01:1x；D234–D248）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R8 `7910c7d4`/回填 `e14aa219`**（门 773.0s/1869/0/6/146+QEMU 8/8；CI `51977521469` success 4/4；borrow 137；B9 8/40；**R9 WIP**）；P33 = B9 R1–R10（task-92）；R1–R7 已复核；R8 本单元；R9–R10 待；不预判 v56；不碰 B9-R9+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33h；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R8 复核通过（RB4 动态下标 FP 收口；无新 P0/IR）**：`7910c7d4`（`crates/l-mir/src/lower.rs`+borrow；`idx_expr_ok`：常量/标量局部/标量一元·二元·强转；`place_parts` Index 接受安全动态下标；其余 R7 同根/同字段规则不变）；**RB4 / D1 `a[0].r.bump(a[i].r.b+1)`、D2、D3 `a[0].r.add_mut(&mut *a[i].s)`、D4、D6 `a[i].r.bump(a[i].r.b+1)`、D8 `a[i].r.bump(a[j].r.b+1)`、D9、D12 `a[i].r.add_mut(&mut *a[i+1].s)` R7 拒（FP）→R8 允**（8 gate 探针 1→0；Rust D1/D3/D6/D8/D9/D12 = 0）；**保持拒：D5 `&mut *a[i].r`、D10 `&mut *a[j].r`（同字段；Rust E0499）；D11 `a[i].r.bump(p.b)`（根 p；Rust E0503）；D13 `a[p.a]` 字段读下标（Man 保守；Rust 类型需 usize；FP→B9-R9+）；X1/X2/X5/X6/X7；Vec X3/X4（E0502/E0499；D231 非 FP）**；R7 X3/X4/AR4/AR5/AR9/AR10/AR16、Z3/Z4、零实参、结构体保持允；测试 8 允+4 拒；borrow 137/1869；R-12 11/11；R8 gate 12 探针（8 变化）+`%TEMP%` D1–D13+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `51977521469` success 4/4；门 773.0s/1869+QEMU 8/8；evidence 1873/1869/6/1867。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 8/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R9 WIP；R10 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R8**）；C+5=A；D193–D248 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：B9-R9–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；**RB4 已收口；D13 字段读下标 FP→B9-R9+**；R9+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R8 独立复核

| 用例 | B9-R7 | B9-R8 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| D1/D2/D3/D4/D6/D8/D9/D12（动态下标 / 同元素 / 不同元素 / `i+1`） | 拒（FP） | **允** | 0 | **RB4 收口** |
| D5/D10 同字段 `&mut`（动态下标） | 拒 | 拒 | E0499 | 保持 |
| D11 根 p | 拒 | 拒 | E0503 | 保持 |
| **D13 `a[p.a]` 字段读下标** | 拒 | 拒（**FP**） | 类型（需 usize） | **→B9-R9+** |
| X1/X2/X5/X6/X7；Vec X3/X4 | 拒 | 拒 | E0503/E0499/E0502 | 保持 |
| R7 X3/X4/AR4/AR5/AR9/AR10/AR16；Z3/Z4；零实参 | 允 | 允 | 0 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R8 gate 12 探针 R7→R8：`dyn_arg_const_recv`、`dyn_arg_self`、`dyn_both`、`dyn_mut_other2`、`dyn_mut_other`、`dyn_plus_one`、`dyn_recv_mut`、`dyn_recv_self` 1→0（8 项）；`dyn_recv_root`、`dyn_same_field_ij`、`dyn_same_field`、`field_index_conservative` 1→1；`%TEMP%\b9r8-probe`：D1–D4/D6/D8/D9/D12 1→0；D5/D10/D11/D13 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 773.0s/1869/0/6/146+QEMU 8/8；CI `51977521469` success 4/4（API 核验）；回填 `e14aa219` docs-only；borrow 137；测试 1869（8 允+4 拒 `array_elem_dynamic_index_args_allowed`）；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：动态下标仅限安全标量表达式（局部/常量/标量运算/强转）；字段读索引 `a[p.a]` 保守拒（Rust 类型需 usize；FP 边界→R9+）；调用/块索引保守拒；同字段 `&mut`/根 p/X1/X2/X5/X6/X7/Vec X3/X4 保持拒；R8 无新 P0/IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R8 gate 1869/1869 含 borrow 137）**；B7 66 诊断变化（D245/D246 verify；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R8 复核通过**；RB4 动态下标 FP 收口；D13 字段读下标 FP→B9-R9+；Vec X3/X4 仍拒；R9 WIP；R10 待；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 8/40；B8 归档 29/40；B7 归档 29/40；R9 WIP；R10 待。
- **C+4/D193–D248/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R8）；C+5=A；C+3/C+2 不动；D193–D248 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：B9-R9–R10 到齐/收口 → P33 批次复核；D13 字段读下标 FP→B9-R9+；新 P0 候选逐项（先报 Lead、不自行关闭）；R9+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 2A. 补记（2026-12-27 01:0x；verify `1711b54c` 与 R7 RB4 更正）

- **verify `1711b54c`（P33/B9-R8；38/38；0 diff；B8 171/B7 old55/54/66 0 diff）**：RB4/动态下标 D1/D2/D3/D6/D8/D12 R7 拒→R8 允；D5/D10 同字段 `&mut`（E0499）、D11 根 p（E0503）保持拒；**D13 `a[p.a].r.b` 字段读下标仍拒（FP→R9+；Rust 需 usize）**；R7 X3/AR3/X1、Vec X3/X4、H1（IR-82）/E2（IR-81）/M4（IR-80）保持；H6/D2/A1 允；Rust 18=10 拒+8 允（D13 未编译）；**更正：R7 的 RB4 用 `&[W24;2]` 切片参数探针无效（Man E-TYPE-MISMATCH；R7 报告 RB4 注记更正）；实际 RB4=D1 动态下标实参，R7 拒→R8 允已实测**；R8 无新 IR；B9-R9 WIP 未碰；R9–R10 待。
- **对齐**：P33h 结论（R8 通过；RB4 收口；D13 FP→R9+；无新 IR）不变；R7 RB4 探针注记更正已记；**独立全量重扫未完成（不作 0 diff 声明；0 diff=verify `1711b54c`）**；R9 WIP；v55 不变；不预判 v56。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33h；task-92）：B9-R8 复核**通过**；RB4 动态下标 FP 收口；无新 P0/IR；D13 字段读下标 FP→B9-R9+；Vec X3/X4 仍拒；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 8/40；B8 归档 29/40；B7 归档 29/40；R9 WIP；R10 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D248 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R9+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
