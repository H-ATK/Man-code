# B13-R32 探针（GAP-25/GL-11j 批 36）：`let` 元组解构 4 O 级——直接解构、函数返回元组、嵌套解构、if 分支赋元组、通配解构、while 内解构

> B13（2026-12-27 起；新批 40 轮；B13-R32）；Man `lanc --check/--run`（B13-R31 构建，binary 未变）；**GAP-25/GL-11j 批 36（错编译检测体系化；`let` 元组解构 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| D1_let_tuple_destructure | `let (x, y): (i64,i64) = (5,6)`；x*10+y | 56 |
| D2_tuple_destructure_from_fn | `fn pair() (i64,i64)`；`let (a,b) = pair()`；a*10+b | 34 |
| D3_nested_tuple_destructure | `let ((a,b),c) = ((1,2),3)`；a*100+b*10+c | 123 |
| D4_if_assign_tuple | `if c { t=(1,2) } else { t=(3,4) }`；解构 t；x*10+y | 12 |
| D5_tuple_destructure_wildcard | `let (a, _) = (7,8)`；return a | 7 |
| D6_while_tuple_destructure | `while i<2 { let (a,b)=(i,i+1); acc += a*10+b; i+=1 }` | 13 |

## 记录（v1 语法边界；E-PARSE-*；不写成已支持）
- **match 不支持元组/结构体模式**：`match t { (a,b) => ... }` → E-PARSE-TOKEN「需要模式，却看到 `(`」；`P { a, b } =>` → E-PARSE-TOKEN「需要 `=>` 却看到 `{`」；嵌套 `((a,b),c)` 同。
- **match 块 arm 语句位** `match n { 1 => { acc = acc + 1 }, _ => {...} }` → E-PARSE-EXPR「需要表达式却看到 `{`」。
- **结构体解构 let** `let P { a, b } = p` → E-PARSE-EXPR；**match 字符串字面量模式** `match s { "aa" => ..., _ => ... }` → E-PARSE-TOKEN。
- 另：`let (a,b) = vec_get(v,1)`（Vec<(i64,i64)>）可（BB10 探针，34，未归档）。
- 测试：新 `miscompile_probes::b13_r28_tuple_destructure_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 51→**52/52**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
