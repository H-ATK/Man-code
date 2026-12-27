# B13-R5（B13 第五轮；GAP-03 A65 修复；R80；FP 收窄；非新 IR/P0 族）——`if`/`while` 条件为 Never（`!`）→ 允（发 `Unreachable`；R67 前 `E-MIR-SWITCH-NOT-INT`）；短路形状 4 O 级运行值 5/6/7；**A65=FIXED**；矩阵 126 行（FIXED 24）；B13 5/40——2026-12-27

> **状态（B13-R5，2026-12-27 24:0x）**：B13 第五轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**GL-04c 🟡 未完成（B13-R3 评估；不关闭）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A65（GAP-03；`if`/`while` 条件 Never；R80；FP 收窄；非新 IR/P0 族）
- **旧（R67 前）**：`if dive() { return 1i64 } return 2i64` / `while dive() { } return 2i64` —— HIR 放过（通用 Never 兼容接受）、MIR `SwitchInt` 判别式类型 `!` → **E-MIR-SWITCH-NOT-INT**（Rust 允：`!` 强制为 bool）。
- **修（B13-R5；1 文件 `crates/l-mir/src/lower.rs`）**：`lower_if` / `lower_while`：`cond.ty == Never` → 先 `lower_operand(cond)`（发 call/副作用；条件求值即发散）→ `Terminator::Unreachable`，**不降级分支**（分支不可达）；无新 MIR 变体/无新 IR；HIR 侧无需改。
- **效果（编译）**：N1 `if dive() { return 1i64 } return 2i64`、N2 `while dive() { } return 2i64` → `--check` rc 0；`-O0/-O2/-O3/-Os` `--emit-ir` rc 0 且含 `unreachable`、无 `load void`/`store void`。
- **效果（运行；A61 短路保留）**：R1 `c=true; if c || dive() { return 5i64 } return 0i64` → **5**；R2 `c=false; if c && dive() { return 5i64 } return 6i64` → **6**；R3 `c=true; while c || dive() { return 7i64 } return 0i64` → **7**（4 O 级、stderr 空）。
- **测试/探针**：新 `miscompile_probes::b13_r5_never_if_while_condition`（2 编译×4 O 级 emit-ir + 3 运行×4 O 级）；探针 `b13r4/`（N1/N2/R1–R3 + README）；`miscompile_probes` 28→**29/29**。
- **边界（另记、不在本轮）**：`drop(dive())` → E-DROP-COPY（Rust 允，保守）；`match dive() { _ => 1 }` → match 对象类型限制（E-TYPE-MISMATCH）；`(i64, dive())` 元组元素 Never 强转 → E-TYPE-MISMATCH；`loop {}`/`if` 作为表达式 → parse 限制。

## 2. 验证（B13-R5 构建；binary sha `14819B56153EBBD6`）
- `miscompile_probes` **29/29**；`init_flow` 11/11；`field_moves` 3/3；`drop_frontend` 13/13；`borrow_soundness` **179/0**；`real_bench` 5/5；`checks` **406 passed/1 ignored**；`l-hir`/`l-mir`/`l-codegen-llvm` 无失败；`clippy --all-targets -- -D warnings` 0。
- R-12 **11/11**（sha `14819B56153EBBD6`）；示例 19 正确；总测试 1935→**1936**；evidence OK（129/1940/6/1934/1936；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**B12-R1 `2e43089e`、B13-R1 `34efe10e`、B13-R2 `8653e167` 4/4 success**；**B13-R4 `11062e0f` in_progress**；**R28、B11-R1/R2/R3、B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720` 均 4/4 success**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B13-R3 docs-only skip；B13-R5 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B13（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`；B13 台账）
- **126 行**：`CLOSED 91 / FIXED 24 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A65=FIXED B13-R5（R80；GAP-03 A65 修复）**；FIXED 23→24；`summary.r80`；探针 `b13r4/`；矩阵 MD 结论/行计数/证据/限制更新到 R80。
- 未变：A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6（return 引用；v1 无生命周期）；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R5**：GAP-03 修复 + FP 收窄（`if`/`while` 条件 Never；非新 IR/P0 族）；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 5/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B13-R5 哈希与 CI。
- **后续（B13-R6+）**：GAP-03 Never 边界余项（`drop(dive())`、元组元素 Never 强转等）评估 / GL-11j/GL-04a 收尾 → GAP-07/GL-04d → GL-04c（待 Lead 设计）；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
