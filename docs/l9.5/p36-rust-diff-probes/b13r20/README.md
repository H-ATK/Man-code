# B13-R25 探针（GAP-25/GL-11j 批 29）：函数/递归 4 O 级——递归 fact/fib、互递归、早返回 clamp、元组返回、结构体返回

> B13（2026-12-27 起；新批 40 轮；B13-R25）；Man `lanc --check/--run`（B13-R24 构建，binary 未变）；**GAP-25/GL-11j 批 29（错编译检测体系化；函数/递归 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| S1_recursion_fact | `fact(5)`（`n* fact(n-1)`） | 120 |
| S2_recursion_fib | `fib(10)`（双递归 `fib(n-1)+fib(n-2)`） | 55 |
| S3_mutual_recursion | `is_even`/`is_odd` 互递归；is_even(10) 真 | 1 |
| S4_early_return_clamp | clamp(-3)=0、clamp(5)=5、clamp(20)=10；`0+5*2+10` | 20 |
| S5_tuple_return_divmod | `divmod(23,5)` 返回 `(4,3)`；`t.0+t.1*10` | 34 |
| S6_struct_return_helper | `make(3)` → `S(3,6)`；`s.a+s.b*10` | 63 |

## 说明
- 测试：新 `miscompile_probes::b13_r21_recursion_functions_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 44→**45/45**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
