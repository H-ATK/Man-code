# B13-R23 探针（GAP-25/GL-11j 批 27）：Vec 算法 4 O 级——vec_sort、vec_contains、vec_reverse、vec_position、vec_binary_search

> B13（2026-12-27 起；新批 40 轮；B13-R23）；Man `lanc --check/--run`（B13-R22 构建，binary 未变）；**GAP-25/GL-11j 批 27（错编译检测体系化；Vec 算法 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | 结果 |
|---|---|---|
| Q1_vec_sort | [3,1,2] → `vec_sort(v)` → 升序 [1,2,3]；`v0+v1*2+v2*3` | exit **14** |
| Q2_vec_contains | contains(3) 真 → return 1；contains(9) 假 | exit **1** |
| Q3_vec_reverse | [1,2,3] → `vec_reverse` → [3,2,1]；`v0+v1*10+v2*100` | exit **123** |
| Q4_vec_position | `vec_position(v,1)` → 1；print | stdout `1`；exit 0 |
| Q5_vec_binary_search | 升序 [1,3,5] 中 `vec_binary_search(v,5)` → 2；print | stdout `2`；exit 0 |
| Q6_vec_contains_branches | contains(9) 假、contains(7) 真 → return 5 | exit **5** |

## 记录（非缺口）
- `vec_extend` 源参数需 `&[i64]` 切片（`Vec<i64>` 实参 → E-TYPE-MISMATCH）；`vec_position`/`vec_binary_search` 返回可 `@{i}` 打印（索引值）。
- 测试：新 `miscompile_probes::b13_r19_vec_algorithms_opt_levels`（Q4/Q5 stdout 断言；其余 exit 值；6 形状×4 O 级）；`miscompile_probes` 42→**43/43**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
