# B14-R21 探针（GAP-25/GL-11j 批 48）：数组 `[T; N]` 4 O 级——字面量/索引、下标赋值、while 循环求和（usize 下标）、嵌套数组 `[[i64;2];2]`、结构体数组、`[7i64; 4]` 重复、for 循环 + `i as usize` 下标求和

> B14（2026-12-28 起；新批 40 轮；连续制 D413）；Man `lanc --check/--run`（B13 终稿构建，binary 未变）；**GAP-25/GL-11j 批 48（错编译检测体系化；数组 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| A1_array_literal_index | `[3,4,5]` → a[0]+a[1]+a[2] | 12 |
| A2_array_assign | `[1,2,3]`；a[1]=9 → a[1]+a[2] | 12 |
| A3_array_loop | `[1,2,3,4]`；while i<4 usize 下标求和 | 10 |
| A4_array_nested | `[[1,2],[3,4]]` → m[0][1]+m[1][0] | 5 |
| A5_array_of_structs | `[Pt(1,2),Pt(3,4)]` → ps[0].x+ps[1].y | 5 |
| A6_array_repeat | `[7i64; 4]` → a[0]+a[3] | 14 |
| A7_array_sum_via_for | `[10,20,30]`；for i in 0..3：a[i as usize] 求和 | 60 |

## 说明
- 记录：数组字面量/重复 `[v; N]`/下标读/下标赋值/嵌套数组/结构体数组/`usize` 下标（while 循环 i:usize、for 的 i64 用 `i as usize`）均正确；4 O 级一致。
- 测试：新 `miscompile_probes::b14_r21_array_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 63→**64**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
