# 独立评审 P33b：B9-R2 单元复核——**B9-R2 通过（嵌套重借用字段续借豁免 FP；无新 IR；S7e/S7f 更正）**；array X3/X4 仍 FP→B9-R3+；B9 2/40；R3 WIP；v49 不变（不预判 v50）（2026-12-26 22:3x–22:5x；D234–D236）

> 角色：独立评审 AI `independent-review`（task-92；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：B9 R1–R40；B9-R2 `7fa90759`/回填 `e958ce17`（门 827.5s/1863/0/6/146+QEMU 8/8；CI `51961728155` success 4/4；borrow 131；B9 2/40；R3 WIP）；P33 = B9 R1–R10（task-92）；R1 已复核（P33a）；R2 本单元；R3–R10 待；不预判 v50；不碰 B9-R3+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P33b；不代签/不发布/P0 不 waiver/L2）**：
> - **B9-R2 复核通过**：`7fa90759`（嵌套重借用 `r2=&mut *r`：B7-R3 同字段续借豁免 `[Field f, Deref]`；B9-R1 边界 FP；**无新 P0/IR**）；**S7 `r2.b+p.b`、S7b `r2.b+q.b`、S7c `r3=&mut *r2` R1 拒→R2 允**（3 探针；Rust 0）；S7d `...; r.a`/S7g `...; w.s.b` 保持拒（Rust E0503）；B7-R3 容器整体借用保持拒；**S7e/S7f（数组元素嵌套重借用）在 B9-R1 已允（探针 0→0；R2 报告把 S7e/S7f 列为 R1 拒→R2 允过宽，更正）**；S1–S6/S8/S9 保持允；**array X3/X4 仍拒（保守 FP；Rust 允；→B9-R3+）**；Vec X3/X4 非 FP；测试 5 允+2 拒；borrow 131/1863；R-12 11/11；B8/B9 gate 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51961728155` success 4/4；门 827.5s/1863+QEMU 8/8；evidence 1867/1863/6/1861。
> - **无新 IR/残留**：array X3/X4 仍为已知保守 FP（Rust 允、Man 拒；非 P0；→B9-R3+）；S7 已修（R2）；S7e/S7f R1 已允（更正）；B9-R2 无其它新 P0；IR-78/IR-79 保持 CLOSED；**v49 保持：79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 41/38 闭**；**B9 2/40**；B8 归档 29/40；B7 归档 29/40；P32 归档 `91d2d834`/verify `f1df908c`（R22–R29；R30–R31 未跑；task-90 完成）；R3 WIP；R4–R10 待；不预判 v50；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R2**）；C+5=A；D193–D236 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **待办**：B9-R3–R10 到齐/收口后加入 P33 批次复核（每轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围；新 P0 候选先报 Lead、不自行关闭；通过且 Lead 登记后按实际关闭/v50+；不预判）；array X3/X4→B9-R3+；R3+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 1. B9-R2 独立复核

| 用例 | B9-R1 | B9-R2 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|
| S7 `r2.b+p.b`；S7b `r2.b+q.b`；S7c `r3=&mut *r2` | 拒（FP） | **允** | 0 | B9-R2 修 |
| S7d `...; r.a`；S7g `...; w.s.b` | 拒 | 拒 | E0503 | 保持 |
| B7-R3 容器整体借用 vs 元素借用 | 拒 | 拒 | 拒 | 保持 |
| S7e/S7f 数组元素嵌套重借用 | 允 | 允 | 0 | **R1 已允（报告行更正）** |
| S1–S6/S8/S9 | 允 | 允 | 0 | 保持 |
| **array X3/X4** | 拒 | 拒（**保守 FP**） | 0 | **→B9-R3+** |
| Vec X3/X4 | 拒 | 拒（非 FP） | E0502/E0499 | 保持（D231） |
| R-12 | 11/11 | **11/11** | — | — |
- 探针：R2 gate 7 探针 B9-R1→R2：`nested_reborrow_root/other_root`、`triple_nested_reborrow` 1→0；`nested_then_r_used`/`nested_then_w_used` 1→1；array_nested 0→0；`%TEMP%\b9r2-probe` S7/S7b/S7c 1→0；S7d/S7g 1→1；S7e/S7f 0→0；B8/B9 gate 探针 0 diff；R-12 11/11。
- 门/CI/回填/范围：门尝试1 827.5s/1863/0/6/146+QEMU 8/8；CI `51961728155` success 4/4（API 核验）；回填 `e958ce17` docs-only；borrow 131；测试 1863（5+2 `nested_reborrow_field_reborrow_allowed`）；范围仅 check.rs+borrow；无其它 crates/C+4/C+3/C+2。
- 更正：**R2 报告 §1/§3/§4 把 S7e/S7f（数组元素嵌套重借用）列为 B9-R1 拒→B9-R2 允；B9-R1 探针已允（0→0）**；实际 R2 变化为 S7/S7b/S7c（+三重嵌套）；S7e/S7f 仍作测试项（R2 测试 5 允含 S7e/S7f；R1 已允）；P33 终稿/台账建议同步更正。

## 2. 判定 / 状态 / 待办

- **B9-R2 复核通过**（FP 修复；无新 P0/IR）；S7e/S7f 报告行更正；array X3/X4 保守 FP→B9-R3+；R3 未审/未触碰；R4–R10 待；v49 不变；不预判 v50。
- **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；B9 2/40；B8 归档 29/40；B7 归档 29/40；R3 WIP；R4–R10 待。
- **C+4/D193–D236/verify/docs/repair**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R2）；C+5=A；C+3/C+2 不动；D193–D236 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（B8 R29 完成 f1df908c；B9-R1 完成 680605c7；B9 R2–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **待办**：B9-R3–R10 到齐/收口 → P33 批次复核；array X3/X4 保守 FP→B9-R3+；新 P0 候选逐项（先报 Lead、不自行关闭；通过且 Lead 登记后按实际关闭/v50+；不预判）；R3+ WIP/锁不碰；verify/docs 对齐；P33 终稿待 R1–R10。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P33b；task-92）：B9-R2 复核**通过**；无新 P0/IR；S7e/S7f 报告行更正；array X3/X4 保守 FP 候选 B9-R3+；v49 不变；不预判 v50；B9 2/40；B8 归档 29/40；B7 归档 29/40；P32 归档 `91d2d834`/verify `f1df908c`（R22–R29；R30–R31 未跑；task-90 完成）；C+4 冻结/D178；C+5=A；D193–D236 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R3+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
