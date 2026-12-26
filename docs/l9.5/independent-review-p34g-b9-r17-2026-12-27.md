# 独立评审 P34g：B9-R17 单元复核——**B9-R17 通过（字段引用链兄弟区 `&mut`：`sa.w.r.add_mut(&mut *sa.arr[0].r)` 与反向/`w.s`/`arr[0].s` 放行；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；无新 IR）**；B9 17/40；R18 WIP；v55（不预判 v56）（2026-12-27 05:0x–05:1x；D234–D267）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R17 `7b9c9458`/回填 `525485c7`**（门尝试1 771.4s/1879/0/6/146+QEMU 8/8 PASSED；CI `52007057496` success 4/4 attempt1；borrow 147；B9 17/40；**R18 WIP**）；R17 本单元；R18–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34g；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R17 复核通过（字段引用链兄弟区 `&mut` FP 收口；无新 P0/IR）**：`7b9c9458`（`crates/l-borrow/src/lib.rs`+`check.rs`+borrow；`Borrow` 增 `origin: Vec<Segment>`（祖先→被引用点路径，Deref 前）；事实解析 `hb` 分支 `b.origin=b.path[..dpos].to_vec()`；B7-R3 条件增 `origin_disjoint`：新借用 `path.first()` 与既有事实 `origin.first()` 均为 `Field` 且字段名不同 → 不同字段兄弟区，不冲突；否则按原 B7-R3）：**R16 拒（FP）→R17 允**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`、`&mut *sa.arr[0].s`、`sa.arr[0].r.add_mut(&mut *sa.w.r)`、`&mut *sa.w.s`、`sa.w.r.add_mut(&mut *sa.w.s)`、`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)`（2 gate 探针 1→0；Rust 0）；**保持允**：`sa.arr[0].r.add_mut(&mut *sa.arr[2].r)` 越界非本、`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（R15）、`sa.w.r.bump(sa.arr[0].r.b)`/反向；**保持拒**：`sa.w.r.add_mut(&mut *sa.w.r)`（E0499 同字段）、`sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499 同元素）、`add_mut(&mut *sa.arr[1].r)`（E0499 跨索引）、`bump(p.b)`（E0503）、`sa.w.r.bump(p3.b)`（E0503）、`sa.w.r.add_mut(&mut p3)`（E0499）；**B7-R3 容器整体借用/替换保持**（`&sv`/`&sv.v`/`sv.v=…`/`sv=…`）；B9-R2 S7/S7d/S7g 保持；**本轮未发现新 FP**；无新 FN/IR；测试 9 允+6 拒；borrow 147/1879；R-12 11/11；R17 gate 15 探针（2 变化）+`%TEMP%` b9r17-probe+Rust；范围 **`l-borrow/src/{lib.rs,check.rs}`+borrow**；回填 docs-only；CI `52007057496` success 4/4 attempt1；门 771.4s/1879+QEMU 8/8；evidence 1883/1879/6/1877。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 17/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R18 WIP；R19–R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R17**）；C+5=A；D193–D267 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R17 verify 待）；docs task-102；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R17 到齐后交叉；R18–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；P34 终稿待 R20。

## 1. B9-R17 独立复核

| 用例 | B9-R16 | B9-R17 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| `sa.w.r.add_mut(&mut *sa.arr[0].r)`/`&mut *sa.arr[0].s`；`sa.arr[0].r.add_mut(&mut *sa.w.r)`/`&mut *sa.w.s`；`sa.w.r.add_mut(&mut *sa.w.s)`；`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)` | 拒（FP） | **允** | 0 | **字段引用链兄弟区放行** |
| `sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（R15）；`sa.w.r.bump(sa.arr[0].r.b)`/反向（R14/R15） | 允 | 保持允 | 0 | 保持 |
| 同字段 `w.r→w.r`（E0499）；同元素（E0499）；跨索引（E0499）；`sa.w.r.bump(p3.b)`（E0503）；`sa.w.r.add_mut(&mut p3)`（E0499）；`sa.arr[0].r.bump(p.b)`（E0503） | 拒 | 保持拒 | E0499/E0503 | 保持 |
| B7-R3 容器整体借用/替换（`&sv`/`&sv.v`/`sv.v=…`/`sv=…`）；S7/S7d/S7g；R11–R16 | 保持 | 保持 | 一致 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R17 gate 15 探针 R16→R17：`w_mut_arr_allowed`、`w_mut_arr_s_allowed` 1→0（2）；`arr_mut_other/same`、`arr_mut_self`、`borrowed_p`、`w_mut_root_p3`、`w_mut_w_r`、`w_root_p3` 1→1；`arr_bump_w`、`arr_mut_arr2`、`arr_mut_arr_s`、`arr_mut_w`、`arr_mut_w_s`、`w_bump_arr`、`w_mut_w_s` 0→0；`%TEMP%\b9r17-probe`：A17_w_mut_arr/A17_w_mut_arr_s 1→0；A17_arr_bump_w/arr_mut_arr2/arr_mut_arr_s/arr_mut_w/arr_mut_w_s/w_bump_arr/w_mut_w_s 0→0；R17_arr_mut_other/arr_mut_self/borrowed_p/w_mut_arr_root_p3/w_mut_w_r/w_mut_w_r_same_pair/w_root_p3 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 771.4s/1879/0/6/146+QEMU 8/8 PASSED；CI `52007057496` success 4/4 attempt1（API 核验）；回填 `525485c7` docs-only；borrow 147；测试 1879；范围 **`l-borrow/src/{lib.rs,check.rs}`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：字段引用链兄弟区 `&mut` 放行（origin 首字段不同）；同字段/同元素/跨索引/借根/w 根读保持拒（Rust E0499/E0503 对齐）；B7-R3 容器整体借用保持；本轮未发现新 FP；无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R17 gate 1879/1879 含 borrow 147；verify 待）**；B7 66 诊断变化（D245/D246；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R17 复核通过**；字段引用链兄弟区 `&mut` FP 收口；本轮未发现新 FP；R18 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 17/40；B8 归档 29/40；B7 归档 29/40；R18 WIP；R19–R20 待。
- **C+4/D193–D267/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R17）；C+5=A；C+3/C+2 不动；D193–D267 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R17 verify 待）；docs task-102；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R17；R18–R20 到齐/收口 → P34 批次复核；新 P0 候选逐项（先报 Lead、不自行关闭）；R18+ WIP/锁不碰；P34 终稿待 R20。

## 2A. 更正（2026-12-27 06:3x；verify R16–R19 批次 `3bb9b12a`）

- **R17 报告/D268 与 P34g 表格「R16 拒→R17 允」过宽**：R17 将 `sa.arr[0].r.add_mut(&mut *sa.w.r)`、`sa.w.r.add_mut(&mut *sa.w.s)`、`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)` 等列为「R16 拒→R17 允」；verify R16–R19 矩阵显示 `arr→w`、`w→w.s`、`arr→arr.s` 在 **R16 已允**（R17 初跑 22/26，4 violations，改标 allow 后 26/26）；**R16→R17 实际修复仅 `w→arr`、`w→arr.s`**。
- **本评审 P34g 的偏差**：P34g 表格/R 列表沿用了 R17 报告的过宽表述；但 P34g 自身 R17 gate 探针实测已显示 `arr_mut_w`、`w_mut_w_s`、`arr_mut_arr_s` 为 **0→0**、仅 `w_mut_arr`/`w_mut_arr_s` 为 **1→0**——本应据此界定「实际修复仅 w→arr/w→arr.s」；现按 verify 更正。
- **结论不变**：R17 实质修复（`w→arr` `&mut` FP 收口）有效；`arr→w`/`w→w.s`/`arr→arr.s` R16 已允（非 R17 修复）；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP；无新 FN/IR；R17 复核通过维持（D268 口径按 verify 更正）。R18/R19 Rust 探针更正（P34h/P34i 已记录）与 verify 一致。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34g；task-99）：B9-R17 复核**通过**；字段引用链兄弟区 `&mut` FP 收口；本轮未发现新 FP；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 17/40；B8 归档 29/40；B7 归档 29/40；R18 WIP；R19–R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D267 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R18+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
