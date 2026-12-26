# B9-R5（**IR-81 CLOSED_BY_REVIEW（D243）（D242）**：经共享引用调 `&mut self`/写 `&mut` 字段仍可变更；`behind_shared_ref`/`vec_index_immutable` 保守收口；B9 第五轮）——2026-12-26

> **状态**：实现/测试完成；门/CI 回填 §6；**D241：B9-R4 复核/verify 完成（P33d 通过；verify `67f53b0e`；38/38；Rust 19=6 拒+13 允；0 diff；无新 IR）；B3/B6 R3 已允（R4 报告已更正）；B9 4/40；B9-R5 WIP；P33 R1–R4 复核/verify；v51 80/OPEN 7（P0 3：IR-01/02/03；P2 4；closed 65；P0 42/39）**；**IR-78/IR-79/IR-80 CLOSED_BY_REVIEW（D227/D230/D239）**；**B9-R5 未 clean/未独立复核**（P33 R5–R10 待；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-hir/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1865→1866**；`borrow_soundness` 133→**134**；`checks` 406 不变；诊断码 102。

## 1. ⚠ IR-81 CLOSED_BY_REVIEW（D243）（B9-R5 发现；**D242 登记 OPEN；B9-R5 保守收口；R6+ 根解析；未关闭；不自行关闭**）
**经共享引用可变更（`&mut` 字段/接收者靠类型 `&mut T` 绕过共享屏障）**：Rust 拒绝，旧 Man 允 = **FN**：
- **方法接收者**：`let s: &W = &w; s.r.bump(1)`（`s.r` 类型已是 `&mut Pair`，旧 `recv_ty == m.recv_ty` 直接跳过接收者检查 → 允；Rust **E0596**）；同类：`rr: &mut &W; rr.r.bump(1)`（E0596）、`vr: &Vec<W>; vr[0].r.bump(1)`（E0596）、`fn f(s: &W) { s.r.bump(1) }`（E0596）、`fn f(v: Vec<W>) { v[0].r.bump(1) }`（E0596：需 `mut v`）；
- **写 `&mut` 字段**：`sr: &mut &W; sr.r.a = 9`（旧 `place_mutability` 落到 Local `&mut` → 允；Rust **E0594**）；`s: &W; s.r.a = 9` 已由 B9-R4 拒；
- **D242 已登记 IR-81 CLOSED_BY_REVIEW（D243）；待 P33 复核/关闭；B9-R5 不自行关闭**；B9-R5 已保守收口（D1/E1/E3b/F1/F6 方法改拒；E2/E3 赋值改拒）。
- **保持允（rustc 允；回归/边界）**：D2 `m: &mut W; m.r.bump`；D3 `t.0.r.a = 9`（元组）；D4 `a[0].r.a += 1`（数组）；E4 `mr: &mut Vec<W>; mr[0].r.bump`；E5 `mut v; v[0].r.bump`；E6 `a[0].r.bump`；E7 `t.0.r.bump`；E8 `r: &mut Pair; r.bump`；F3/F4/F5 数组/元组/结构体参数方法；B9-R4 A1–A6/B3/B5/B6/B8/B10 回归。
- **保持拒（rustc 拒）**：B1 `s: &W; s.r.a = 9`；B2 `w.r = &mut q`；C2 `a[0].r = &mut q`；E11 `let r: &mut Pair = s.r`（不能复制）。

## 2. 修（`crates/l-hir/src/check.rs`）
- 新增 `type_behind_shared(ty)`：类型链 `&`/`&mut`/`Box` 中含共享引用 `&T` → true（`&mut &W` 的 `rr.r`/`rr.r.bump` 仍位于 `&W` 之后；`&mut W` → false）。
- 新增 `behind_shared_ref(expr)`：共享引用屏障（不含 Vec mut 要求）——Local 类型链 / Field / Deref / Index 递归 + `type_behind_shared(base.ty)`；`s.r`、`rr.r`、`vr[0].r` → true；`w.r`、`m.r`、`v[0].r`（mut v）→ false。
- 新增 `vec_index_immutable(expr)`：接收者地点链是否经**不可写 Vec 下标**（`fn f(v: Vec<W>) { v[0].r.bump(1) }`；`mut v`/`&mut Vec`/数组 → false）。
- 方法接收者 `&mut self`：`behind_shared_ref(recv)` → 拒「不能通过 `&T` 调用 `&mut self` 方法」（含旧 `recv_ty == m.recv_ty` 捷径）；`vec_index_immutable(recv)` → 拒「要求接收者可写（`let mut`）」；其余旧链/`place_mutability` 判定保留。
- `place_mutability` Field/Index：base 类型 `&mut T` 时——`behind_shared_ref(base)` → 拒「不能通过 `&T` 写」（`&mut &W; sr.r.a`）；`behind_shared(base)`（Vec 下标屏障）→ 落回递归按 `mut v` 判（`v[0].r.a` 需 mut v；`mr[0].r.a`/`a[0].r.a` 允）；其余 → Yes。
**不改**：IR-78/IR-79/IR-80 CLOSED_BY_REVIEW（B9-R5 不重开）；array X3/X4 仍 FP（B9-R7+）；Vec X3/X4 非 FP；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R4 | B9-R5 | rustc |
|---|---|---|---|
| D1 `s:&W; s.r.bump(1)`；E1 `rr:&mut &W; rr.r.bump(1)`；E3b `vr:&Vec<W>; vr[0].r.bump(1)`；F6 `fn f(s:&W){s.r.bump(1)}`；F1 `fn f(v:Vec<W>){v[0].r.bump(1)}` | **允（FN）** | **拒** | E0596 |
| E2/E3 `sr:&mut &W; sr.r.a = 9` | **允（FN）** | **拒** | E0594 |
| D2 `m:&mut W; m.r.bump`；D3 `t.0.r.a=9`；D4 `a[0].r.a+=1`；E4 `mr:&mut Vec<W>; mr[0].r.bump`；E5 `mut v; v[0].r.bump`；E6/E7 `a[0].r.bump`/`t.0.r.bump`；E8 `r.bump`；F3/F4/F5 参数方法 | 允 | 保持允 | 允 |
| B1 `s:&W; s.r.a=9`；B2；C2；E11 | 拒 | 保持拒 | E0594/E0596/E0507 |
| B9-R4 A1–A6/B5/B6/B8/B10 回归 | — | 保持（`borrow_soundness` 134/134） | 允 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r5.json`；sha `116BBDC9…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `shared_ref_mut_field_method_fp_closed`（**8 允 + 6 拒**）：拒 D1/E1/E3b/E2/F6/F1（`不能通过 &T 调用`×4、`不能通过 &T 写`×1、`要求接收者可写`×1）；允 D2/D3/D4/E4/E5/E6/E7/E8。
- `borrow_soundness` 133→**134**；总测试 1865→**1866**（1870/6/1864/1866）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 134/134；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 134/checks 406）。
- 探针：`%TEMP%\b9r5-probe`（D1–D9、E1–E11、F1–F6）；rustc 对照 `%TEMP%\b9r5-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `23:41:51–23:55:05`（791.0s ≈13.2min；exit 0；1866 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `8275f102`；门期间/门后他人 docs-only 提交（D242 IR-81 登记 `d76822aa`）未改代码；B9-R5 只跑 CI。
- CI：**`8275f102` CI run `51969817624` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R5 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **D242：IR-81 CLOSED_BY_REVIEW（D243）（B9-R5 发现经共享引用调 `&mut self`/写 `&mut` 字段 FN；D1/E1/E3b/F1/F6/E2/E3 B9-R4 允→R5 拒；Rust E0596/E0594；`behind_shared_ref`/`vec_index_immutable` 保守收口；R6+ 根解析；未关闭）；v52 81/OPEN 8（P0 4：IR-01/02/03/81；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；closed 65；P0 43/39 闭**；**IR-78/IR-79/IR-80 CLOSED_BY_REVIEW（D227/D230/D239；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**IR-81 CLOSED_BY_REVIEW（D243）（D242 登记；B9-R5 发现；B9-R5 保守收口；R6+ 根解析；未关闭）**；**array X3/X4 仍 FP→B9-R7+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（R1–R4 已复核/verify；R5–R10 待；P33 终稿待；不预判 v52）**；B8 归档 29/40；B7 归档 29/40；**B9 5/40（`8275f102` 提交/门 791.0s/1866/CI `51969817624` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **⚠ IR-81 CLOSED_BY_REVIEW（D243）（D242；B9-R5 发现；B9-R5 保守收口改拒；R6+ 根解析；待 P33 复核/关闭；不自行关闭）**：经共享引用调 `&mut self`/写 `&mut` 字段仍可变更（D1/E1/E3b/F1/F6/E2/E3）；旧允 → 拒；`&mut &W` 内层 `&W` 屏障、`&Vec` 屏障、不可写 Vec 下标方法均已纳入；`&mut W`/owned/数组/元组/`&mut Vec` 经 `&mut` 字段仍允（匹配 rustc）；**array X3/X4 仍 FP（B9-R7+ 未修）**；Vec X3/X4 非 FP；IR-78/IR-79/IR-80 保持 CLOSED_BY_REVIEW；S7 保持允；R25–R29 保持；B9-R4 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R5 未 clean/未独立复核**（P33 R5–R10 待；按批）；**IR-81 未关闭**。
