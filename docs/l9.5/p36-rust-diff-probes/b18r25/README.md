# B18-R25 探针（GAP-25/GL-11j 批 152）：**动态规划（LCS/背包/编辑距离/LIS/找零/fib/Kadane/路径）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 152（错编译检测体系化；动态规划（LCS/背包/编辑距离/LIS/找零/fib/Kadane/路径）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Y1_lcs | LCS("abcde","ace") → 3 | 3 |
| Y2_lcs_same | LCS("abc","abc") → 3 | 3 |
| Y3_knapsack | 0/1 背包 w[2,3,4,5] v[3,4,5,6] cap5 → 7 | 7 |
| Y4_edit_distance | 编辑距离 kitten/sitting → 3 | 3 |
| Y5_lis | LIS([10,9,2,5,3,7,101,18]) → 4 | 4 |
| Y6_coin_change | 硬币 [1,2,5] 凑 11 最少 3 枚 | 3 |
| Y7_fib_dp | 自底向上 fib(10) → 55 | 55 |
| Y8_kadane | Kadane [-2,1,-3,4,-1,2,1,-5,4] → 6 | 6 |
| Y9_unique_paths | 3×3 唯一路径 → 6 | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：二维 `[[i64;N];M]` DP 表（LCS/编辑距离/唯一路径）；一维 `[i64;N]` DP（0/1 背包倒序、硬币找零、fib、LIS）；Kadane 最大子段和；字符串按 `&a[i..i+1usize]` 切片 `str_eq` 比较；`999i64` 哨兵初值；min/max 手写比较
- **注意**：DP 表尺寸写死（小规模）；未测大输入/内存；LCS/编辑距离用 `&str` 单字符切片（非 char_at）；金额/容量固定（11/5）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
