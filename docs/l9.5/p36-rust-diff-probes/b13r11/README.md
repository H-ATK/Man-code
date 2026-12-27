# B13-R15 探针（GAP-25/GL-11j 批 20）：owned enum 的 match 绑定/`_`/Num 变体/结构体字段/Vec/Box/显式 drop/嵌套 enum 4 O 级运行值

> B13（2026-12-27 起；新批 40 轮；B13-R15）；Man `lanc --run`（B13-R14 构建，binary 未变）；对照 `enum_drop.rs` owned_enum_payloads_are_dropped_and_moved（此前仅默认 `--run`）。**GAP-25/GL-11j 批 20（错编译检测体系化；owned enum 析构/match 绑定 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| E1_owned_enum_full_positive | 12 项正向：match 绑定移出 result / `_`（scrutinee 照常 drop）/ Num 变体 / 结构体字段 h.m / Vec<Msg> 逐元素析构 / Box<Msg> / 显式 drop(m7) / 嵌套 Outer::Inner(Msg) / 绑定后 string_len / take(m10) 移动 / 字段拆分+借用 | 0 |
| E2_owned_enum_match_len | `match Msg::Text("xy") { Text(x)=>string_len(x), Num(_)=>0 }` | 2 |
| E3_owned_enum_num_variant | `match Msg::Num(5) { Text(_)=>0, Num(k)=>k }` | 5 |
| E4_owned_enum_struct_field | `match h.m { Text(x)=>x, .. }` → len + h.k − 7 | 1 |

## 说明
- E1 为 `enum_drop.rs` 正向源的精简版（去掉未用参数 x 的 no_alloc_flag，避免 W-UNUSED-VARIABLE）；4 O 级 exit 0、stderr 空。
- 测试：新 `miscompile_probes::b13_r12_owned_enum_match_opt_levels`（4 形状×4 O 级）；`miscompile_probes` 35→**36/36**。
- 不写成已验证/通用安全（exit code 无法观察内存泄漏；仅覆盖不崩/值正确/无警告）；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
