# B18-R21 探针（GAP-25/GL-11j 批 148）：**搜索/二分算法手写 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 148（错编译检测体系化；搜索/二分算法手写 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_bsearch_found | 手写二分查 8 → 下标 3 | 3 |
| T2_bsearch_missing | 查 7 未命中（ans=-1）→ 11 | 11 |
| T3_lower_bound | lower_bound(3) → ans*10+v[ans]=1*10+3 | 13 |
| T4_linear_search | 线性查 9 → i*10+v[i]=2*10+9 | 29 |
| T5_count_occurrences | 2 出现 3 次、首现 1 → 3*10+1 | 31 |
| T6_two_sum | 两指针 target=9 → i*10+j=1*10+3 | 13 |
| T7_window_max | 滑窗 k=3 最大和 9+3+5 | 17 |
| T8_peak_find | 二分找峰 → lo*10+v[lo]=3*10+12 | 42 |
| T9_missing_number | 1..5 缺 3：n(n+1)/2 - sum | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`[i64; N]` 数组 + 手写 lo/hi 二分（`while lo <= hi`/`lo < hi`、`break`）；`(lo + hi) / 2i64` 中点；lower_bound（`v[mid] >= x` 右移 hi）；线性搜索 + `return` 提前返回；出现次数 + 首现；有序两指针 two-sum；滑窗 max；二分找峰；`n*(n+1i64)/2i64` 求和公式
- **注意**：二分要求数组有序；边界 lo<=hi 与 lo<hi 两种写法；滑窗/两指针均界内；越界下标=trap（未触发）；数组长度写死（`[i64; 6]` 等）；未测空数组
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
