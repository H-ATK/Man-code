# B13-R1（B13 新批第一轮；GAP-25/GL-11j 错编译检测体系化·批 15）——嵌套字段链 drop（`o.p.b` / `o.p.b.s` / `*o.p.b`）3 允许 × 4 O 级 + 3 拒（部分移出后整 Box/整根、`&mut Box` 解引用）；**重开 40 轮（B13 R1–R40；新 goal `goal-822e53f0…` roundsStarted 0）**；B12 停 1/40、B11 停 6/40、B10 停 28/40 保留——2026-12-27

> **状态（B13-R1，2026-12-27 23:0x）**：**用户 23:0x 指令“继续。然后重开40轮。每轮结束后自动下一轮。”** → 旧 B12 goal 已清除（无当前 goal；无待发送轮次；scheduled tasks 空；无运行中 job）；**重开新批 B13 R1–R40**（新 goal `goal-822e53f0-6505-4d69-8b26-fbc6a62b790b`，active/armed，roundsStarted 0；B13 非 B12/B11/B10/B9）；**B12 停在 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 15；嵌套字段链 drop 4 O 级；R76）
- **背景**：R70–R72 的 drop 收窄（临时聚合/经 Box 字段/`drop(*Box)`）在**嵌套字段链**（`o.p.b`、`o.p.b.s`、`*o.p.b`）上的 4 O 级运行值 + 边界拒绝（归档 `b13r1/`）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r1_drop_nested_chain_opt_levels`）：
  - **允（4 O 级、stderr 空）**：O1 `drop(o.p.b); o.k`→**3**（`o: O{p: P{b: Box<Q>, k}, k}`；丢 Box 字段）；O2 `drop(o.p.b.s); o.p.k + o.k`→**5**（Box 内字段）；O3 `drop(*o.p.b); o.k`→**3**（Box 解引用）；
  - **拒（保持）**：O5 `drop(o.p.b.s); drop(o.p.b)` → E-USE-AFTER-MOVE（Rust E0382 同）；O6 `drop(o.p.b.s); drop(o)` → E-USE-AFTER-MOVE；O7 `drop(*r)`（`r: &mut Box<Q>`；Rust E0507）→ E-DROP-REF；
  - **边界记录**：O4 `**o.p.b` → E-TYPE-MISMATCH「只能解引用指针、引用或 `Box<T>`」——`o.p.b` 仅一层 Box（`*o.p.b` 已得 Q）；写法错误，非缺陷（嵌套 `Box<Box<Q>>` 的 `**b` 由 B11-R6 覆盖，可）。
- 结果：`miscompile_probes` 25→**26/26**；探针 `b13r1/`（O1–O7 + README）。

## 2. 验证（B13-R1；binary sha `F06F183293A64A27` 不变——本轮无编译器改动）
- `miscompile_probes` **26/26**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 **11/11**（sha `F06F183293A64A27`）；示例 19 正确；总测试 1932→**1933**；evidence OK（129/1937/6/1931/1933；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00`、B11-R1 `85f11386`、B11-R2 `be17b7d6`、B11-R3 `5b44e3d4` 4/4 success**；**B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720`、B12-R1 `2e43089e` in_progress**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B13-R1 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B13
- 矩阵 **125 行不变**（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r76` 记录批 15；探针 `p36-rust-diff-probes/b13r1/`。
- **B13 台账** `docs/l9.5/mainline-40-rounds-2026-12-27-b13.md`（新批）；B12 台账（停 R1）、B11 台账（停 R6）、B10 台账（停 R28）保留；不混入。
- 未变：A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R1**：只增嵌套字段链 4 O 级运行值探针（不改编译器语义）；**不写成“已验证/无错编译保证”**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留）**；**B13 1/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B13-R1 哈希与 CI。
- **后续（B13-R2+）**：GAP-25 批 16 / GL-04a 收尾 → GAP-03 → GAP-07/GL-04d → GL-04c（评估）→ GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
