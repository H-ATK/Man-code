# B18-R1 探针（GAP-25/GL-11j 批 128）：**Vec 排序 + 二分查找 + 查找/位置 + 排序后去重 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 128（错编译检测体系化；Vec 排序/二分查找 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| V1_sort_basic | `[5,1,4,2,3]` 原地 `vec_sort` → v[0]*10+v[4] | 15 |
| V2_sort_duplicates | `[3,1,2,3,1,2]` 排序保留重复 → v[0]+v[2]+v[4] | 6 |
| V3_binary_search_found | `[2,4,6,8,10]`：`vec_binary_search(v,8)*10+bs(v,2)` | 30 |
| V4_binary_search_missing | 未命中返回 **-1**：`(bs(v,7)+2)*10+(bs(v,11)+2)` | 11 |
| V5_contains_position | `vec_position` 首匹配 1；未命中 -1；`vec_contains` 30 真/31 假 | 111 |
| V6_sort_then_bsearch | 乱序 `[9,3,7,1,5]` 排序后二分：bs(7)*10+bs(1) | 30 |
| V7_negative_sort | `[3,-1,2,-5,0]` 排序：(-5+6)*100+(0+1)*10+(3+2) | 115 |
| V8_dedup_sorted | 排序后相邻去重（while+usize 下标）→ len*10+末元素 | 33 |
| V9_sort_reverse_roundtrip | sort→reverse→sort 后 bs(4)*10+position(5) | 34 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`vec_sort(v)`（i64 升序原地）；`vec_binary_search(v, x)` → 下标或 **-1**；`vec_position(v, x)` → 首个匹配下标或 -1；`vec_contains(v, x)` → bool；`vec_reverse(v)`；`usize` 循环变量与 `vec_len(v)` 比较、`v[i]` 下标。
- **注意**：`vec_binary_search` 要求升序（先 `vec_sort`）；`vec_position` 是线性首匹配（未排序也可用）；负数排序正确。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
