# B21-R18（B21 第十八轮；GAP-25 / GL-11j 批 262）——**图论连通性进阶 4 O 级**（9 形状：SCC 数、SCC 互达对、桥数、割点数、欧拉路径、欧拉回路、二分图、DAG 最长路、有向环）；`miscompile_probes` 279/279；tests 2205；B21 18/40——2026-12-29

> **状态（B21-R18，2026-12-29）**：**B21 第十八轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/18（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 262：图论连通性进阶）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r18/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r18_graph_connectivity_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_scc_count | 5 点 0→1→2→0、2→3、3↔4；Floyd 闭包 + 互相可达分组 | **2** |
  | T2_scc_pairs | 有序互达对：3 点 SCC 6 + 2 点 SCC 2 | **8** |
  | T3_bridge_count | 无向边 0-1-2-0、2-3、3-4；逐边删除不连通 → 2 桥 | **2** |
  | T4_articulation_count | 边 0-1、1-2、2-3、3-4、1-3；逐点删除分量≥2 → 2 割点 | **2** |
  | T5_euler_path | 0-1、1-2、2-0、2-3：2 奇度且连通 → 1 | **1** |
  | T6_euler_circuit | 三角形全偶 →1（×10）；路径有奇度 →0 | **10** |
  | T7_bipartite | C4→1（×100）、三角形→0（×10）、路径→1 | **101** |
  | T8_dag_longest | DAG 0→1(3)、0→2(5)、1→2(2)、1→3(1)、2→3(4)、3→4(2)；Kahn+DP | **11** |
  | T9_directed_cycle | 环图（×10）+ DAG（0）→ 10 | **10** |
- **可用**：`[i64; 25]` 邻接矩阵 + `&[i64]` 切片参数；`e[j*2usize] as usize` 边表；Floyd 传递闭包；逐边/逐点删除暴力连通性；度奇偶；BFS 二染色（数组队列 head/tail）；Kahn 拓扑 + DP 最长路；Kahn 计数判环。
- **注意**：规模 ≤5–6 点；暴力法不适用大图；自环/重边未测；输入写死；`let mut kk` 等内层变量避免与外层同名（E-RESOLVE-DUPLICATE）。
- **矩阵**：JSON `summary.r333` + MD `批 262`；行数 129 不变；`miscompile_probes` 278→**279/279**；tests 2204→**2205**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:23`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R17 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/18；不称 clean**。
- **下一步**：B21-R19（批 263）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
