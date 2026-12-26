# B9-R4（经 `&mut` 引用字段赋值 `w.r.a = 9`/`+=` 不再要求 `let mut w`——**FP 修复**；R21 S4 报告更正；B9 第四轮）——2026-12-26

> **Lead correction（D241，2026-12-26 23:4x）**：R4 报告将 **B3 `(*w.r).a=9`、B6 `v[0].r.a=9`（mut v）列为 R3 拒→R4 允过宽**；verify `67f53b0e` 确认 **B3/B6 在 R3 已允（0→0）**；实际 R3 拒→R4 允为 **A1–A4、B5、B8**（不可变 w/a/o 经 `&mut` 字段赋值 6 FP 修；**R21 S4 更正成立**）；A5/B10/S7 允；B1/B2/C2/E1 拒（`E-ASSIGN-IMMUTABLE`；Rust E0594/E0384）；**array X3/X4 仍 FP→B9-R5+**；Vec X3/X4 非 FP；M4 拒（IR-80 保持）；R4 无新 IR；v51 不变；不预判 v52。

> **Lead/verify 更正（D241，B9-R5 记录）**：B3 `(*w.r).a = 9` 与 B6 `v[0].r.a = 9`（mut v）在 **B9-R3 已允**（R4 前）；R4 报告把它们列为 R4 变化不准确——**B9-R4 实际变化为 A1–A6、B5（不可变数组 `a[0].r.a = 9`）、B8（`o.w.r.a = 9`）**；B3/B6/B10 为回归保持允；见 D241/P-256/21 §491。



> **R21 S4 更正（B9-R4）**：R21 报告 §4 写「S4 `w.r.a = 9`（`let mut w` 与否均可）」——实测 B8-R21–B9-R3 实现要求 `let mut w`（不可变 w 报「这个变量没有用 `let mut` 声明」）；B9-R4 修复后该断言成立（A1/A2/A3/A4/A5/A6 均允）；B9-R4 报告/P-256/21 §491 记录。

> **状态**：实现/测试完成；门/CI 回填 §6；**D239：IR-80 → CLOSED_BY_REVIEW [P0]（B9-R3 `b127669d`/回填 `1c54e2e1` 保守收口；verify `6c31c0c9`；independent P33c `b1ff8601`；M4/N4/N8/P1/P2/P3/P4 改拒；array X3/X4 FP→B9-R4+）；v51 80/CLOSED 64/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 65；P0 42/39 闭**；**B9-R3 收口 3/40（门 862.9s/1864；CI `51964280244` success；borrow 132）；B9-R4 WIP**；**v51 80/OPEN 7**；**B9-R4 未 clean/未独立复核**（P33 R4–R10 待；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-hir/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1864→1865**；`borrow_soundness` 132→**133**；`checks` 406 不变；诊断码 102。

## 1. 背景/缺陷（B9-R4；基线 B9-R3 `b127669d`；rustc 1.100.1 对照）
`w: W { r: &mut Pair, s: &mut Pair }` **不可变绑定**；经 `&mut` 字段写 referent——`w.r.a = 9`、`w.r.a += 1`、循环内 `w.r.a = 9`、`a[0].r.a = 9`（`a: [W;1]` 不可变）、`v[0].r.a = 9`（`mut v`）、`o.w.r.a = 9`（`o: O { w: W }` 不可变）、`(*w.r).a = 9`、`w.r.bump(1)`——Rust 均允（写的是 referent，不要求容器 `let mut`；数组下标是 place，不要求 `mut a`）；旧 `place_mutability` 对 `Field`/`Index` 只递归 base → `w` 不可变 → 误报 `这个变量没有用 let mut 声明` → 拒（FP）；**R21 报告 §4 S4「`w.r.a = 9`（`let mut w` 与否均可）」与实现不符——B8-R21–B9-R3 实际要求 `let mut w`；B9-R4 更正并修复**。
- **保持拒（rustc 拒）**：B1 `let s: &W = &w; s.r.a = 9`（Rust E0594；Man `不能通过 &T 写`）；B2 `w.r = &mut q`（不可变 w；E0594）；C2 `a[0].r = &mut q`（不可变 a；E0594）；E1 `x = 1`（不可变局部）、`&T` 写等既有规则不变。

## 2. 修（`crates/l-hir/src/check.rs`）
- `place_mutability` 的 `Field`/`Index` 分支：base 类型为 `&mut T` 且 `!behind_shared(base)` → `Yes`（`w.r.a = 9` 写 referent 只需可读 `w.r`，不要求 `let mut w`）；base 类型 `&T` → `No("不能通过 &T 写")`；其余递归 base。
- 新增 `behind_shared(expr)`：Local 共享引用 → true；Field → 递归 base 或 base 类型 `&T`；Deref → 递归 inner 或 inner `&T`；Index → 递归 base 或 base `&T` 或 base 为 `Vec`（数组下标为 place 不视为屏障；Vec 下标共享访问保守视为屏障，`v[0].r.a` 仍要求 `mut v`）；其他 false。
**不改**：IR-78/IR-79 CLOSED_BY_REVIEW；IR-80 保持 CLOSED_BY_REVIEW（D239；不重开）；array X3/X4 仍 FP（B9-R5+）；Vec X3/X4 非 FP；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R3 | B9-R4 | rustc |
|---|---|---|---|
| A1 `w.r.a = 9`；A2 循环内；A3 `w.r.a += 1`；A4 循环内 `+=`；A5/A6 `mut w`；B3 `(*w.r).a = 9`；B5 `a[0].r.a = 9`（不可变 a）；B6 `v[0].r.a = 9`（mut v）；B8 `o.w.r.a = 9`；B10 `w.r.bump(1)` | **拒（FP）** | **允** | 允 |
| B1 `s: &W; s.r.a = 9`；B2 `w.r = &mut q`（不可变 w）；C2 `a[0].r = &mut q`（不可变 a） | 拒 | 拒（保持） | E0594 |
| B9-R3/R2/R1 回归 | — | 保持（`borrow_soundness` 133/133） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r4.json`；sha `66AC11B2…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `ref_field_assign_mut_allowed`（**9 允 + 3 拒**）：A1/A2/A3/A4/B3/B5/B6/B8/B10 允；B1/B2/C2 拒。
- `borrow_soundness` 132→**133**；总测试 1864→**1865**（1869/6/1863/1865）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 133/133；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 133/checks 406）。
- 探针：`%TEMP%\b9r4-probe`（A1–A6、B1–B10、C1/C2、L1–L10、K1–K9、M1–M7）；rustc 对照 `%TEMP%\b9r4-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `23:18:01–23:31:50`（825.4s ≈13.8min；exit 0；1865 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `22bf0702`；门期间无新提交（HEAD 保持 `22bf0702`）；B9-R4 只跑 CI。
- CI：**`22bf0702` CI run `51967012510` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R4 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v51 80/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；closed 65；P0 42/39 闭**；**IR-78/IR-79/IR-80 CLOSED_BY_REVIEW（D227/D230/D239；不重开）**；**IR-63..67 CLOSED_BY_REVIEW（P29 `bfd6d234`；D214）；IR-68..72 CLOSED_BY_REVIEW（P30 `1286739c`/verify `ed765d6a`；D220）；IR-73..77 CLOSED_BY_REVIEW（P31 `39d51f37`/verify `8af31022`；D221）**；**array X3/X4 仍 FP→B9-R5+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（R1–R3 已复核/verify；R4–R10 待；P33 终稿待；不预判 v52）**；B8 归档 29/40；B7 归档 29/40；**B9 4/40（`22bf0702` 提交/门 825.4s/1865/CI `51967012510` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- B9-R4 修复 `&mut` 引用字段/自动解引用的写权限（A1–A6/B3/B5/B6/B8/B10）；`&T`/共享引用之后仍拒（B1）；`w.r = &mut q`/`a[0].r = &mut q` 不可变容器仍拒（B2/C2）；`Vec` 不可变下标保守视为屏障（`v[0].r.a` 需 `mut v`，匹配 Rust E0596）；数组下标为 place（B5 允，匹配 Rust）；raw ptr/Box 既有逻辑不变；**array X3/X4 仍 FP（B9-R5+ 未修）**；Vec X3/X4 非 FP；IR-78/IR-79/IR-80 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；R22/R23/R21 结构体保持；R19/R20/R13–R18/R8–R12 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R4 未 clean/未独立复核**（P33 R4–R10 待；按批）；**R21 报告 S4 更正**（B9-R4 报告/P-256/21 §491）。
