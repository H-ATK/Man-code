# B12-R1（B12 新批第一轮；GAP-25/GL-11j 错编译检测体系化·批 14）——`mem_replace`/`mem_swap` 目标形状 8 允许 × 4 O 级运行值 + 自别名拒绝；**重开 40 轮（B12 R1–R40）；B11 停 6/40、B10 停 28/40 保留、不混入**——2026-12-27

> **状态（B12-R1，2026-12-27 22:4x）**：**用户 22:4x 指令“继续。先清除后台待发送目标轮次。然后重开40轮。每轮结束后自动下一轮。”** → 旧 B11 goal paused/disarmed、旧待发送轮次已清（scheduled tasks 空；无运行中 job；B11 停在 6/40 保留、不续 R7+；B10 停在 28/40 保留）；**重开新批 B12 R1–R40**（B12 非 B11/B10/B9）；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 14；mem_replace/mem_swap 4 O 级；R75）
- **背景**：`mem_replace`/`mem_swap`（BI-31/BI-32；GL-04a/GL-11c）自 R10 起有默认 `--run` 测试；本轮把目标形状（局部/字段/`*r`/`arr[i]`/Box 字段/Box 解引用）在 **`-O0/-O2/-O3/-Os`** 逐一锁定运行值（stderr 空），防错值/旧值漏移出/重复析构被优化级掩盖。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b12_r1_mem_replace_swap_opt_levels`；归档 `b12r1/`）：
  - M1 `mem_replace(&mut s, "bb")` 局部→**6**；M2 字段 `&mut h.s`→**6**；M3 `&mut *r`→**7**；M4 `&mut a[0]`→**6**；
  - M5 Box 字段 `&mut p.b.s`→**8**；M6 `mem_swap(&mut p.b.s, &mut p.b.t)`→**8**；M7 `mem_swap(&mut h.s, &mut h.x)`→**4**；M8 `mem_replace(&mut *b, Q(..))`（Box 解引用）→**8**；
  - M9 `mem_replace(&mut h.s, h.s)` 自别名 → `--check` exit 1 + **E-BORROW-CONFLICT**。
- 结果：`miscompile_probes` 24→**25/25**；探针 `b12r1/`（M1–M9 + README）。

## 2. 验证（B12-R1；binary sha `F06F183293A64A27` 不变——本轮无编译器改动）
- `miscompile_probes` **25/25**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 **11/11**（sha `F06F183293A64A27`）；示例 19 正确；总测试 1931→**1932**；evidence OK（129/1936/6/1930/1932；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00`、B11-R1 `85f11386`、B11-R2 `be17b7d6`、B11-R3 `5b44e3d4` 4/4 success**；**B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720` in_progress**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B12-R1 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B12
- 矩阵 **125 行不变**（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r75` 记录批 14；探针 `p36-rust-diff-probes/b12r1/`。
- **B12 台账** `docs/l9.5/mainline-40-rounds-2026-12-27-b12.md`（新批）；B11 台账（停 R6）、B10 台账（停 R28）保留；不混入。
- 未变：A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B12-R1**：只增 4 O 级运行值探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 8 允许形状 × 4 O 级，非穷尽）；**B11 停 6/40、B10 停 28/40（保留）**；**B12 1/40；非 B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B12/B11 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B12-R1 哈希与 CI。
- **后续（B12-R2+）**：GAP-25 批 15 / GL-04a 剩余边界 → GAP-03 → GAP-07/GL-04d → GL-04c（评估）→ GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
