# B18-R38 探针（GAP-25/GL-11j 批 165）：**错误处理组合（`?` 链/Err 提前返回/循环内 `?`/嵌套 Result/Option/Err 载荷/fallback）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 165（错编译检测体系化；错误处理组合（`?` 链/Err 提前返回/循环内 `?`/嵌套 Result/Option/Err 载荷/fallback）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| O1_question_chain | `?` 两步链 step1→step2→*2（x=3）→24 | 24 |
| O2_question_err | `?` 遇 Err(7) 提前返回；Ok 路径 6 → 7*10+6 | 76 |
| O3_option_halve | half 链 20→10→5；5→None→9 → 5*10+9 | 59 |
| O4_nested_result | `Result<Result<i64,i64>,i64>` 三层 match：5+2+3 | 10 |
| O5_result_option | `Result<Option<i64>,i64>`：5+7+2 | 14 |
| O6_question_in_loop | 循环内 `?`：-3→Err(3)；全正→6 → 3*10+6 | 36 |
| O7_result_is_ok | is_ok(match) 谓词：Ok 真/Err 假 → 7 | 7 |
| O8_result_err_values | Err 载荷：-5→5；20→120；3→6 → 131 | 131 |
| O9_mixed_fallback | `?` 链 + match fallback（34 + 101）→ 135 | 135 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`?` 两步链/遇 Err 提前返回/循环内 `?`（`let v = check(x)?`）；`Result<Result<i64,i64>,i64>` 嵌套（逐层 match 解包）；`Result<Option<i64>,i64>` 嵌套（Result→Option 两层 match）；Err 带载荷（`Result::Err(0 - x)` / `100 + x`）；match fallback（`Err(e) => e + 100`）；`is_ok` 谓词 `match r { Ok(v)=>..., Err(e)=>... }` → bool；`&&`/`!` 组合
- **注意**：**嵌套泛型需显式标注**：`Result::Err(3)` 作 `Result<Result<i64,i64>,i64>` 内层 / `Result::Ok(Option::None)` → **E-INFER-AMBIGUOUS**；须 `let inner: Result<i64,i64> = ...` / `let n: Option<i64> = Option::None`；无内建 `is_ok`/`map`/`unwrap_or` 方法（用 `match` 手写 helper）；错误码为 i64 值；未测错误消息字符串
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
