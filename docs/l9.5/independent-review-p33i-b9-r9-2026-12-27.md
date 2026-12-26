# 独立评审 P33i：B9-R9 单元复核——**B9-R9 通过（字段读下标无关根 `a[o.i]` 放行；D13 更正非 FP=E0503 对齐；无新 IR；无关根实参仍 FP→B9-R10+）**；B9 9/40；R10 WIP；v55（不预判 v56）（2026-12-27 01:1x–01:3x；D234–D250）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R9 `034556fa`/回填 `9c3a72df`**（门 781.0s/1870/0/6/146+QEMU 8/8；CI `51981052868` success 4/4；borrow 138；B9 9/40；**R10 WIP**）；P33 = B9 R1–R10（task-92）；R1–R8 已复核；R9 本单元；R10 待；不预判 v56；不碰 B9-R10 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33i；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R9 复核通过（字段读下标无关根放行；D13 分类更正；无新 P0/IR）**：`034556fa`（`crates/l-mir/src/lower.rs`+borrow；`idx_expr_ok` 新增标量字段读下标：`Field`→`ty_is_scalar && index_place_ok(base)`；`index_place_ok` 限字段/下标/解引用链+安全索引；`place_parts` 字段读下标占位；实参规则保持 R8 保守）；**G2 `a[o.i].r.bump(a[0].r.b+1)`、G3 `a[o.i].r.add_mut(&mut *a[0].s)`、G6 `a[0].r.bump(a[o.i].r.b+1)` R8 拒（FP）→R9 允**（3 gate 探针 1→0；Rust 0）；**G7 `a[o.i].r.bump(1)` R8 已允（探针 0→0；更正：非 R9 变化；R9 报告把它列 R8 拒/允不一致，实测 R8 已允）**；**D13 `a[p.a].r.bump(a[0].r.b+1)` 与 Rust E0503 对齐（`p` 被 `a[0].r` 借用）→ 非 FP；R8/D249 分类更正为 FP 系误差；D13/X1s/X2i 保持拒**；保持拒 X1/X2/X5/X6/X7、Vec X1–X7、AR3/AR15、T3/T4/O3、V1–V3、Q1/Q3–Q7；**剩余保守 FP（Rust 允、Man 仍拒→B9-R10+）：G1 `a[0].r.bump(o.i)`、G4 `v[0].r.bump(o.i)`、G5 `a[0].r.bump(a[0].r.b+o.i)`、G8b `a[0].r.add_mut(&mut o2)`、G9b `v[0].r.add_mut(&mut o2)`**；R9 曾全面放宽实参→X1/X2/X5/X6/X7 变允（新 FN）已回退（报告 P-261；实测最终保持拒）；测试 4 允+9 拒；borrow 138/1870；R-12 11/11；R9 gate 14 探针（3 变化；G7 0→0）+`%TEMP%` G/X/AR/R_VX+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `51981052868` success 4/4；门 781.0s/1870+QEMU 8/8；evidence 1874/1870/6/1868。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 9/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R10 WIP；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R9**）；C+5=A；D193–D250 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：B9-R10 收口后加入 P33 批次复核（临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；**无关根实参 G1/G4/G5/G8b/G9b FP→B9-R10+**；R10 WIP/锁不碰；verify/docs 对齐；**P33 终稿待 R10（B9 R1–R10）**。

## 1. B9-R9 独立复核

| 用例 | B9-R8 | B9-R9 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| G2 `a[o.i].r.bump(a[0].r.b+1)`；G3 `&mut *a[0].s`；G6 `a[0].r.bump(a[o.i].r.b+1)` | 拒（FP） | **允** | 0 | **字段读下标（无关根）放行** |
| G7 `a[o.i].r.bump(1)` | **允** | 允 | 0 | **R8 已允（更正；非 R9 变化）** |
| **D13 `a[p.a].r.bump(a[0].r.b+1)`；X1s/X2i** | 拒 | 拒 | E0503 | **E0503 对齐；非 FP（分类更正）** |
| G1 `a[0].r.bump(o.i)`；G4 `v[0].r.bump(o.i)`；G5 `a[0].r.bump(a[0].r.b+o.i)`；G8b/G9b `add_mut(&mut o2)` | 拒 | 拒（**FP**） | 0 | **→B9-R10+** |
| X1/X2/X5/X6/X7；Vec X1–X7；AR3/AR15；T3/T4/O3；V1–V3；Q1/Q3–Q7 | 拒 | 拒 | E0503/E0499/E0502 | 保持（R9 放宽后回退） |
| R7 X3/X4/AR4/AR5/AR9/AR10/AR16；R8 D1–D4/D6/D8/D9/D12；Z3/Z4；零实参 | 允 | 允 | 0 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R9 gate 14 探针 R8→R9：`field_index_arg_allowed`、`field_index_mut_other_allowed`、`field_index_self_read_allowed` 1→0（3 项）；`field_index_scalar_arg_allowed` 0→0（G7 R8 已允）；`d13_borrowed_root`、`field_index_borrowed_mut`、`field_index_borrowed_root`、`field_index_q_borrowed_root`、`field_index_scalar_borrowed_root`、`fp_unrelated_mut_arg`、`fp_unrelated_scalar_arg`、`fp_unrelated_scalar_binary`、`fp_vec_unrelated_mut_arg`、`fp_vec_unrelated_scalar_arg` 1→1；`%TEMP%\b9r9b-probe`/`b9r9-probe`：A_G2/A_G3/A_G6 1→0；A_G7 0→0；A_G1/A_G4/A_G5/A_G8/A_G8b/A_G9/A_G9b 1→1；R_X1/X1s/X2/X2i/X5/X6/X7、R_VX1–VX7、R_D13 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 781.0s/1870/0/6/146+QEMU 8/8；CI `51981052868` success 4/4（API 核验）；回填 `9c3a72df` docs-only；borrow 138；测试 1870（4 允+9 拒 `field_index_unrelated_root_allowed_borrowed_root_rejected`；旧 `b9r8_field_index_conservative_rejected` 改名 `b9r9_field_index_borrowed_root_rejected`）；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：无关根字段读下标 G2/G3/G6 允；被借用根字段读 D13/X1s/X2i 拒（E0503 对齐）；无关根实参 G1/G4/G5/G8b/G9b 仍保守 FP→R10+；X1/X2/X5/X6/X7、Vec、AR3/AR15 等保持拒（R9 曾放宽实参→新 FN 已回退）；**D13 分类更正（非 FP；R8/D249 误差）**；**G7 更正（R8 已允；非 R9 变化）**；R9 无新 P0/IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R9 gate 1870/1870 含 borrow 138）**；B7 66 诊断变化（D245/D246 verify；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R9 复核通过**；字段读下标无关根放行；D13 更正非 FP；无关根实参 FP→B9-R10+；R10 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 9/40；B8 归档 29/40；B7 归档 29/40；R10 WIP。
- **C+4/D193–D250/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R9）；C+5=A；C+3/C+2 不动；D193–D250 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：B9-R10 到齐/收口 → P33 批次复核与终稿（B9 R1–R10）；无关根实参 FP→B9-R10+；新 P0 候选逐项（先报 Lead、不自行关闭）；R10 WIP/锁不碰；verify/docs 对齐。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33i；task-92）：B9-R9 复核**通过**；字段读下标无关根放行；D13 更正非 FP（E0503 对齐）；G7 R8 已允更正；无关根实参 FP→B9-R10+；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 9/40；B8 归档 29/40；B7 归档 29/40；R10 WIP；不预判 v56；C+4 冻结/D178；C+5=A；D193–D250 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R10 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
