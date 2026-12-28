# B15-R30 探针（GAP-25/GL-11j 批 76）：match 进阶 4 O 级——负整数字面量（21）、返回 tuple（34）、arm 调用函数（12）、嵌套 match（44）、enum 无 `_` 穷尽（21）、负值匹配（7）、bool 需 `_`（10）、char 字面量（11）、返回 struct（12）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 76（错编译检测体系化；match 进阶 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Q1_match_neg | f(0)=22；-1→11；_→33；22-1 | 21 |
| Q3_match_tuple_ret | match 返回 (3,4) → 3*10+4 | 34 |
| Q4_match_arm_call | arm 调 `twice(x)`=12 | 12 |
| Q5_match_nested | 嵌套 match：a=1,b=0 → 300+… 低 8 位 44 | 44 |
| Q6_match_enum_arm_expr | enum match Green→2 → 2*10+1 | 21 |
| Q7_match_neg_val | x=-5 → -5 字面量 → 7 | 7 |
| Q2b_match_bool | bool match `true => 10, _ => 20` | 10 |
| Q9_match_char | char `'a'` → 1 → 1*10+1 | 11 |
| Q11_match_struct_ret | match 返回 `P(1,2)` → 1*10+2 | 12 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：负整数字面量模式；match 返回 tuple/struct；arm 调用函数；嵌套 match 表达式；enum 穷尽/带 `_`；char 字面量模式；bool 带 `_`；`match` 作赋值 RHS（M15=20 另验）；enum 带 `_` 通配（Q10=19 另验）。
- **不支持/限制（记录；未入套件）**：**bool match 不写 `_` → E-MATCH-NON-EXHAUSTIVE**（「字面量模式必须带 `_ => ...` 兜底（整数/char 无法静态穷尽；bool 也先要求 `_`）」——即 `match b { true => 10, false => 20 }` 报错，需 `_`）；**String 不能作 match 对象** → E-TYPE-MISMATCH（「match 的对象必须是枚举，或整数/bool/char（字面量模式）」）；match 分支体不能是块/return（R27）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
