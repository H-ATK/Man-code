# 独立评审 P33f：B9-R6 单元复核——**B9-R6 通过；IR-82 候选确认（经共享引用字段显式 `&mut *s.r`/`*s.r = …` FN；D244 OPEN [P0]；R6 保守收口）；I2 更正确认；建议 Lead 收口 IR-82→CLOSED_BY_REVIEW；array X3/X4→B9-R7+；B9 6/40；R7 WIP；v54（不预判 v55）**（2026-12-27 00:0x–00:2x；D234–D244）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R6 `0ca19b69`/回填 `25e428a3`**（门 810.9s/1867/0/6/146+QEMU 8/8；CI `51972248274` success 4/4；borrow 135；**IR-82 [P0] OPEN（D244；v54 82/OPEN 8）**；B9 6/40；**R7 WIP**）；P33 = B9 R1–R10（task-92）；R1–R5 已复核；R6 本单元；R7–R10 待；不预判 v55；不碰 B9-R7+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33f；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R6 复核通过（新 P0 候选 IR-82 确认；R6 保守收口）**：`0ca19b69`（`l-hir/src/check.rs`+borrow；`place_mutability` Unary Deref：`deref_behind_shared(inner)`→`No("不能通过 &T 写")`、`vec_index_immutable(inner)`→`No("这个变量没有用 let mut 声明")`；新增 `deref_behind_shared`）；**经共享引用字段显式 `&mut *s.r`/`*s.r = …` FN**：**H1 `s:&W; &mut *s.r`、H2 `fn f(s:&W)`、H3 `rr:&mut &W; &mut *rr.r`、H5 `fn f(v:Vec<W>){&mut *v[0].r}`、H11 `*s.r=…`、I6 `&mut *(*s).r`（+G1/G4 探针）在 B9-R5 均允（FN）→B9-R6 改拒**；**Rust 独立实测：H1/H2/H5/I6 E0596；H11 E0594；I2 E0596**；保持允 H6 `mut v`/H7 `&mut W`/H8 owned/H9 数组/H10 元组/I1 `*sr=&q`/I3 `&mut w.r`/I5 `&mut *v[0].r`（Rust 0）；保持拒 H1/H2/H3/H5/H11/I2/I6；**I2 更正确认：I2 在 B9-R5 已拒（探针 1→1；R6 报告把它列为 R5 允→R6 拒过宽；D244 更正；非 R6 修）**；**IR-82 → D244 OPEN [P0]（v54 82/OPEN 8：P0 4=IR-01/02/03/82；P2 4；closed 66；P0 44/40）**；R7+ 根解析；**建议 Lead 在本 P33f 后收口 IR-82 → CLOSED_BY_REVIEW [P0]（不代签，不自行关闭）**；**array X3/X4 仍拒（保守 FP；Rust 0；→B9-R7+）**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；IR-78/IR-79/IR-80/IR-81 保持 CLOSED；测试 8 允+7 拒；borrow 135/1867；R-12 11/11；R6 gate 15 探针（6 变化）+`%TEMP%` G/H/I+Rust；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R6 gate 1867/1867 含 borrow 135；verify `bdf438a5` 报告 B8 171/B7 old55/54 0 diff + B7 66 一项 reject→reject 诊断变化 IR68_S2c E-BORROW-CONFLICT→E-ASSIGN-IMMUTABLE、分类不变）**；范围 l-hir+borrow；回填 docs-only；CI `51972248274` success 4/4；门 810.9s/1867+QEMU 8/8；evidence 1871/1867/6/1865。
> - **状态**：**v54：82 发现；CLOSED_BY_REVIEW 65；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/82；P2 4：IR-28/29/35/38；P1 0）；closed 66；P0 44/40 闭**；IR-78/IR-79/IR-80/IR-81 CLOSED；IR-82 OPEN（候选确认；建议收口）；**B9 6/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R7 WIP；R8–R10 待；不预判 v55；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R6**）；C+5=A；D193–D244 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：Lead 收口 IR-82（→CLOSED_BY_REVIEW [P0]/v55 按实际；不预判）→ 本报告补记；B9-R7–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；IR-82 R7+ 根解析（R7 WIP）；array X3/X4→B9-R7+；R7+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R6 独立复核

| 用例 | B9-R5 | B9-R6 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| H1 `s:&W; &mut *s.r`；H2 `fn f(s:&W)`；H3 `rr:&mut &W; &mut *rr.r`；H5 `fn f(v:Vec<W>){&mut *v[0].r}`；H11 `*s.r=…`；I6 `&mut *(*s).r` | **允（FN）** | **拒** | E0596（H1/H2/H5/I6）；E0594（H11） | **IR-82：B9-R6 保守收口** |
| G1/G4 `&mut *w.r`/共享字段借 `&mut` 探针 | 允 | 拒（0→1） | E0596 | IR-82 同族 |
| **I2 `&mut s.r`（`&mut &mut Pair`）** | **拒** | 拒 | E0596 | **R5 已拒（报告更正；非 R6 修）** |
| H6 `mut v`；H7 `&mut W`；H8 owned；H9 数组；H10 元组；I1 `*sr=&q`；I3；I5 | 允 | 允 | 0 | 保持允 |
| **array X3/X4** | 拒 | 拒（**保守 FP**） | 0 | **→B9-R7+** |
| Vec X3/X4；S7；Z3/Z4；IR-81 收口保持 | — | 保持 | — | — |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R6 gate 15 探针 R5→R6：`shared_borrow_mut_deref`、`shared_deref_assign`、`shared_param_borrow_mut_deref`、`mutmut_shared_borrow_mut_deref`、`immut_vec_param_borrow_mut_deref`、`double_deref_shared` 0→1（6 项）；其余 9 项保持；`%TEMP%\b9r6-probe`：G1/G4/H1/H2/H3/H5/H11/I6 0→1；I2 1→1（R5 已拒）；H6–H10/I1/I3/I5 0→0；G2/G3/G6/G7/G8/G10/I4 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 810.9s/1867/0/6/146+QEMU 8/8；CI `51972248274` success 4/4（API 核验）；回填 `25e428a3` docs-only；borrow 135；测试 1867（8 允+7 拒 `shared_ref_deref_borrow_fp_closed`）；范围 l-hir/src/check.rs+borrow；无其它 crates/C+4/C+3/C+2；IR-82 登记 D244 `a8913b7c`。
- 边界/诚实：R6 保守收口 H1/H2/H3/H5/H11/I6+G1/G4；`&mut &W`/`&Vec`/不可写 Vec 下标纳入；owned/`&mut W`/数组/元组/`&mut Vec`/引用槽 `*sr` 保持允；array X3/X4 仍 FP（→R7+）；R6 无其它新 P0/IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R6 gate 1867/1867 含 borrow 135；verify `bdf438a5` 覆盖 0 diff + B7 66 一项 reject→reject 诊断变化、分类不变）**；I2 R5 已拒（D244 更正；R6 报告行过宽）；verify `bdf438a5` 与 P33f 对齐。

## 2. 判定 / 状态 / 待办

- **B9-R6 复核通过**；**IR-82 候选确认（P0；D244 OPEN；R6 保守收口；R7+ 根解析）**；建议 Lead 收口 IR-82→CLOSED_BY_REVIEW [P0]（据 D227/D230/D239/D243 先例；本报告不代签）；array X3/X4 保守 FP→B9-R7+；R7 WIP；R8–R10 待；v54；不预判 v55。
- **v54**：**82 发现；CLOSED_BY_REVIEW 65；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/82；P2 4：IR-28/29/35/38；P1 0）**；closed 66；P0 44/40 闭；P1 12；P2 26（17/2/3/4）；B9 6/40；B8 归档 29/40；B7 归档 29/40；R7 WIP；R8–R10 待。
- **C+4/D193–D244/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R6）；C+5=A；C+3/C+2 不动；D193–D244 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-96 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：Lead 收口 IR-82（本报告后补记）；B9-R7–R10 到齐/收口 → P33 批次复核；IR-82 R7+ 根解析；array X3/X4 保守 FP→B9-R7+；新 P0 候选逐项（先报 Lead、不自行关闭）；R7+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 2A. 补记（2026-12-27 00:2x；D246 收口）

- **Lead 已收口 IR-82（D246 `45943429`）**：**IR-82 → CLOSED_BY_REVIEW [P0]**（B9-R6 `0ca19b69`/回填 `25e428a3` 保守收口；verify `bdf438a5`；independent P33f `9376e426`；H1/H2/H3/H5/H11/I6 改拒；I2 R5 已拒更正；array X3/X4 FP→B9-R7+；B7 66 诊断变化分类不变）。
- **v55 更新**：82 发现；**CLOSED_BY_REVIEW 66**；CWL 1；FIXED 4；PARTIAL 4；**OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；**closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；B9-R6 收口 6/40；B9-R7 WIP；R8–R40 待；不预判 v56；不发布/P0 不 waiver/L2；全量重扫边界（0 diff=verify；不归 independent）已记；**独立 P33f 结论不变；IR-82 关闭与记录一致；R7–R10 待批。**

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33f；task-92）：B9-R6 复核**通过**；IR-82 候选确认（D244 OPEN [P0]；R6 保守收口；建议 Lead 收口→CLOSED_BY_REVIEW）；I2 R5 已拒更正；array X3/X4 保守 FP→B9-R7+；v54 82/OPEN 8（P0 4：IR-01/02/03/82；P2 4；closed 66；P0 44/40）；B9 6/40；B8 归档 29/40；B7 归档 29/40；R7 WIP；R8–R10 待；不预判 v55；C+4 冻结/D178；C+5=A；D193–D244 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38/82。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R7+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
