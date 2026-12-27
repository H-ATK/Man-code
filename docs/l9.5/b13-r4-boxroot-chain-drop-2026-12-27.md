# B13-R4（B13 第四轮；GAP-25/GL-11j 错编译检测体系化·批 17）——Box 根上的字段链 drop（`drop(p.b)` / `drop(p.b.s)` / `drop(*p.b)` / `drop(p)` on `Box<P>`）4 允许 × 4 O 级 + 部分移出后整根拒；B13 4/40——2026-12-27

> **状态（B13-R4，2026-12-27 23:2x）**：B13 第四轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**GL-04c 🟡 未完成（B13-R3 评估；不关闭）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 17；Box 根字段链 drop 4 O 级；R79）
- **背景**：`p: Box<P>`（`P{b: Box<Q>, k}`）根上的字段链显式 drop 的 4 O 级运行值 + 部分移出后整根拒（归档 `b13r3/`）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r3_boxroot_chain_drop_opt_levels`）：
  - **允（4 O 级、stderr 空）**：G1 `drop(p.b); p.k`→**2**（丢 Box 字段）；G2 `drop(p.b.s); p.k + 1`→**3**（Box 字段内字段）；G3 `drop(*p.b); p.k`→**2**（Box 解引用）；G4 `drop(p)`→**5**（整 Box）；
  - **拒（保持）**：G5 `drop(p.b); p.b.n` → E-USE-AFTER-MOVE（Rust E0382 同）。
- 结果：`miscompile_probes` 27→**28/28**；探针 `b13r3/`（G1–G5 + README）。

## 2. 验证（B13-R4；binary sha `F06F183293A64A27` 不变——本轮无编译器改动）
- `miscompile_probes` **28/28**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 **11/11**（sha `F06F183293A64A27`）；示例 19 正确；总测试 1934→**1935**；evidence OK（129/1939/6/1933/1935；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00`、B11-R1 `85f11386`、B11-R2 `be17b7d6`、B11-R3 `5b44e3d4`、B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720` 4/4 success**；**B12-R1 `2e43089e`、B13-R1 `34efe10e`、B13-R2 `8653e167` in_progress**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B13-R3 docs-only skip；B13-R4 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B13
- 矩阵 **125 行不变**（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r79` 记录批 17；探针 `p36-rust-diff-probes/b13r3/`；B13 台账 R4 行。
- 未变：A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R4**：只增 4 O 级运行值探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 4 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 4/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B13-R4 哈希与 CI。
- **后续（B13-R5+）**：GAP-25 批 18 / GL-04a 收尾 → GAP-03 → GAP-07/GL-04d → GL-04c（待 Lead 设计）→ GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
