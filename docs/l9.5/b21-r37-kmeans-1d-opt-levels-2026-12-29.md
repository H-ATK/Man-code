# B21-R37（B21 第三十七轮；GAP-25 / GL-11j 批 281）——**K-means 聚类（一维/两簇/迭代收敛/SSE）4 O 级**（9 形状）；`miscompile_probes` 298/298；tests 2224；B21 37/40——2026-12-29

> **状态（B21-R37，2026-12-29）**：**B21 第三十七轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/37（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 281：K-means 聚类）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r37/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r37_kmeans_1d_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；点 [1,2,3,10,11,12]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_assign_c0 | 簇 0 分配计数 | **3** |
  | T2_centroid_c0 | mean(1,2,3) | **2** |
  | T3_centroid_c1 | mean(10,11,12) | **11** |
  | T4_update_code | c0*10+c1 | **31** |
  | T5_iters | 初值 (2,11) 迭代数 | **1** |
  | T6_iters_shifted | 初值 (5,6) 迭代数 | **2** |
  | T7_sse | 簇内平方误差和 | **4** |
  | T8_final_c0 | 初值 (5,6) 终 c0 | **2** |
  | T9_final_c1 | 初值 (5,6) 终 c1 | **11** |
- **可用**：`pts[6]`+`c0/c1`+`a0[6]`；`absv`；最近质心 `<=`（平局归簇 0）；簇均值整数除法；`changed`+`iter<10` 收敛循环；SSE。
- **注意**：一维 6 点、k=2 固定；整数均值截断；未测高维/空簇/k-means++/随机初始化；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r352` + MD `批 281`；行数 129 不变；`miscompile_probes` 297→**298/298**；tests 2223→**2224**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:19`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R36 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/37；不称 clean**。
- **下一步**：B21-R38（批 282）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
