# B9-R9（字段读下标：无关根 `a[o.i]` 放行；被借用根 `a[p.a]` 拒=E0503；**D13 分类更正（非 FP）**；无关根实参仍 FP→R10+；无新 IR；B9 第九轮）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D249：B9-R8 收口 8/40（`7910c7d4`/回填 `e14aa219`；门 773.0s/1869；CI `51977521469` success；borrow 137；verify `1711b54c` 38/38；P33h `a3b1eb37`；RB4 动态下标 FP 收口；无新 IR；D13 字段读下标 FP→B9-R9+；R7 RB4 探针更正；R1–R7/B8/B7 0 diff）；B9-R9 WIP；v55 不变；不预判 v56**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**B9-R9 未 clean/未独立复核**（P33 R9–R10 待；按批）；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1869→1870**；`borrow_soundness` 137→**138**；`checks` 406 不变；诊断码 102。

## 1. 背景/发现（B9-R9；基线 B9-R8 `7910c7d4`；rustc 1.100.1 对照）
- **R8 的 FP 边界**：`idx_expr_ok` 只接受常量/标量局部/标量运算下标；字段读下标 `a[o.i]` 一律保守拒：
  - **G2** `a[o.i].r.bump(a[0].r.b + 1)`、**G3** `a[o.i].r.add_mut(&mut *a[0].s)`、**G6** `a[0].r.bump(a[o.i].r.b + 1)`、**G7** `a[o.i].r.bump(1)`（`o: O { i: i64 }` 与 `a` 无关）——Rust 均允；R8 拒（G7 因标量实参已允）。
- **D13 分类更正（D249 记 FP→R9+；B9-R9 更正为非 FP）**：D13 `a[p.a].r.bump(a[0].r.b + 1)`（`p: Pair` 被 `a[0].r` 借用；`p.a=1`）——Rust 类比 `a[p.a as usize].r.bump(a[0].r.b + 1)` = **E0503 cannot use `p.a` because it was mutably borrowed**（标量实参 `a[p.a as usize].r.bump(1)` 亦 E0503）；Man 拒（`无法读取 p.a：它正被 &mut p 借用`）**与 Rust 一致 → 非 FP**；X1s/X2i 同。R8/D249 的“D13 字段读下标 FP”系分类误差；B9-R9 更正。
- **R9 尝试（已回退）**：曾把实参规则全面放宽到“任意根只读标量/`&mut` 不同根”，借用检查在数组自动重借用事实下**未能拦住** `a[0].r.bump(p.b)`/`q.b`/`add_mut(&mut p)`/`&mut q`/`p.a`（X1/X2/X5/X6/X7 变允，新 FN），已回退为 R8 保守实参规则；仅保留字段读下标支持（被借用根字段读由借用检查拒）。

## 2. 修（`crates/l-mir/src/lower.rs` R21）
- `idx_expr_ok`：新增**标量字段读**下标（`Field` → `ty_is_scalar && index_place_ok(base)`；`index_place_ok` 限字段/下标/解引用链 + 安全索引）；`place_parts` 相应支持字段读下标（动态占位，仅索引个数参与同根判定）。
- 实参规则保持 R8 保守：数组接收者仅同容器根（同/不同元素、不同字段 `&mut`）/纯标量；Vec 仅纯标量（`elem_args_safe`）；`p.b`/`q.b`/`&mut p`/`&mut q`/`p.a`/`o.i`/`&mut o2` → 拒。
**不改**：IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 仍拒（D231）；Z3/Z4 已允；S7 保持允；R25–R29/重借用/字段引用读；B7-R3；R22/R23/R21；R19/R20/R13–R18；`checks` 406；诊断码 102。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | B9-R8 | B9-R9 | rustc |
|---|---|---|---|
| G2 `a[o.i].r.bump(a[0].r.b+1)`；G3 `a[o.i].r.add_mut(&mut *a[0].s)`；G6 `a[0].r.bump(a[o.i].r.b+1)` | **拒（FP）** | **允** | 允 |
| G7 `a[o.i].r.bump(1)`；G1 `a[0].r.bump(o.i)`；G4 `v[0].r.bump(o.i)`；G5 `a[0].r.bump(a[0].r.b+o.i)`；G8b `a[0].r.add_mut(&mut o2)`；G9b `v[0].r.add_mut(&mut o2)` | 拒/允（G7 已允） | 拒（G1/G4/G5/G8b/G9b 仍保守 FP→R10+） | 允 |
| D13 `a[p.a].r.bump(a[0].r.b+1)`；X1s `a[p.a].r.bump(1)`；X2i `a[q.a].r.bump(1)`；`a[p.a].r.add_mut(&mut *a[0].s)` | 拒（R8 保守/复制错误） | 拒（`无法读取 p.a：它正被 &mut p 借用` = E0503 对齐；**非 FP**） | E0503 |
| X1/X2/X5/X6/X7；Vec X1–X7；AR3/AR15 同字段 `&mut`；T3/T4/O3；V1–V3；Q1/Q3–Q7 | 拒 | **保持拒** | E0503/E0499/E0502 |
| R7 X3/X4/AR4/AR5/AR9/AR10/AR16；R8 D1–D4/D6/D8/D9/D12；Z3/Z4；零实参；`a[0].r.a=9`；T1/T2/O1/O2/O4/O5/U1–U5/U7/U8/Q2/MA9/MA10 | 允 | 保持允 | 允 |
| B9-R1–R8 回归 | — | 保持（`borrow_soundness` 138/138） | 允/拒一致 |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b9r9.json`；sha `86C5A58B…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `field_index_unrelated_root_allowed_borrowed_root_rejected`（**4 允 + 9 拒**）：允 G2/G3/G6/G7；拒 D13、X1s、X2i、`a[p.a]`+X4、以及剩余 FP 边界 G1/G5/G8b/G4/G9b。
- 旧 R8 `b9r8_field_index_conservative_rejected` → `b9r9_field_index_borrowed_root_rejected`（D13 更正；仍拒）。
- `borrow_soundness` 137→**138**；总测试 1869→**1870**（1874/6/1868/1870）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 138/138；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 138/checks 406）。
- 探针：`%TEMP%\b9r9b-probe`（R_X*/A_G*/A_AR*/A_Z3）；rustc 对照 `%TEMP%\b9r9-rust`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `01:15:11–01:28:16`（781.0s ≈13.0min；exit 0；1870 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=2）；孤儿 0）**；开跑 HEAD `034556fa`；门期间无新提交（HEAD 保持 `034556fa`）；B9-R9 只跑 CI。
- CI：**`034556fa` CI run `51981052868` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`）**；release 未触发；**B9-R9 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标：无关根放行（R9）；D13 更正为非 FP；无关根实参 G1/G4/G5/G8b/G9b R10 已修（允）；死亡借用根 FP→R11+**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；**P33 = B9 R1–R10（R1–R8 已复核/verify；R9–R10 待；P33 终稿待；不预判 v56）**；B8 归档 29/40；B7 归档 29/40；**B9 9/40（`034556fa` 提交/门 781.0s/1870/CI `51981052868` success/回填）**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- **R9 修**：G2/G3/G6（无关根字段读下标 + 同容器实参）→ 允；G7 保持允；D13/X1s/X2i 被借用根字段读 → 拒（E0503 对齐）；X1/X2/X5/X6/X7、Vec X1–X7、AR3/AR15、T3/T4/O3、V1–V3、Q1/Q3–Q7 保持拒（R9 曾放宽实参→X1/X2/X5/X6/X7 变允，已回退，记录于报告/P-261）。
- **剩余保守 FP**：无关根实参 G1 `a[0].r.bump(o.i)`、G4 `v[0].r.bump(o.i)`、G5 `a[0].r.bump(a[0].r.b+o.i)`、G8b `a[0].r.add_mut(&mut o2)`、G9b `v[0].r.add_mut(&mut o2)`——**B9-R10 已修（函数级借用根计数→允）；R9 当时为 FP；R10 后剩余 FP 为死亡借用根（NLL 活跃性未建模→R11+）**。
- **D13 更正（非 FP）**：`a[p.a]` 读被 a 借用的 p.a → Rust E0503；Man 拒一致；R8/D249 分类更正；**无新 P0 候选**（B9-R9 无新 FN；未登记 IR）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R8 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R9 未 clean/未独立复核**（`034556fa` 门 781.0s/1870/CI `51981052868` success/回填）。
