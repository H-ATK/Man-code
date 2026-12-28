# B15-R27 探针（GAP-25/GL-11j 批 73）：`&mut self` 方法 4 O 级——Counter inc×2（2）、add（22）、reset 后 add（3）、循环内 add（10）、`&mut self` push Vec（31）、数组元素 `&mut self`（25）、`&mut Counter` 参数内调方法（3）、`inc_and_get` 返回（56）、String 字段 `&mut self` push（5）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 73（错编译检测体系化；`&mut self` 方法 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_inc_twice | Counter(0).inc ×2 | 2 |
| M2_add | Counter(10).add(5).add(7) | 22 |
| M3_reset | inc→reset→add(3) | 3 |
| M4_loop_mut | 循环 add(0..4) 和 | 10 |
| M5_bag_put | `&mut self` 内 vec_push ×3 → 3*10+1 | 31 |
| M6_array_counters | `[Counter;2]` 元素 `&mut self` → 2*10+5 | 25 |
| M7_param_mut | `bump(&mut c)`: inc+add(2) | 3 |
| M8_mutself_return | inc_and_get 两次：5*10+6 | 56 |
| M10_buf_mutself | `Buf{s:String}` `&mut self` push "cd","e" → 5 | 5 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **`&mut self` 方法可用**：字段赋值、带参、`&self` 读取、`reset`、`&mut self` 返回 i64、Vec 字段 `vec_push`、数组元素调用、`&mut Counter` 参数内调方法、String 字段 `string_push_str`。嵌套 struct `&mut self`（Outer→inner.inc）额外验证（M11=35，未入 9 形）。
- **不支持/限制（记录；未入套件）**：**match 分支体不能是块 `{ ... }`**（`0i64 => { ... }` → E-PARSE-EXPR）；**arm 不能是 `return`**（`=> return 10i64` → E-PARSE-EXPR）；match arm 须为**单表达式**；`s = match n { ... }` 可用（M15=20）；因此 enum `&mut self` 状态改写（需块 arm）未测通（M9）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
