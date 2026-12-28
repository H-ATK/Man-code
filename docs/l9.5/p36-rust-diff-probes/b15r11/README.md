# B15-R11 探针（GAP-25/GL-11j 批 58）：闭包进阶 4 O 级——两捕获、两参数、闭包调用闭包、`&mut` 式可变捕获（`let mut inc = || -> i64 { n = n + 1; return n }`）、无参闭包、条件闭包、String 捕获、struct 捕获、循环中调用闭包

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 58（错编译检测体系化；闭包进阶 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| C1_two_captures | a=3,b=4: f(5)=5+3+4 | 12 |
| C2_two_params | a=3: f(2,3)=2*3+3 | 9 |
| C3_closure_calls_closure | g(x)=x+1; f(x)=g(x)*2 → f(3)=8 | 8 |
| C4_mut_capture | n 可变捕获：inc()=1、inc()=2 → 1+2 | 3 |
| C5_no_params | `|| -> i64 { 7 }` 两次 → 14 | 14 |
| C6_cond_closure | f(-3) → 3（abs） | 3 |
| C7_string_capture | s="abc" 捕获（string_len=3）+2 | 5 |
| C8_struct_capture | p=P(10) → p.x+5 | 15 |
| C10_closure_in_loop | k=2 闭包循环 i=0..3 求和 → 0+2+4+6 | 12 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **不支持（记录）**：`move |x: i64| -> i64 { … }` → E-PARSE-EXPR（move 闭包语法不支持）；闭包作为参数/结构体字段类型未测（无闭包类型名）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
