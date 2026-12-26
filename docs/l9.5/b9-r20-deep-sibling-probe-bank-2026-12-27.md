# B9-R20（深层兄弟字段探针库——读/自读/跨元素/跨数组/w×arr 与写兄弟区矩阵锁定；写同叶/跨元素同叶仍拒；无代码改动；无新 IR；P34=B9 R11–R20 末轮）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D270：B9-R19 收口 19/40（`3686ad55`/回填 `838578dc`；门 789.4s/1881；CI `52012068123` success 4/4；borrow 149；下标后嵌套兄弟字段 `&mut` 放行；本轮未发现新 FP；无新 IR/FN；P34i `ba16b2ed`；verify R16–R19 待）；B9-R20 WIP；v55 不变；不预判 v56**；**D274/D275/D278/D279（Lead）**：verify R16–R19 `3bb9b12a`；R17 过宽更正（arr→w/w→w.s/arr→arr.s R16 已允）；P34 interim `b0f8b535`/2A `10f41ab7`/P34g 2A `686afbcb`；R20 曾停顿（Lead 观察）；本报告=恢复后收口；**R20 未 clean/未独立复核**；**B9 20/40（`76c4cb33` 提交/门 814.9s/1882/CI `52026559901` success/回填）**；**v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`）**；**P34=B9 R11–R20（task-99/100/101；R11–R20 完成；P34a–P34i 已入库；P34 终稿待 R20+verify）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：仅 `crates/lanc/tests/borrow_soundness.rs`（+85 行测试；无代码改动）；测试 **1881→1882**；`borrow_soundness` 149→**150**；`checks` 406 不变；诊断码 102。

## 1. 背景/目的（B9-R20；基线 B9-R19 `3686ad55`；rustc 1.100.1 对照；P34 末轮）
R14–R19 把兄弟区判定从「根后首段」升级到「逐段/完整下标后字段序列」。R20 做 **P34 末轮边界矩阵锁定**（只增测试、不改代码）：覆盖深层读/自读/跨元素/跨数组/`w×arr` 互斥借用，以及**写兄弟区**（`&mut` 借用活跃时的赋值）——全部以 rustc 1.100.1 对照；用于防止后续轮次回归。探测结论：**无新 FP、无新 FN**（全部与 rustc 一致）。

## 2. 边界矩阵（实测；rustc 1.100.1 对照）
### 2.1 深层读/自读/跨元素/跨数组/w×arr（允；rustc 允）
- `sa.arr[0].inner.r.bump(sa.arr[0].inner.r.b)`（自读深层；Rust 允，两阶段）；
- `sa.arr[0].inner.r.bump(sa.arr[1].inner.r.b)`（跨元素同叶读）；
- `sa.w.inner.r.bump(sa.arr[0].inner.s.b)`；`sa.w.inner.r.add_mut(&mut *sa.arr[0].inner.s)`（w×arr）；
- `sa.arr[0].inner.r.bump(sa.arr2[1].inner.s.b)` / `add_mut(&mut *sa.arr2[1].inner.s)`（跨数组）；
- `sa.arr[0].r.add_mut(&mut *sa.arr[1].inner.r)` / `sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].r)`（外层字段 vs 嵌套叶，跨元素）；
- `sa.w.r.add_mut(&mut *sa.w.inner.r)` / `sa.w.inner.r.add_mut(&mut *sa.w.r)`（w 内兄弟）。

### 2.2 写兄弟区（允；rustc 允）
- `let x: &mut Pair = &mut *sa.arr[0].inner.r; sa.arr[0].inner.s.a = 5; x.a`（同元素兄弟写；Rust 允）；
- `sa.arr[0].r.a = 5`（外层字段写；Rust 允）；
- `sa.arr[1].inner.s.a = 5`（跨元素兄弟写；Rust 允）；
- `sa.arr2[0].inner.s.a = 5`（跨数组写；Rust 允）；
- `sa.w.inner.s.a = 5`（w 写；Rust 允）；
- 写后自读：`sa.arr[0].inner.s.a = 5; sa.arr[0].inner.r.bump(1)`（Rust 允）；
- 写后读兄弟：`sa.arr[0].inner.r.a = 5; sa.arr[0].inner.s.bump(1)`（Rust 允）。

### 2.3 拒（rustc 拒 E0506）
- `let x: &mut Pair = &mut *sa.arr[0].inner.r; sa.arr[0].inner.r.a = 5; x.a`（同叶写；Rust E0506；Man 拒）；
- `let x: &mut Pair = &mut *sa.arr[0].inner.r; sa.arr[1].inner.r.a = 5; x.a`（跨元素同叶写；Rust E0506；Man 拒；Rust 视借用根为 `sa` 路径，故跨下标同叶仍冲突）。

### 2.4 对照矩阵（Man vs rustc）
| 用例组 | Man | rustc | 一致 |
|---|---|---|---|
| 深层读/自读/跨元素/跨数组/w×arr（10 例） | 允 | 允 | ✅ |
| 写兄弟区（7 例） | 允 | 允 | ✅ |
| 写同叶/跨元素同叶（2 例） | 拒 | E0506 | ✅ |
| **保守 FP（→R21+）**：本轮未发现新 FP；R7–R19 其余边界保留 | — | — | — |
| **新 FN**：本轮未发现 | — | — | — |

## 3. 测试（仅测试；无代码改动）
- 新增 `nested_sibling_probe_bank_r20`（**17 允 + 2 拒**）：10 深层读/自读/跨元素/跨数组/w×arr 允；7 写兄弟区允；写同叶/跨元素同叶拒。
- R14–R19 测试保持；新增仅本测试。
- `borrow_soundness` 149→**150**；总测试 1881→**1882**（1886/6/1880/1882）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 150/150；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 150/checks 406）。
- 探针：`%TEMP%\b9r20-probe`（A20_self_deep_read/cross_elem_deep_read/w_cross_deep_read/w_cross_deep_mut/arr2_cross_read/arr2_cross_mut/r_vs_inner_r_other_elem_mut/inner_r_vs_r_other_elem_mut/w_r_vs_inner_r_mut/w_inner_r_vs_r_mut；w1–w9 写/读兄弟；A20 写兄弟 7 允/2 拒）；rustc 对照 `%TEMP%\b9r20-rust`（10 深层读/互斥允；w1/w3/w4/w5/w6/w8/w9 允；w2/w7 E0506）。

## 4. 全量门/CI（回填）
- 全量门：**通过：尝试1 `07:42:32–07:56:11`（814.9s ≈13.6min；exit 0；1882 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；非 R20 代码变更（R20 仅测试），未细列；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `76c4cb33`；门期间无新提交（HEAD 保持 `76c4cb33`）；B9-R20 只跑 CI。
- CI：**`76c4cb33` CI run `52026559901` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R20 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41 闭**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（D227/D230/D239/D243/D246；不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；无 B9 遗留 OPEN P0）**；**P34=B9 R11–R20（task-99/100/101；R11–R20 完成；P34a–P34i 已入库；R16–R19 verify `3bb9b12a`；R17 过宽更正；P34 interim `b0f8b535`/2A `10f41ab7`/P34g 2A `686afbcb`；P34 终稿待 R20+verify）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20**；**B8/P32 归档（R22–R29；R30–R31 未跑；P32 终稿 R22–R29；task-90/91 completed）**；B8 归档 29/40；B7 归档 29/40；**B9 20/40**；**D178** C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 5. 边界（诚实）
- **R20 性质**：**测试/矩阵锁定轮**（无代码改动）；新增 `nested_sibling_probe_bank_r20`（17 允+2 拒）；覆盖深层读/自读/跨元素/跨数组/w×arr 与写兄弟区；写同叶/跨元素同叶仍拒（E0506 对齐）；无新 FP/无新 FN；R7–R19 全部保持。
- **R20 曾停顿**：05:53:43–07:41（Lead 观察 D271/D278/D279；lock 05:51:37 无进程；无产物）；本报告/提交为恢复后收口；不改变 B9 19/40→20/40 之外的状态；不重开 verify R16–R19；不代签 P34 终稿。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；B9-R1–R19 回归保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R20 未 clean/未独立复核**；**P34 R11–R20：R11–R20 完成；P34 复核/终稿待；R20 verify 待**；**B9-R21–R40 待**。
