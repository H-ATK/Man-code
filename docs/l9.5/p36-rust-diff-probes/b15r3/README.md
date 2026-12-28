# B15-R3 探针（GAP-25/GL-11j 批 54）：`Result` 路径与嵌套组合 4 O 级——`Result::Ok`/`Err` match、函数返回 `Result` 的成功/错误路径、`Option<Result<…>>`、`Result<Option<…>, …>`、`Result<Result<…>, …>`、结构体字段 `Result`、match 后链式计算

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 54（错编译检测体系化；Result 路径 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| R1_ok | `Result::Ok(3)` → Ok(v) → v | 3 |
| R2_err | `Result::Err(9)` → Err(e) → e | 9 |
| R3_fn_ok | `f(4)` → Ok(5) → 5 | 5 |
| R4_fn_err | `f(-1)` → Err(100) → 100 | 100 |
| R5_option_result | `Option<Result<i64,i64>>` Some(Ok(7)) → 嵌套 match | 7 |
| R6_result_option | `Result<Option<i64>, i64>` Ok(Some(6)) → 嵌套 match | 6 |
| R7_result_result | `Result<Result<i64,i64>, i64>` Ok(Err(8)) → 嵌套 match | 8 |
| R8_result_struct | `R(Result::Ok(5))` → match h.r | 5 |
| R9_chain | `f(2)`→Ok(3) → *2 → 6 | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **嵌套泛型需内层类型注解**：`Option<Result<i64,i64>>` 内 `Result::Ok(7)`、`Result<Option<i64>,i64>` 内 `Option::Some(6)`、`Result<Result<i64,i64>,i64>` 内 `Result::Err(8)` 直接写会 E-INFER-AMBIGUOUS「无法推断 … 的实例：需要类型上下文」；先 `let inner: … = …` 再传入即可（同批 52 嵌套 Option 记录）。
- 未测：`Result<String,i64>`/owned 载荷、`?` 传播（语言无）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
