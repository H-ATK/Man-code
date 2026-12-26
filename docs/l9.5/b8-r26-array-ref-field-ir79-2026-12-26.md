# B8-R26（数组元素里的 `&mut` 引用字段读后读根——**FP 修复**；同时发现数组元素接收者 FN 候选 **IR-79** 并保守收口；R26）——2026-12-26

> **Lead correction（D230，2026-12-26 20:0x）**：§4 把 **A10（if 条件分支）列为“R25 拒→R26 允”过宽**；verify `28220d81` 与 independent P32d 一致：`array_cond_branch_root_allowed` R25/R26 **均允（0→0）**；实际 R25 拒→R26 允的是 **A1–A4 + `array_plain_field`（A10b）**；A8/A9/A11 保持拒（Rust E0503）。R26 测试/报告/台账按此更正；IR-79 仍按 D230 收口（X1/X2/X5/X6/X7 改拒；X3/X4/Z3/Z4 保守 FP→R27+）。


> **状态**：实现/测试完成；门/CI 回填 §6；**D228：IR-79 [P0] OPEN（R26 发现；R26 保守收口；X3/X4/Z3/Z4 保守 FP→R27+）；v48 79/OPEN 8（P0 4：IR-01/02/03/79；P2 4）；CLOSED_BY_REVIEW 62；closed 63；P0 41/37 闭**；**D227：IR-78 → CLOSED_BY_REVIEW [P0]（R25 `bfcb0c29` 保守收口；verify `55b2040d`；independent P32c `80b1e129`；Z3/Z4 保守 FP→R26+；P31 覆盖缺口记录）；v47 78/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 62；CWL 1；FIXED 4；PARTIAL 4；closed 63；P0 40/37 闭**；**B8 R1–R25 已收口（25/40=62.5%；R25 `78a162c4`；门 1059.0s/1856；CI `51937899340` success；borrow 124）；R26 本轮收口 → 26/40=65%**；**P31 已收口（`39d51f37`/verify `8af31022`）；P32 = B8 R22–R31（R22–R25 已复核/verify；R26–R31 待；P32 终稿待齐；不预判 v48）**；**IR-79 [P0] OPEN（R26 发现；D228 登记；R26 保守收口完成；`31282152` 提交/门 1010.6s/1858/CI `51941099709` success/回填；X3/X4/Z3/Z4 保守 FP→R27+；待 Lead/P32c 复核/关闭；不自行关闭）**；**B8-R26 未 clean/未独立复核**（P32c 待 R26；另批）；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R26 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1856→1858**；`borrow_soundness` 124→**126**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B8-R26；B8-R25 `bfcb0c29` 代码；rustc 1.100.1 对照）
**（A）数组元素引用字段读 FP**：`a: [W; 1]` 元素聚合含 `&mut` 引用字段，经元素字段引用读（`a[0].r.b`）后读根（`p.b`/`q.b`）在二元/调用/聚合中——Rust NLL：`a[0]` 是 a 最后使用 → 元素内借用结束 → 后续读根允；旧 `ref_field_strip_prefix` 只认结构体字段/Vec 元素（`Field "ptr"`），R6 数组事实 `holder_path==[Field "#0", Field r]` 与投影 `[Index(0), Field r, Deref, ...]` 不命中 → 拒：A1 `a[0].r.b + p.b`、A2 `+ q.b`、A3 `f(a[0].r.b,p.b)`、A4 `(a[0].r.b,p.b)`。
**（B）数组元素接收者 FN（新 P0 候选 IR-79）**：R21 对**数组元素** `&mut` 引用字段方法接收者（`a[0].r.bump(..)`；投影 `[Index, Field r]`；R25 只覆盖 Vec 的 `Field "ptr"`）自动重借用事实挂容器 a 而非元素根 p/q → 有实参时漏检：X1 `a[0].r.bump(p.b)`、X2 `...q.b`、X5 `a[0].r.add_mut(&mut p)`、X6 `...&mut q`、X7 `...p.a`（Man 允 vs rustc E0503/E0499）；X3 `a[0].r.bump(a[0].r.b+1)`、X4 `a[0].r.add_mut(&mut *a[0].s)` rustc 允。

## 2. 修
**（A）`crates/l-borrow/src/check.rs` `ref_field_strip_prefix`**：
- 前缀构建把**常量** `Index` 归一为 `Segment::Field("#i")`（与 R6 数组元素事实/key_from_projections 一致）；动态下标保留 `Index`（不匹配，保守）；嵌套 `o.arr[0]...` 同。
- 精确 `holder_path==prefix` 命中 → 返该前缀；数组**普通字段**读（`a[0].k + p.b`；无 Deref 或无精确命中）→ 若 local 为 Array 且存在元素事实 holder_path 以元素前缀（`[Field "#0"]`/`[Field arr, Field "#0"]`）开头 → 返空前缀（与 Vec Y1 同：a 最后使用且 rhs 不经 a → 该 holder 借用已死）。R22 Binary/R8 Call/R12 Aggregate 共用 helper。
**（B）`crates/l-mir/src/lower.rs` R21 自动重借用条件（保守收口 IR-79）**：R25 的「Vec 元素（`Field "ptr"`）」条件扩展为「接收者路径含 `Index`（Vec 或数组元素）」+ `!args.is_empty()` → 不自动重借用，回落 `copy` → 拒；零实参仍允许；结构体字段接收者（无 Index：`w.r.bump`）保持 R21；嵌套 `vv[0][0]`/`o.arr[0]` 覆盖。
**不改**：IR-78 结论（CLOSED_BY_REVIEW；R26 不重开）；R24/R25 Vec 逻辑（回归保持）；R23/R22/R21 结构体；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. ⚠ IR-79 [P0] OPEN（R26 发现；**D228 登记为 OPEN；R26 保守收口；待 Lead/P32c 复核/关闭；不自行关闭**）
**数组元素 `&mut` 引用字段方法接收者自动重借用（R21 lowering）事实根记录错误 → FN**（与 IR-78 同类；IR-78 只修了 Vec 的 `Field "ptr"`，数组 `Index` 未覆盖）：R21 前 `copy a[0].r` 会拒（FP）；R21 自动重借用后 X1/X2/X5/X6/X7 变允（FN；rustc E0503/E0499）。R26 保守收口后 X1/X2/X5/X6/X7 拒；X3/X4（rustc 允）与 Z3/Z4 同成保守 FP；零实参 `a[0].r.bump0()` 仍允（Z1/Z2；rustc 允）；结构体接收者不变（Z5 允/Z6 拒）。**D228 已登记 IR-79 [P0] OPEN（R26 保守收口；X3/X4/Z3/Z4 保守 FP→R27+）；待 Lead/P32c 复核/关闭；R26 不自行关闭**。

## 4. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R25 | B8-R26 | rustc |
|---|---|---|---|
| A1 `a[0].r.b+p.b`；A2 `+q.b`；A3 `f(a[0].r.b,p.b)`；A4 `(a[0].r.b,p.b)`；A5 `a[0].r.b; p.b`；A6 alone；A7 `a[0].r.b; a[0].s.b`；A10 if 条件体读根；普通字段 `a[0].k+p.b` | 拒（FP） | **允** | 允 |
| A8 `a[0].r.b; p.b; a[0].s.b`；A9 `p.b+a[0].r.b`；A11 while 体真实读 p.b | 拒 | 拒（保持） | E0503 |
| X1 `a[0].r.bump(p.b)`；X2 `...q.b`；X5 `...add_mut(&mut p)`；X6 `...&mut q`；X7 `...p.a` | **允（FN）** | **拒** | E0503/E0499 |
| X3 `a[0].r.bump(a[0].r.b+1)`；X4 `add_mut(&mut *a[0].s)` | 允 | **拒（保守 FP）** | 允 |
| Z1/Z2 零实参；Z3 字面量实参；Z4 无关标量实参 | 允 | 允 / **拒（Z3/Z4 保守 FP）** | 允 |
| Vec R1/R2/R3/R4 字段读；R5 后续用 v 拒；R7 根实参拒；R8 字面量拒（R25 保守 FP）；R6 零实参允；结构体 R9 允/R10 拒 | — | 保持（回归） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r26.json`；sha `AB8923D2…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 5. 测试
- 新增 `array_ref_field_read_allowed`（**9 允 + 3 拒**：A1/A2/A3/A4/A5/A6/A7/A10/普通字段；A8/A9/A11）与 `array_elem_receiver_ir79_conservative`（**3 允 + 10 拒**：Z1/Z2/Z5；X1/X2/X3/X4/X5/X6/X7/Z3/Z4/Z6）。
- `borrow_soundness` 124→**126**；总测试 1856→**1858**（1862/6/1856/1858）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 126/126；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 126/checks 406）。
- 探针：`%TEMP%\b8r26-probe`（A1–A11、X1–X7、Z1–Z4、R1–R10）；rustc 对照 `%TEMP%\b8r26-rust`。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `19:27:29–19:44:23`（1010.6s ≈16.8min；exit 0；1858 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `31282152`；门期间/门后他人 docs-only 提交（D228 IR-79 登记 `241abab6`）未改代码；B8-R26 只跑 CI。
- CI：**`31282152` CI run `51941099709` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R26 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **D228：IR-79 [P0] OPEN（R26 发现数组元素接收者 FN；R26 保守收口；X3/X4/Z3/Z4 保守 FP→R27+；待 Lead/P32 复核/关闭）；v48 79/OPEN 8（P0 4：IR-01/02/03/79；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 62；CWL 1；FIXED 4；PARTIAL 4；closed 63；P0 41/37 闭**；**IR-78 CLOSED_BY_REVIEW（D227；R25 `bfcb0c29`；verify `55b2040d`；independent `80b1e129`；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**P31 已收口；P32 = B8 R22–R31（R22–R25 已复核/verify；R26 待 P32c；R27–R31 待；P32 终稿待齐；不预判 v49）**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R26 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 7. 边界（诚实）
- B8-R26 修数组元素字段引用读（**A1–A4 + 普通字段/A10b**；A10 条件分支 R25/R26 均允——D230 更正；A8/A9/A11 仍拒）；数组接收者 FN 候选 **IR-79 保守收口**（X1/X2/X5/X6/X7 改拒；X3/X4 保守 FP；Z3/Z4 保守 FP）；**Z3/Z4（Vec/数组接收者 + 字面量/无关标量实参；rustc 允）仍为保守 FP（R27 候选；D227 记 R26+；本轮未真正根解析/实参分析）**；数组动态下标不匹配（保守）；a 后续仍用不剥离；根在前仍拒；Vec/结构体接收者语义保持（R24/R25 回归）；IR-78 保持 CLOSED_BY_REVIEW（不重开）；R21 结构体接收者保持；R22/R23/R24/R25 保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R26 未 clean/未独立复核**；**IR-79 未登记/未关闭**。
