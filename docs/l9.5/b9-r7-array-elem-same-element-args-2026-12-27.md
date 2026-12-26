# B9-R7（数组元素接收者「同元素/同字段」实参允许——**array X3/X4 FP 收口**；Vec X3/X4 仍拒；B9 第七轮）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D246：IR-82 → CLOSED_BY_REVIEW [P0]（B9-R6 `0ca19b69`/回填 `25e428a3` 保守收口；verify `bdf438a5`；independent P33f `9376e426`；H1/H2/H3/H5/H11/I6 改拒；I2 R5 已拒更正；array X3/X4 FP→B9-R7+；B7 66 诊断变化分类不变）；v55 82/CLOSED 66/OPEN 7（P0 3：IR-01/02/03；P2 4；closed 67；P0 44/41）；B9-R6 收口 6/40（门 810.9s/1867；CI `51972248274` success；borrow 135）；B9-R7 WIP；P33 R1–R6 复核/verify；R7–R10 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**B9-R7 未 clean/未独立复核**（P33 R7–R10 待；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1867→1868**；`borrow_soundness` 135→**136**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R7；基线 B9-R6 `0ca19b69`；rustc 1.100.1 对照）
**array X3/X4（R26–R28 保守 FP；D231 区分：Vec X3/X4 非 FP、array X3/X4 FP）**：`a: [W; 1]`（`W { r: &mut Pair, s: &mut Pair }`）元素字段 `&mut` 接收者 + 实参：
- **X3** `a[0].r.bump(a[0].r.b + 1)`（自读同元素）——Rust 允（两阶段借用）；R25–R28 Man 拒（"不能把 `&mut` 引用（`a[…].r`）按值复制出来"）；
- **X4** `a[0].r.add_mut(&mut *a[0].s)`（借同元素**不同字段**）——Rust 允；Man 拒；
- 同类 Rust 允：`a[0].r.bump(a[0].s.b + 1)`、`a[0].r.bump(a[0].r.b + a[0].s.b)`、不同元素 `a[0].r.bump(a[1].r.b + 1)` / `a[0].r.add_mut(&mut *a[1].s)`、反向 `a[1].r.bump(a[0].r.b + 1)`（`[W(p,q),W(r,s)]`）。
- 根因：`lower.rs` R21 元素接收者（路径含 `Index`）+ 有实参时保守不自动重借用（R25/R26 消 IR-78/IR-79 FN）；R28 仅放行纯标量实参（Z3/Z4）；同元素/不同字段实参仍拒。
- **保持拒（rustc 拒；R7 验证）**：X1 `a[0].r.bump(p.b)`、X2 `q.b`、X5 `add_mut(&mut p)`、X6 `&mut q`、X7 `p.a`；AR3 `a[0].r.add_mut(&mut *a[0].r)`、AR15 `a[0].r.add_mut(&mut *a[1].r)`（同字段 E0499）；RB1 `add_mut(a[0].r)`（移动 `&mut` E0499）；RB2 `a[0].r.bump_w(&a[0])`（E0502）；AR17 `&mut a[1]`（不可写）；**Vec X3/X4（Rust E0502/E0499；D231 非 FP）保持拒**；动态下标 RB4 `a[i].r.b`（Rust 允；Man 保守拒，边界 FP→R8+）。

## 2. 修（`crates/l-mir/src/lower.rs` R21 元素接收者）
- `elem_args_conflict = crosses_elem && !args.is_empty() && !(elem_args_safe || elem_args_same)`；新增 `elem_args_same`（仅**数组**接收者：首 Index 的基类型 `Array`；Vec 仍拒）：
  - `place_parts`：从 HIR 取根局部 + 常量 Index 序列 + 字段序列（Field/Index/Unary Deref）；
  - `post_index_fields`：首个 Index 之后的字段后缀；`first_index_base_is_array`：首 Index 基类型为数组；
  - `arg_same_element`：标量字面量/常量/标量局部 → 安全；字段/下标 → 同根、索引个数相同（常量）；一元（`&`/`&mut`/`*`/`-`/`!`）/二元/强转递归；`&mut` 目标 → 同根同索引个数且**字段后缀首字段非空且 != 接收者首字段**（同字段/整元素 → 拒；不同元素按 rustc `a[_]` 字段模型：`&mut *a[1].s` 允、`&mut *a[1].r` 拒）；调用/块/动态下标 → 拒。
- 放行：X3/X4 及同类；保持：X1/X2/X5/X6/X7、Vec X3/X4、同字段 `&mut`、AR17、RB1/RB2；array Z3/Z4、零实参、结构体接收者、不同元素读/不同字段借不变。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R6 | B9-R7 | rustc |
|---|---|---|---|
| X3 `a[0].r.bump(a[0].r.b+1)`；X4 `a[0].r.add_mut(&mut *a[0].s)`；AR4 `a[0].s.b` 读；AR5 两字段读；AR9 `a[1].r.b`；AR10 `&mut *a[1].s`；AR16 反向 | **拒（FP）** | **允** | 允 |
| X1/X2/X5/X6/X7；AR3/AR15 同字段 `&mut`；AR17 `&mut a[1]`；RB1 移动 `&mut`；RB2 `&a[0]`；Vec X3/X4；RB4 动态下标 | 拒 | 拒（保持） | E0503/E0499/E0502/E0596/允（RB4 FP） |
| array Z3/Z4、零实参、结构体接收者、`a[0].r.a=9`、`a[0].r.bump(1)` | 允 | 保持允 | 允 |
| B9-R1–R6 回归 | — | 保持（`borrow_soundness` 136/136） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r7.json`；sha `2B18551E…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `array_elem_same_element_args_allowed`（**7 允 + 6 拒**）：允 X3/X4/AR4/AR5/AR9/AR10/AR16；拒 AR3/AR15/AR6b/AR7b/Vec X3/Vec X4。
- 旧 FP 拒绝改允（4 处）：`b8r26_ir79_x3/x4_array_recv_*` → `b9r7_array_elem_*_allowed`；`b8r28_array_x3/x4_*_rejected_fp` → `b9r7_array_*_allowed_r28`（array X3/X4 收口；Vec X3/X4 仍拒）。
- `borrow_soundness` 135→**136**；总测试 1867→**1868**（1872/6/1866/1868）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 136/136；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 136/checks 406）。
- 探针：`%TEMP%\b9r7-probe`（AR1–AR17、RB1–RB5、X3/X4、K1–K7）；rustc 对照 `%TEMP%\b9r7-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `00:25:49–00:38:59`（786.4s ≈13.1min；exit 0；1868 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `91b62647`；门期间无新提交（HEAD 保持 `91b62647`）；B9-R7 只跑 CI。
- CI：**`91b62647` CI run `51975097287` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R7 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**array X3/X4 已收口（R7；Vec X3/X4 仍拒；动态下标 RB4 已收口（R8；字段下标/调用仍 FP→R9+））**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（R1–R6 已复核/verify；R7–R10 待；P33 终稿待；不预判 v56）**；B8 归档 29/40；B7 归档 29/40；**B9 7/40（`91b62647` 提交/门 786.4s/1868/CI `51975097287` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **array X3/X4 收口（FP→允）**：X3/X4 及同类（AR4/AR5/AR9/AR10/AR16）允；X1/X2/X5/X6/X7、同字段 `&mut`（AR3/AR15，E0499）、RB1/RB2、AR17、**Vec X3/X4** 保持拒；**动态下标 RB4 `a[i].r.b` 仍保守拒（Rust 允；FP→R8+）**；调用实参/块/不同索引个数 → 保守拒（FP 边界）；`&mut` 仅按字段后缀判（rustc `a[_]` 模型）；无新 P0 候选（B9-R7 无新 FN；R7 未登记 IR）。
- **B7 66 诊断变化（D245/D246 verify；分类不变）**：B9-R6 后 B7 #66 由 `E-BORROW-CONFLICT` 变 `E-ASSIGN-IMMUTABLE`（仍拒；非新 FN/FP）；记录。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R6 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R7 未 clean/未独立复核**（`91b62647` 门 786.4s/1868/CI `51975097287` success/回填）。
