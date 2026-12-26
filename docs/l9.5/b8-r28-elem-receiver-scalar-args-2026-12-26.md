# B8-R28（元素接收者 + 纯标量/字面量实参——**Z3/Z4 保守 FP 收口**；Vec/数组 X3/X4 区分；R28）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §6；**D231：B8 R27 收口（`eae13d3c`/回填 `cccdeabd`；门 1110.5s/1859；CI `51944234368` success；borrow 127；27/40=67.5%）；R27 无新 IR；P32e `b86b0f0f`/verify `ac7b6276`；X3/X4 区分：Vec X3/X4 非 FP（Rust E0502/E0499）、array X3/X4 FP、Z3/Z4 FP→R28+；IR-79 不重开；v49 不变**；**v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**B8 R1–R27 已收口（27/40=67.5%；R27 `cccdeabd`；门 1110.5s/1859；CI `51944234368` success；borrow 127）；R28 本轮收口 → 28/40=70%（`298aac98` 提交/门 941.6s/1860/CI `51947287062` success/回填）**；**P31 已收口（`39d51f37`/verify `8af31022`）；P32 = B8 R22–R31（R22–R27 已复核/verify；R28 待 P32c；R28–R31 待；P32 终稿待齐；不预判 v50）**；**B8-R28 未 clean/未独立复核**（P32c 待 R28；另批）；D178 C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R28 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1859→1860**；`borrow_soundness` 127→**128**；`checks` 406 不变；诊断码 102。

## 1. 背景（B8-R28；R25/R26 保守溢出 + D231 X3/X4 区分）
R25（IR-78）/R26（IR-79）为消 FN，对元素接收者（Vec/数组 `v[0].r.bump(..)`/`a[0].r.bump(..)`）**有实参**一律不自动重借用 → 拒；其中**实参为纯标量字面量/常量/标量局部**的合法调用（rustc 允）被误拒：
- **Z3**：`v[0].r.bump(1)`、`a[0].r.bump(1)`；**Z4**：`v[0].r.bump(z1)`、`a[0].r.bump(k2)`（z1/k2 为标量局部）；`v[0].r.bump(C1)`（常量）、`v[0].r.add(1,2)`（多标量）；标量实参后读 v/根/写根（VZ5/VZ6/VZ7、AZ3）rustc 均允。
- 这些实参不涉及任何根借用 → 自动重借用安全；R25/R26 一律拒为**保守 FP**（D230/D231 记 Z3/Z4 FP→R28+）。
- **D231 X3/X4 区分**：**Vec** X3 `v[0].r.bump(v[0].r.b+1)`（rustc E0502）、X4 `v[0].r.add_mut(&mut *v[0].s)`（rustc E0499）——Man 拒与 rustc 一致，**非 FP**；**array** X3 `a[0].r.bump(a[0].r.b+1)`、X4 `a[0].r.add_mut(&mut *a[0].s)`——rustc 允、Man 拒，**仍为 FP（R29+）**。

## 2. 修（`crates/l-mir/src/lower.rs` R21 自动重借用条件）
- 元素接收者（路径含 `Index`）且 `!args.is_empty()` 时：若**全部实参**为纯标量字面量/常量/标量局部（`HirExprKind::Int/Float/Char/Bool/Local/Const` 且类型为 `Int/Float/Bool/Char`）→ 自动重借用允许（实参不涉根借用；Z3/Z4 等）；否则（Field/Binary/Unary/引用局部等：`bump(p.b)`、`bump(v[0].r.b+1)`、`add_mut(&mut p)`、`add_mut(&mut *v[0].s)`）→ 仍保守不自动重借用 → 拒。
- 零实参仍允许（R25/R26）；结构体字段接收者（无 Index：`w.r.bump`）保持 R21；嵌套 `vv[0][0]`/`o.arr[0]` 同；**不改 check.rs**；R25/R26 测试中 Z3/Z4 从拒改允（R28）；Vec X3/X4 保持拒（非 FP）；array X3/X4 保持拒（FP，R30+；R29 未修）。
**不改**：IR-78/IR-79 结论（CLOSED_BY_REVIEW；不重开）；X1/X2/X5/X6/X7 仍拒；A10 按 D230（R25/R26 均允）；R24–R27 字段引用读；R22/R23；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B8-R27 | B8-R28 | rustc |
|---|---|---|---|
| VZ1 `v[0].r.bump(1)`；VZ2 `bump(z1)`；VZ3 `bump(C1)`；VZ4 `add(1,2)`；VZ5/VZ6/VZ7；AZ1 `a[0].r.bump(1)`；AZ2 `bump(k2)`；AZ3 | 拒（FP） | **允** | 允 |
| X1 `v[0].r.bump(p.b)`；X2 `...q.b`；X5 `add_mut(&mut p)`；X6 `...&mut q`；X7 `...p.a`；array 同 | 拒 | 拒（保持） | E0503/E0499 |
| **Vec X3** `v[0].r.bump(v[0].r.b+1)`；**Vec X4** `v[0].r.add_mut(&mut *v[0].s)` | 拒 | 拒（**非 FP；D231**） | E0502/E0499 |
| **array X3** `a[0].r.bump(a[0].r.b+1)`；**array X4** `a[0].r.add_mut(&mut *a[0].s)` | 拒 | 拒（**保守 FP；R30+；R29 未修**） | 允 |
| R24–R27 字段引用读 / Vec R1–R10 / 数组 A1–A11 / 结构体 W 回归 | — | 保持（`borrow_soundness` 128/128） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b8r28.json`；sha `45E00385…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `elem_receiver_scalar_args_allowed`（**10 允 + 11 拒**）：VZ1–VZ7、AZ1–AZ3 允；X1/X2/X5/X6/X7（Vec 5 + array 2）、Vec X3/X4（非 FP）、array X3/X4（FP）拒。
- 更新 R25/R26 测试：Z3/Z4 从拒改允（`*_allowed_r28`）；`borrow_soundness` 127→**128**（+1 测试）；总测试 1859→**1860**（1864/6/1858/1860）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 128/128；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 128/checks 406）。
- 探针：`%TEMP%\b8r28-probe`（VZ1–VZ7、AZ1–AZ3、VX1–VX3、AX1–AX3、VX4/AX4）；rustc 对照 `%TEMP%\b8r28-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `20:24:17–20:40:02`（941.6s ≈15.7min；exit 0；1860 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `298aac98`；门期间无新提交（HEAD 保持 `298aac98`）；B8-R28 只跑 CI。
- CI：**`298aac98` CI run `51947287062` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B8-R28 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；closed 64；P0 41/38 闭**；**IR-78/IR-79 CLOSED_BY_REVIEW（D227/D230；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**array X3/X4 保守 FP→B9-R2+（B8 R30 未跑；R29 未修；B8 归档 29/40）**；**P31 已收口；P32 = B8 R22–R31（R22–R27 已复核/verify；R28–R31 待；P32 终稿待齐；不预判 v50）**；B7 归档 29/40；**D178** C+4 冻结/暂不做 C+5；B7-R1..R29/B8-R1..R28 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B8-R28 只放行元素接收者 + **纯标量字面量/常量/标量局部**实参（Z3/Z4 等）；其余实参（根读/字段读/二元/借用）仍保守拒；零实参允；结构体接收者不变；嵌套同；**Vec X3/X4 非 FP（D231；Rust E0502/E0499）**；**array X3/X4 仍为保守 FP（rustc 允、Man 拒；B9-R2+ 真正根解析/实参分析（B8 R30 未跑））**；X1/X2/X5/X6/X7 保持拒；IR-78/IR-79 保持 CLOSED_BY_REVIEW；A10 按 D230（R25/R26 均允）；R24–R27 保持；R22/R23/R21 结构体保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B8；无发布；P0 不 waiver；L2；**B8-R28 未 clean/未独立复核**。
