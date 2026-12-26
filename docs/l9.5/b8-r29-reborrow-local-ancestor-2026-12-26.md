# B8-R29（重借用局部 `r = &mut *w.r` 后二元/调用/聚合读根——**R28 边界 FP 修复**；R29）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §6；**D232：B8 R28 收口（`298aac98`/回填 `ba536795`；门 941.6s/1860；CI `51947287062` success；borrow 128；28/40=70%）；R28 元素接收者+纯标量/字面量实参（Z3/Z4 FP 收口）；array X3/X4 FP→R29+；Vec X3/X4 非 FP；R28 无新 IR；P32f `8a39e30a`；v49 不变**；**v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**B8 R1–R28 已收口（28/40=70%；R28 `ba536795`；门 941.6s/1860；CI `51947287062` success；borrow 128）；R29 本轮收口 → 29/40=72.5%（`78d71113` 提交/门 928.0s/1861/CI `51950369896` success/回填）**；**P31 已收口（`39d51f37`/verify `8af31022`）；P32 = B8 R22–R31（R22–R28 已复核/verify；R28 verify `32a30c62`；R29 待 P32c；R29–R31 待；P32 终稿待齐；不预判 v50）**；**B8-R29 未 clean/未独立复核**（P32c 待 R29；另批）；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R29 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1860→1861**；`borrow_soundness` 128→**129**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R29；B8-R28 `298aac98` 代码；rustc 1.100.1 对照）
重借用局部 `r = &mut *w.r`（r 事实 `ancestors` 含 w）后，二元 `r.b + p.b` / 调用 `f(r.b, p.b)` / 聚合 `(r.b, p.b)`——`r.b` 是 r 的最后使用（w 之后不再用）→ 求值 rhs/后续字段时 r 与其祖先 w 的同根借用均已结束 → 读根允（rustc 允）；R22/R8/R12 的剥离只删 `holder==r` 事实，祖先 w 的 root p 事实仍在（r 事实祖先链保留 w 事实）→ 拒（FP）：
- **R1** `let r = &mut *w.r; r.b + p.b`；**R5** `f(r.b, p.b)`；**R6** `(r.b, p.b)`；**Q7** `let r = &mut *v[0].r; r.b + p.b`（Vec 元素重借用）——旧拒（`无法读取 p.b：它正被 &mut p 借用`；rustc 允）。
- **保持拒（rustc 拒）**：R2 `...; let y = w.s.b`（w 后续仍用；E0503）；R3 `...; let y = w.r.a`；R4 `...; let y = r.a`（r 后续仍用；E0503）；R7 `p.b + r.b`（根在前；E0503）。
- 关联：`let r = &mut *w.r; r.b + w.s.b`（w 后续用）仍拒；`concat` 跨分支保守。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新增 `holder_used_in_ops_or_later(f, types, ops, bi, si, h, skip_overflow)`：剩余操作数/字段 + 后续 stmt（R22 跳过 overflow_flag）是否仍用 h。
- R22 Binary / R8 Call / R12 Aggregate：在剥离 `holder==h` 事实（且 h 后续不再用）时，收集被剥事实的 `ancestors` 与 `root`；对每个祖先 a，若 `holder_used_in_ops_or_later(a)` 为假 → 一并剥离 `holder==a` 且 root ∈ 被剥根集合的事实（`w` 的 root p）→ R1/R5/R6/Q7 允；祖先/ r 后续仍用或根在前 → 保留 → 仍拒（R2/R3/R4/R7）。
**不改**：IR-78/IR-79 结论（CLOSED_BY_REVIEW；不重开）；Z3/Z4 已 R28 允；array X3/X4 仍 FP（R30+，本轮未修）；Vec X3/X4 非 FP（D231）；R25–R28 字段引用读/数组/Vec/结构体；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R28 | B8-R29 | rustc |
|---|---|---|---|
| R1 `r=&mut *w.r; r.b+p.b`；R5 `f(r.b,p.b)`；R6 `(r.b,p.b)`；Q7 `r=&mut *v[0].r; r.b+p.b` | 拒（FP） | **允** | 允 |
| R2 `...; w.s.b`；R3 `...; w.r.a`；R4 `...; r.a`；R7 `p.b+r.b` | 拒 | 拒（保持） | E0503 |
| Z3/Z4（Vec/array 纯标量实参） | 允 | 保持允 | 允 |
| array X3/X4 | 拒 | 拒（保守 FP；R30+ 未修） | 允 |
| Vec X3/X4 | 拒 | 拒（非 FP；D231） | E0502/E0499 |
| R24–R28 字段引用读/数组/Vec/结构体回归 | — | 保持（`borrow_soundness` 129/129） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r29.json`；sha `9726EECF…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `reborrow_local_ancestor_strip_allowed`（**4 允 + 4 拒**）：R1/R5/R6/Q7 允；R2/R3/R4/R7 拒。
- `borrow_soundness` 128→**129**；总测试 1860→**1861**（1865/6/1859/1861）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 129/129；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 129/checks 406）。
- 探针：`%TEMP%\b8r29-probe`（R1–R7、Q4/Q7、Q1–Q8）；rustc 对照 `%TEMP%\b8r29-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `20:52:05–21:07:36`（928.0s ≈15.5min；exit 0；1861 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `78d71113`；门期间无新提交（HEAD 保持 `78d71113`）；B8-R29 只跑 CI。
- CI：**`78d71113` CI run `51950369896` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R29 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**array X3/X4 保守 FP→B9-R2+（B8 R30 未跑）**；**P31 已收口；P32 = B8 R22–R31（R22–R28 已复核/verify；R29–R31 待；P32 终稿待齐；不预判 v50）**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R29 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R29 只扩展重借用局部祖先事实剥离（R1/R5/R6/Q7）；祖先后续仍用（R2/R3）、r 后续仍用（R4）、根在前（R7）仍拒；跨分支保守；Z3/Z4 已 R28 允；**array X3/X4 仍为保守 FP（R30+ 未修）**；Vec X3/X4 非 FP（D231）；IR-78/IR-79 保持 CLOSED_BY_REVIEW；R25–R28 保持；R22/R23/R21 结构体保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R29 未 clean/未独立复核**。
