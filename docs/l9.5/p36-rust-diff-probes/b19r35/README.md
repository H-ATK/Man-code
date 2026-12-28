# B19-R35 探针（GAP-25/GL-11j 批 201）：**图论综合（Kruskal MST/Prim MST/Kahn 课程表/网络延迟 Dijkstra/一维点集 MST/BFS 分量/拓扑序位置/二分图匹配/Kruskal 5 节点） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 201（错编译检测体系化；图论综合（Kruskal MST/Prim MST/Kahn 课程表/网络延迟 Dijkstra/一维点集 MST/BFS 分量/拓扑序位置/二分图匹配/Kruskal 5 节点） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| G1_kruskal_mst | Kruskal MST 4 节点 4 边（1,2,3,4）→ 选 1+2+3=6、3 边 → 63 | 63 |
| G2_prim_mst | Prim MST 5 节点 6 边 → 1+2+2+4=9、4 边 → 94 | 94 |
| G3_course_schedule | Kahn 课程表：可行图可行(10)、环图判不可行(1) → 11 | 11 |
| G4_network_delay | 网络延迟（Dijkstra 源 0）：距离 [0,1,2,3] 和 6、最远 3 → 63 | 63 |
| G5_points_mst | 一维点集 MST [0,2,5,9] → 相邻差 2+3+4=9、4 点 → 94 | 94 |
| G6_bfs_components | BFS 分量 n=6 边 (0,1),(1,2),(3,4) → 分量 3、最大 3 → 33 | 33 |
| G7_toposort_position | Kahn 拓扑序 [2,0,1,3]：3 位于位置 3、n=4 → 34 | 34 |
| G8_bipartite_matching | Kuhn 二分图匹配：左 3 右 3（5 条边）→ 最大匹配 3、3 点 → 33 | 33 |
| G9_kruskal_five | Kruskal 5 节点 7 边 → 选 3+4+5+8=20、4 边 → 204 | 204 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：边表 + 冒泡排序 + 并查集 Kruskal（`union` 返回 bool 判断环）；邻接矩阵 Prim（`key`/`used`/`parent` 数组，选最小 key）；Kahn 入度 + 队列判环；朴素 Dijkstra 最远距离/总和；一维点集 MST = 排序后相邻差；BFS/并查集分量；拓扑序位置扫描；Kuhn 二分图最大匹配（`matchR` + `seen` + 递归 dfs）；边表排序 + 5 节点 MST
- **注意**：节点 4–6、边 ≤8；未测负权/多源/大图；Dijkstra 未用堆；匹配左右各 3；MST 假设连通（G1 4 节点、G9 5 节点）；未测最小生成森林；返回值 ≤255
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
