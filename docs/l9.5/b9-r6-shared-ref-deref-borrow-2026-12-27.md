# B9-R6（**⚠ 新 P0 候选 IR-82**：显式 `&mut *s.r`/`*s.r = …` 经共享引用字段仍可变更；`deref_behind_shared` 保守收口；B9 第六轮）——2026-12-27

> **Lead correction（D244，2026-12-27 00:1x）**：报告将 **I2 `&mut s.r`（`s:&W`）列为 R5 允→R6 拒过宽**；independent P33f 确认 **I2 在 B9-R5 已拒（1→1）**；实际 R6 变化为 **H1/H2/H3/H5/H11/I6 + G1/G4**；保持允 H6–H10/I1/I3/I5；保持拒 G10/G6/G7/G8/G2/G3；**IR-82 仍按 D244 登记（R6 保守收口；H1/H2/H3/H5/H11/I6 改拒）**；array X3/X4→B9-R7+；v54；不预判 v55。


> **状态**：实现/测试完成；门/CI 回填 §6；**D243：IR-81 → CLOSED_BY_REVIEW [P0]（B9-R5 `8275f102`/回填 `33bed442` 保守收口；verify `33b3cd11`；independent P33e `a9aada7b`；D1/E1/E3b/F6/F1/E2/E3 改拒；array X3/X4 FP→B9-R6+）；v53 81/CLOSED 65/OPEN 7（P0 3：IR-01/02/03；P2 4；closed 66；P0 43/40）；B9-R5 收口 5/40（门 791.0s/1866；CI `51969817624` success；borrow 134）；B9-R6 WIP；P33 R1–R5 复核/verify；R6–R10 待**；**IR-78/IR-79/IR-80/IR-81 CLOSED_BY_REVIEW（D227/D230/D239/D243）**；**B9-R6 未 clean/未独立复核（P33 R6–R10 待）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-hir/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1866→1867**；`borrow_soundness` 134→**135**；`checks` 406 不变；诊断码 102。

## 1. ⚠ IR-82 CLOSED_BY_REVIEW（D246）（B9-R6 发现；**D244 登记 OPEN；B9-R6 保守收口；R7+ 根解析；未关闭；不自行关闭**）
**显式 `&mut *s.r`/解引用写经共享引用字段仍可变更**：`place_mutability` 的 Unary Deref 只看 `inner.ty` 为 `&mut T` → 旧 Man 允；Rust 拒 = **FN**：
- **H1** `let s: &W = &w; let r: &mut Pair = &mut *s.r; r.a = 9`（Rust **E0596**）；
- **H2** `fn f(s: &W) { let r: &mut Pair = &mut *s.r; … }`（E0596）；
- **H3** `let rr: &mut &W = &mut &w; let r: &mut Pair = &mut *rr.r`（E0596）；
- **H5** `fn f(v: Vec<W>) { let r: &mut Pair = &mut *v[0].r; … }`（E0596：需 mut v）；
- **H11** `let s: &W = &w; *s.r = Pair(7, 8)`（Rust **E0594**）；
- **I6** `&mut *(*s).r`（E0596）；**I2 更正**：`let s: &W = &w; let r: &mut &mut Pair = &mut s.r`（E0596）**B9-R5 已拒**（`&mut s.r` 经 Field mut 检查；非 R6 变化；D244 更正；保留为回归拒绝）；
- **报 Lead 登记候选 IR-82 / P33 复核；B9-R6 不自行登记/关闭**；B9-R6 已保守收口（H1/H2/H3/H5/H11/I6 改拒；I2 为 R5 已拒回归）。
- **保持允（rustc 允）**：H6 `mut v; &mut *v[0].r`；H7 `m: &mut W; &mut *m.r`；H8 `let w=W; &mut *w.r`；H9 `a[0].r`；H10 `t.0.r`；I1 `sr: &mut &Pair; *sr = &q`（写引用槽）；I3 `mut w; &mut w.r`；I5 `mut v; &mut *v[0].r`；`&mut *r`（r:&mut Pair）。
- **保持拒（rustc 拒）**：H1/H2/H3/H5/H11/I6（FN 收口）；I2/I4（回归；I2 R5 已拒）；B1/B2/C2/E11；B9-R5 D1/E1/E3b/F1/F6/E2/E3 收口保持；B9-R4 回归。

## 2. 修（`crates/l-hir/src/check.rs`）
- `place_mutability` 的 `Unary Deref`（inner 类型 `&mut T`/`*mut T`）分支：`deref_behind_shared(inner)` → `No("不能通过 &T 写")`；`vec_index_immutable(inner)` → `No("这个变量没有用 let mut 声明")`；其余 `Yes`。
- 新增 `deref_behind_shared(inner)`：`!matches!(inner.kind, Local)` 且 `behind_shared_ref(inner)` → true（`s.r`、`rr.r`、`vr[0].r`、`(*rr).r` 等；本地 `sr: &mut &Pair` 的 `*sr` 写引用槽 → false）。
**不改**：IR-78/IR-79/IR-80/IR-81 CLOSED_BY_REVIEW（B9-R6 不重开）；array X3/X4 仍 FP（B9-R7+）；Vec X3/X4 非 FP；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R5 | B9-R6 | rustc |
|---|---|---|---|
| H1 `s:&W; &mut *s.r`；H2 `fn f(s:&W)`；H3 `rr:&mut &W; &mut *rr.r`；H5 `fn f(v:Vec<W>){&mut *v[0].r}`；H11 `*s.r = …`；I2 `&mut s.r`；I6 `&mut *(*s).r` | **允（FN）** | **拒** | E0596/E0594 |
| H6/H7/H8/H9/H10 `&mut *` owned/`&mut W`/数组/元组；I1 `*sr=&q`；I3 `&mut w.r`；I5 `&mut *v[0].r`（mut v） | 允 | 保持允 | 允 |
| B9-R5 D1/E1/E3b/F1/F6/E2/E3 收口；B9-R4 A1–A6/B3/B5/B6/B8/B10 回归 | 拒/允 | 保持（`borrow_soundness` 135/135） | 拒/允一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r6.json`；sha `FFBBFB0D…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `shared_ref_deref_borrow_fp_closed`（**8 允 + 7 拒**）：拒 H1/H2/H3/H5/H11/I6（6 FN 收口）+ I2（R5 已拒回归）；允 H6/H7/H8/H9/H10/I1/I3/I5。
- `borrow_soundness` 134→**135**；总测试 1866→**1867**（1871/6/1865/1867）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 135/135；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 135/checks 406）。
- 探针：`%TEMP%\b9r6-probe`（G1–G10、H1–H11、I1–I6）；rustc 对照 `%TEMP%\b9r6-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `00:02:31–00:16:05`（810.9s ≈13.5min；exit 0；1867 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `0ca19b69`；门期间/门后他人 docs-only 提交（D244 IR-82 登记 `a8913b7c`）未改代码；B9-R6 只跑 CI。
- CI：**`0ca19b69` CI run `51972248274` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R6 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **D244：IR-82 CLOSED_BY_REVIEW（D246）（B9-R6 经共享引用字段显式 `&mut *s.r`/`*s.r = …` FN；H1/H2/H3/H5/H11/I6 B9-R5 允→R6 拒；Rust E0596/E0594；I2 R5 已拒更正；`deref_behind_shared` 保守收口；R7+ 根解析；未关闭）；v55 82/OPEN 7（P0 4：IR-01/02/03/82；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 65；CWL 1；FIXED 4；PARTIAL 4；closed 66；P0 44/40 闭**；**IR-78/IR-79/IR-80/IR-81 CLOSED_BY_REVIEW（D227/D230/D239/D243；不重开）**；**IR-82 CLOSED_BY_REVIEW（D246）（D244 登记；B9-R6 发现；B9-R6 保守收口；R7+ 根解析；未关闭）**；**array X3/X4 已收口（B9-R7；Vec 仍拒；动态下标仍 FP）**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（R1–R5 已复核/verify；R6–R10 待；P33 终稿待；不预判 v54）**；B8 归档 29/40；B7 归档 29/40；**B9 6/40**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **⚠ IR-82 CLOSED_BY_REVIEW（D246）（D244；B9-R6 发现；B9-R6 保守收口改拒；R7+ 根解析；待 P33 复核/关闭；不自行关闭）**：显式 `&mut *s.r`/`*s.r = …` 经共享引用字段仍可变更（H1/H2/H3/H5/H11/I6；I2 为 R5 已拒回归）；旧允 → 拒；`&mut &W`/`&Vec`/不可写 Vec 下标均已纳入；owned/`&mut W`/数组/元组/`&mut Vec`/引用槽 `*sr` 仍允（匹配 rustc）；**array X3/X4 仍 FP（B9-R7+ 未修）**；Vec X3/X4 非 FP；IR-78/IR-79/IR-80/IR-81 保持 CLOSED_BY_REVIEW；S7 保持允；R25–R29 保持；B9-R4/R5 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R6 未 clean/未独立复核**（`0ca19b69` 门 810.9s/1867/CI `51972248274` success/回填）；**IR-82 CLOSED_BY_REVIEW（D246）（D244；R7+ 根解析；未关闭）**。
