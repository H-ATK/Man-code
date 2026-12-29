# B22-R7（B22 第七轮；GAP-25 / GL-11j 批 291）——**俄罗斯方块（4×4 旋转/满行检测/消行计分/落点/碰撞/放置成行）4 O 级**（9 形状）；`miscompile_probes` 308/308；tests 2234；**B22 7/40**——2026-12-29

> **状态（B22-R7，2026-12-29）**：**B22 第七轮**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/7（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 291：俄罗斯方块）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r7/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r7_tetris_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_rot_cw_idxsum | T 块顺时针 idx 和 | **25** |
  | T2_rot_ccw_idxsum | 逆时针 idx 和 | **35** |
  | T3_full_rows | 满行数 | **2** |
  | T4_score_two | 消 2 行 300/100 | **3** |
  | T5_drop_col2 | 列 2 落点行 | **3** |
  | T6_collision | 位 (1,1) 有块 | **1** |
  | T7_full_after_place | 补齐行 0 → 满行 1 | **1** |
  | T8_score_four | 消 4 行 800/100 | **8** |
  | T9_drop_col0 | 列 0 落点行 3 | **3** |
- **可用**：`&[i64]` 切片参数可下标；**`&[i64; 16]` 固定数组引用不可下标**（需 `&[i64]` 切片）；`rot_cw` 返回 `[i64; 16]`（`o[r*4+c]=p[(3-c)*4+r]`）；`rot_ccw`（`p[c*4+(3-r)]`）；`sum_idx`；`full_rows`（按行求和==4）；`drop_row` 从底向上找空位；`score(n)` 100/300/500/800。
- **注意**：4×4 棋盘/单块；未测 10×20 场地、踢墙、重力帧、连击；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r362` + MD `批 291`；行数 129 不变；`miscompile_probes` 307→**308/308**；tests 2233→**2234**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:50`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/7（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R8（批 292）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
