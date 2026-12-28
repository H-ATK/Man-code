# B14-R2 探针（GAP-25/GL-11j 批 42）：HashMap 进阶 4 O 级——keys/values 求和、struct 持有 HashMap、返回/按值传参、200 键增长、try_reserve/reserve、循环内自动 Drop、负/大键

> B14（2026-12-28 起；新批 40 轮；连续制 D413）；Man `lanc --check/--run`（B13 终稿构建，binary 未变）；**GAP-25/GL-11j 批 42（错编译检测体系化；HashMap 进阶 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| K1_keys_values_sum | `for k in hashmap_keys(m)` 求和 6；`for v in hashmap_values(m)` 求和 60 | 66 |
| K2_struct_field_hashmap | `Holder(hashmap_new())`；`hashmap_insert(h.m,...)`；get(7)+get(1)=70+5 | 75 |
| K3_return_pass_hashmap | `fn make() HashMap<i64,i64>`；`fn take(m: HashMap<i64,i64>)`；take(make()) | 70 |
| K4_growth_200_keys | while i<200 insert(i, i*2)；len=200；get(100)=200 | 200 |
| K5_try_reserve_get | `hashmap_try_reserve(m,4)` 真；reserve(16)；insert 5/6；50+60 | 110 |
| K6_hashmap_loop_drop | while i<3 { let mut m=hashmap_new(); insert(i,i*10); acc+=get(m,i) }；自动 Drop | 30 |
| K7_negative_large_keys | insert(-5,55)、insert(1000000000,7)；get 两者返回 55+7 | 62 |

## 记录（v1 边界/语法）
- **结构体命名域字面量 `Holder { m: ... }` 表达式位 → E-PARSE-EXPR「需要表达式却看到 `{`」**；**位置式 `Holder(hashmap_new())` 可**（K2）。
- `hashmap_keys`/`hashmap_values` 快照 for 可；HashMap 返回值/按值传参可；循环内 HashMap 自动 Drop 可；负键与大键可；`hashmap_try_reserve`/`hashmap_reserve` 可。
- 测试：新 `miscompile_probes::b14_r2_hashmap_advanced_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 57→**58**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
