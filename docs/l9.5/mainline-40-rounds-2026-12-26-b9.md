# 主线 B9 40 轮台账（2026-12-26 起；用户 21:0x「重新开40轮…重新从第一轮开始跑。跑40轮。继续」）

> **D234**：B8 归档于 29/40（R1–R29 收口；R30–R40 未跑；R29 已复核 P32g `3fc06e4c`；R29 verify 待补；P32 终稿待 R29–R31）；**B9 R1–R40 从第一轮开始**；基线=B8 R29 收口 `00fd1cdf`（v49 79/OPEN 7；IR-78/IR-79 CLOSED_BY_REVIEW；borrow 129；测试 1861；array X3/X4 仍 FP；P32=B8 R22–R31）。scheduled tasks 0；无运行中作业；旧 B8 goal paused（模型无 resume 权限；自动续跑待用户恢复 goal）。规则同 B8（GAP-03 主线；每轮增量/测试/证据/文档/状态/HANDOFF/提交推送/CI/回填/孤儿清理；不新增 Gate/语法；P0 不 waiver；L2；Gate-L 未过/1.0 未完成；无发布；C+4 冻结/C+5=A；不碰他人 WIP）。**B9 40 轮跑完自停并写摘要。**

| 轮次 | 日期 | 内容 | 测试/证据 | 门 | CI | 状态 |
|---|---|---|---|---|---|---|
| B9-R1 | 2026-12-26 | **重借用局部跨根祖先事实（R29 边界 FP 修复）**：S4 `r.b+q.b`/S5 `f(r.b,q.b)`/S6 `(r.b,q.b)` 旧拒（FP；rustc 允）→ 祖先 w 不再用时剥离其**全部**根事实（p/q）；T1/T2/T3/T4/T5 拒；S1/S2/S3/S8/S9 允；S7 嵌套重借用（B9-R2 已修） + array X3/X4 仍 FP→B9-R3+；borrow 129→**130**；测试 1862；**门尝试1 通过 `21:17:43–21:33:30`（943.3s；1862/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0；TOTAL 34/34；开跑 `f2b1c0c0`；门期间无新提交）**；**CI `51953235872` success（4/4；仅 ci）** | 见证据；**门绿/CI success；R1 回填** | ✅ 门绿/CI success | `f2b1c0c0`（门/CI/回填同提交） |
| B9-R2 | 2026-12-26 | **嵌套重借用 `r2=&mut *r`（B7-R3 字段续借豁免；B9-R1 边界 FP 修复）**：S7/S7b/S7c/S7e/S7f 允；S7d/S7g 拒；B7-R3 容器整体借用保持拒；array X3/X4 仍 FP→B9-R3+；`check.rs` B7-R3 `field_reborrow`；borrow 130→**131**；测试 1863；**门/CI 待回填** | 见证据；全量门（回填） | ⏳ 门中/待回填 | 待提交 |
| B9-R3–R40 | — | 待续（D235 goal active；P33 = R1–R10；array X3/X4 仍 FP） | — | — | — | — |

## B9-R1（2026-12-26，B9 第一轮）— 重借用局部跨根祖先事实（R29 边界 FP 修复；S7 嵌套重借用（B9-R2 已修） + array X3/X4 仍 FP→B9-R3+）
- **触发**：基线 B8 R29 `00fd1cdf`；S4 `let r=&mut *w.r; r.b+q.b`、S5 `f(r.b,q.b)`、S6 `(r.b,q.b)` 旧拒（`无法读取 q.b`；rustc 允：r.b 最后使用，w 之后不用）；根因 R29 剥离祖先事实只剥与 r 同根（p）的 w 事实，w 的 root q 事实（w.s）仍在。
- **修**：R22/R8/R12 祖先 a 不再用 → 剥离其**全部**根事实（`holder==a`；不再限同根）；S4/S5/S6 允。
- **保持拒（rustc 拒）**：T1 `...; w.s.b`、T2 `...; w.r.a`、T4/T5 后 `w.s.b`（w 后续仍用；E0503）；T3 `q.b+r.b`（根在前；E0503）；**S7 嵌套重借用 `r=&mut *w.r; r2=&mut *r; r2.b+p.b` 仍 FP→B9-R2+**；**array X3/X4 仍 FP→B9-R3+**；S1 `w.r.bump(w.s.b+1)`/S2 `w.r.add_mut(&mut *w.s)`/S3 `r.b+w.s.b`/S8/S9 保持允。
- **验证**：新测试 `reborrow_local_other_root_ancestor_allowed`（5 允+5 拒：S4/S5/S6/S8/S9；T1/T2/T3/T4/T5）；`borrow_soundness` **130/130**（129→130）；`l-mir` 53/0；`nll` 2/2；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `29479F5B…`）；示例 19 正确；总测试 **1862**；checks 406 不变；clippy 通过；evidence OK（B2 130/checks 406）。
- **状态**：**B9-R1 为重借用局部跨根祖先事实 FP 修复**；**IR-78/IR-79 CLOSED_BY_REVIEW（不重开）**；**S7 嵌套重借用（B9-R2 已修） + array X3/X4 仍 FP→B9-R3+**；**Z3/Z4 已允；Vec X3/X4 非 FP**；**v49 79/OPEN 7（P0 3；P2 4）；CLOSED_BY_REVIEW 63；closed 64；P0 41/38 闭**；**P32 = B8 R22–R31（R22–R29 已复核 P32g `3fc06e4c`；R29 verify 待补；R30–R31 未跑；P32 终稿待；不预判 v50）**；B8 归档 29/40；B7 归档 29/40；B9 1/40；D178 C+4 冻结；C+3/C+2 未动；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；P0 不 waiver；L2；B9-R1 未独立复核（`f2b1c0c0` 门 943.3s/1862/CI `51953235872` success/回填）；**旧 B8 goal paused；自动续跑待用户恢复 goal**。
- **文档/证据**：`b9-r1-reborrow-ancestor-other-root-2026-12-26.md`、P-253、P-252/P-251 交叉、21 §488、B9 台账 R1、17/三环 B9-R1、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：尝试1 `21:17:43–21:33:30`（943.3s ≈15.7min；exit 0；1862 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `f2b1c0c0`；门期间无新提交（HEAD 保持 `f2b1c0c0`）；B9-R1 只跑 CI。
- **CI**：**`f2b1c0c0` CI run `51953235872` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R1 CI/回填完成**；**B9-R1 未 clean/未独立复核**（B9 首轮；按批）；B9-R2 待（S7 嵌套重借用/array X3/X4 或 GAP-03 边界）；**旧 B8 goal paused；自动续跑待用户恢复 goal**。
> **2026-12-26 22:0x D235**：用户 21:55「恢复」；goal active/armed；B9-R1 收口（`f2b1c0c0`/回填 `ed41b771`；门 943.3s/1862；CI `51953235872` success；borrow 130；1/40）；B9-R2 WIP；B8 归档 29/40；P32 归档 R22–R29（R29 verify 待）；P33 task-92/93/94；v49 不变；不预判 v50。
> **2026-12-26 22:1x D236**：B9-R1 复核/verify 通过（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允）；B9 1/40；B9-R2 WIP；S7 嵌套+array X3/X4→B9-R2+；B8/P32 归档完成（R22–R29；R30–R31 未跑；task-90/91 completed）；v49 不变；不预判 v50。

## B9-R2（2026-12-26，B9 第二轮）— 嵌套重借用 `r2 = &mut *r`（B7-R3 字段续借豁免；B9-R1 边界 FP 修复）
- **触发**：基线 B9-R1 `f2b1c0c0`；`let r=&mut *w.r; let r2=&mut *r`——lowering 把 `*r` 内联为 `w.r.*`（new.root=w、new.path=[Field r, Deref]）；B7-R3 检查见 w 的 root p 事实 + r 的 root p 事实（ancestors 首 w）→ 误报 `无法借用 w` → 拒（FP）；实际是续借同一字段引用（w.r 的 p）→ rustc 允：S7 `r2.b+p.b`、S7b `r2.b+q.b`、S7c `r3=&mut *r2`、S7e/S7f 数组嵌套。
- **修（`check.rs` B7-R3）**：冲突闭包新增 `field_reborrow`：`new.path == [Field f, Deref]`（len 2）且存在 `holder==new.root && root==fd.root && holder_path==[Field f]` → 同一字段续借 → 不按 B7-R3 拒；容器整体借用仍拒。
- **保持拒（rustc 拒）**：S7d `r2.b+p.b; r.a`（r 后续仍用；E0503）；S7g `...; w.s.b`（w 后续仍用；E0503）；B7-R3 容器整体借用保持拒；array X3/X4 仍 FP→B9-R3+；Vec X3/X4 非 FP；Z3/Z4 已允。
- **验证**：新测试 `nested_reborrow_field_reborrow_allowed`（5 允+2 拒：S7/S7b/S7c/S7e/S7f；S7d/S7g）；`borrow_soundness` **131/131**（130→131）；`l-mir` 53/0；`nll` 2/2；`checks` 406/0/1；17 套件全绿；R-12 **11/11**（sha `EFC729A3…`）；示例 19 正确；总测试 **1863**；checks 406 不变；clippy 通过；evidence OK（B2 131/checks 406）。
- **状态**：**B9-R2 为嵌套重借用 B7-R3 字段续借豁免 FP 修复**；**IR-78/IR-79 CLOSED_BY_REVIEW（不重开）**；**array X3/X4 仍 FP→B9-R3+**；**Vec X3/X4 非 FP；Z3/Z4 已允**；**v49 79/OPEN 7（P0 3；P2 4）；CLOSED_BY_REVIEW 63；closed 64；P0 41/38 闭**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（B9-R1 已复核/verify P33a `b0933123`/verify `680605c7`；R2–R10 待；P33 终稿待；不预判 v50）**；B8 归档 29/40；B7 归档 29/40；B9 2/40；D178 C+4 冻结；C+3/C+2 未动；D179/D180；R20 HOLD；GAP-03/GL-11c/GAP-07/25 仍 OPEN；无发布；P0 不 waiver；L2；B9-R2 未独立复核。
- **文档/证据**：`b9-r2-nested-reborrow-field-2026-12-26.md`、P-254、P-253 交叉、21 §489、B9 台账 R2、17/三环 B9-R2、HANDOFF、manifest、B2 同步。
- **全量门/CI**：（回填）。
