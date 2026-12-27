# B13-R2（B13 第二轮；GAP-25/GL-11j 错编译检测体系化·批 16）——R46/B10-R6 `drop(p.s)` 自有聚合字段析构 4 形状 × 4 O 级运行值；B13 2/40——2026-12-27

> **状态（B13-R2，2026-12-27 23:3x）**：B13 第二轮（新批 40 轮；新 goal `goal-822e53f0…` roundsStarted 1→2）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 16；drop 字段基础形状 4 O 级；R77）
- **背景**：R46/B10-R6（A53 CLOSED）引入 `drop(p.s)` 自有聚合字段显式析构；其测试只跑默认 `--run`。本轮把 4 个基础形状在 `-O0/-O2/-O3/-Os` 的运行值逐一锁定（stderr 空），防漏析构/重复析构/错值被优化级掩盖。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r2_drop_field_opt_levels`；归档 `b13r2/`）：
  - F1 `drop(p.s); p.k` → **1**（`P{s:String, k:i64}`）；
  - F2 `drop(o.p.s); len(o.z)` → **2**（`O{p:P, z:String}` 嵌套字段）；
  - F3 `if c { drop(p.s) }; p.k`（c=true）→ **7**（条件 drop）；
  - F4 `vec_push(v.v, 1); drop(v.v); v.k` → **7**（`V{v:Vec<i64>, k}`）。
- 结果：`miscompile_probes` 26→**27/27**；探针 `b13r2/`（F1–F4 + README）。

## 2. 验证（B13-R2；binary sha `F06F183293A64A27` 不变——本轮无编译器改动）
- `miscompile_probes` **27/27**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 **11/11**（sha `F06F183293A64A27`）；示例 19 正确；总测试 1933→**1934**；evidence OK（129/1938/6/1932/1934；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00`、B11-R1 `85f11386`、B11-R2 `be17b7d6`、B11-R3 `5b44e3d4` 4/4 success**；**B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720`、B12-R1 `2e43089e`、B13-R1 `34efe10e` in_progress**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B13-R2 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B13
- 矩阵 **125 行不变**（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r77` 记录批 16；探针 `p36-rust-diff-probes/b13r2/`；B13 台账 R2 行。
- 未变：A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R2**：只增 4 O 级运行值探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 4 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 2/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B13-R2 哈希与 CI。
- **后续（B13-R3+）**：GAP-25 批 17 / GL-04a 收尾 → GAP-03 → GAP-07/GL-04d → GL-04c（评估）→ GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
