# B13-R26 探针（GAP-25/GL-11j 批 30）：结构体/字段变更 4 O 级——嵌套结构体字段赋值、&mut 参数写字段、Vec<struct> 取字段、数组结构体字段赋值、Box 字段写、三元组读取

> B13（2026-12-27 起；新批 40 轮；B13-R26）；Man `lanc --check/--run`（B13-R25 构建，binary 未变）；**GAP-25/GL-11j 批 30（错编译检测体系化；结构体/字段变更 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_nested_struct_field_assign | `p.a=4; p.inner.x=5; p.inner.y=6`；`a + x*10 + y` | 60 |
| T2_mut_ref_param_write | `setp(&mut p)` 内 `p.a=9`；`p.a + p.inner.x` | 11 |
| T3_vec_struct_field | `Vec<P>` 两元素；`vec_get(v,1)` 的 a/x/y → `4+5*10+6` | 60 |
| T4_array_struct_mut | `[In;2]`；`a[1].x=9`；`a[0].x + a[1].x*10 + a[1].y` | 95 |
| T5_box_struct_field_write | `Box<In>`；`b.x=7`；`b.x + b.y*10` | 27 |
| T6_tuple_field_read | `(1,2,3)`；`t.0 + t.1*10 + t.2*100`（321→低 8 位） | 65 |

## 说明
- 测试：新 `miscompile_probes::b13_r22_struct_field_mutation_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 45→**46/46**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
