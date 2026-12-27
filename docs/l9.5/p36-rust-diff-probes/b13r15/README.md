# B13-R19 探针（GAP-25/GL-11j 批 24）：`for` 迭代 / 数组 / 闭包捕获 / 嵌套循环 break-continue / 元组-结构体下标 4 O 级运行值

> B13（2026-12-27 起；新批 40 轮；B13-R19）；Man `lanc --check/--run`（B13-R18 构建，binary 未变）；**GAP-25/GL-11j 批 24（错编译检测体系化；for/数组/闭包/嵌套循环 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code = 返回值低 8 位——测试值均 <256）
| 用例 | 说明 | run |
|---|---|---|
| J1_for_range_sum | `for i in 0..5 { acc = acc + i as i64 }` | 10 |
| J2_for_vec_sum | `for x in v { acc = acc + x }`（Vec<i64> 按值迭代） | 12 |
| J3_array_ops | `let mut a: [i64;3] = [1,2,3]; a[1]=20`；`a[0]+a[1]*10+a[2]` | 204 |
| J4_closure_capture_i64 | `let f = |x: i64| -> i64 { return x + k }`（k=10）；f(3)+f(7) | 30 |
| J5_nested_loop_break_continue | 外层 `while` + `continue`，内层 `while` + `break`；计数 | 3 |
| J6_tuple_struct_index | `struct T { a: i64, b: (i64, i64) }`；s.b.0+s.b.1*10+s.a*100 | 254 |

## 记录（非缺口；探针观察）
- `for i in 0..5` 的循环变量为 **i32**（`acc + i` → E-TYPE-MISMATCH「算术运算两侧需要 i32，却得到 i64」）；需 `i as i64`。
- `--run` 的 exit code 为返回值低 8 位（501 → 245）；探针值保持在 <256。
- 测试：新 `miscompile_probes::b13_r16_for_array_closure_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 39→**40/40**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
