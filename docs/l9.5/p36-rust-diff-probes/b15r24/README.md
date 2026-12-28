# B15-R24 探针（GAP-25/GL-11j 批 70）：闭包返回复合类型 + `else if` 链 4 O 级——闭包捕获数组（10）/tuple 返回（56）/struct 返回（18）/捕获变量×2 闭包（31）/bool 返回（1）/两变量捕获（89）/捕获 Vec（7）/bool 参数闭包（30）/`else if` 语句链（34）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 70（错编译检测体系化；闭包复合类型 + else-if 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| G2_closure_array | 闭包捕获 `[1,2,3]` + i → 6+4 | 10 |
| G3_closure_tuple | 闭包返回 `(x, x+1)` → 5*10+6 | 56 |
| G4_closure_struct | 闭包返回 `P(6,12)` → 6+12 | 18 |
| G7_closure_capture_var | base=10：f(1)=11 + g(2)=20 | 31 |
| G8_closure_bool | `x > 5` 闭包 → true → 1 | 1 |
| G5b_elseif_stmt | grade(80)=3 → 34 | 34 |
| G9_closure_2capture | a=3,b=4：3*100+4*10+5 | 89 |
| G10_closure_vec | 捕获 Vec(len 2) + 5 | 7 |
| G11_closure_bool_param | `|b: bool| -> i64`：10+20 | 30 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **闭包必须显式写返回类型 + 块体**：`|x: i64| -> i64 { return … }`（省略 `-> T` 报 E-PARSE-TYPE「闭包必须写返回类型」）；`|| -> i64 { … }` 空参可用。
- **可用**：闭包捕获数组/Vec/两个标量变量；返回 tuple/struct/bool；bool 参数；`else if` 语句链（赋值 + 末尾 return）。
- **不支持/限制（记录；未入套件）**：`if/else if/else` 各分支 `return` 写法 → E-MISSING-RETURN（改为赋值 + 末尾 return 可用，G5b/G12）；match 的元组模式 `(1i64, 2i64) =>` / `(x, y) =>` → E-PARSE-TOKEN（match 模式不支持元组）；`match (a, b)` 元组 scrutinee 同样不支持。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
