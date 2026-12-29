# B23-R24（B23 第二十四轮；GAP-25 / GL-11j 批 348）——**树的直径与中心（BFS/两次最远点/离心率/半径/叶数/路径和）4 O 级**（9 形状）；`miscompile_probes` 365/365；tests 2291；**B23 24/40**——2026-12-29

> **状态（B23-R24，2026-12-29）**：**B23 第二十四轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/24（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 348：树的直径与中心）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r24/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r24_tree_diameter_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；7 节点树边 0-1,1-3,3-5,3-6,1-4,0-2：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_diameter | 直径 4 | **4** |
  | T2_end_a | 端点 5 | **5** |
  | T3_end_b | 端点 2 | **2** |
  | T4_radius | 半径 2 | **2** |
  | T5_center | 中心 1 | **1** |
  | T6_ecc_0 | ecc(0)=3 | **3** |
  | T7_ecc_center | 2 | **2** |
  | T8_n_leaves | 叶 4 | **4** |
  | T9_path_sum | 11 | **11** |
- **可用**：邻接矩阵 `adj[49]`；`bfs(s, adj)` 返回 `[i64;7]` 距离（255 未访、`q[7]` 队列、head/tail）；两次最远点（首次从 0 取最大 dist、平手取小下标 → 5）；对每点 BFS 求 ecc → `radius=min ecc`、`center=argmin`；度数统计叶；BFS 父指针数组回溯路径求和。
- **注意**：固定 7 节点树；邻接矩阵 O(V²)；未测带权/森林/多直径；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r419` + MD `批 348`；行数 129 不变；`miscompile_probes` 364→**365/365**；tests 2290→**2291**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/24（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R25（批 349）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
