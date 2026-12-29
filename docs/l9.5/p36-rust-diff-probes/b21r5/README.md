# B21-R5 探针（GAP-25/GL-11j 批 249）：**LRU 缓存模拟 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 249（错编译检测体系化；LRU 缓存模拟 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_basic_evict | 容量 2：put(1,10)、put(2,20)、get(1)→10、put(3,30) 淘汰 2、get(2)→−1、get(3)→30 → 命中 2、缺失 1、淘汰 1 → 211 | 211 |
| T2_update_existing | 更新已有键不新增：put(1,10)、put(2,20)、put(1,11)、get(1)→11、get(2)→20 → 命中 2、和 31 → (31*10+2)%256=56 | 56 |
| T3_lru_order | LRU 顺序：cap 3，put 1/2/3、get(1) 后 put(4) 淘汰 2；get(3)→3、get(4)→4 → 命中 3、缺失 1、淘汰 1 → 311%256=55 | 55 |
| T4_hit_rate_stats | 命中/缺失统计：cap 2，get(1)、get(2) 命中；get(3) 缺失后 put(3) 淘汰 1；get(1) 缺失 → 命中 2、缺失 2 → 22 | 22 |
| T5_capacity_one | 容量 1：put(1,5)、get(1)→5、put(2,6) 淘汰 1、get(1)→−1、get(2)→6 → 和 10、淘汰 1 → 10*10+1=101 | 101 |
| T6_leetcode_example | LeetCode 146 示例：cap 2，get 序列 [1,−1,−1,3,4] → 命中 3、缺失 2 → 3*10+2=32 | 32 |
| T7_fill_evictions | 连续填满淘汰：cap 2 连续 put 5 个不同键 → 淘汰 3；get(5) 命中、get(1) 缺失 → 淘汰 3、命中 1 → 3*10+1=31 | 31 |
| T8_eviction_and_hits | cap 3 混合：命中 3、缺失 2、淘汰 2 → 3*100+2*10+2=322 → 322%256=66 | 66 |
| T9_repeated_get_recency | 重复 get 刷新近期度：cap 2，get(1)、get(1)、get(2) 后 put(3) 淘汰 1；get(1)→−1、get(2)→2 → 命中 4、缺失 1 → 4*10+1=41 | 41 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：固定容量数组缓存（keys/vals/used/stamp）；get 命中更新 stamp、缺失计 −1；put 已有键更新值+stamp；未满找空槽；满则扫最小 stamp 淘汰；命中/缺失/命中值和/淘汰数统计；容量 1 边界；LeetCode 146 访问序列
- **注意**：容量 ≤3、操作 ≤10、键为小整数；未测 HashMap+双向链表 O(1) 实现、未测并发、未测大容量/长序列、未测随机访问、未测 TTL；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
