# 独立评审 P34d：B9-R14 单元复核——**B9-R14 通过（结构字段兄弟区：`sa.arr[0].r` 与 `sa.w.r` 互斥借用放行；同元素/借根仍拒；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者 FP→B9-R15+；无新 IR）**；B9 14/40；R15 WIP；v55（不预判 v56）（2026-12-27 03:4x–04:0x；D234–D261）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R14 `6d6c3e4a`/回填 `e8efee58`**（门尝试1 828.0s/1876/0/6/146+QEMU 8/8 PASSED；CI `51999215688` success 4/4 attempt1；borrow 144；B9 14/40；**R15 WIP**）；R14 本单元；R15–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34d；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R14 复核通过（结构兄弟字段 FP 收口；无新 P0/IR）**：`6d6c3e4a`（`crates/l-mir/src/lower.rs`+borrow；`place_segments` 根+完整段序列；`arg_same_element` 增 `recv_first`/`sibling`：同根且接收者根后首段与实参根后首段不同（`f:arr` vs `f:w`）→ 兄弟区，只读字段/下标与 `&mut` 目标放行；同首段仍按原规则；`elem_args_same` 传 `recv_first`；Unary/Binary/Cast 递归透传；RefMut 分支 `plain_ok(target,true) || sibling(target)`）：**`sa.arr[0].r.bump(sa.w.r.b)`、`sa.w.s.b`、`sa.w.r.b+1`、`sa.arr[1].r.bump(sa.w.r.b)`、`sa.arr[0].r.add_mut(&mut *sa.w.r)`、`&mut *sa.w.s` R13 拒（FP）→R14 允**（6 gate 探针 1→0；Rust 0）；**保持允**：`sa.arr[0].r.bump(sa.arr[0].r.b+1)`、`sa.arr[0].r.bump(sa.arr[1].r.b)`、`sa.arr[0].r.bump(sa.arr2[0].r.b)`、`sa.w.r.bump(sa.w.r.b+1)`、`sa.w.r.bump(sa.arr[0].r.b)`（Rust 0）；**保持拒**：借根 `sa.arr[0].r.bump(p.b)`（E0503）、`add_mut(&mut p)`/`&mut p3`（E0499）、同元素同字段 `&mut *sa.arr[0].r`/跨索引 `&mut *sa.arr[1].r`（E0499）、`sa.w.r.bump(p3.b)`（E0503）、数组跨索引 `&mut`；**保守 FP→B9-R15+**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 0；Man 根 sa 借用检查→拒）、`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（Rust 0；`same_place` 未区分下标前字段→拒）、Vec 死亡可变持有者/循环可变持有者；无新 FN（sibling 仅根后首段不同时放行）；测试 11 允+9 拒+2 保守 FP 拒；borrow 144/1876；R-12 11/11；R14 gate 22 探针（6 变化）+`%TEMP%` b9r14-probe+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `51999215688` success 4/4 attempt1；门 828.0s/1876+QEMU 8/8；evidence 1880/1876/6/1874。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 14/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R15 WIP；R16–R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R14**）；C+5=A；D193–D261 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R14 verify 待）；docs task-102；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R14 到齐后交叉；R15–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者 FP→B9-R15+；P34 终稿待 R20。

## 1. B9-R14 独立复核

| 用例 | B9-R13 | B9-R14 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| `sa.arr[0].r.bump(sa.w.r.b)`、`sa.w.s.b`、`sa.w.r.b+1`、`sa.arr[1].r.bump(sa.w.r.b)`、`add_mut(&mut *sa.w.r)`/`&mut *sa.w.s` | 拒（FP） | **允** | 0 | **结构兄弟字段放行** |
| 借根 `p`/`q`/`p3`/`q3`（E0503/E0499）；同元素同字段/跨索引 `&mut`（E0499）；`sa.w.r.bump(p3.b)`；数组跨索引 `&mut` | 拒 | 拒 | E0503/E0499 | 保持 |
| 自读/跨索引读/跨 arr2 读/`sa.w.r` 自读/w 接收 arr 读 | 允 | 允 | 0 | 保持 |
| **w→arr `&mut`（`sa.w.r.add_mut(&mut *sa.arr[0].r)`）；arr→arr2 `&mut`（`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`）；Vec 死亡/循环可变持有者** | 拒 | 拒（**FP**） | 0 | **→B9-R15+** |
| R7–R13；R-12 | 11/11 | **11/11** | — | — |
- 探针：R14 gate 22 探针 R13→R14：`sibling_mut_allowed`、`sibling_mut_s_allowed`、`sibling_other_index_allowed`、`sibling_read_allowed`、`sibling_read_binary_allowed`、`sibling_s_read_allowed` 1→0（6）；借根/同元素/同字段/数组跨索引/FP 等 16 项保持（`fp_arr_mut_arr2`、`fp_w_mut_arr`、`w_root`、`mut_self`、`mut_other_index`、`borrowed_root_*`、`w_receiver_arr_arg`、`w_self`、`cross_*`、`self_read` 等）；`%TEMP%\b9r14-probe`：A_sa_arr0_w/A_sa_arr0_w_bin/A_sa_arr0_w_s/A_sa_arr1_w/A_sa_arr_mut_w/A_sa_arr_mut_w_s 1→0；A_sa_arr0_w_read 1→1；A_sa_arr2_cross/A_sa_arr_other/A_sa_arr_self/A_sa_w_arg_arr/A_sa_w_self 0→0；A_sa_arr_mut_other/A_sa_arr_mut_root/A_sa_arr_other_read/A_sa_arr_root_read/A_sa_arr_self_read/A_sa_w_mut_arr/A_sa_w_root_read 1→1；R_sa_arr_mut_w/R_sa_arr_mut_w_read 1→0；R_sa_* 其余 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 828.0s/1876/0/6/146+QEMU 8/8 PASSED；CI `51999215688` success 4/4 attempt1（API 核验）；回填 `e8efee58` docs-only；borrow 144；测试 1876；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：结构兄弟字段放行（根后首段不同）；同元素/同字段跨索引/借根/w 根读/数组保持拒（Rust E0503/E0499 对齐）；w→arr/arr→arr2 `&mut`、Vec 死亡/循环可变持有者仍 FP→B9-R15+；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R14 gate 1876/1876 含 borrow 144；verify 待）**；B7 66 诊断变化（D245/D246；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R14 复核通过**；结构兄弟字段 FP 收口；w→arr/arr→arr2 `&mut`、Vec 死亡/循环可变持有者 FP→B9-R15+；R15 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 14/40；B8 归档 29/40；B7 归档 29/40；R15 WIP；R16–R20 待。
- **C+4/D193–D261/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R14）；C+5=A；C+3/C+2 不动；D193–D261 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R14 verify 待）；docs task-102；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R14；R15–R20 到齐/收口 → P34 批次复核；w→arr/arr→arr2 `&mut`、Vec 死亡/循环可变持有者 FP→B9-R15+；新 P0 候选逐项（先报 Lead、不自行关闭）；R15+ WIP/锁不碰；P34 终稿待 R20。

## 2A. 补记（2026-12-27 04:0x；verify `5aac0be2`）

- **verify `5aac0be2`（P34/B9-R14；24 探针×B9R13/R14=48/48；R13 22/R12..R1 探针、B8 171、B7 old55/54/66 全 0 diff；Rust 24=7 拒+17 允；R14 无新 IR/无新 FN）**：结构字段兄弟区互斥借用放行（`sa.arr[0].r.bump(sa.w.r.b)`、`sa.w.s.b`、`sa.w.r.b+1`、`sa.arr[1].r.bump(sa.w.r.b)`、`add_mut(&mut *sa.w.r)`、`&mut *sa.w.s` R13 拒→R14 允；Rust 允）；同元素/同字段跨索引 `&mut`、借根 p/p3、w 根读、数组跨索引 `&mut` 保持拒；FP→R15+：`sa.w.r.add_mut(&mut *sa.arr[0].r)`、`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`、Vec 死亡/循环可变持有者；探针 vbase 初版漏 `}` 已修正（不影响 R14 结论）。
- **对齐**：P34d 结论（R14 通过；结构兄弟字段收口；w→arr/arr→arr2 `&mut`、Vec 死亡/循环可变持有者→B9-R15+；无新 IR）不变；R15 WIP 未碰；v55 不变；不预判 v56；R15–R20 待。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34d；task-99）：B9-R14 复核**通过**；结构兄弟字段 FP 收口；w→arr/arr→arr2 `&mut`、Vec 死亡/循环可变持有者 FP→B9-R15+；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 14/40；B8 归档 29/40；B7 归档 29/40；R15 WIP；R16–R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D261 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R15+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
