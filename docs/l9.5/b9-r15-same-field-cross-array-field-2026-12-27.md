# B9-R15（同字段名跨数组字段——`sa.arr[0].r` 与 `sa.arr2[0].r` 互斥借用放行：`add_mut(&mut *sa.arr2[0].r)` 等 FP 收口；同元素/跨索引同字段/借根仍拒；w→arr &mut FP→R17+（Vec 死亡/循环持有者 R16 已修）；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D262：B9-R14 收口 14/40（`6d6c3e4a`/回填 `e8efee58`；门 828.0s/1876；CI `51999215688` success 4/4；borrow 144；verify `5aac0be2` 48/48；结构兄弟字段互斥借用放行；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者 FP→R15+；无新 IR/FN；R13 22/R12..R1/B8/B7 0 diff）；B9-R15 WIP；P34d `812c0ce1` 已入库；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11–R15 完成；R16–R20 待；P34a/P34b/P34c/P34d 已入库）**；**B9-R15 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1876→1877**；`borrow_soundness` 144→**145**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R15；基线 B9-R14 `6d6c3e4a`；rustc 1.100.1 对照）
R14 以「同根且根后首段不同」放行结构兄弟字段（`arr` vs `w`），但 `same_place` 只按「同根 + 下标数」判同元素，忽略**下标前字段**：`sa.arr[0].r` 与 `sa.arr2[0].r`（同字段名 `r`、`arr` vs `arr2` 不同字段）被误判同元素 → `&mut` 迭代 FP（D262 记 w→arr/arr→arr2 &mut、Vec 死亡/循环 FP→R15+；R15 修 arr/arr2）：
- `sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（Rust 允：互斥字段 `arr`/`arr2`；R14 拒）；
- 同类：`sa.arr[0].r.add_mut(&mut *sa.arr2[1].r)`、`sa.arr[0].r.add_mut(&mut *sa.arr2[0].s)`、`sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)`。
- **保持允（rustc 允）**：`sa.arr[0].r.bump(sa.arr2[0].r.b)`（读跨数组字段；R14 已允）、R14 兄弟字段（`sa.w`）/自读/跨索引读全部。
- **保持拒（rustc 拒）**：同元素同字段 `sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499）、跨索引同字段 `sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499）、`sa.arr[0].r.bump(p.b)`（E0503）、`sa.w.r.bump(p3.b)`（E0503）、`add_mut(&mut p)`/`add_mut(&mut p3)`（E0499）；R14 全部拒保持。
- **保守 FP**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器根 `sa` 借 `p3` 后再借 `sa` → 拒；**B9-R17 已修→允**）；Vec 死亡可变持有者/循环可变持有者（R13 边界保留；**B9-R16 已修：`o` 未用/调用前读/循环内未用 → 允；移动/借出/活跃/容器别名仍拒**）；`sa.arr[0].r.add_mut(&mut *sa.arr[2].r)` 越界由执行期检查；其余 R7–R14 FP 边界保留。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- `arg_same_element` 增 `recv_prefix: &[String]`（接收者首 `i:` 前的段前缀，如 `["l0","f:arr"]`）；`same_place` 除原「同根 + 同下标数」外，要求**实参首 `i:` 前段前缀与 `recv_prefix` 完全一致**；不一致 → 非同一元素（由 `sibling`/`plain_ok` 判）；一致 → 原规则（同元素同字段 `&mut` 拒、不同字段允、跨索引同字段 `&mut` 拒）。
- 调用点：`elem_args_same` 传 `&recv_prefix`；`Unary`/`Binary`/`Cast` 递归透传；`arg_same_element` 加 `#[allow(clippy::too_many_arguments)]`（8 参数）。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R14 | B9-R15 | rustc |
|---|---|---|---|
| `sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)` / `sa.arr2[1].r` / `sa.arr2[0].s`；`sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)`；`sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)` | **拒（FP）** | **允** | 允 |
| `sa.arr[0].r.bump(sa.arr2[0].r.b)`；R14 兄弟/`w`/自读/跨索引读/跨数组读 | 允 | 保持允 | 允 |
| `sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499）；`add_mut(&mut *sa.arr[1].r)`（E0499）；`bump(p.b)`（E0503）；`sa.w.r.bump(p3.b)`（E0503）；`add_mut(&mut p)`/`add_mut(&mut p3)`（E0499）；R14 全部拒 | 拒 | **保持拒** | E0499/E0503 |
| R7–R14 全部允许/拒用例 | — | 保持一致（`borrow_soundness` 145/145） | 允/拒一致 |
| **保守 FP（→R16+）**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；根 sa 借用检查）；Vec 死亡/循环可变持有者 | 拒 | 拒（保守） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r15.json`；sha `47346B5E…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `same_field_name_cross_array_field_allowed`（**9 允 + 7 拒 + 1 保守 FP 拒**）：允 arr→arr2 &mut（同/异索引、`s`）、arr1→arr2、arr2→arr；跨数组读、兄弟读、自读、跨索引读；拒同元素同字段、跨索引同字段、借根 p/q、`&mut p`/`&mut p3`、w 根 p3；FP 拒 w→arr &mut。
- R14 `struct_sibling_field_receiver_allowed_and_same_element_mut_rejected` 的 `b9r14_fp_arr_mut_arr2_rejected` 移入 R15 允（`b9r15_arr_mut_arr2_allowed`）；注释 FP→R16+；R11–R13 保持。
- `borrow_soundness` 144→**145**；总测试 1876→**1877**（1881/6/1875/1877）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 145/145；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 145/checks 406）。
- 探针：`%TEMP%\b9r15-probe`（A15_arr_mut_arr2_0/1、A15_arr_mut_arr2_s、A15_arr1_mut_arr2、A15_arr2_mut_arr、A15_arr0_w；R15_arr_mut_self0/R15_arr_mut_other1/R15_borrowed_root/R15_w_mut_arr）；rustc 对照 `%TEMP%\b9r14-rust`（arr_mut_arr2 允、arr0_w_s 允、arr_mut_w_s 允、arr2_cross 允；arr_mut_self/arr_mut_other E0499；arr/w 借根 E0503/E0499）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `04:08:19–04:21:51`（809.0s ≈13.5min；exit 0；1877 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `f2757418`；门期间无新提交（HEAD 保持 `f2757418`）；B9-R15 只跑 CI。
- CI：**`f2757418` CI run `52001846488` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R15 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11–R15 完成；R16–R20 待；P34a/P34b/P34c/P34d 已入库）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；w→arr &mut、Vec 死亡/循环可变持有者 FP→R16+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 15/40（`f2757418` 提交/门 809.0s/1877/CI `52001846488` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R15 修**：结构体内同字段名、不同数组字段（`arr` vs `arr2`）的互斥借用 → 读/`&mut` 放行（Rust 字段模型）；同元素同字段 `&mut`、跨索引同字段 `&mut`、借根 p/q/p3、w 根读 → 拒（E0499/E0503 对齐）；R7–R14 全部保持；无新 FN（前缀不同仅在 `sibling`/`plain_ok` 进一步判定；前缀相同仍按原规则）。
- **保守 FP（→R16+）**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器根 sa 借 p3 后再借 sa → 拒）；Vec 死亡可变持有者/循环可变持有者（R13 边界保留）；其余 R7–R14 FP 边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R14 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R15 未 clean/未独立复核**（`f2757418` 门 809.0s/1877/CI `52001846488` success/回填）；**P34 R11–R20：R11–R15 完成、R16–R20 待；P34 复核/终稿待**。
