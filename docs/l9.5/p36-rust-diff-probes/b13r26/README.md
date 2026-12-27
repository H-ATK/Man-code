# B13-R31 探针（GAP-25/GL-11j 批 35）：while+match enum、嵌套 match、字面量 match、str 条件链、format 浮点/bool/int、match on str== 4 O 级

> B13（2026-12-27 起；新批 40 轮；B13-R31）；Man `lanc --check/--run`（B13-R30 构建，binary 未变）；**GAP-25/GL-11j 批 35（错编译检测体系化；match/enum/format 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Z1_while_match_enum | `while i<4 { let e: E = match i%2 { 0 => E::A(i), _ => E::B(i) }; acc += match e { E::A(x)=>x*2, E::B(x)=>x+10 }; i+=1 }` | 28 |
| Z2_nested_match | 外层 `match E::A(1)`，arm 内嵌 `match x==1 { true=>10, _=>20 }` | 10 |
| Z3_literal_match | `match n { 1=>11, 2=>22, 3=>33, _=>99 }`；f(1)+f(2)+f(3)+f(7) | 165 |
| Z4_str_cond_chain | `if a=="x" && b=="y"` 真；`||` 分支 | 1 |
| Z5_format_float_bool | `format("@{x} @{b} @{n}")`（x=1.5,b=true,n=7）=="1.5 true 7"；len | 10 |
| Z6_match_on_string_eq | `match s == "yes" { true=>1, _=>2 }` | 1 |

## 记录（非缺口；v1 边界）
- `print` 参数必须是带 `@` 的格式字面量（`print("MISMATCH")` → E-FORMAT-MISUSE）；`@{String}` → E-FORMAT-TYPE（B13-R18 已记）；`@{1.5}` 字面量浮点 → E-FORMAT-TYPE，**浮点/bool/int 变量**可（`format("@{x} @{b} @{n}")` → "1.5 true 7"）。
- 测试：新 `miscompile_probes::b13_r27_match_enum_format_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 50→**51/51**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
