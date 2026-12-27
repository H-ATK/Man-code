# B13-R6（B13 第六轮；GAP-03 A66 修复；R81；FP 收窄；非新 IR/P0 族）——元组元素 Never（`!`）→ 期望元素类型：`let x: (i64, bool) = (1i64, dive())` / return / 实参 / 双 Never → 允（Rust 同）；**A66=FIXED**；矩阵 127 行（FIXED 25）；B13 6/40——2026-12-27

> **状态（B13-R6，2026-12-27 22:2x）**：B13 第六轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**GL-04c 🟡 未完成（B13-R3 评估；不关闭）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A66（GAP-03；元组元素 Never 强转；R81；FP 收窄；非新 IR/P0 族）
- **旧（R67 前）**：`let x: (i64, bool) = (1i64, dive())` / `(bool, i64) = (true, dive())` / `return (1i64, dive())` / `g((1i64, dive()))` / `(dive(), dive())` → HIR 把元组类型记为 `(i64, !)`，外层 `expect(tup, exp)` → **E-TYPE-MISMATCH「元组需要 (i64, bool)，却得到 (i64, !)」**（Rust 允：`!` 强制为 bool；rustc `tuple_never` rc 0）。
- **修（B13-R6；1 文件 `crates/l-hir/src/check.rs` Tuple 推断）**：`want_i` 为 Some 且元素 `actual == Never` → `e.ty = Some(want)`、元素类型记 `want`；MIR 的 Never→T 赋值由 A60 放行、emit 跳过 store；无新 MIR 变体/无新 IR。
- **效果（编译；4 O 级 `--emit-ir` rc 0，无 `load void`/`store void`/`insertvalue void`，IR 含 `unreachable`）**：
  - N7 `let x: (i64, bool) = (1i64, dive())`；N11 `let x: (bool, i64) = (true, dive())`；
  - T1 `fn f() (i64, bool) { return (1i64, dive()) }`；T2 `g((1i64, dive()))`（形参 `(i64,bool)`）；T3 `(dive(), dive())`。
- **效果（运行回归；4 O 级）**：R4 `let x: (i64, bool) = (1i64, true); let (a, b) = x; if b { return a + 1i64 } return a` → **2**。
- **测试/探针**：新 `miscompile_probes::b13_r6_tuple_never_coercion`（5 编译×4 O 级 + 1 运行×4 O 级）；探针 `b13r5/`（N7/N11/T1–T3 + R4 + README）；`miscompile_probes` 29→**30/30**。
- **边界（另记、不在本轮）**：`drop(dive())`（Rust 允；Man E-DROP-COPY 按 needs_drop 策略保守）；`match dive()`（match 对象类型限制）仍不在本轮。

## 2. 验证（B13-R6 构建；binary sha `D3A04DE817B44695`）
- `miscompile_probes` **30/30**；`init_flow` 11/11；`field_moves` 3/3；`drop_frontend` 13/13；`borrow_soundness` **179/0**；`real_bench` 5/5；`checks` **406 passed/1 ignored**；`l-hir`/`l-mir`/`l-codegen-llvm` 无失败；`clippy --all-targets -- -D warnings` 0。
- R-12 **11/11**（sha `D3A04DE817B44695`）；示例 19 正确；总测试 1936→**1937**；evidence OK（129/1941/6/1935/1937；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**B13-R4 `11062e0f` 4/4 success**；**B13-R5 `009ee1ce` in_progress**；**R28、B11-R1/R2/R3/R4/R5/R6 4/4 success**；**B12-R1 `2e43089e`、B13-R1 `34efe10e`、B13-R2 `8653e167` 4/4 success**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B13-R3 docs-only skip；B13-R6 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实；Lead 并行提交 `6685159d`/`c7bdeca7` 的 CI in_progress 如实。

## 3. 矩阵/B13（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`；B13 台账）
- **127 行**：`CLOSED 91 / FIXED 25 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A66=FIXED B13-R6（R81；GAP-03 A66 修复）**；FIXED 24→25；`summary.r81`；探针 `b13r5/`；矩阵 MD 结论/行计数/证据/限制/探针列表更新到 R81。
- 未变：A65=FIXED B13-R5；A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6（return 引用；v1 无生命周期）；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R6**：GAP-03 修复 + FP 收窄（元组元素 Never 强转；非新 IR/P0 族）；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 6/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B13-R6 哈希与 CI。
- **后续（B13-R7+）**：GAP-03 Never 边界余项（`drop(dive())`/`match dive()` 评估）→ GL-04a 收尾 → GAP-07/GL-04d → GL-04c（Lead task-146 M1 设计 draft 已交；task-147 实现待排期）→ GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
