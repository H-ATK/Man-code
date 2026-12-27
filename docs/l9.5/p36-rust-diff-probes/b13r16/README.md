# B13-R21 探针（GAP-25/GL-11j 批 25）：数值运算 4 O 级——算术优先级、div/mod、位运算/移位、casts（i32/u32→i64）、f64 算术、bool 逻辑

> B13（2026-12-27 起；新批 40 轮；B13-R21）；Man `lanc --check/--run`（B13-R20 构建，binary 未变）；**GAP-25/GL-11j 批 25（错编译检测体系化；数值运算 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位；值均 <256）
| 用例 | 说明 | run |
|---|---|---|
| N1_arith_precedence | `7*6 + 100 - 2` | 140 |
| N2_div_mod | `100/7`=14、`100%7`=2；q+r*10 | 34 |
| N3_bit_ops | `(1<<4)|3`=19；`(x&15)^2`=1；x+y*10 | 29 |
| N4_casts | `30i32 as i64` + `40u32 as i64` | 70 |
| N5_f64_arith | `1.5*2.0 + 0.25`=3.25；`as i64` | 3 |
| N6_bool_logic | `(5<7)&&(7!=0)` 真；`(5>7)||(5==0)` 假 | 1 |

## 说明
- 测试：新 `miscompile_probes::b13_r17_numeric_ops_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 40→**41/41**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
