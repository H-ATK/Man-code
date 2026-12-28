# B15-R4 探针（GAP-25/GL-11j 批 55）：`Box` 组合 4 O 级——`Box<Option<i64>>`、`Option<Box<i64>>`、`Box<Result<i64,i64>>`、`Vec<Box<i64>>` + `vec_pop`、`Box<Pt>`、`Box<[i64;3]>`、`Box<(i64,i64)>`、`Vec<i64>` for 对照

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 55（错编译检测体系化；Box 组合 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| H1_box_option | `Box<Option<i64>>` Some(3) → match *b | 3 |
| H2_option_box | `Option<Box<i64>>` Some(box_new(4)) → *b | 4 |
| H3_box_result | `Box<Result<i64,i64>>` Ok(5) → match *b | 5 |
| H4_vec_box_pop | `Vec<Box<i64>>` [6,7] → vec_pop → *b | 7 |
| H6_box_pt | `Box<Pt>` (2,3) → (*b).x+(*b).y | 5 |
| H8_box_array | `Box<[i64;3]>` [1,2,3] → *b → a[0]+a[2] | 4 |
| H9_box_tuple | `Box<(i64,i64)>` (2,3) → *b → t.0+t.1 | 5 |
| H10_vec_i64_for | `Vec<i64>` for 对照 | 5 |

## 记录
- 8 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **记录（不支持/语义）**：`vec_pop(v)` 返回元素值（`Vec<Box<i64>>` → `Box<i64>`，非 `Option<…>`）；`Vec<Box<i64>>` 的 `vec_get` 不支持（owned 元素非 Copy）；`Box<Box<Option<i64>>>` 的 `*b` 移出非 Copy 值不支持（E-UNSUPPORTED「不能把 … 里的非 Copy 值移出来」）；`Box<Vec<i64>>` 已在 B14-R13 B6 覆盖。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
