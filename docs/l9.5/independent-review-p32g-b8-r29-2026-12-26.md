# 独立评审 P32g：B8 R29 单元复核——**R29 通过（重借用局部祖先事实剥离 FP；无新 IR；Q7 更正）**；array X3/X4 保守 FP→R30+；R30–R31 待；v49 不变（不预判 v50）（2026-12-26 20:5x–21:1x；D219–D232）

> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D232 R28 收口/v49（79/OPEN 7；B8 28/40）；R29 `78d71113`/回填 `00fd1cdf`（门 928.0s/1861/0/6/146+QEMU 8/8；CI `51950369896` success 4/4；B8 29/40=72.5%）；P32 = B8 R22–R31（R22–R28 已复核 P32a–P32f；R29 本单元；R30–R31 待）；不预判 v50；不碰 R30+ WIP/锁。
> **结论（P32g；不代签/不发布/P0 不 waiver/L2）**：
> - **R29 复核通过**：`78d71113`（重借用局部 `r=&mut *w.r` 后二元/调用/聚合读根：祖先事实剥离 FP 修复；**无新 P0/IR**）；**R1 `r.b+p.b`、R5 `f(r.b,p.b)`、R6 `(r.b,p.b)` R28 拒→R29 允**（3 gate 探针；`%TEMP%` Q4 同 1→0）；R2 `...; w.s.b`/R3 `...; w.r.a`/R4 `...; r.a`/R7 `p.b+r.b` 保持拒（Rust E0503）；**Q7 `let r=&mut *v[0].r; r.b+p.b` 在 R28 已允（探针 0→0；R29 报告把 Q7 列为 R28 拒→R29 允过宽，更正）**；Z3/Z4 保持允；array X3/X4 保持拒（保守 FP；Rust 允；→R30+）；Vec X3/X4 非 FP（D231；Rust E0502/E0499）；测试 4 允+4 拒；borrow 129/1861；R-12 11/11；B8 R1–R28 gate 探针 0 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51950369896` success 4/4；门 928.0s/1861+QEMU 8/8；evidence 1865/1861/6/1859。
> - **无新 IR/残留**：array X3/X4 仍为已知保守 FP（Rust 允、Man 拒；非 P0；候选 R30+）；Q7 已允（R28）；R29 无其它新 P0；IR-78/IR-79 保持 CLOSED；**v49 保持：79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 41/38 闭**；B8 29/40=72.5%；B7 归档 29/40；R30 WIP；R31 待；不预判 v50；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29**）；C+5=A；D193–D232 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91（R29 待补）；verify task-89（repair zip；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：R30–R31 到齐/收口后加入 P32 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选逐项；通过且 Lead 登记后按实际关闭/v50+；不预判）；array X3/X4 保守 FP→R30+；R30+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 1. R29 独立复核

| 用例 | R28 | R29 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| R1 `let r=&mut *w.r; r.b+p.b`；R5 `f(r.b,p.b)`；R6 `(r.b,p.b)` | 拒（FP） | **允** | 0 | R29 修 |
| R2 `...; w.s.b`；R3 `...; w.r.a`；R4 `...; r.a`；R7 `p.b+r.b` | 拒 | 拒 | E0503 | 保持 |
| Q7 `let r=&mut *v[0].r; r.b+p.b` | 允 | 允 | 0 | **R28 已允（报告行更正）** |
| Z3/Z4 | 允 | 允 | 0 | 保持 |
| array X3/X4 | 拒 | 拒（**保守 FP**） | 0 | **R30+** |
| Vec X3/X4 | 拒 | 拒（**非 FP**） | E0502/E0499 | 保持（D231） |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R29 gate 8 探针 R28→R29：R1/R5/R6（`reborrow_local_*`）1→0；R2/R3/R4/R7 1→1；`vec_reborrow_local_bin_root_allowed`（Q7）0→0；`%TEMP%\b8r29-probe` R1/R5/R6/Q4 1→0、R2/R3/R4/R7/Q2/Q6 1→1、Q7 0→0、Q1/Q3/Q5/Q8 0→0；B8 R1–R28 gate 探针 0 diff；B7 255 探针 0 diff；R-12 11/11。
- 门/CI/回填/范围：门尝试1 928.0s/1861/0/6/146+QEMU 8/8；CI `51950369896` success 4/4（API 核验）；回填 `00fd1cdf` docs-only；borrow 129；测试 1861（4+4 `reborrow_local_ancestor_strip_allowed`）；范围仅 check.rs+borrow；无其它 crates/C+4/C+3/C+2。
- 更正：**R29 报告 §3/§5 把 Q7（Vec 重借用局部 `r=&mut *v[0].r; r.b+p.b`）列为 R28 拒→R29 允；R28 探针已允（0→0）**；实际 R29 变化为 R1/R5/R6（+Q4 探针）；Q7 仍作为测试项（R29 测试 4 允含 Q7；Q7 在 R28 已允）；P32 终稿/台账建议同步更正。

## 2. 判定 / 状态 / 待办

- **R29 复核通过**（FP 修复；无新 P0/IR）；Q7 报告行更正；array X3/X4 保守 FP→R30+；R30 未审/未触碰；R31 待；v49 不变；不预判 v50。
- **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；B8 29/40；B7 归档 29/40；R30 WIP；R31 待。
- **C+4/D219–D232/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29）；C+5=A；C+3/C+2 不动；D193–D232 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91（R29 待补；R30–R31 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P32）；docs task-84/87 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：R30–R31 到齐/收口 → P32 批次复核；array X3/X4 保守 FP→R30+；新 P0 候选逐项（待 Lead 登记后按实际关闭/v50+；不预判）；R30+ WIP/锁不碰；verify/docs 对齐；P32 终稿待 R22–R31。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P32g；task-90）：B8 R29 复核**通过**；无新 P0/IR；Q7 报告行更正；array X3/X4 保守 FP 候选 R30+；v49 不变；不预判 v50；B8 29/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D232 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B8 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；R29 独立 worktree/`%TEMP%`；CI 只读 API）；B8 R30+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
