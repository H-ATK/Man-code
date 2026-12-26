# B9-R8（数组元素接收者动态下标实参允许——**RB4 等 FP 收口**；字段下标/同字段 `&mut`/根实参仍拒；无新 IR；B9 第八轮）——2026-12-27

> **Lead correction（D251，2026-12-27 01:4x）**：**D13 `a[p.a].r.b` 不是 FP**——R9/verify `85e8d379`/P33i `099a12b6` 确认被借用根字段读拒与 Rust **E0503 对齐**；R8/D249 “D13 FP→R9+” 标注误差已更正；**G7 在 R8 已允（非 R9 变化）**；实际 R9 变化 **G2/G3/G6 无关根字段读下标 R8 拒→R9 允**；**无关根实参 G1/G4/G5/G8b/G9b 仍 FP→B9-R10+**；X1/X2/X5/X6/X7/Vec/AR3/AR15 保持拒；R9 曾放宽实参致 X1/X2/X5/X6/X7 变允（新 FN）已回退；R9 最终无新 FN/新 IR；v55 不变；不预判 v56。


> **状态**：实现/测试完成；门/CI 回填 §6；**D248：B9-R7 收口 7/40（`91b62647`/回填 `4f240ea0`；门 786.4s/1868；CI `51975097287` success；borrow 136；verify `44316d4b` 40/40；P33g `7b114354`；array X3/X4 FP 收口；无新 IR；RB4 动态下标 FP→B9-R8+；R1–R6 各 2 diff 预期；B8/B7 0 diff；B7 66 R7 0 diff）；B9-R8 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**B9-R8 未 clean/未独立复核**（P33 R8–R10 待；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1868→1869**；`borrow_soundness` 136→**137**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R8；基线 B9-R7 `91b62647`；rustc 1.100.1 对照）
R7 允许数组元素接收者「同元素/同字段」实参，但 `place_parts` 只接受**常量** Index → 动态下标仍保守拒（R7 边界 FP；D248 记 RB4）：
- **RB4 / D1** `let i = 1; a[0].r.bump(a[i].r.b + 1)`；**D2** `i = 0`；**D3** `a[0].r.add_mut(&mut *a[i].s)`；**D4** `i = 1`；**D6** `a[i].r.bump(a[i].r.b + 1)`；**D8** `a[i].r.bump(a[j].r.b + 1)`；**D9** `a[i].r.add_mut(&mut *a[i].s)`；**D12** `a[i].r.add_mut(&mut *a[i + 1].s)`——Rust 均允（`a[_]` 模型）；旧 Man 拒（"不能把 `&mut` 引用（`a[…].r`）按值复制出来"）。
- **保持拒（rustc 拒/保守）**：D5 `a[0].r.add_mut(&mut *a[i].r)`、D10 `a[i].r.add_mut(&mut *a[j].r)`（同字段 E0499）；D11 `a[i].r.bump(p.b)`（根 p，E0503）；D13 `a[p.a]` 字段读下标——**B9-R9 更正：非 FP**；Rust 类比 `a[p.a as usize].r.bump(...)` = E0503（读被 a 借用的 p.a）；Man 拒一致；Vec X3/X4 保持拒（D231）；X1/X2/X5/X6/X7 保持拒。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- 新增 `idx_expr_ok`：下标表达式安全——常量/标量局部/标量二元·一元·强转（`a[i]`、`a[i+1]`、`a[0]`）；字段读/调用等保守拒。
- `place_parts`：Index 接受安全动态下标（占位，仅索引个数参与同根判定）；其余 R7 规则不变（仅数组接收者、根局部==接收者根、`&mut` 字段后缀首字段非空且 != 接收者首字段）。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R7 | B9-R8 | rustc |
|---|---|---|---|
| D1 `a[0].r.bump(a[i].r.b+1)`；D2；D3 `&mut *a[i].s`；D4；D6 `a[i].r.bump(a[i].r.b+1)`；D8 `a[i].r.bump(a[j].r.b+1)`；D9；D12 `a[i].r.add_mut(&mut *a[i+1].s)` | **拒（FP）** | **允** | 允 |
| D5/D10 同字段 `&mut`（动态下标）；D11 根 p；D13 `a[p.a]` 字段下标；X1/X2/X5/X6/X7；Vec X3/X4 | 拒 | 拒（保持；D13 保守） | E0499/E0503/类型（D13）/E0502·E0499 |
| R7 X3/X4/AR4/AR5/AR9/AR10/AR16；Z3/Z4；零实参；结构体接收者；`a[0].r.a=9`；`a[0].r.bump(1)` | 允 | 保持允 | 允 |
| B9-R1–R7 回归 | — | 保持（`borrow_soundness` 137/137） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r8.json`；sha `2DB9BB32…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `array_elem_dynamic_index_args_allowed`（**8 允 + 4 拒**）：允 D1/D2/D3/D4/D6/D8/D9/D12；拒 D5/D10/D11/D13。
- `borrow_soundness` 136→**137**；总测试 1868→**1869**（1873/6/1867/1869）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 137/137；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 137/checks 406）。
- 探针：`%TEMP%\b9r8-probe`（D1–D13）；rustc 对照 `%TEMP%\b9r8-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `00:45:58–00:58:54`（773.0s ≈12.9min；exit 0；1869 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `7910c7d4`；门期间无新提交（HEAD 保持 `7910c7d4`）；B9-R8 只跑 CI。
- CI：**`7910c7d4` CI run `51977521469` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R8 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段下标/调用索引仍保守 FP→R9+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（R1–R7 已复核/verify；R8–R10 待；P33 终稿待；不预判 v56）**；B8 归档 29/40；B7 归档 29/40；**B9 8/40（`7910c7d4` 提交/门 773.0s/1869/CI `51977521469` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **RB4/动态下标 FP 收口（FP→允）**：D1/D2/D3/D4/D6/D8/D9/D12 允；同字段 `&mut`（D5/D10）、根 p（D11）、字段下标（D13）、X1/X2/X5/X6/X7、Vec X3/X4 保持拒；动态下标仅限安全标量表达式（局部/常量/标量运算/强转）；**字段读索引 `a[p.a]` 保守拒（FP 边界→R9+；Rust 类型层面需 usize）**；调用/块索引 → 保守拒；无新 P0 候选（B9-R8 无新 FN；未登记 IR）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R7 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R8 未 clean/未独立复核**（`7910c7d4` 门 773.0s/1869/CI `51977521469` success/回填）。
