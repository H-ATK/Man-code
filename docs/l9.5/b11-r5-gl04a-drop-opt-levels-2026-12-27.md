# B11-R5（B11 第五轮；GAP-25/GL-11j 错编译检测体系化·批 12）——GL-04a drop 收窄形状（R70/R71/R72）13 形状 × 4 O 级运行值；B11 5/40——2026-12-27

> **状态（B11-R5，2026-12-27 22:0x）**：B11 第五轮（新批 40 轮）；**B11 非 B10/B9**；**B10 停在 28/40（保留、不续 R29+、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 12；GL-04a drop 收窄 4 O 级运行值；R73）
- **背景**：B11-R2（R70 临时值/字段 drop）、R3（R71 经 Box 字段 drop）、R4（R72 `drop(*Box)`）的测试只跑了默认 `--run`；本轮把 **13 个归档允许形状**在 `-O0/-O2/-O3/-Os` 逐一锁定运行值（stderr 空），防错值/漏析构/重复析构被优化级掩盖。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b11_r5_gl04a_drop_opt_levels`）：
  - b11r2：T1 `drop(P(..).s)`→**1**；T2 `drop(O(..).p.s)`→**2**；T3 `drop(P(..))`→**3**；T4 `drop(string_from(..))`→**0**；
  - b11r3：Q5 `drop(p.b.s); p.k`→**2**；S1 `drop(b.s); b.k`→**3**；S2 `drop(box_new(P(..)).s)`→**4**；S3 `drop(p.b.s); p.b.k + p.k`→**5**；S6 `drop(o.p.b.s); o.p.k + o.p.b.k`→**5**；Q1 tuple field→**1**；
  - b11r4：D1 `drop(*b)`→**1**；D2 `drop(*p.b); p.k`→**2**；D3 `drop(*box_new(Q(..)))`→**4**。
- 结果：`miscompile_probes` 22→**23/23**。

## 2. 验证（B11-R5；binary sha `F06F183293A64A27` 不变——本轮无编译器改动）
- `miscompile_probes` **23/23**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 **11/11**（sha `F06F183293A64A27`）；示例 19 正确；总测试 1929→**1930**；evidence OK（129/1934/6/1928/1930；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R28 `f2d7ec00`、B11-R1 `85f11386`、B11-R2 `be17b7d6` 4/4 success**；**B11-R3 `5b44e3d4`、B11-R4 `b580d0c9` in_progress**；R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22–R27 4/4 success；B11-R5 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B11
- 矩阵 **125 行不变**（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r73` 记录批 12。
- 未变：A64=FIXED B11-R4；A63=FIXED B11-R3；A62=FIXED B11-R2；A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B11-R5**：只增 4 O 级运行值探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 13 形状 × 4 O 级，非穷尽）；**B10 停在 28/40**；**B11 5/40；非 B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B11 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B11-R5 哈希与 CI。
- **后续（B11-R6+）**：GL-04a 剩余边界评估（如子集/别名链）；GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权）→ GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
