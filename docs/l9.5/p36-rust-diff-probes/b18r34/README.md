# B18-R34 探针（GAP-25/GL-11j 批 161）：**综合算法（区间合并/并集/会议重叠/拓扑/Dijkstra/贪心/活动选择/股票/旋转数组）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 161（错编译检测体系化；综合算法（区间合并/并集/会议重叠/拓扑/Dijkstra/贪心/活动选择/股票/旋转数组）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| J1_interval_merge | 区间合并 → 2 段、末 end 12 → 2*10+12 | 32 |
| J2_interval_union_len | 并集长度 (6-1)+(12-8)=5+4 | 9 |
| J3_meeting_rooms | 最大并发（0-30 覆盖全部 3 个） | 3 |
| J4_topological | Kahn 拓扑序长度 6 即有效 → 1 | 1 |
| J5_dijkstra_small | 5 节点 Dijkstra 距离和 0+3+1+8+11 | 23 |
| J6_greedy_coins | 贪心找零 63（25/10/5/1）→ 6 枚 | 6 |
| J7_activity_selection | 活动选择按 end → 3 | 3 |
| J8_buy_sell_stock | 买卖股票最大利润 1→6 | 5 |
| J9_rotated_search | 旋转有序数组找 0 → 下标 4 | 4 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`Vec<(i64,i64)>` 按 start/end 冒泡；区间合并/并集长度/会议重叠计数；Kahn 拓扑：`indeg` 数组 + 邻接矩阵 `[[i64;6];6]` + `Vec` 队列；O(n²) Dijkstra：`999` INF 矩阵、`vis` 数组、松弛；距离和；贪心找零；活动选择（按 end 排序）；股票最大利润（minp/gain）；旋转数组二分（`a[lo] <= a[mid]` 分支）
- **注意**：图规模写死 5/6 节点；Dijkstra O(n²) 未用堆；J3 会议重叠含自身（0-30 覆盖 3 个 → 3）；贪心找零仅对 canonical 币值（25/10/5/1）；未测一般币值
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
