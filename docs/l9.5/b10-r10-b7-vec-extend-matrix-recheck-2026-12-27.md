# B10-R10（B10 第十轮；GAP-03 矩阵复核）——B7 `vec_extend(vv, &[i64])` 当前实测已允（矩阵更正 + 回归锁；B6 值传递仍 FP）；B10 10/40——2026-12-27

> **状态（B10-R10，2026-12-27 20:0x）**：B10 第十轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R10 GAP-03 矩阵复核（B7/B6/B8/B13/B14/A17/A18）；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 矩阵复核：B7 `vec_extend(vv, &[i64])`——当前已允；B6/B8/B13/B14/A17/A18 保持
- **矩阵原状态（B7）**：「`vec_extend(vv, &[inner])`（Vec<i64> 元素）拒/FP（低价值；冻结候选）」——为 **R27/R32 时点**状态；当前实测**已允**（Rust `extend_from_slice` Clone 允；Rust 编译 OK）→ 更正为 **CLOSED B10-R10**（**非 B10-R10 新修**；归因未逐轮溯源）。
- **保持项（实测复核）**：**B6** `vec_extend(v1, v2)` 值传递 `Vec<P>` → `E-TYPE-MISMATCH`「源切片需要 `&[P]`，却得到 `Vec<P>`」（Rust `extend(v2)` 移动允 → **仍 FP**，→B10+）；**B8** `vec_extend(vw, &[iw])`（`W2` 含 `&mut` 非 Clone；Rust E0599）→ `E-BORROW-CONFLICT`（保守对齐，保持）；**B13** `let g: &mut W2 = &mut *vec_get(v,0)` → `E-TYPE-MISMATCH`（仍 FP）；**B14** `vec_get(v,0).inner.r.a = 9` → `E-NOT-A-PLACE`（结构规则；FP-STRUCT）；**A17** 闭包 `rd_sa(&sa)` + 外部读 → 仍拒（FP）；**A18** 闭包存活期写根 `p5.a` → 拒（Rust 亦 E0506；保守对齐）。
- **回归锁**：新 `borrow_soundness::vec_extend_i64_slice_b10r10`（4 允+2 拒；B6/B8 保持拒）；探针 `p36-rust-diff-probes/b10r10/`（B6/B7a–d/B8/B13/B14/A17/A18 + README）。

## 2. 验证（B10-R10 构建；binary sha `F413AD210324015A`）
- **允（Rust `extend_from_slice` 允；`--run` 运行值）**：B7a `&s`（`[i64;2]`）→ **2**；B7b `&[1i64,2i64,3i64]` → **3**；B7c `&src`（`&Vec<i64>`）→ **1**；B7d `&[x]` → **1**；Rust 对照 `extend_from_slice` 编译 OK。
- **拒（保持）**：B6 值传递 `Vec<P>`（E-TYPE-MISMATCH，仍 FP）；B8 `W2` 切片（E-BORROW-CONFLICT，保守对齐）。
- **测试/计数**：新 `vec_extend_i64_slice_b10r10`（**4 允+2 拒**）；`borrow_soundness` 174→**175**；总测试 1909→**1910**；R-12 **11/11**（sha `F413AD210324015A`）；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1914/6/1908/1910）+ `-CheckOnly` OK（B2 175/checks 406）。
- **CI 回填**：B10-R7 `53ca27c6` run `52095012418` **4/4 success**；B10-R8 `f8778fc3` run `52096155174` in_progress；B10-R9 `7d14524a` run `52096569302` in_progress；R1/R3–R6 4/4；R2 hash-fix windows audit flake 如实；R10 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 116 行：`CLOSED 88 / FP 4 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 14`；**B7=CLOSED B10-R10**；探针 `p36-rust-diff-probes/b10r10/`。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A15 CLOSED B10-R9；A53 drop(field) CLOSED B10-R6；A17/A18/B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R10**：矩阵状态复核/回归锁（**非新修复**；B7 当前已允为既有行为）；B6 值传递 Vec 仍 FP；B8/B13/B14/A17/A18 保持；不新开 IR/P0 族；**B9 clean 36/40 不变**；**B10 10/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 标准 runner 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R11+）**：按 D364：GAP-03（A17/A18/B6/B13/B14 评估：A17 可用「纯只读+共享引用调用」收窄；B6 值传递 Vec 需 `extend` 移动语义；B13 `&mut *vec_get` 需 VecGet 引用语义）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项评估）→ GL-04c（首个受限增量：`Once`/`SpinLock` 类型层或 23 章静态契约，多 crate 设计）→ GL-11j；GL-04a 续（临时字段/经 Box 字段保守项）；每轮单次推送+CI。
