# B18-R33 探针（GAP-25/GL-11j 批 160）：**tuple 容器 `Vec<(i64,i64)>`/数组/按和排序/映射/过滤 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 160（错编译检测体系化；tuple 容器 `Vec<(i64,i64)>`/数组/按和排序/映射/过滤 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| I1_tuple_vec_sum | `Vec<(i64,i64)>` for-in 求和 1+2+3+4+5+6 | 21 |
| I2_tuple_access | `p.0*10+p.1` → 79 | 79 |
| I3_tuple_swap | `fn swap(p:(i64,i64)) (i64,i64)`→(8,3)→83 | 83 |
| I4_tuple_array | `[(i64,i64);3]` for-in `t.0*t.1` 求和 2+12+30 | 44 |
| I5_pairs_count | 数 `p.0<p.1`（3 对） | 3 |
| I6_pair_sort_by_sum | 按和冒泡排序 pairs → f.0*10+l.1=1*10+5 | 15 |
| I7_pair_map | `map_pair((3,4))`→(6,5)→65 | 65 |
| I8_pair_filter_sum | filter `p.1>3` 求 p.0 和 3+5 | 8 |
| I9_pair_abs_diff | 对差绝对值 3+0+4 | 7 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`(i64,i64)` 作 `Vec` 元素、`[(i64,i64);3]` 数组元素、函数参数/返回值；`p.0`/`p.1` 访问；`vec_push(v, (x,y))`；`for p in v` 解构访问；tuple 整体赋值 `v[j]=b`（值语义）；tuple 不能直接 `<` 比较：按自定义键 `a.0+a.1` 冒泡排序；元组映射 `fn map_pair(p:(i64,i64)) (i64,i64)`；过滤求和；绝对值
- **注意**：tuple 无内建 Ord/比较（排序用自定义键 O(n²) 冒泡）；`Vec<(i64,i64)>` 长度 5 左右；未测 tuple 嵌套；未测 tuple 作 HashMap 键（HashMap 仅 i64,i64）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
