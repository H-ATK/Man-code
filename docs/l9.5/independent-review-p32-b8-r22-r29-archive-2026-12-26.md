# 独立评审 P32 终稿/归档注记：B8 R22–R29 归档复核（**R22–R29 通过；IR-78/IR-79 CLOSED；B8 归档 29/40；R30–R31 未跑；R29 verify 待补；v49 不变；不预判 v50**）（2026-12-26；D219–D235）

> 角色：独立评审 AI `independent-review`（task-90；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D234 用户 21:1x/21:55 重启 40 轮——**B8 归档 29/40（R1–R29 收口；R30–R40 未跑）**；新批 **B9 R1–R40**（B9-R1 `f2b1c0c0`/回填 `ed41b771`；门 943.3s/1862；CI `51953235872` success；borrow 130；B9-R2 WIP）；D235 恢复；P32 = B8 R22–R31；**按归档范围 R22–R29** 出终稿/归档注记（R30–R31 未跑；R29 verify 待补）；R29 verify 状态如实；不预判 v50；不碰 B9/R2+ WIP/锁；不代签/不发布/P0 不 waiver/L2。
> **结论（P32 终稿/归档；不代签/不发布/P0 不 waiver/L2）**：
> - **P32 归档范围复核通过（B8 R22–R29；8 轮）**：R22 `0b2b508c`（R21 残留 S6/R11 边界 FP；残余 C1–C3→R23）；R23 `57fa1a0d`（C1/C2/C3/C6 FP；C10 更正；C7 未覆盖记录）；R24 `61d953a9`（Vec 字段读 FP；**IR-78 候选**）；R25 `bfcb0c29`（**IR-78 保守收口**；Z3/Z4 保守 FP；D5 Rust E0503）；R26 `31282152`（数组字段读 FP；**IR-79 候选**；X3/X4 区分；A10 更正）；R27 `eae13d3c`（结构体/元组字段 Vec 读 FP）；R28 `298aac98`（Z3/Z4 标量实参 FP；Vec X3/X4 非 FP；array X3/X4 FP）；R29 `78d71113`（重借用局部祖先 FP；Q7 更正；array X3/X4 FP）。**逐轮临时构建/探针/Rust/回归/R-12/门/CI/回填/范围均核；无其它新 P0/IR。**
> - **IR**：**IR-78 → CLOSED_BY_REVIEW [P0]**（R24 发现；D224 OPEN；R25 `bfcb0c29` 保守收口；P32c `80b1e129`；D227/D230；D226 更正）；**IR-79 → CLOSED_BY_REVIEW [P0]**（R26 发现；D228 OPEN；R26 `31282152` 保守收口；P32d `4bafb40d`；D230；A10 更正）；P31 覆盖缺口（Vec 元素接收者）记录；P31/v45、P32c/v47 结论不变；R22–R29 无其它新 IR。
> - **R30–R31 未跑（B8 归档 29/40；R30–R40 未跑）**：不属 P32 归档范围；P32 按 R22–R29 归档；**不预判 v50**；**剩余已知 FP（不属新 IR）**：array X3/X4（Rust 允、Man 拒；R30+ 候选；B9 恢复后 B9-R2+）；S7 嵌套重借用（B9-R1 发现、仍 FP→B9-R2+）；Vec X3/X4 非 FP（D231）；Z3/Z4 已收口（R28）；Q7 已允（R28）。
> - **R29 verify 待补（如实）**：`78d71113`/回填 `00fd1cdf`；独立 P32g 已复核（`3fc06e4c`）；**verify 独立复核由 verify task-93（原 task-91）待补；本报告不代签 verify**；门 928.0s/1861；CI `51950369896` success；borrow 129。
> - **v49 保持**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64；P0 41/38 闭**；**B8 归档 29/40=72.5%（R1–R29 收口；R30–R40 未跑）**；B7 归档 29/40；**B9 1/40（R1 收口；R2 WIP）**；**不预判 v50**；C+4 冻结/D178（含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R29/B8 R1–R29**）；C+5=A；D193–D235 仅记录；教程 v0.3.2（254,082/`6f814e0a`）；verify task-91/93（R29 待补）；verify task-89（repair zip；不属 P32）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
> - **task-90 完成（P32 归档收尾）**：P32a–P32g + 本终稿/归档注记；R22–R29 复核；R30–R31 未跑；R29 verify 待补；完成后转 B9 P33（task-92；R1 先做；R2+ 按批）。

## 1. 归档范围 R22–R29 汇总

| 轮 | commit/回填 | 门/CI | borrow/测试 | 结论/IR/边界 |
|---|---|---|---|---|
| R22 | `0b2b508c`/`0cc293a6` | 尝试1 flake→尝试2 1086.1s/1853；CI `51927171521` success | 121/1853；4+4 | S6/S6d FP；C1–C3 残→R23；S6b/S6e 已在 R21 允（更正） |
| R23 | `57fa1a0d`/`14d14073` | 884.0s/1854；CI `51931952350` success | 122/1854；5+5 | C1/C2/C3/C6 FP；C10 更正；C7 未覆盖记录 |
| R24 | `61d953a9`/`d66a1d90` | 975.6s/1855；CI `51935210961` success | 123/1855；6+5 | V FP；**IR-78 候选**；W/D5 非 FP（D226） |
| R25 | `bfcb0c29`/`78a162c4` | 1059.0s/1856；CI `51937899340` success | 124/1856；7+12 | **IR-78 保守收口**；Z3/Z4 保守 FP；D5 Rust E0503 |
| R26 | `31282152`/`1976aece` | 1010.6s/1858；CI `51941099709` success | 126/1858；9+3、3+10 | 数组字段读 FP；**IR-79 候选**；A10 更正 |
| R27 | `eae13d3c`/`cccdeabd` | 1110.5s/1859；CI `51944234368` success | 127/1859；7+2 | 结构体/元组字段 Vec 读 FP；无新 IR |
| R28 | `298aac98`/`ba536795` | 941.6s/1860；CI `51947287062` success | 128/1860；10+11 | Z3/Z4 标量实参 FP；Vec X3/X4 非 FP；array X3/X4 FP |
| R29 | `78d71113`/`00fd1cdf` | 928.0s/1861；CI `51950369896` success | 129/1861；4+4 | 重借用局部祖先 FP；Q7 更正；array X3/X4 FP；**R29 verify 待补** |
- 全部轮：R-12 11/11；B8/B7 探针无 FN 回归；范围仅 `check.rs`/`l-mir/lower.rs`+`borrow_soundness`；回填 docs-only（R29 回填 `00fd1cdf`）；无其它新 P0/IR。
- 更正记录：R22 报告 S6b/S6e 行（P32a 更正）；R23 C10 行、C7 未覆盖（P32b）；R24 W1/W2/B4/D5 非 FP（D226；P32c）；R26 A10 行（D230；P32d）；R27 X3/X4 区分（D231；P32e）；R29 Q7 行（P32g）；均已在报告/台账同步。

## 2. 判定 / 状态 / 归档

- **P32 归档范围（B8 R22–R29）复核通过（8 轮）**；R30–R31 未跑（B8 归档 29/40）；IR-78/IR-79 CLOSED_BY_REVIEW [P0]；R22–R29 无其它新 P0/IR；剩余已知 FP：array X3/X4、S7 嵌套重借用（→B9-R2+）；R29 verify 待补（verify task-93）。
- **v49**：**79 发现；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 64；P0 41/38 闭；P1 12；P2 26（17/2/3/4）；B8 归档 29/40；B7 归档 29/40；B9 1/40；不预判 v50。
- **C+4/D193–D235/verify/docs/repair/教程**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29/B8 R1–R29）；C+5=A；C+3/C+2 不动；D193–D235 仅记录；设计 26/27 不在本任务；教程 v0.3.2（254,082/`6f814e0a`；不审旧 346,974）；verify task-91/93（R29 待补；B9 R1–R10 待）；verify task-89（repair 便携 zip；GAP-35 OPEN；不属 P32）；docs task-94 WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **task-90**：P32 归档终稿完成；R22–R29 复核；R30–R31 未跑；R29 verify 待补；无新 IR；不代签 verify；完成后 P33（task-92）继续。

## 2A. 补记（2026-12-26 22:0x；verify 对齐）

- **R29 verify 状态更新（由“待补”→“完成”）**：verify `f1df908c`（P32 终稿归档；B8 R22–R29；R30–R31 未跑；task-91 完成）——R29 18 探针×R28/R29=36/36；R1/R5/R6 R28 拒→R29 允；**Q7 R26–R29 已允（R29 报告行过宽；P32g 更正；verify 确认）**；R2/R3/R4/R7 拒（Rust E0503）；array X3/X4 保持 FP（Rust 允；R30+ 未跑）；Vec X3/X4 非 FP；Rust 18=8 拒+10 允；R27/R28 探针、B8 171、B7 175 全 0 diff；**P32 最终范围 R22–R29 已独立 verify；R30–R31 未运行/未验证（B8 归档 29/40）；task-91 完成**；归档注记 `verify-b8-r22-r29-p32-archive-note-2026-12-26.md`。本报告此前“R29 verify 待补”为归档提交时点状态；现据 verify 更新为完成；独立意见（P32 归档复核通过）不变。
- **B9-R1 verify/独立对齐**：verify `680605c7`（P33/B9-R1；P33a 对齐；R2–R10 待）——B9-R1 22 探针×R29/B9-R1=44/44；S4/S5/S6 R29 拒→B9-R1 允；S1/S2/S3/S8/S9 允；T1–T5 拒（Rust E0503）；**S7 嵌套重借用 + array X3/X4 拒（FP→B9-R2+；Rust 允）**；Vec X3/X4 非 FP；Rust 22=8 拒+14 允；R28/R29/R27 探针、B8 171、B7 175 全 0 diff；B9-R1 无新 IR；B9 1/40；B8 归档 29/40；B9-R2 WIP 未碰；R2–R10 待；v49 79/OPEN 7；不预判 v50。
- **归档口径**：P32 终稿/归档范围 = B8 R22–R29（8 轮；P32a–P32g + 本终稿；独立 verify 完成）；R30–R31 未运行/未验证；array X3/X4、S7 嵌套重借用 FP → B9-R2+；IR-78/IR-79 CLOSED_BY_REVIEW；v49 不变；task-90 完成；task-92（P33）进行中。

## 3. 签署与限制

- 本意见为独立评审 L2 只读复核（P32 终稿/归档；task-90）：B8 R22–R29 复核**通过**；IR-78/IR-79 CLOSED_BY_REVIEW [P0]；R30–R31 未跑（B8 归档 29/40）；R29 verify 待补（不代签）；剩余已知 FP array X3/X4、S7（→B9-R2+）；v49 不变；不预判 v50；B8 归档 29/40；B9 1/40；B7 归档 29/40；C+4 冻结/D178；C+5=A；D193–D235 仅记录；设计 26/27 不在本任务；教程 v0.3.2；verify task-91/93/task-89 不代签；docs WIP；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（临时构建按 task 授权；独立 worktree/`%TEMP%`；CI 只读 API）；B9 R2+ WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
