# B23-R22（B23 第二十二轮；GAP-25 / GL-11j 批 346）——**桥与割点（无向图/删边连通性/删点连通分量/DFS）4 O 级**（9 形状）；`miscompile_probes` 363/363；tests 2289；**B23 22/40**——2026-12-29

> **状态（B23-R22，2026-12-29）**：**B23 第二十二轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/22（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 346：桥与割点）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r22/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r22_bridges_cut_vertices_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；6 顶点 7 边：三角形 (0,1,2) + 桥 (2,3) + 三角形 (3,4,5)：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_bridges | 桥 1 | **1** |
  | T2_bridge_u | 2 | **2** |
  | T3_bridge_v | 3 | **3** |
  | T4_cut_vertices | 割点 2 | **2** |
  | T5_cut_sum | 和 5 | **5** |
  | T6_components | 整图连通 1 | **1** |
  | T7_connected | 1 | **1** |
  | T8_cut_vertex_0 | 非割点 0 | **0** |
  | T9_comps_no2 | 删 2 后 2 | **2** |
- **可用**：边表 `eu[7]`/`ev[7]`；迭代 DFS 用 `stk[6]`/`seen[6]`（`top--` 取点，压邻居）；**删边**：逐边 `k!=ei` 跳过做 DFS，`vis<6` → 桥，记端点；**删点**：`seen[v]=1` 后逐未访点起 DFS 计连通分量 `cc`，`cc>1` → 割点；整图 DFS 连通性；`vv==2` 时存 `no2=cc`。
- **注意**：暴力重跑 DFS（O(E·(V+E))）仅小图；无向无重边自环；固定 6 顶点 7 边；未测多连通分量/重边；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r417` + MD `批 346`；行数 129 不变；`miscompile_probes` 362→**363/363**；tests 2288→**2289**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/22（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R23（批 347）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
