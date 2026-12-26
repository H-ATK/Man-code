# 独立评审 P33j：B9-R10 单元复核——**B9-R10 通过（无关根实参 G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6 FP 收口；无新 FN；无新 IR；NLL 死亡借用根仍 FP→B9-R11+）**；B9 10/40；v55（不预判 v56）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R10 `9131995e`/回填 `50c6e1aa`**（门 799.3s/1872/0/6/146+QEMU 8/8；CI `51984219172` success 4/4；borrow 140；verify `6a0d9dcd` 44/44；B9 10/40；v55）；P33 = B9 R1–R10（task-92）；R1–R9 已复核；R10 本单元 = P33 收尾轮；不预判 v56；不碰 B9-R11+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33j；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R10 复核通过（无关根实参 FP 收口；无新 FN/IR）**：`9131995e`（`crates/l-mir/src/lower.rs`+borrow；`scan_fn_borrows` 函数级借用根扫描 `HashMap<u32,usize>`+`borrow_scan_disabled`；`plain_ok`：非接收者根、非引用/指针、借用全部发生在当前调用实参内；未支持表达式（match/closure/asm/format 等）→ 回退 R9 保守）；**G1 `a[0].r.bump(o.i)`、G4 `v[0].r.bump(o.i)`、G5 `a[0].r.bump(a[0].r.b+o.i)`、G8b `a[0].r.add_mut(&mut o2)`、G9b `v[0].r.add_mut(&mut o2)`、G10 `o.i+1`、G11 另一数组 `av[0].r.b`、G12 `&mut *av[0].s`、G13 `o.r.a`、FN5/FN6 R9 拒（FP）→R10 允**（R10 gate 46 探针 16 项 1→0；`%TEMP%` A_G1/G4/G5/G8b/G9b/G10–G13/F_FN5/F_FN6 1→0；Rust G1/G4/G5/G8b/G9b/G11/G12 = 0）；保持拒 X1/X2/X5/X6/X7（被容器初始化借用根；Rust E0503）、D13/X1s（E0503）、`p.b+o.i`、Vec X1–X7、AR3/AR15（E0499）；**NLL 死亡借用根 FP→R11+**：F_FN2/F_FN3（`o` 不再使用→NLL 释放 `o.r` 对 `p` 借用）、`let x=&o; a[0].r.bump(o.i)`（x 死亡）、`o2.bump(1); a[0].r.bump(o2.a)`（方法借用结束）——R10 以「曾借用」上界保守拒（Rust 允；FP，非新 FN）；R9 放宽实参教训（P-261）避免；**R10 无新 FN/无新 IR**；测试 1872（`receiver_scope_and_loop_control_matrix` 11 允+13 拒；`unrelated_root_args_allowed_and_liveness_fp_boundary` 12 允+5 拒）；borrow 140/1872；R-12 11/11；gate 46 探针（16 变化）+`%TEMP%` A_G/F_FN/R_X/R_VX/R_AR+Rust；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `51984219172` success 4/4；门 799.3s/1872+QEMU 8/8；evidence 1876/1872/6/1870；verify `6a0d9dcd` 44/44、R9 5 项预期 diff（G1/G4/G5/G8b/G9b）、R8..R1/B8/B7 0 diff。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 10/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R10**）；C+5=A；D193–D251 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 verify 完成 6a0d9dcd）；verify task-89（repair zip；不属 P33）；docs task-96/97/98 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：P33 终稿（B9 R1–R10）见 `independent-review-p33-final-b9-r1-r10-2026-12-27.md`；R11+ 待 Lead（新 P0 候选先报 Lead、不自行关闭）；NLL 死亡借用根 FP→B9-R11+；verify/docs 对齐；不预判 v56。

## 1. B9-R10 独立复核

| 用例 | B9-R9 | B9-R10 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| G1 `a[0].r.bump(o.i)`；G4 `v[0].r.bump(o.i)`；G5；G8b/G9b `add_mut(&mut o2)`；G10–G13；FN5/FN6 | 拒（FP） | **允** | 0 | **无关根实参收口** |
| X1/X2/X5/X6/X7；D13/X1s；`p.b+o.i`；Vec X1–X7；AR3/AR15 | 拒 | 拒 | E0503/E0499/E0502 | 保持 |
| **F_FN2/F_FN3；dead shared；dead method** | 拒 | 拒（**FP**） | 允 | **→B9-R11+（NLL 死亡根）** |
| T3/T4/O3/O6/V1–V3/Q1/Q3–Q7/MA11 | 拒 | 拒 | 拒 | 保持 |
| T1/T2/O1/O2/O4/O5/U1/U3/MA9/MA10/Q2；R7–R9 允用例 | 允 | 允 | 0 | 保持 |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R10 gate 46 探针 R9→R10：16 项 1→0（`g1`/`g4`/`g5`/`g8b`/`g9b`/`g10`/`g11`/`g12`/`g13`、`fn5`/`fn6`、`unrelated_mut_arg`/`unrelated_scalar_arg`/`unrelated_scalar_binary`、`vec_unrelated_mut_arg`/`vec_unrelated_scalar_arg`）；`fp_dead_method`/`fp_dead_shared`/`fp_owner_dead_mut`/`fp_owner_dead_read` 1→1；`borrowed_root_mixed`、`mutvec_*`、`nested_array_*`、`struct_*`、`tuple_*`、`loop_*` 保持；`%TEMP%\b9r10-probe`：A_G1/G4/G5/G8b/G9b/G10–G13/F_FN5/F_FN6 1→0；F_FN2/F_FN3 1→1；R_X*/R_VX*/R_AR3/AR15/R_D13/R_G_borrowed* 1→1；R-12 11/11。
- 门/CI/回填/范围：门尝试1 799.3s/1872/0/6/146+QEMU 8/8；CI `51984219172` success 4/4（API 核验）；回填 `50c6e1aa` docs-only；borrow 140；测试 1872（新增 2 测试；R9 五例旧 FP 拒绝改允）；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：R10 修 G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6；X1/X2/X5/X6/X7/D13/Vec/AR3/AR15 保持拒；无新 FN（P-261 教训；未支持表达式回退 R9 保守）；**NLL 死亡借用根 FP→R11+**（F_FN2/F_FN3/dead shared/dead method）；R7–R9 其它边界保留；R10 无新 P0/IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；verify `6a0d9dcd` 报告 44/44、R9 5 项预期 diff、R8..R1/B8/B7 0 diff）**；B7 66 诊断变化（D245/D246 verify；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R10 复核通过**；无关根实参 FP 收口；无新 FN/IR；NLL 死亡借用根 FP→B9-R11+；B9 10/40；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 10/40；B8 归档 29/40；B7 归档 29/40。
- **C+4/D193–D251/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R10）；C+5=A；C+3/C+2 不动；D193–D251 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 verify 完成 6a0d9dcd）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-96/97/98 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：P33 终稿（B9 R1–R10）；R11+ 待 Lead；NLL 死亡借用根 FP→B9-R11+；新 P0 候选逐项（先报 Lead、不自行关闭）；R11+ WIP/锁不碰；verify/docs 对齐。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33j；task-92）：B9-R10 复核**通过**；无关根实参 FP 收口；无新 FN/IR；NLL 死亡借用根 FP→B9-R11+；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 10/40；B8 归档 29/40；B7 归档 29/40；不预判 v56；C+4 冻结/D178；C+5=A；D193–D251 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R11+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
