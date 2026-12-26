# B9-R14（结构字段兄弟区——`sa.arr[0].r` 与 `sa.w.r` 互斥借用放行：`sa.arr[0].r.bump(sa.w.r.b)` / `add_mut(&mut *sa.w.r)` 等 FP 收口；同元素/借根仍拒；w→arr &mut、arr→arr2 &mut、Vec 死亡/循环可变持有者 FP→R15+；无新 IR；P34=B9 R11–R20）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D261：B9-R13 clean（CI attempt1 Windows DAP 偶发→重跑 `51996376635` success 4/4，head `7e1d62b9`，11m22s；回填 `e512e303`/台账 `b0ab2876`；verify `9b46b21c`；P34c `f15168af`/1A `983b508e`；门 808.3s/1875；borrow 143）；B9 13/40；B9-R14 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11–R14 完成；R15–R20 待；P34a/P34b/P34c 已入库）**；**B9-R14 未 clean/未独立复核**（P34 R11–R20 待复核/终稿；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1875→1876**；`borrow_soundness` 143→**144**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R14；基线 B9-R13 `af95bbff`；rustc 1.100.1 对照）
R13 及以前 `arg_same_element` 只按「同根 + 下标数」判元素/字段 → 结构体内**数组字段元素接收者**与**另一字段（兄弟区）**被误判重叠（D261 记 Vec 死亡/循环 FP→R14+；R14 另探得结构兄弟 FP）：
- `sa.arr[0].r.bump(sa.w.r.b)`（Rust 允：`sa.arr[0].r` 可变借用，读 `sa.w.r.b` 为不同字段；R13 拒）；
- `sa.arr[0].r.bump(sa.w.s.b)`、`sa.arr[0].r.bump(sa.w.r.b + 1)`、`sa.arr[1].r.bump(sa.w.r.b)`；
- `sa.arr[0].r.add_mut(&mut *sa.w.r)`、`sa.arr[0].r.add_mut(&mut *sa.w.s)`（Rust 允：不同字段 `arr` vs `w`；R13 拒）。
- **保持允（rustc 允）**：`sa.arr[0].r.bump(sa.arr[0].r.b + 1)`（两阶段）、`sa.arr[0].r.bump(sa.arr[1].r.b)`、`sa.arr[0].r.bump(sa.arr2[0].r.b)`、`sa.w.r.bump(sa.w.r.b + 1)`、`sa.w.r.bump(sa.arr[0].r.b)`；数组/R11–R13 全部。
- **保持拒（rustc 拒）**：`sa.arr[0].r.bump(p.b)`（E0503）、`sa.arr[0].r.add_mut(&mut p)`（E0499）、`sa.arr[0].r.add_mut(&mut p3)`（p3 在 `sa.w`；E0499）、`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499）、`sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499）、`sa.w.r.bump(p3.b)`（E0503）；`a[0]`/`a[1]` 跨索引 &mut 等。
- **保守 FP（→R15+）**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器以根 `sa` 借 `p3` 后再借 `sa` → 拒；**B9-R17 已修→允**）；`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（Rust 允；Man `same_place` 未区分下标前字段 `arr`/`arr2` → 拒）；Vec 死亡可变持有者/循环可变持有者（R13 边界保留）。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- 新增 `place_segments`（根 + 完整段序列：`f:` 字段 / `i:` 下标（常量 `i:N`，动态 `i:?`）/ `d` 解引用）。
- `arg_same_element` 增 `recv_first`（接收者根后首段；由 `place_segments(recv)` 得）与 `sibling`：同根且 `recv_first` 与实参根后首段不同（如 `f:arr` vs `f:w`）→ 兄弟区：只读 Field/Index 与 `&mut` 目标放行；同首段仍按原规则（`same_place` 同元素同字段拒、不同字段允；跨索引 `&mut` 同字段拒）。
- 调用点：`elem_args_same` 传 `recv_first`；`Unary`/`Binary`/`Cast` 递归透传 `recv_first`；RefMut 分支 `plain_ok(target,true) || sibling(target)`。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R13 | B9-R14 | rustc |
|---|---|---|---|
| `sa.arr[0].r.bump(sa.w.r.b)` / `sa.w.s.b` / `sa.w.r.b+1`；`sa.arr[1].r.bump(sa.w.r.b)`；`sa.arr[0].r.add_mut(&mut *sa.w.r)` / `&mut *sa.w.s` | **拒（FP）** | **允** | 允 |
| `sa.arr[0].r.bump(sa.arr[0].r.b+1)`；`sa.arr[0].r.bump(sa.arr[1].r.b)`；`sa.arr[0].r.bump(sa.arr2[0].r.b)`；`sa.w.r.bump(sa.w.r.b+1)`；`sa.w.r.bump(sa.arr[0].r.b)` | 允 | 保持允 | 允 |
| `sa.arr[0].r.bump(p.b)`（E0503）；`add_mut(&mut p)`（E0499）；`add_mut(&mut p3)`（E0499）；`add_mut(&mut *sa.arr[1].r)` / `&mut *sa.arr[0].r`（E0499）；`sa.w.r.bump(p3.b)`（E0503）；数组 a[0]/a[1] 跨索引 `&mut`（E0499）；R11–R13 全部拒 | 拒 | **保持拒** | E0503/E0499 |
| R7–R13 全部允许/拒用例 | — | 保持一致（`borrow_soundness` 144/144） | 允/拒一致 |
| **保守 FP（→R15+）**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；根 sa 借用检查）；`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（Rust 允；下标前字段未区分）；Vec 死亡/循环可变持有者 | 拒 | 拒（保守） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r14.json`；sha `6F091879…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `struct_sibling_field_receiver_allowed_and_same_element_mut_rejected`（**11 允 + 9 拒 + 2 保守 FP 拒**）：允兄弟读/s/binary/另一索引/兄弟 &mut/自读/跨索引/跨 arr2/w 自读/w 接收 arr 读；拒借根 p/q/p3/q3、w 根读、`&mut p`/`&mut p3`、同元素同字段 `&mut`、跨索引同字段 `&mut`；FP 拒 w→arr &mut、arr→arr2 &mut。
- R13 测试注释更新（Vec 死亡/循环 FP→R15+）；R11/R12 保持。
- `borrow_soundness` 143→**144**；总测试 1875→**1876**（1880/6/1874/1876）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 144/144；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 144/checks 406）。
- 探针：`%TEMP%\b9r14-probe`（A_sa_* 兄弟/同元素/跨 arr2；R_sa_* 借根/同元素；R_sa_arr_mut_arr2；A_sa_w_mut_arr）；rustc 对照 `%TEMP%\b9r14-rust`（arr_mut_arr2 允、arr0_w_s 允、arr_mut_w_s 允、arr2_cross 允；arr_mut_self/arr_mut_other E0499；arr/w 借根 E0503/E0499）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `03:45:48–03:59:39`（828.0s ≈13.8min；exit 0；1876 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `6d6c3e4a`；门期间无新提交（HEAD 保持 `6d6c3e4a`）；B9-R14 只跑 CI。
- CI：**`6d6c3e4a` CI run `51999215688` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R14 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20 启动（task-99/100/101；R11–R14 完成；R15–R20 待；P34a/P34b/P34c 已入库）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；w→arr &mut、Vec 死亡/循环可变持有者 FP→R16+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 14/40（`6d6c3e4a` 提交/门 828.0s/1876/CI `51999215688` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R14 修**：结构体内数组字段元素接收者与兄弟字段（`arr` vs `w`）互斥借用 → 只读/`&mut` 放行（Rust 字段模型）；同元素/同字段跨索引 `&mut`、借根（p/q/p3/q3）、w 根读 → 拒（E0503/E0499 对齐）；数组/R11–R13 全部保持；无新 FN（sibling 仅在根后首段不同时放行；同首段仍按原规则）。
- **保守 FP（→R15+）**：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器根 sa 借 p3 后再借 sa → 拒）；`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（Rust 允；`same_place` 未区分下标前字段）；Vec 死亡可变持有者/循环可变持有者（R13 边界保留）；其余 R7–R13 FP 边界保留。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R13 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R14 未 clean/未独立复核**（`6d6c3e4a` 门 828.0s/1876/CI `51999215688` success/回填）；**P34 R11–R20：R11–R14 完成、R15–R20 待；P34 复核/终稿待**。
