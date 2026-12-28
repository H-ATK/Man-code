# B17-R7 探针（GAP-25/GL-11j 批 96）：**Box 包装组合 4 O 级**——`Box<Option<i64>>`（5）、`Box<Result<i64,i64>>`（7）、`Box<(i64,i64)>` 字段（34）、`Box<Option<Vec<i64>>>`（2）、`Box<Vec<i64>>`+box_take（26）、`Box<String>`+box_take+push（5）、`Box<Box<i64>>` 两层 take（7）、`Box<Vec<Option<i64>>>`（2）、`Box<Option<String>>`（3）；`Box<(i64,i64,i64)>` 另验（65）；**记录：`match` 元组模式 → E-PARSE-TOKEN（不支持）**

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第七轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 96（错编译检测体系化；Box 包装组合 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| X1_box_option | `Box<Option<i64>>` Some(5) → match `*b` | 5 |
| X2_box_result | `Box<Result<i64,i64>>` Ok(7) → match `*b` | 7 |
| X3_box_tuple | `Box<(i64,i64)>` (3,4) → `b.0*10+b.1` | 34 |
| X4_box_option_vec | `Box<Option<Vec<i64>>>` Some(len 2) | 2 |
| X5b_box_vec_take | `Box<Vec<i64>>` → `box_take` → len*10+get(1) | 26 |
| X6b_box_string_take | `Box<String>` → `box_take` → push "de" → len | 5 |
| X8_box_box | `Box<Box<i64>>` → take 两层 → 4+3 | 7 |
| X9_box_vec_option | `Box<Vec<Option<i64>>>` → take → for+match 求和 | 2 |
| X11_box_option_string | `Box<Option<String>>` → take → match → len | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。X12（`Box<(i64,i64,i64)>` → b.0+b.1*10+b.2*100 → **65**）另验。
- **可用**：`Box<Option<T>>`/`Box<Result<T,E>>`（match `*b`）；`Box<(i64,i64)>` 字段访问（`b.0`）；`Box<Vec<T>>`/`Box<String>` → **`box_take(b)`** 取出后再变；`Box<Box<i64>>` 两层 `box_take`；`Box<Vec<Option<i64>>>`；`Box<Option<String>>`。
- **限制（探针实测；未入 9 形）**：**`string_push_str(*b, ...)` / `vec_push(*b, ...)` → E-TYPE-MISMATCH**（首参须为可变 `let mut` 位置；`*b` 不是可变位置）→ 改 `let mut s: String = box_take(b)` 再 push；**`match` 不支持元组模式**（`(a,b) => ...` → E-PARSE-TOKEN：这里需要模式，却看到 `(`）——元组解构用 `let (a,b) = t`（B16-R2）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
