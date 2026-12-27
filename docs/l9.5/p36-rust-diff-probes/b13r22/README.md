# B13-R27 探针（GAP-25/GL-11j 批 31）：闭包捕获/参数/循环调用 + for 遍历 Vec<struct> 4 O 级

> B13（2026-12-27 起；新批 40 轮；B13-R27）；Man `lanc --check/--run`（B13-R26 构建，binary 未变）；**GAP-25/GL-11j 批 31（错编译检测体系化；闭包/for-struct 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| U1_closure_capture_string | 闭包捕获 `String s="hello"`；`string_len(s)` | 5 |
| U2_closure_string_param | 闭包参数 `x: String`；`string_len(x)` | 4 |
| U3_closure_called_in_loop | `while i<3 { acc += f(i) }`（`f(x)=x*2`） | 6 |
| U4_closure_capture_struct_field | 闭包捕获 `P(3,4)`；`p.a + p.b*10` | 43 |
| U5_for_vec_struct_fields | `for p in v`（`Vec<P>` 两元素）；`acc += p.a + p.b` | 10 |
| U6_closure_two_args | 闭包两参数 `a,b`；`a*10+b` | 25 |

## 说明
- 测试：新 `miscompile_probes::b13_r23_closures_for_struct_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 46→**47/47**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
