# B13-R16 探针（GAP-25/GL-11j 批 21）：`match` 表达式（值位置）4 O 级——String/调用实参/元组/结构体/fn 调用臂/嵌套 match

> B13（2026-12-27 起；新批 40 轮；B13-R16）；Man `lanc --check/--run`（B13-R15 构建，binary 未变）；**GAP-25/GL-11j 批 21（错编译检测体系化；match 表达式值位置 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。注：`if` 非表达式（E-PARSE-EXPR）；`match` 臂为块 `{ … }` 亦不支持表达式位置（E-PARSE-EXPR；记录，不作为缺口）。

## 允（4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| G3_match_expr_string | `let s: String = match n { 0 => string_from("aa"), _ => string_from("bbbb") }`；f(0)*10+f(1) | 24 |
| G7_match_expr_in_call_arg | `string_len(match n { 0 => string_from("aa"), _ => string_from("bbbb") })` | 2 |
| G8_match_expr_tuple | `let t: (i64,i64) = match n { 0 => (1,2), _ => (3,4) }`；t.0*10+t.1 | 34 |
| G9_match_expr_struct | `let s: S = match n { 0 => S(5,6), _ => S(7,8) }`；s.a*10+s.b | 56 |
| G10_match_expr_fn_call | `match n { 0 => mk(0), _ => mk(2) }`（臂为函数调用，返回 String） | 4 |
| G11_match_expr_nested | `match a { 0 => match b { 0 => "x", _ => "yy" }, _ => "zzz" }` | 2 |

## 说明
- 测试：新 `miscompile_probes::b13_r13_match_expr_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 36→**37/37**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
