# B9-R10（无关根实参放行——**G1/G4/G5/G8b/G9b 等 FP 收口**；死亡借用根仍保守拒（NLL 活跃性未建模→R11+）；无新 IR；**P33 B9 R1–R10 收尾轮**）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D251：B9-R9 收口 9/40（`034556fa`/回填 `9c3a72df`；门 781.0s/1870；CI `51981052868` success；borrow 138；verify `85e8d379` 44/44；P33i `099a12b6`；字段读下标无关根 G2/G3/G6 放行；D13 更正非 FP=E0503 对齐；G7 R8 已允；无关根实参 G1/G4/G5/G8b/G9b FP→B9-R10+；R9 放宽实参新 FN 已回退 P-261；无新 IR；0 diff）；B9-R10 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**B9-R10 未 clean/未独立复核**（P33 终稿待；R10 待复核；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1870→1872**；`borrow_soundness` 138→**140**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R10；基线 B9-R9 `034556fa`；rustc 1.100.1 对照）
R9 把「无关根实参」登记为剩余 FP→R10+（D251）：`a: [W;2]`/`v: Vec<W>` 元素接收者，实参读取**未被任何借用占用的无关根** `o`（`o: O{i}`/`o2: Pair`）：
- **G1** `a[0].r.bump(o.i)`、**G4** `v[0].r.bump(o.i)`、**G5** `a[0].r.bump(a[0].r.b + o.i)`、**G8b** `a[0].r.add_mut(&mut o2)`、**G9b** `v[0].r.add_mut(&mut o2)`；同类 **G10** `o.i + 1`、**G11** 另一数组 `av[0].r.b`、**G12** `&mut *av[0].s`、**G13** `o.r.a`（o 持无关根）、**FN5** `o.r.b`、**FN6** `&mut *o.r`——Rust 均允；R9 拒（"不能把 `&mut` 引用…按值复制"）。
- **R9 失败尝试**：把实参规则放宽到「任意根只读标量/`&mut` 不同根」→ 借用检查在数组自动重借用事实下**未拦住** `p.b`/`q.b`/`&mut p`/`&mut q`/`p.a`（X1/X2/X5/X6/X7 变允，新 FN），已回退（P-261）。
- **根因**：数组/Vec 接收者自动重借用只把事实挂在容器根 `a`/`v`，无法从事实分辨实参根 `o` 与容器内引用根 `p/q` 的别名关系；需要**函数级**判断实参根是否被借用。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- 新增函数级扫描 `scan_fn_borrows(f) -> (HashMap<u32, usize>, bool)`：统计函数体内 `&`/`&mut` 借用根（`Unary Ref/RefMut`）、方法接收者根（`MethodCall recv`）、调用实参内借用根次数；语句/表达式覆盖 Let/Assign/AssignOp/Semi/While/For/ForEach/Unsafe/Unchecked/If/Loop/Return/Break/Continue + 常用表达式；**match/closure/asm/format 等未支持表达式 → `borrow_scan_disabled=true`（关闭无关根放行，回退 R9 保守）**；`FnBuilder` 增 `borrow_counts`/`borrow_scan_disabled`。
- 实参判定 `plain_ok(x)`：根不是接收者根；根类型非引用/指针（`Ref`/`Ptr`）；且该根借用**全部**发生在当前调用实参内（`total > arg_bcounts` 则拒；容器初始化里的 `&mut p` 等仍计入）→ 与容器无别名，放行。
- `arg_same_element`（数组）：只读标量字段/下标或 `&mut` 目标：同容器根走 R7–R9 规则（`a[_]` 字段模型）；否则 `plain_ok` 放行。
- `vec_plain_arg`（Vec）：纯标量（R28）或无关根实参（`plain_ok`）；含 `v` 的 X3/X4 与曾被借用根 X1/X2/X5/X6/X7 仍拒。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R9 | B9-R10 | rustc |
|---|---|---|---|
| G1 `a[0].r.bump(o.i)`；G4 `v[0].r.bump(o.i)`；G5 `a[0].r.bump(a[0].r.b+o.i)`；G8b `a[0].r.add_mut(&mut o2)`；G9b `v[0].r.add_mut(&mut o2)`；G10–G13；FN5/FN6 | **拒（FP）** | **允** | 允 |
| X1/X2/X5/X6/X7（p/q 被数组初始化借用）；D13/X1s（p.a 被借用 E0503）；`p.b + o.i`；Vec X1–X7；AR3/AR15 同字段 `&mut` | 拒 | **保持拒** | E0503/E0499/E0502 |
| T3/T4/O3/V1–V3/Q1/Q3–Q7/MA11 等（R10 矩阵） | 拒 | 保持拒 | 拒 |
| T1/T2/O1/O2/O4/O5/U1/U3/MA9/MA10/Q2（R10 矩阵） | 允 | 保持允 | 允 |
| R7/R8/R9 全部允许/拒用例 | — | 保持一致（`borrow_soundness` 140/140） | 允/拒一致 |
| **保守 FP（R10 边界；B9-R11 已修→允）：F_FN2 `o=W(&mut p,…); a=…; a[0].r.bump(p.b)`（o 死亡→NLL 释放 p 借用）；F_FN3 同 `&mut p`；`let x=&o; a[0].r.bump(o.i)`（共享借用死亡）；`o2.bump(1); a[0].r.bump(o2.a)`（方法借用结束） | 拒 | 拒（保守；Rust 允） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r10b.json`；sha `7378636B…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `receiver_scope_and_loop_control_matrix`（**11 允 + 13 拒**）：T1/T2/O1/O2/O4/O5/U1/U3/MA9/MA10/Q2；T3/T4/O3/O6/V1–V3/Q1/Q3–Q7/MA11。
- 新增 `unrelated_root_args_allowed_and_liveness_fp_boundary`（**12 允 + 5 拒**）：允 G1/G4/G5/G8b/G9b/G10/G11/G12/G13/FN5/FN6；拒 `p.b + o.i`（借用根）与 4 个保守 FP 边界（F_FN2/F_FN3/dead shared/dead method；R11+）。
- R9 `field_index_unrelated_root_allowed_borrowed_root_rejected` 中五例旧 FP 拒绝 → **允**（`b9r10_*_allowed`；G1/G4/G5/G8b/G9b 由 R10 修）。
- `borrow_soundness` 138→**140**；总测试 1870→**1872**（1876/6/1870/1872）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 140/140；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 140/checks 406）。
- 探针：`%TEMP%\b9r10-probe`（A_G1/G4/G5/G8b/G9b/G10–G13、F_FN2/FN3/FN5/FN6、R_X*/R_VX*/R_AR3/AR15、R_G_borrowed_*）；rustc 对照 `%TEMP%\b9r10-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `01:41:33–01:54:56`（799.3s ≈13.3min；exit 0；1872 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `9131995e`；门期间无新提交（HEAD 保持 `9131995e`）；B9-R10 只跑 CI。
- CI：**`9131995e` CI run `51984219172` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R10 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 G1/G4/G5/G8b/G9b 已收口（R10）；死亡借用根 FP 边界→R11+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10：R1–R9 已复核/verify；R10 待复核；P33 终稿待（R10 收尾轮完成）**；B8 归档 29/40；B7 归档 29/40；**B9 10/40（`9131995e` 提交/门 799.3s/1872/CI `51984219172` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R10 修**：G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6 允；X1/X2/X5/X6/X7、D13、Vec X1–X7、AR3/AR15 保持拒；**无新 FN**（R9 放宽实参导致 X1/X2/X5/X6/X7 变允的教训；R10 用函数级借用根计数 + 未支持表达式回退避免）；`p.b + o.i` 拒（E0503 对齐）。
- **保守 FP（→R11+）**：**借用根的 NLL 死亡未建模**——F_FN2/F_FN3（o 不再使用→NLL 释放；B9-R11 已修）、`let x=&o; a[0].r.bump(o.i)`（x 死亡）、`o2.bump(1); a[0].r.bump(o2.a)`（方法借用结束）——R10 以「曾借用」上界保守拒，rustc 允；与 R7–R9 的其余 FP 边界（同字段/整元素/不同索引长度/调用索引/非安全标量索引等）保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R9 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R10 未 clean/未独立复核**（`9131995e` 门 799.3s/1872/CI `51984219172` success/回填）；**P33 B9 R1–R10：R10 待复核、P33 终稿待**。
