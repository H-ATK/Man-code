# B16-R6 探针（GAP-25/GL-11j 批 89）：**容器嵌套组合 4 O 级**——`Vec<Option<i64>>` 求和（10）、`Option<Vec<i64>>` len×10（20）、`Vec<(i64,i64)>` 和（10）、`Option<(i64,i64)>`（25）、`Result<Vec<i64>,i64>`（1）、`Result<(i64,i64),i64>`（23）、`Vec<Option<i64>>` pop 和（10）、`Vec<Result<i64,i64>>`（105）、`Option<Vec<(i64,i64)>>`（15）

> B15 40/40 收口后 D413 连续制 → **B16（2026-12-29；B16 第六轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 89（错编译检测体系化；容器嵌套组合 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| V1_vec_option | `Vec<Option<i64>>` Some(3)/None/Some(7) → 10 | 10 |
| V2_option_vec | `Option<Vec<i64>>` len=2 → ×10 | 20 |
| V3_vec_tuple | `Vec<(i64,i64)>` (1,2)+(3,4) → 10 | 10 |
| V4_option_tuple | `Option<(i64,i64)>` (2,5) → 25 | 25 |
| V7_result_vec | `Result<Vec<i64>,i64>` Ok(v) → len 1 | 1 |
| W2_result_tuple | `Result<(i64,i64),i64>` (2,3) → 23 | 23 |
| W3_vec_option_pop | `Vec<Option<i64>>` pop 6+4 | 10 |
| W4_vec_result | `Vec<Result<i64,i64>>` Ok5+Err→100 | 105 |
| W5_option_vec_tuple | `Option<Vec<(i64,i64)>>` w[0] (7,8) → 15 | 15 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`Vec<Option<i64>>`、`Option<Vec<i64>>`、`Vec<(i64,i64)>`、`Option<(i64,i64)>`、`Result<Vec<i64>,i64>`、`Result<(i64,i64),i64>`、`Vec<Result<i64,i64>>`、`Option<Vec<(i64,i64)>>`；`vec_pop` 返回 `Option<i64>`。
- **不支持/限制（探针实测；未入 9 形）**：**`Vec<Vec<i64>>`** `for x in xs` → **E-UNSUPPORTED**（值遍历是元素复制；`Vec<i64>` 非 Copy）；**`Vec<(String,i64)>`** 与 **`Vec<Box<i64>>`** → **E-UNSUPPORTED**（`v[i]` 下标仅支持可复制的纯数据元素/非 Copy 元素）；**`Option<Option<i64>>`** 与 **`Result<Option<i64>,i64>`** → **E-INFER-AMBIGUOUS**（无法推断 `Option` 的实例：需要类型上下文）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
