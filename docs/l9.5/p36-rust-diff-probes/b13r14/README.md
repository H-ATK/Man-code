# B13-R18 探针（GAP-25/GL-11j 批 23）：`print` / `format` 插值 4 O 级——int/bool/&str 插值输出、format 结果 string_eq + len、负数/表达式、format len

> B13（2026-12-27 起；新批 40 轮；B13-R18）；Man `lanc --check/--run`（B13-R17 构建，binary 未变）；**GAP-25/GL-11j 批 23（错编译检测体系化；print/format 插值 4 O 级输出）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级；stderr 空）
| 用例 | 说明 | 结果 |
|---|---|---|
| I1_print_int_bool_str | `print("@{n} @{t} @{s}")`（n=42, t=true, s="hi"） | stdout `42 true hi`；exit 0 |
| I2_format_then_check | `format("@{n}/@{t}/@{s}")` == `"7/false/xy"`；返回 `string_len(f)` | exit **10** |
| I3_print_neg_and_expr | `a=0-5; b=2+3; print("@{a} @{b}")` | stdout `-5 5`；exit 0 |
| I4_format_len | `format("v=@{n}!")` == `"v=12345!"`；返回 len | exit **8** |

## 记录（非缺口）
- `@{...}` 仅支持 整数 / 浮点 / `str` / `&str` / `bool`；`@{String}` → E-FORMAT-TYPE（I5 探针；不归档）。
- 字符串字面量类型为 `&str`；`let s: str = "hi"` → E-TYPE-MISMATCH（用 `let s = "hi"`）。
- 测试：新 `miscompile_probes::b13_r15_print_format_interp_opt_levels`（stdout 断言 I1/I3；exit 值 I2=10/I4=8；4 形状×4 O 级）；`miscompile_probes` 38→**39/39**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
