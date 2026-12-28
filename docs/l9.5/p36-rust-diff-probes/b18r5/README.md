# B18-R5 探针（GAP-25/GL-11j 批 132）：**Option/Result 组合 + `?` 链 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 132（错编译检测体系化；Option/Result 组合 + `?` 链 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| R1_some_match | `Option::Some(7)` match → 7*10+1 | 71 |
| R2_none_match | `Option::None` match → 5 | 5 |
| R3_result_try_chain | `?` 两步：add(3)=5→add(5)=7→*2 | 14 |
| R4_err_propagate | run(0)→Err(42)；run(2)→Ok(4)；42+4 | 46 |
| R5_nested_option_result | 先 `let o: Option<i64>` 再 `Result::Ok(o)`；Ok(Some(5))→50，Err(3)→3 | 53 |
| R6_option_in_struct | `Holder { o: Option<i64> }` Some(9) → 9*10+2 | 92 |
| R7_try_in_loop | while 内 `?`：i=4 时 val(4)=Err(4) 提前返回 | 4 |
| R8_vec_option | `Vec<Option<i64>>` [Some(1),None,Some(3)]：sum*10+nones | 41 |
| R9_nested_try | f(2)=6→f(6)=18→+1 | 19 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`Option::Some`/`Option::None` + match；`Result::Ok`/`Result::Err` + `?`（链式/循环内/Err 提前返回）；`Result<Option<i64>, i64>` 两层 match；struct 字段 `Option<i64>`；`Vec<Option<i64>>` for-in + `sum = sum + match o {…}`；`?` 在 `while` 循环内提前返回
- **注意**：直接 `Result::Ok(Option::Some(5i64))` 嵌套构造 → **E-INFER-AMBIGUOUS**（「无法推断 `Option` 的实例：需要类型上下文」）；先 `let o: Option<i64> = Option::Some(5i64)` 再 `Result::Ok(o)` 可用；`?` 仅可用于返回 Result 的函数（旧已知）；match 臂为表达式；带 `{}` 块语句的臂不支持（旧已知）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
