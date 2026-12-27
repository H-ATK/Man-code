# B13-R8（B13 第八轮；GAP-03 A67 修复；R83；FP 收窄；非新 IR/P0 族）——`match` 对象为 Never（`!`）：`match dive() { _ => 1i64 }`（let/return/臂也发散）→ 允（发 `Unreachable`；保守只允 `_` 通配臂）；**A67=FIXED**；矩阵 128 行（FIXED 26）；B13 8/40——2026-12-27

> **状态（B13-R8，2026-12-27 22:3x）**：B13 第八轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**GL-04c 🟡 未完成（M1 spec v2 `eefb0cbb`；task-147 待排期；不关闭）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A67（GAP-03；`match` 对象 Never；R83；FP 收窄；非新 IR/P0 族）
- **旧（R67 前）**：`match dive() { _ => 1i64 }` / `let x: i64 = match dive() { _ => 1i64 }` / `return match dive() { _ => 7i64 }` → **E-TYPE-MISMATCH「`match` 的对象必须是枚举，或整数/`bool`/`char`（字面量模式）」**（Rust 允：`!` 可匹配任意模式；rustc `match_never` rc 0）。
- **修（B13-R8；2 文件）**：
  1. `crates/l-hir/src/check.rs`：`never_match` = scrutinee `TyData::Never` → 允许作 match 对象（字面量模式对 `!` 仍 mismatch；无 `_` 不穷尽 → 拒；保守只允 `_` 通配臂）；
  2. `crates/l-mir/src/lower.rs` `lower_match`：`raw_ty == Never` → `lower_operand(scrutinee)`（发 call/副作用；被匹配值求值即发散）→ `Terminator::Unreachable`，不降级臂；返回死临时以满足表达式调用方（后续 emit 因 current=None 忽略）；无新 MIR 变体/无新 IR。
- **效果（编译；4 O 级 `--emit-ir` rc 0、含 `unreachable`、无 `load void`/`store void`）**：
  - N5 `match dive() { _ => 1i64 }; return 2i64`；K1 `let x: i64 = match dive() { _ => 1i64 }; return x`；K2 `fn f() i64 { return match dive() { _ => 7i64 } }`；K3 `match dive() { _ => dive2() }`（臂也发散）。
- **拒（保持；保守边界）**：K4 `match dive() { 0i64 => 1i64, _ => 2i64 }`、K5 `match dive() { 0i64 => 1i64 }` → E-TYPE-MISMATCH（字面量模式对 `!`；Rust 允但 unreachable 警告 → Man 保守拒，另记后续）。
- **测试/探针**：新 `miscompile_probes::b13_r7_match_never`（4 编译×4 O 级 emit-ir + 2 拒）；探针 `b13r6/`（N5/K1–K3 + K4/K5 + README）；`miscompile_probes` 30→**31/31**。
- **边界（另记、不在本轮）**：`drop(dive())`（Rust 允；Man E-DROP-COPY 按 needs_drop 策略保守）仍另记。

## 2. 验证（B13-R8 构建；binary sha `BF288E0FCC3D5108`）
- `miscompile_probes` **31/31**；`init_flow` 11/11；`field_moves` 3/3；`drop_frontend` 13/13；`borrow_soundness` **179/0**；`real_bench` 5/5；`checks` **406 passed/1 ignored**；`l-hir`/`l-mir`/`l-codegen-llvm` 无失败；`clippy --all-targets -- -D warnings` 0。
- R-12 **11/11**（sha `BF288E0FCC3D5108`）；示例 19 正确；总测试 1937→**1938**；evidence OK（129/1942/6/1936/1938；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**B13-R5 `009ee1ce` 4/4 success**；**B13-R6 `aea72f2a` in_progress**；**`6685159d` 4/4 success**、`c7bdeca7` in_progress；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4 4/4 success；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B13-R3 docs-only skip；B13-R7 docs-only skip；B13-R8 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B13
- **128 行**：`CLOSED 91 / FIXED 26 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A67=FIXED B13-R8（R83；GAP-03 A67 修复）**；FIXED 25→26；`summary.r83`；探针 `b13r6/`；矩阵 MD 结论/行计数/证据/探针列表更新到 R83。
- 未变：A66=FIXED B13-R6；A65=FIXED B13-R5；A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6（return 引用；v1 无生命周期）；HashMap B18/B19=N/A；IR-83 OPEN。
- D391 接受标注（A61–A65；verify task-149 in_progress）保留；B13-R7 记录对齐保留。

## 4. 边界（诚实）
- **B13-R8**：GAP-03 修复 + FP 收窄（`match` 对象 Never；非新 IR/P0 族）；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 8/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B13-R8 哈希与 CI。
- **后续（B13-R9+）**：GAP-03 Never 边界余项（`drop(dive())` 评估）→ GL-11j/GL-04a 收尾 → GAP-07/GL-04d → GL-04c M1（Lead task-147；spec v2 `eefb0cbb`；3 spikes；待排期）→ GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
