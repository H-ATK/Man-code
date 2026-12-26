# B8-R27（结构体/元组字段里的 Vec 元素 `&mut` 引用字段读后读根——**R26 边界 FP 修复**；含 R26 A10 更正对照；R27）——2026-12-26

> **Lead correction（D231，2026-12-26 20:2x）**：§6 将“X3/X4/Z3/Z4 保守 FP”合并表述过宽；按 verify `ac7b6276`/independent P32e 更正：**Vec X3/X4**（`v[0].r.bump(v[0].r.b+1)` / `add_mut(&mut *v[0].s)`）R25–R27 拒、Rust E0502/E0499 拒（**一致；非 FP**）；**array X3/X4** 才是保守 FP（Rust 数组允）；**Z3/Z4**（Vec 字面量/无关标量实参）保守 FP；array X3/X4 + Z3/Z4 留 R28+；IR-79 不重开；v49 不变；P32 终稿/台账记录。


> **状态**：实现/测试完成；门/CI 回填 §6；**D230：IR-79 → CLOSED_BY_REVIEW [P0]（R26 `31282152` 保守收口；verify `28220d81`；independent P32d `4bafb40d`；X1/X2/X5/X6/X7 改拒；X3/X4/Z3/Z4 保守 FP→R27+）；v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**A10 更正（D230：A10 if 条件分支 R25/R26 均允；实际 R25 拒→R26 允为 A1–A4 + 普通字段/A10b）**；**B8 R1–R26 已收口（26/40=65%；R26 `1976aece`；门 1010.6s/1858；CI `51941099709` success；borrow 126）；R27 本轮收口 → 27/40=67.5%（`eae13d3c` 提交/门 1110.5s/1859/CI `51944234368` success/回填）**；**P31 已收口（`39d51f37`/verify `8af31022`）；P32 = B8 R22–R31（R22–R26 已复核/verify；R27 待 P32c；R27–R31 待；P32 终稿待齐；不预判 v50）**；**B8-R27 未 clean/未独立复核**（P32c 待 R27；另批）；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R27 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1858→1859**；`borrow_soundness` 126→**127**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R27；B8-R26 `31282152` 代码；rustc 1.100.1 对照）
Vec 元素聚合含 `&mut` 引用字段，但 Vec 位于**结构体/元组字段**（`o.v[0]`/`t.0.v[0]`/`o.inner.v[0]`；投影 `[Field v, Field ptr, Deref, Index, Field r, Deref, ...]`），经元素字段引用读后读根（`p.b`/`q.b`）在二元/调用/聚合——Rust NLL：`o.v[0]` 是 o 最后使用 → 元素内借用结束 → 后续读根允；R26 helper 的 Vec 情形只认裸 Vec 前缀 `[Field "ptr"]`（或 Vec local），结构体前缀 `[Field v, Field ptr]` 不命中 → 拒：
```man
let mut o: OV = OV(vec_new(), 5i64)
vec_push(o.v, W(&mut p, &mut q, 7i64))
let x: i64 = o.v[0].r.b + p.b    // P1：旧拒（无法读取 p.b：它正被 &mut p 借用）；rustc 允
```
- **FP（旧拒；rustc 允）**：P1 `o.v[0].r.b + p.b`；P2 `+ q.b`；P3 `f(o.v[0].r.b, p.b)`；P4 `(o.v[0].r.b, p.b)`；P6 普通字段 `o.v[0].k + p.b`；P8 元组字段 `t.0.v[0].r.b + p.b`；P9 嵌套 `o.inner.v[0].r.b + p.b`。
- **保持拒（rustc 拒）**：P5 `o.v[0].r.b+p.b; let y=o.v[0].s.b`（o 后续仍用；E0503）；P7 `p.b + o.v[0].r.b`（根在前）；O5–O9（`p.bump(v[0].r.b)` 等根/接收者冲突；E0499/E0503）保持拒。
- 根因：`ref_field_strip_prefix` 的 Vec 情形要求 `prefix` 恰为 `[Field "ptr"]` 且 local 为 `Vec(_)`；结构体/元组前缀 `[Field v, Field ptr]` 既不等于 `[Field "ptr"]`，local 也不是 Vec；事实为 `holder==o, holder_path==[]`（与裸 Vec 同）。

## 2. 修（`crates/l-borrow/src/check.rs` `ref_field_strip_prefix`）
- Vec 情形由「裸 Vec 前缀 `[Field "ptr"]`」扩展为：**前缀以 `Field "ptr"` 结尾**（`prefix.last()`）且存在事实 `holder==local && holder_path==[]` → 返回 `Some(vec![])`（剥 holder 全部事实；与裸 Vec 同：o 最后使用且 rhs 不经 o → 该 holder 借用已死）；覆盖裸 Vec、结构体字段 `o.v`、元组字段 `t.0.v`、嵌套 `o.inner.v`；R22 Binary/R8 Call/R12 Aggregate 共用 helper。
- **A10 更正对照（D230）**：R26 §4 把 A10（if 条件分支 `if a[0].r.b>0 { return p.b }`）列为“R25 拒→R26 允”过宽；verify `28220d81`/P32d 实测 R25/R26 **均允（0→0）**；实际 R25 拒→R26 允为 **A1–A4 + 普通字段/A10b**（`a[0].k+p.b`）；R26 报告顶部已加 Lead correction；R27 不改 A10（保持允）；A8/A9/A11 保持拒（Rust E0503）。
**不改**：IR-78/IR-79 结论（均 CLOSED_BY_REVIEW；不重开）；X3/X4/Z3/Z4 保守 FP（R28+）；R24/R25/R26 Vec/数组/结构体字段读逻辑；R23/R22/R21 结构体；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R26 | B8-R27 | rustc |
|---|---|---|---|
| P1 `o.v[0].r.b+p.b`；P2 `+q.b`；P3 `f(o.v[0].r.b,p.b)`；P4 `(o.v[0].r.b,p.b)`；P6 普通字段；P8 `t.0.v[0].r.b+p.b`；P9 `o.inner.v[0].r.b+p.b` | 拒（FP） | **允** | 允 |
| P5 `o.v[0].r.b+p.b; o.v[0].s.b`；P7 `p.b+o.v[0].r.b` | 拒 | 拒（保持） | E0503 |
| O5 `p.bump(v[0].r.b)`；O6 `p.bump(a[0].r.b)`；O7 `p.bump(w.r.b)`；O8 `v[0].r.bump(w.s.b+1)`；O9 `w.r.bump(v[0].s.b+1)` | 拒 | 拒（保持） | E0499/E0503 |
| A1–A11 / Vec R1–R10 / 结构体 W 回归 | — | 保持（`borrow_soundness` 127/127） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r27.json`；sha `396A308C…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `struct_field_vec_ref_field_read_allowed`（**7 允 + 2 拒**）：P1/P2/P3/P4/P6/P8/P9 允；P5/P7 拒。
- `borrow_soundness` 126→**127**；总测试 1858→**1859**（1863/6/1857/1859）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 127/127；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 127/checks 406）。
- 探针：`%TEMP%\b8r27-probe`（O1–O9、P1–P9）；rustc 对照 `%TEMP%\b8r27-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `19:56:47–20:15:21`（1110.5s ≈18.5min；exit 0；1859 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `eae13d3c`；门期间无新提交（HEAD 保持 `eae13d3c`）；B8-R27 只跑 CI。
- CI：**`eae13d3c` CI run `51944234368` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R27 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78 CLOSED_BY_REVIEW（D227）；IR-79 CLOSED_BY_REVIEW（D230；R26 `31282152`；verify `28220d81`；independent P32d `4bafb40d`）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**Vec X3/X4 非 FP（D231；Rust E0502/E0499；Man 拒一致）；array X3/X4 FP；Z3/Z4 FP→R28+（Z3/Z4 已 R28 修；array X3/X4 仍 R29+）**；**P31 已收口；P32 = B8 R22–R31（R22–R26 已复核/verify；R27–R31 待；P32 终稿待齐；不预判 v50）**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R27 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R27 只扩展 Vec 元素前缀到「以 `Field "ptr"` 结尾 + holder_path==[]」（结构体/元组/嵌套里的 Vec 字段）；`o` 后续仍用不剥离（P5）；根在前仍拒（P7）；动态下标保守；静态数组仍按数组规则；O5–O9 根/接收者冲突保持拒；**D231 区分：Vec X3/X4 非 FP（Rust E0502/E0499）；array X3/X4 FP（R29+）；Z3/Z4 FP→R28（R28 已修允）**；IR-78/IR-79 均 CLOSED_BY_REVIEW（不重开）；A10 按 D230 更正（R25/R26 均允；R27 保持）；R21 结构体接收者保持；R22/R23/R24/R25/R26 保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R27 未 clean/未独立复核**。
