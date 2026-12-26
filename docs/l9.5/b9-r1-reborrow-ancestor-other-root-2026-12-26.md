# B9-R1（重借用局部跨根祖先事实——**R29 边界 FP 修复**；B9 第一轮）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §6；**D234：用户 2026-12-26 21:1x「先清除后台准备好的待发送目标轮次。然后重新开40轮并每轮结束后自动继续下一轮。就是说重新从第一轮开始跑。跑40轮。继续」→ B8 归档 29/40（R1–R29 收口；R30–R40 未跑；R29 已复核 P32g `3fc06e4c`；R29 verify 待补；P32 终稿待 R29–R31）；新批 B9 R1–R40 从第一轮开始**；**scheduled tasks 0；无运行中作业；旧 B8 goal paused（模型无 resume 权限；自动续跑待用户恢复 goal）**；**v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**B9-R1 未 clean/未独立复核**（B9 首轮；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1861→1862**；`borrow_soundness` 129→**130**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R1；基线 B8 R29 `00fd1cdf`；rustc 1.100.1 对照）
重借用局部 `r = &mut *w.r`（r 事实 ancestors 含 w）后，二元 `r.b + q.b` / 调用 `f(r.b, q.b)` / 聚合 `(r.b, q.b)`——`r.b` 是 r 最后使用（w 之后不再用）→ r 与其祖先 w 的**全部**借用（w.r 的 p 与 w.s 的 q）均已结束 → 读另一根 q 允（rustc 允）；R29 剥离祖先事实时只剥**与 r 同根**（p）的 w 事实，w 的 root q 事实（`w.s`）仍在 → 拒：
- **S4** `let r = &mut *w.r; r.b + q.b`；**S5** `f(r.b, q.b)`；**S6** `(r.b, q.b)`——旧拒（`无法读取 q.b：它正被 &mut q 借用`；rustc 允）。
- **保持拒（rustc 拒）**：T1 `...; let y = w.s.b`（w 后续仍用；E0503）；T2 `...; let y = w.r.a`；T4 `(r.b,q.b); w.s.b`；T5 `f(r.b,q.b); w.s.b`；T3 `q.b + r.b`（根在前；E0503）。
- 关联：S1 `w.r.bump(w.s.b+1)`、S2 `w.r.add_mut(&mut *w.s)`、S3 `r.b + w.s.b`、S8/S9 数组元素重借用 `r=&mut *a[0].r; r.b+p.b`/`f(r.b,p.b)` 已允（保持；rustc 允）；**S7 嵌套重借用 `r=&mut *w.r; r2=&mut *r; r2.b+p.b` 仍 FP（Rust 允、Man 拒“无法借用 w”）→ B9-R2+**。

## 2. 修（`crates/l-borrow/src/check.rs`）
- R22 Binary / R8 Call / R12 Aggregate：祖先 a 不再用时（`holder_used_in_ops_or_later` 为假）剥离其**全部**根事实（`facts[id].holder == Some(a)`；不再限于 `strip_roots` 同根）→ S4/S5/S6 允；w 后续仍用 → 保留 → T1/T2/T4/T5 仍拒；根在前 T3 仍拒。
- 不再收集 `strip_roots`；行为变化仅在「祖先不再用且持有异根事实」场景。
**不改**：IR-78/IR-79 结论（CLOSED_BY_REVIEW；不重开）；Z3/Z4 已允（R28）；Vec X3/X4 非 FP（D231）；array X3/X4 仍 FP（B9-R2+ 候选；本轮未修）；R25–R29 字段引用读/数组/Vec/结构体/重借用同根；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R29 | B9-R1 | rustc |
|---|---|---|---|
| S4 `r=&mut *w.r; r.b+q.b`；S5 `f(r.b,q.b)`；S6 `(r.b,q.b)` | 拒（FP） | **允** | 允 |
| S1 `w.r.bump(w.s.b+1)`；S2 `w.r.add_mut(&mut *w.s)`；S3 `r.b+w.s.b`；S8 `r=&mut *a[0].r; r.b+p.b`；S9 `f(r.b,p.b)` | 允 | 保持允 | 允 |
| T1 `...; w.s.b`；T2 `...; w.r.a`；T4/T5 后 `w.s.b`；T3 `q.b+r.b` | 拒 | 拒（保持） | E0503 |
| S7 `r2=&mut *r; r2.b+p.b`（嵌套重借用） | 拒 | 拒（**FP；B9-R2+**） | 允 |
| array X3/X4；Vec X3/X4 | 拒 | 拒（array FP；Vec 非 FP） | 允 / E0502·E0499 |
| R25–R29 回归 | — | 保持（`borrow_soundness` 130/130） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r1.json`；sha `29479F5B…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `reborrow_local_other_root_ancestor_allowed`（**5 允 + 5 拒**）：S4/S5/S6/S8/S9 允；T1/T2/T3/T4/T5 拒。
- `borrow_soundness` 129→**130**；总测试 1861→**1862**（1866/6/1860/1862）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 130/130；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 130/checks 406）。
- 探针：`%TEMP%\b9r1-probe`（S1–S9、T1–T5）；rustc 对照 `%TEMP%\b9r1-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `21:17:43–21:33:30`（943.3s ≈15.7min；exit 0；1862 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `f2b1c0c0`；门期间无新提交（HEAD 保持 `f2b1c0c0`）；B9-R1 只跑 CI。
- CI：**`f2b1c0c0` CI run `51953235872` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R1 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**array X3/X4 仍 FP→B9-R2+**；**P32 = B8 R22–R31（R22–R29 已复核 P32g `3fc06e4c`；R29 verify 待补；R30–R31 未跑；P32 终稿待；不预判 v50）**；B8 归档 29/40；B7 归档 29/40；**B9 1/40**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B9-R1 只修复重借用局部祖先跨根事实剥离（S4/S5/S6）；w 后续仍用（T1/T2/T4/T5）、根在前（T3）仍拒；**S7 嵌套重借用仍 FP（B9-R2+ 候选）**；**array X3/X4 仍 FP**；Vec X3/X4 非 FP；Z3/Z4 已允；IR-78/IR-79 保持 CLOSED_BY_REVIEW；R25–R29 保持；R22/R23/R21 结构体保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R1 未 clean/未独立复核**；**旧 B8 goal paused；自动续跑待用户恢复 goal**。
