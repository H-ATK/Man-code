# 独立评审 P34a：B9-R11 单元复核——**B9-R11 通过（借用持有者 NLL 近似活跃性：死亡持有者借用 F_FN2/F_FN3/dead shared/dead method FP 收口；活跃共享借用仍 FP→B9-R12+；无新 IR）**；B9 11/40；R12 WIP；v55（不预判 v56）（2026-12-27 02:0x–02:4x；D234–D253）

> 角色：独立评审 AI `independent-review`（task-99；P34 = B9 R11–R20；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；**B9-R11 `25d6e991`/回填 `59f09965`**（门尝试1 约 807s/1873/0/6/146+QEMU 8/8；CI `51987157446` success 4/4；borrow 141；B9 11/40；**R12 WIP**）；R11 本单元；R12–R20 待；不预判 v56；不碰 WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P34a；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R11 复核通过（死亡持有者借用 FP 收口；无新 P0/IR）**：`25d6e991`（`crates/l-mir/src/lower.rs`+borrow；`scan_fn_borrows`→`PersistScan`：持久借用记录 + NLL 近似活跃性；持有者归属/`last_use`/`loop_used`；`plain_ok` 数组接收者用持有者活跃性、Vec 接收者保持 R10 全函数计数上界；未支持表达式→`borrow_scan_disabled`）；**F_FN2 `o=W(&mut p,…); a=…; a[0].r.bump(p.b)`、F_FN3 同 `&mut p`、dead shared（`let x=&o; a[0].r.bump(o.i)` x 未用）、dead method（`o2.bump(1); a[0].r.bump(o2.a)`）R10 拒（FP）→R11 允**（4 gate 探针 1→0；Rust 0）；**保持拒：`o` 活跃（`a[0].r.bump(p.b); let y=o.s.a`；Rust E0503）、`for i { a[0].r.bump(p.b) }`（E0503）、`p.b+o.i`、X1/X2/X5/X6/X7（E0503）、D13/X1s、Vec X1–X7、AR3/AR15（E0499）；R10 无关根实参 G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6 保持允**；**保守 FP→B9-R12+**：`let x=&o; a[0].r.bump(o.i); let y=x.i`（活跃共享借用；Rust 允；R11 活跃借用一律计→拒）、循环内持有者保守视作跨回边活跃、holder 路径级 liveness；**Vec 分支回退 R10 上界**（R11 曾因 Vec 用持有者活跃性→`mr[0].r.bump(p.b)`/Z11 变允，已修；R11 无新 FN）；测试 5 允+4 拒（`dead_borrow_holder_liveness_allowed_and_shared_live_fp_boundary`；R10 四例旧 FP 拒绝改允）；borrow 141/1873；R-12 11/11；R11 gate 9 探针（4 变化）+`%TEMP%` `b9r11b-probe` A_FN2/FN3/dead shared/dead method 1→0 + `b9r11-probe` Box/L 保持；范围 l-mir/lower.rs+borrow；回填 docs-only；CI `51987157446` success 4/4；门约 807s/1873+QEMU 8/8；evidence 1877/1873/6/1871。
> - **状态**：**v55 保持：82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 11/40**；B8 归档 29/40（P32 归档终稿 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R12 WIP；R13–R20 待；不预判 v56；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R11**）；C+5=A；D193–D253 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-100/101（R11 verify 待）；docs task-101；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：verify R11 到齐后交叉；R12–R20 随批复核（每轮构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭）；活跃共享借用 FP→R12+；R12+ WIP/锁不碰；P34 终稿待 R20。

## 1. B9-R11 独立复核

| 用例 | B9-R10 | B9-R11 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| F_FN2 `o=W(&mut p,…); a=…; a[0].r.bump(p.b)`；F_FN3 `&mut p`；dead shared（x 未用）；dead method | 拒（FP） | **允** | 0 | **死亡持有者借用收口** |
| `o` 活跃读；`for { a[0].r.bump(p.b) }`；`p.b+o.i`；X1/X2/X5/X6/X7；D13；Vec X1–X7；AR3/AR15 | 拒 | 拒 | E0503/E0499/E0502 | 保持 |
| 无关根实参 G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6；`for` 无关根 | 允 | 允 | 0 | 保持 |
| **活跃共享借用（x 后续使用）** | 拒 | 拒（**FP**） | 0 | **→B9-R12+** |
| R7–R10 全部允/拒；R-12 | 11/11 | **11/11** | — | — |
- 探针：R11 gate 9 探针 R10→R11：`dead_method_borrow`、`dead_owner_mut`、`dead_owner_read`、`dead_shared_borrow` 1→0（4）；`borrowed_root_mixed`、`for_borrowed_arg`、`for_unrelated_arg`（0→0）、`fp_live_shared_borrow`、`owner_alive_read` 保持；`%TEMP%\b9r11b-probe`：A_FN2/A_FN3/A_dead_method_borrow/A_dead_shared_unused 1→0；A_G1/A_G13/A_G8b/A_for_unrelated_arg 0→0；R_AR3/AR15/R_D13/R_VX1/2/3/5/R_X1/2/5/6/7/R_for_borrowed_arg/R_mixed/R_owner_alive/R_shared_used_after 1→1；`%TEMP%\b9r11-probe` Box/L 保持；R-12 11/11。
- 门/CI/回填/范围：门尝试1 约 807s/1873/0/6/146+QEMU 8/8（回填注记“约 807s”；verify 待）；CI `51987157446` success 4/4（API 核验）；回填 `59f09965` docs-only；borrow 141；测试 1873（5 允+4 拒；旧 4 例 FP 改允）；范围 **`l-mir/src/lower.rs`+borrow**；无其它 crates/C+4/C+3/C+2；无新 IR。
- 边界/诚实：死亡持有者借用 F_FN2/F_FN3/dead shared/dead method 允；活跃共享借用/循环内借用根/活跃 owner/`p.b+o.i`/X1/X2/X5/X6/X7/D13/Vec/AR3/AR15 保持拒；Vec 分支回退 R10 上界（避免 `mr`/Z11 漏计；已修）；R11 无新 FN/无新 IR；**全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；R11 gate 1873/1873 含 borrow 141；verify 待）**；B7 66 诊断变化（D245/D246 verify；分类不变）保持记录。

## 2. 判定 / 状态 / 待办

- **B9-R11 复核通过**；NLL 死亡持有者借用 FP 收口；活跃共享借用 FP→B9-R12+；R12 WIP；v55；不预判 v56。
- **v55**：**82 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 67；P0 44/41 闭；P1 12；P2 26（17/2/3/4）；B9 11/40；B8 归档 29/40；B7 归档 29/40；R12 WIP；R13–R20 待。
- **C+4/D193–D253/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R11）；C+5=A；C+3/C+2 不动；D193–D253 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-100/101（R11 verify 待）；docs task-101；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P34）；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：verify R11；R12–R20 到齐/收口 → P34 批次复核；活跃共享借用 FP→B9-R12+；新 P0 候选逐项（先报 Lead、不自行关闭）；R12+ WIP/锁不碰；P34 终稿待 R20。

## 2A. 补记（2026-12-27 02:3x；verify `930e2388` 与探针更正）

- **verify `930e2388`（P34/B9-R11；38/38；R10 2 项预期 diff=F_FN2/dead shared；R9..R1/B8/B7 0 diff）**：F_FN2/F_FN3/dead shared/dead method R10 拒→R11 允；owner alive（E0503）、loop（o 循环后仍活 E0503）、活跃共享借用（FP→R12+）、X1/X5/mix/AR3/D13/Vec X3 保持拒；G1/G8b/R9 G2/R7 X3/A1/loop 无关根允；Rust 19=8 拒+11 允；R11 无新 IR/无新 FN。
- **更正（verify 探针）**：初版 loop（o 死亡）Rust/R11 均允非拒→改为 o 循环后仍活复现拒；X1/X5/mix/D13 需 `p` 被 `a` 借用（否则 Rust 允）；已记，不影响 R11 结论。
- **对齐**：P34a 结论（R11 通过；死亡持有者借用收口；活跃共享借用 FP→R12+；无新 IR）不变；R12 WIP 未碰；v55 不变；不预判 v56；R12–R20 待。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P34a；task-99）：B9-R11 复核**通过**；死亡持有者借用 FP 收口；活跃共享借用 FP→B9-R12+；无新 P0/IR；v55 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 11/40；B8 归档 29/40；B7 归档 29/40；R12 WIP；R13–R20 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D253 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-100/101/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R12+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
