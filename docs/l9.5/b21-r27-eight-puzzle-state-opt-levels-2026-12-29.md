# B21-R27（B21 第二十七轮；GAP-25 / GL-11j 批 271）——**8-puzzle（八数码）状态函数与可解性 4 O 级**（9 形状：曼哈顿×3、逆序数、可解/不可解、空格位置、中心/角步数）；`miscompile_probes` 288/288；tests 2214；B21 27/40——2026-12-29

> **状态（B21-R27，2026-12-29）**：**B21 第二十七轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/27（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 271：8-puzzle 状态函数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r27/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r27_eight_puzzle_state_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_manhattan_goal | 目标态 [1..8,0] → 0 | **0** |
  | T2_manhattan_b | B=[1,2,3,4,5,6,0,8,7]：7 距目标 2 | **2** |
  | T3_manhattan_c | C=[1,2,3,4,0,5,7,8,6]：5 与 6 各 1 | **2** |
  | T4_inversions_b | B 去掉空格 [1,2,3,4,5,6,8,7] → 1 | **1** |
  | T5_solvable_d | D=[1,2,3,4,0,5,6,7,8] 逆序 0（偶）→ 可解 | **1** |
  | T6_unsolvable_b | B 逆序 1（奇）→ 不可解 | **0** |
  | T7_blank_pos | D 中 0 的下标 | **4** |
  | T8_moves_center | 空格在中心 (4) → 4 个方向 | **4** |
  | T9_moves_corner | 空格在角 (0) → 2 个方向 | **2** |
- **可用**：`&[i64]` 9 元状态数组；`manhattan`（v→gi=v−1；`/3`、`%3` 行列；`absv`）；`inversions`（跳过 0 的双重循环）；`blank_pos`；`moves`（blank 行列边界判定）；`i as i64` 与 `a % b`；**`%` 不能写成 `%%`（E-PARSE-EXPR）**。
- **注意**：仅状态函数/可解性（未写 BFS/A* 搜索）；3×3 固定；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r342` + MD `批 271`；行数 129 不变；`miscompile_probes` 287→**288/288**；tests 2213→**2214**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:49`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R26 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/27；不称 clean**。
- **下一步**：B21-R28（批 272）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
