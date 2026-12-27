# B13-R13（B13 第十三轮；GAP-25/GL-11j 错编译检测体系化·批 18）——`mem_replace`/`mem_swap` 经 Box 解引用 / Box 字段↔局部 混合目标：4 形状 × 4 O 级运行值；B13 13/40——2026-12-27

> **状态（B13-R13，2026-12-27 23:5x）**：B13 第十三轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成（B13-R11/R3 评估；不关闭）**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 18；mem_replace/mem_swap 经 Box 解引用/混合目标 4 O 级；R88）
- **背景**：批 14（b12r1）覆盖 Box 字段 replace/swap（M5/M6）与 `mem_replace(&mut *b, Q)`（M8）；本轮扩到 `mem_swap` 两 Box 解引用、Box 解引用↔局部、Box 字段↔局部（Rust 允；归档 `b13r9/`）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r10_mem_swap_box_deref_opt_levels`）：
  - S1 `mem_swap(&mut *b, &mut *c)`（b,c: `Box<Q>`；交换 Q 值）→ **9**（交换后 len 4+2 + n 2+1）；
  - S2 `mem_swap(&mut *b, &mut q)`（Box 解引用 ↔ 局部 Q）→ **9**；
  - S3 `mem_replace(&mut p.b.s, "zz")`（Box 字段 ← 临时 String）→ **6**（old 4 + p.k 2）；
  - S4 `mem_swap(&mut p.b.s, &mut s)`（Box 字段 ↔ 局部 String）→ **8**（4+2 + p.k 2）；
  - 4 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）、stderr 空。
- 结果：`miscompile_probes` 33→**34/34**；探针 `b13r9/`（S1–S4 + README）。

## 2. 验证（B13-R13；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **34/34**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1940→**1941**；evidence OK（129/1945/6/1939/1941；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R8 `ff669477` 4/4 success**；**B13-R9 `5cb876a2`、B13-R10 `a1219a36`、B13-R12 `f40470cb` in_progress**；B13-R6 `aea72f2a` 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs-only skip；B13-R13 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r88`；探针 `p36-rust-diff-probes/b13r9/`；矩阵 MD 批 18 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B13-R13**：只增 4 O 级运行值探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 4 形状 × 4 O 级，非穷尽）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 13/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；下轮回填 B13-R13 哈希与 CI。
- **后续（B13-R14+）**：GL-11j 批 19 / GL-04a 余项 → GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；3 spikes；待排期）→ GL-11j；全量门锁窗口；CI 回填 B13-R9/R10/R12/R13。
