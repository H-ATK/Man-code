# B10-R27（B10 第二十七轮；GAP-03 A60 修复；R67；FP 收窄；非新 IR/P0 族）——Never（`!`）强制转换 → 允（match 分支 / return / let / 实参 / 闭包 return；对齐 Rust）；B10 27/40——2026-12-27

> **状态（B10-R27，2026-12-27 20:3x）**：B10 第二十七轮（D380 恢复；D383 顺序）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A60（R66 新残余 → R67 修复；GAP-03；Never 强制转换；FP 收窄；非新 IR/P0 族）
- **R66 现象**：Never（`!`）向期望类型强制转换未实现——`let x: i64 = match n { 0 => diverge(), _ => 5 }`、`return diverge()`、`let x: i64 = diverge()` → `--check` 报内部 **`E-MIR-MISMATCH`**；无标注 `let x = match n { 0 => diverge(), _ => 5 }` → `E-TYPE-MISMATCH`（match 首 arm 的 `!` 固定了 result_ty）；Rust 均允。
- **修（B10-R27；3 处）**：
  1. `crates/l-mir/src/verify.rs`：Assign 类型一致检查放行 `value_ty == Never`（`!` → 任意期望类型；Rust 同）；
  2. `crates/l-codegen-llvm/src/emit.rs`：Assign RHS `llty == "void"`（Never）时不 store（同 R25 Unit 处理；noreturn 调用后不可达）；
  3. `crates/l-hir/src/check.rs`：match 分支类型合并——arm 为 Never 时强转到其他 arm 类型；首 arm 为 Never 时采用后续 arm 的类型。
- **效果（Rust 允 → Man 现允）**：T1 match never arm → **5**；T2 match never else → **7**；T3 无标注 match → **5**（4 O 级）；`b10r26/N3/N4/N7`、U1 闭包 `return diverge()`、U2 `let x = diverge(); return x`、U3 `take(diverge())`：`--check` 允、`--emit-ir` 4 O 级成功、IR 无 `store void`（**不运行**：含 diverge）。
- **测试**：`crates/lanc/tests/miscompile_probes.rs::b10_r27_never_coercion_a60`（3 运行值×4 O 级 + 6 只编译形状×4 O 级）；`miscompile_probes` 19→**20/20**；探针 `b10r27/`（T1–T3/U1–U3 + README）。

## 2. 验证（B10-R27 构建；binary sha `61F76BD21DA1D45A`）
- `miscompile_probes` **20/20**；`borrow_soundness` **179/0**；`l-mir`/`l-hir`/`l-codegen-llvm` 测试无失败；`closure_owned_capture`/`drop_frontend`/`field_moves`/`init_flow`/`real_bench`/`enum_drop`/`checks` 无失败；`clippy --all-targets -- -D warnings` 0。
- R-12 **11/11**（sha `61F76BD21DA1D45A`）；示例 19 正确；总测试 1923→**1924**；evidence OK（129/1928/6/1922/1924；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R24 4/4 success；**R25 `0813ca2e`、R26 `603cc8f8` in_progress**；R27 本轮 push 触发（下轮回填）。`241cd7dd`（非主线）failure 如实记录。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- **121 行**：`CLOSED 91 / FIXED 19 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A60=FIXED B10-R27（R67；GAP-03 修复）**；GAP-03 3→2；FIXED 18→19；`summary.r67`；探针 `p36-rust-diff-probes/b10r27/`。
- 未变：A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R27**：GAP-03 A60 修复（FP 收窄；非新 IR/P0 族）；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B9 clean 36/40 不变**；**B10 27/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）→ 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 结论待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R28+，按 D364/D380/D383）**：GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约评估）→ GL-11j（错编译批 11 / 收尾）；GL-04a 续；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
