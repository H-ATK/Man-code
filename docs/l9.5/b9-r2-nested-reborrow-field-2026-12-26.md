# B9-R2（嵌套重借用 `r2 = &mut *r`——**B7-R3 字段续借豁免**；B9-R1 边界 FP 修复；B9 第二轮）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §6；**D236：B8/P32 归档收尾完成（task-90 `91d2d834`/task-91 `f1df908c`；P32 最终 R22–R29；R30–R31 未跑）；B9-R1 复核/verify 通过（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；S4/S5/S6 修；S7 嵌套+array X3/X4→B9-R2+；无新 IR；0 diff）；B9 1/40；B9-R2 WIP；P33=B9 R1–R10**；**v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**B9-R2 未 clean/未独立复核**（P33 R2–R10 待；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1862→1863**；`borrow_soundness` 130→**131**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R2；基线 B9-R1 `f2b1c0c0`；rustc 1.100.1 对照）
嵌套重借用 `let r = &mut *w.r; let r2 = &mut *r`——lowering 把 `*r` 内联成 `w.r.*`（new.root=w、new.path=`[Field r, Deref]`）；B7-R3「容器整体借用 vs 元素借用」检查看到 w 的 root p 事实 + r 的 root p 事实（ancestors 首 w）→ 误报 `无法借用 w：它正被 &mut p 借用` → 拒（FP）；实际是**续借同一字段引用**（w.r 的 p），不是借容器 w 整体 → rustc 允：
- **S7** `r2.b + p.b`；**S7b** `r2.b + q.b`；**S7c** `r3 = &mut *r2; r3.b + p.b`；**S7e** `r=&mut *a[0].r; r2=&mut *r; r2.b+p.b`；**S7f** 数组嵌套 `r2.b+q.b`——旧拒（FP；rustc 允）。
- **保持拒（rustc 拒）**：S7d `r2.b+p.b; let y=r.a`（r 后续仍用；E0503）；S7g `r2.b+p.b; let y=w.s.b`（w 后续仍用；E0503）；**B7-R3 容器整体借用**（`&mut *sv`/`&mut sv` 与元素借用互斥）保持拒。

## 2. 修（`crates/l-borrow/src/check.rs` B7-R3 检查）
- 在 L5000 容器/元素互斥检查的冲突闭包中新增 `field_reborrow`：若 `new.path == [Field f, Deref]`（长度 2）且存在事实 `holder==new.root && root==fd.root && holder_path==[Field f]` → 视为同一字段引用续借 → 不按 B7-R3 拒；仅此窄场景豁免；容器整体借用（new.path 空/更长）仍拒。
**不改**：IR-78/IR-79 结论（CLOSED_BY_REVIEW；不重开）；Z3/Z4 已允（R28）；Vec X3/X4 非 FP（D231）；**array X3/X4 仍 FP（B9-R3+ 候选；本轮未修）**；R25–R29 字段引用读/数组/Vec/结构体/重借用；B7-R3 容器互斥其余场景；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R1 | B9-R2 | rustc |
|---|---|---|---|
| S7 `r=&mut *w.r; r2=&mut *r; r2.b+p.b`；S7b `r2.b+q.b`；S7c `r3=&mut *r2`；S7e/S7f 数组元素嵌套 | 拒（FP） | **允** | 允 |
| S7d `...; r.a`；S7g `...; w.s.b` | 拒 | 拒（保持） | E0503 |
| B7-R3 容器整体借用 vs 元素借用 | 拒 | 拒（保持） | 拒 |
| S1/S2/S3/S4/S5/S6/S8/S9 回归 | 允 | 保持允 | 允 |
| array X3/X4；Vec X3/X4 | 拒 | 拒（array FP→B9-R3+；Vec 非 FP） | 允 / E0502·E0499 |
| R25–R29 回归 | — | 保持（`borrow_soundness` 131/131） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r2.json`；sha `EFC729A3…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `nested_reborrow_field_reborrow_allowed`（**5 允 + 2 拒**）：S7/S7b/S7c/S7e/S7f 允；S7d/S7g 拒。
- `borrow_soundness` 130→**131**；总测试 1862→**1863**（1867/6/1861/1863）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 131/131；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 131/checks 406）。
- 探针：`%TEMP%\b9r2-probe`（S7/S7b–S7g、S7e/S7f）；rustc 对照 `%TEMP%\b9r2-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `22:32:33–22:46:24`（827.5s ≈13.8min；exit 0；1863 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `7fa90759`；门期间无新提交（HEAD 保持 `7fa90759`）；B9-R2 只跑 CI。
- CI：**`7fa90759` CI run `51961728155` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R2 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**array X3/X4 仍 FP→B9-R4+（B9-R3 修循环回边 FN/IR-80 候选）**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（B9-R1 已复核/verify P33a `b0933123`/verify `680605c7`；R2–R10 待；P33 终稿待；不预判 v50）**；B8 归档 29/40；B7 归档 29/40；**B9 2/40**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B9-R2 只豁免 `[Field f, Deref]` 同字段续借（S7/S7b/S7c/S7e/S7f）；r/w 后续仍用（S7d/S7g）仍拒；B7-R3 容器整体借用保持拒；**array X3/X4 仍 FP（B9-R3+）**；Vec X3/X4 非 FP；Z3/Z4 已允；IR-78/IR-79 保持 CLOSED_BY_REVIEW；R25–R29 保持；R22/R23/R21 结构体保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R2 未 clean/未独立复核**（P33 R2–R10 待；按批）。
