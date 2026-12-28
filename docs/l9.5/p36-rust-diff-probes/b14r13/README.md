# B14-R13 探针（GAP-25/GL-11j 批 47）：`Box<T>` 4 O 级——box_new/box_take i64、u64、struct、嵌套 Box<Box<i64>>、struct 字段 Box、Box<Vec<i64>>、循环内 Box 自动 drop

> B14（2026-12-28 起；新批 40 轮；连续制 D413）；Man `lanc --check/--run`（B13 终稿构建，binary 未变）；**GAP-25/GL-11j 批 47（错编译检测体系化；Box<T> 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| B1_box_take_i64 | box_new(7i64) → box_take | 7 |
| B2_box_u64 | box_new(10u64) → take → +2 | 12 |
| B3_box_struct | box_new(Pt(3,4)) → take → p.x+p.y | 7 |
| B4_nested_box | box_new(box_new(9i64)) → 两层 box_take | 9 |
| B5_struct_box_field | `Hold { b: Box<i64> }`；Hold(box_new(5))；box_take(h.b) | 5 |
| B6_box_vec | Box<Vec<i64>>：v=[4,6] → box_new → take → len*10+get(1) | 26 |
| B7_box_auto_drop | while i<3 { box_new(i); take; acc+= } | 3 |

## 说明
- 记录：Box<T> 支持标量/结构体/嵌套 Box/Vec；`Hold(box_new(5i64))` 位置式构造；`box_take(h.b)` 取字段；循环内 box 自动 drop 正常。
- 测试：新 `miscompile_probes::b14_r13_box_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 62→**63**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
