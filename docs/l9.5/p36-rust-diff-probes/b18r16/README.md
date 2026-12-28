# B18-R16 探针（GAP-25/GL-11j 批 143）：**多重循环/矩阵算法 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 143（错编译检测体系化；多重循环/矩阵算法 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Q1_matrix_mul2 | 2×2 矩阵乘（三层 while）→ c00+c11=19+50 | 69 |
| Q2_transpose | 2×3 转置 → t[2][1]*10+t[0][1]=6*10+4 | 64 |
| Q3_row_sums | 行和 6 与 15 → 6*10+15 | 75 |
| Q4_col_sums | 列和 c0=5、c2=9 → 5*10+9 | 59 |
| Q5_diag_sum | 3×3 对角和 1+5+9 | 15 |
| Q6_matrix_max | 3×3 最大值 | 9 |
| Q7_identity_mul | 3×3 单位阵乘 → c[1][2]=6 | 6 |
| Q8_nested_break | 嵌套 while 内层 break（每轮 2 次）→ 4*2 | 8 |
| Q9_2d_for_in | `for row in a { for x in row }` 求和 1..9 | 45 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：二维数组 `[[i64;2];2]` 等；可变写 `c[i as usize][j as usize] = s`；三层 `while` 矩阵乘；2×3→3×2 转置（不同形状二维数组）；行/列求和、对角和、矩阵最大值；`[[i64;3];3]` 单位阵乘；内层 `break`（只跳出内存循环）；外层计数正常；`for row in a { for x in row { ... } }` 两层 for-in 可用
- **注意**：数组长度编译期固定（2×2/3×3 等）；未测动态矩阵；越界下标 = trap（本批全部界内）；未测矩阵乘法溢出边界
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
