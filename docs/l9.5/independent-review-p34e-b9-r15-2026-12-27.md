# 独立评审 P34e：B9-R15 单元复核——**B9-R15 通过（同字段名跨数组字段：`sa.arr[0].r` 与 `sa.arr2[0].r` 互斥借用放行；同元素/跨索引同字段/借根仍拒；w→arr &mut、Vec 死亡/循环可变持有者 FP→B9-R16+；无新 IR）**；B9 15/40；R16 WIP；v55（不预判 v56）（2026-12-27 04:0x–04:2x；D234–D263）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R15 `f2757418`/回填 `fce62e43`**（门尝试1 809.0s/1877/0/6/146+QEMU 8/8 PASSED；CI `52001846488` success 4/4 attempt1；borrow 145；B9 15/40；**R16 WIP**）；R15 本单元；R16–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34e；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R15 复核通过（同字段名跨数组字段 FP 收口；无新 P0/IR）**：`f2757418`（`crates/l-mir/src/lower.rs`+borrow；`arg_same_element` 增 `recv_prefix`（首 `i:` 前段前缀）；`same_place` 要求实参首 `i:` 前段前缀与 `recv_prefix` 完全一致，不一致→非同一元素（由 `sibling`/`plain_ok` 判）；`elem_args_same` 传 `recv_prefix`；Unary/Binary/Cast 递归透传）：**`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[1].r`、`sa.arr2[0].s`、`sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)` R14 拒（FP）→R15 允**（4 gate 探针 1→0；Rust 0）；**保持允**：`sa.arr[0].r.bump(sa.arr2[0].r.b)`、R14 兄弟/`w`/自读/跨索引读/跨数组读；**保持拒**：同元素同字段 `sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499）、跨索引同字段 `&mut *sa.arr[1].r`（E0499）、`bump(p.b)`（E0503）、`sa.w.r.bump(p3.b)`（E0503）、`add_mut(&mut p)`/`&mut p3`（E0499）、R14 全部拒；**保守 FP→B9-R16+**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 0；Man 根 sa 借用检查→拒）、Vec 死亡可变持有者/循环可变持有者；无新 FN（前缀不同仅在 `sibling`/`plain_ok` 进一步判定；前缀相同仍按原规则）；测试 9 允+7 拒+1 保守 FP 拒；borrow 145/1877；R-12 11/11；R15 gate 17 探针（4 变化）+`%TEMP%` b9r15-probe+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `52001846488` success 4/4 attempt1；门 809.0s/1877+QEMU 8/8；evidence 1881/1877/6/1875。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 15/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R16 WIP；R17–R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R15**）；C+5=A；D193–D263 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R15 verify 待）；docs task-102；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R15 到齐后交叉；R16–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；w→arr `&mut`、Vec 死亡/循环可变持有者 FP→B9-R16+；P34 终稿待 R20。

## 1. B9-R15 独立复核

| 用例 | B9-R14 | B9-R15 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| `sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[1].r`、`sa.arr2[0].s`、`sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)` | 拒（FP） | **允** | 0 | **同字段名跨数组字段放行** |
| `sa.arr[0].r.bump(sa.arr2[0].r.b)`；R14 兄弟/`w`/自读/跨索引/跨数组读 | 允 | 允 | 0 | 保持 |
| 同元素同字段/跨索引同字段 `&mut`（E0499）；借根 p/q/p3/q3（E0503/E0499）；`sa.w.r.bump(p3.b)`（E0503）；R14 全部拒 | 拒 | 拒 | E0499/E0503 | 保持 |
| **w→arr `&mut`（`sa.w.r.add_mut(&mut *sa.arr[0].r)`）；Vec 死亡/循环可变持有者** | 拒 | 拒（**FP**） | 0 | **→B9-R16+** |
| R7–R14；R-12 | 11/11 | **11/11** | — | — |
- 探针：R15 gate 17 探针 R14→R15：`arr1_mut_arr2_allowed`、`arr2_mut_arr_allowed`、`arr_mut_arr2_allowed`、`arr_mut_arr2_other_allowed` 1→0（4）；`arr_mut_arr2_s_allowed` 0→0；借根/同元素/同字段/跨索引/FP 等 13 项保持（`arr_cross_read`、`borrowed_root_p/q`、`cross_index_read`、`fp_w_mut_arr`、`mut_other_index`、`mut_root_p3/p`、`mut_self`、`self_read`、`sibling_read`、`w_root` 等）；`%TEMP%\b9r15-probe`：A15_arr1_mut_arr2/A15_arr2_mut_arr/A15_arr_mut_arr2_0/A15_arr_mut_arr2_1 1→0；A15_arr0_w/A15_arr_mut_arr2_s 0→0；R15_arr_mut_other1/self0/borrowed_root/w_mut_arr 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 809.0s/1877/0/6/146+QEMU 8/8 PASSED；CI `52001846488` success 4/4 attempt1（API 核验）；回填 `fce62e43` docs-only；borrow 145；测试 1877；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：同字段名跨数组字段放行；同元素同字段/跨索引同字段/借根/w 根读保持拒（Rust E0499/E0503 对齐）；w→arr `&mut`、Vec 死亡/循环可变持有者仍 FP→B9-R16+；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R15 gate 1877/1877 含 borrow 145；verify 待）**；B7 66 诊断变化（D245/D246；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R15 复核通过**；同字段名跨数组字段 FP 收口；w→arr `&mut`、Vec 死亡/循环可变持有者 FP→B9-R16+；R16 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 15/40；B8 归档 29/40；B7 归档 29/40；R16 WIP；R17–R20 待。
- **C+4/D193–D263/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R15）；C+5=A；C+3/C+2 不动；D193–D263 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R15 verify 待）；docs task-102；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R15；R16–R20 到齐/收口 → P34 批次复核；w→arr `&mut`、Vec 死亡/循环可变持有者 FP→B9-R16+；新 P0 候选逐项（先报 Lead、不自行关闭）；R16+ WIP/锁不碰；P34 终稿待 R20。

## 2A. 补记（2026-12-27 04:4x；verify `2f67a01a`）

- **verify `2f67a01a`（P34/B9-R15；22 探针×B9R14/R15=44/44；R14 1 项预期 diff=F_arr_mut_arr2_fp_kept 拒→允；R13..R1/B8/B7 全 0 diff；Rust 22=7 拒+15 允；R15 无新 IR/无新 FN）**：同字段名跨数组字段互斥借用放行（`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`、`&mut *sa.arr2[1].r`、`sa.arr[1].r→arr2[0].r`、`sa.arr2[0].r→arr[0].r` R14 拒→R15 允）；同元素/跨索引同字段/arr2 跨索引 `&mut`、借根 p/p3、w 根读保持拒；FP→R16+：`sa.w.r.add_mut(&mut *sa.arr[0].r)`、Vec 死亡/循环可变持有者；跨数组读/兄弟读/自读/跨索引读/w 读 arr、arr2[0].s 保持允；**探针更正：arr→arr2[0].s 在 R14 已允（r vs s），初版误标 allow_fix 已改 allow**。
- **对齐**：P34e 结论（R15 通过；同字段名跨数组字段收口；w→arr `&mut`、Vec 死亡/循环可变持有者→B9-R16+；无新 IR）不变；R16 WIP 未碰；v55 不变；不预判 v56；R16–R20 待。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34e；task-99）：B9-R15 复核**通过**；同字段名跨数组字段 FP 收口；w→arr `&mut`、Vec 死亡/循环可变持有者 FP→B9-R16+；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 15/40；B8 归档 29/40；B7 归档 29/40；R16 WIP；R17–R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D263 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R16+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
