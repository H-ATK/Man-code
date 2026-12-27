# B10-R28（B10 第二十八轮；GAP-03 A61 修复；R68；FP 收窄；非新 IR/P0 族）——`&&`/`||` 操作数 Never（`!`）→ bool 强制转换（短路保留；对齐 Rust）；**本轮后暂停（用户指令）**；B10 28/40——2026-12-27

> **状态（B10-R28，2026-12-27 21:0x）**：B10 第二十八轮（D380 恢复；D383 顺序）；**用户 21:0x 指令“本轮结束后先暂停”：R28 为暂停前最后一轮；不开始 R29+；恢复仅等用户指令**；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A61（GAP-03；`&&`/`||` 操作数 Never → bool；R68；FP 收窄；非新 IR/P0 族）
- **R67 前现象**：`c || diverge()` / `c && diverge()`（`diverge() !`）→ `--check` 报 `E-TYPE-MISMATCH`「逻辑运算两侧需要 `!`，却得到 `bool`」；Rust 允（`!` coerce；`||`/`&&` 短路）。
- **修（B10-R28；2 处 + 1 中间修正）**：
  1. `crates/l-hir/src/check.rs`：`And`/`Or` 操作数允许 Never（`!` → bool）；仍走 `lower_short_circuit`（短路保留）。
  2. `crates/l-codegen-llvm/src/emit.rs`：`Rvalue::Use(p)` 当 `llvm_ty == "void"`（Never 局部）时**不发 `load void`**（非法 LLVM IR），返回占位值 + `llty="void"`；后续 Assign 的 `llty=="void"` 跳过 store（R25/R27 已有）。
  - 中间修正记录：初版只改 HIR → `%t = load void` → clang 失败（X2 `--run` 返回 1 实为 clang 失败，非 1 值）；加 Use-Never 修复后 X1/X2 4 O 级复查通过（不把失败当成功）。
- **效果**：**X1** `c=true; b = c || diverge()` → **1**（短路：RHS 不求值）；**X2** `c=false; b = c && diverge()` → **2**（短路）；4 O 级一致、stderr 空。**X3**（`c=false || diverge()`）/**X4**（`c=true && diverge()`）会发散：只编译，`--emit-ir` 4 O 级成功、无 `load void`/`store void`、含 `unreachable`。
- **测试**：`crates/lanc/tests/miscompile_probes.rs::b10_r28_never_logical_a61`（X1/X2 运行值×4 O 级 + X3/X4 emit-ir×4 O 级）；`miscompile_probes` 20→**21/21**；探针 `b10r28/`（X1–X4 + README）。
- **设计/解析边界（非 A61；记录）**：`match n { 0 => { diverge() }, _ => 5 }` → `E-PARSE-EXPR`（match 分支须为表达式，不接受块 `{}`）；`if` 非表达式；闭包须显式 `-> T`。

## 2. 验证（B10-R28 构建；binary sha `88C170AAB2199DFB`）
- `miscompile_probes` **21/21**；`borrow_soundness` **179/0**；`l-mir`/`l-hir`/`l-codegen-llvm` 测试无失败；`closure_owned_capture`/`drop_frontend`/`field_moves`/`init_flow`/`real_bench`/`enum_drop`/`checks` 无失败；`clippy --all-targets -- -D warnings` 0。
- R-12 **11/11**（sha `88C170AAB2199DFB`）；示例 19 正确；总测试 1924→**1925**；evidence OK（129/1929/6/1923/1925；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R1–R19、R21 4/4 success；R22–R27 全部 4/4 success**（含 R25 `0813ca2e`、R26 `603cc8f8`、R27 `50490f00`）；R20 docs-only `[skip ci]`；**R28 `88C170AA…` 待回填**（暂停期间不跟查/不补推）；`241cd7dd`（非主线）failure 如实记录。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- **122 行**：`CLOSED 91 / FIXED 20 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A61=FIXED B10-R28（R68；GAP-03 修复）**；FIXED 19→20；`summary.r68`；探针 `p36-rust-diff-probes/b10r28/`。
- 未变：A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）+ 暂停
- **B10-R28**：GAP-03 A61 修复（FP 收窄；非新 IR/P0 族）；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B9 clean 36/40 不变**；**B10 28/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）→ 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 结论待全量门+CI+verify（暂停期间不跑）。
- **⏸ 暂停（用户 21:0x“本轮结束后先暂停”）**：R28 为暂停前最后一轮；**不开始 R29+；不开新任务/新 CI/新 VM/新复审/新构建；恢复仅等用户指令**；R28 本轮单次 push 为收口动作（其触发的 CI 不再跟查/补推）。
- **恢复后（R29+，按 D364/D380/D383）**：GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权）→ GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口补跑；CI 回填 R28；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
