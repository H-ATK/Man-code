# B13-R36 探针（GAP-25/GL-11j 批 40）：综合程序 4 O 级——排序+二分+求和、Vec<struct> 乘积和、String replace+reverse、enum+match 循环、闭包平方 for、Box 结构体循环

> B13（2026-12-27 起；新批 40 轮；B13-R36）；Man `lanc --check/--run`（B13-R35 构建，binary 未变）；**GAP-25/GL-11j 批 40（错编译检测体系化；综合程序 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Z1_sort_search_sum | [5,3,1,4,2] sort；bs(4)=3；索引循环求和 15；3*10+15 | 45 |
| Z2_vec_struct_product_sum | `Vec<P>` (1,2),(3,4),(5,6)；`for p in v`；∑p.a*p.b=2+12+30 | 44 |
| Z3_string_pipeline | replace("-","+") → "a+b+c"；reverse → "c+b+a"；len | 5 |
| Z4_enum_loop_pipeline | while i<4：match i%2 造 E；match E 累加：0+11+4+13 | 28 |
| Z5_closure_squares_for | 闭包 f(x)=x*x；for i in 0..4；0+1+4+9 | 14 |
| Z6_box_struct_loop | `Box<P>` 循环改 a+=1,b+=2；累加 a*10+b：24+36+48 | 108 |

## 说明
- 测试：新 `miscompile_probes::b13_r32_integrated_programs_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 55→**56/56**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
