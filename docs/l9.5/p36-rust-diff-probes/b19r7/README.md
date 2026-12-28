# B19-R7 探针（GAP-25/GL-11j 批 173）：**图最短路与可达性（Floyd 全源/传递闭包/三色环检测/二分图/Kahn 拓扑/朴素 Dijkstra/Bellman-Ford/最短路计数/不可达对） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 173（错编译检测体系化；图最短路与可达性（Floyd 全源/传递闭包/三色环检测/二分图/Kahn 拓扑/朴素 Dijkstra/Bellman-Ford/最短路计数/不可达对） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| G1_floyd_all_pairs | Floyd 全源最短路（4 节点）→ d[0][3]=6、d[1][3]=4 → 64 | 64 |
| G2_transitive_closure | 传递闭包可达对（0→1→2→3、1→3、4→0）→ 10 对 | 10 |
| G3_cycle_detect_three_color | 三色 DFS 环检测：有环图判环、无环图不判环 → 11 | 11 |
| G4_bipartite | 二分图判定：4 环可二分、三角形不可 → 31 | 31 |
| G5_toposort_kahn | Kahn 拓扑（2→0,2→1,0→3,1→3,3→4）→ 序 [2,0,1,3,4] 校验和 52 | 52 |
| G6_dijkstra_small | 朴素 Dijkstra（5 节点加权图，源 0）→ 距离 [0,3,1,8,11] 和 23 | 23 |
| G7_bellman_ford | Bellman-Ford 负边（4 节点 5 边）→ d[2]=1、d[3]=3 → 13 | 13 |
| G8_shortest_path_count | DAG 最短路计数（6 节点 8 边）→ 路径 4 条、边 8 → 48 | 48 |
| G9_unreachable_pairs | 可达/不可达对（4 节点仅 0→1、2→3）→ 可达 2、不可达 10 → 102 | 102 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`[[i64; 4]; 4]` 邻接矩阵 + Floyd 三重循环（`999` INF）；`[i64; 16]` 扁平邻接矩阵作 `&[i64]` 参数；递归 DFS 三色（0/1/2）+ `&mut [i64]` color；BFS 二分图着色（`Vec<i64>` 队列 + `&mut [i64]` color）；Kahn 入度数组 + 队列；朴素 Dijkstra（`vis` 数组 + 松弛）；Bellman-Ford 边表 `&[i64]`；DAG 路径计数按拓扑序 DP
- **注意**：节点 4–6 写死；Floyd INF=999 小规模；未测负环/溢出；Dijkstra 未用堆；二分图用矩阵对称边；拓扑序队列顺序决定（返回校验和）；未测多源/大图
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
