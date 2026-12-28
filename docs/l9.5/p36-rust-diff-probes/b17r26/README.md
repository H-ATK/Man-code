# B17-R26 探针（GAP-25/GL-11j 批 115）：**容器组合 4 O 级**——`Vec<Option<i64>>` for-in match 求和（3）、`Vec<Option<i64>>` `vec_get` 取 Some（8）、`Option<Vec<i64>>` match→vec_len（2）、`Result<Vec<i64>,i64>`→vec_get（5）、struct 持 `[i64;3]` 字段（12）、struct 数组字段写入 `b.a[1]=20`（34）、`[(i64,i64);2]` 数组（14）、tuple 含 Vec `(Vec<i64>,i64)`（9）、函数返回 `Vec<i64>` for-in 求和（9）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第二十六轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 115（错编译检测体系化；容器组合 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| X1_vec_option | `Vec<Option<i64>>` [Some(3),None] for-in match 求和 | 3 |
| X10_vec_option_none | `Vec<Option<i64>>` [None,Some(8)] `vec_get(v,1)` | 8 |
| X2_option_vec | `Option<Vec<i64>>` Some(mkvec()) → vec_len | 2 |
| X3_result_vec | `Result<Vec<i64>,i64>` Ok → `vec_get(v,1)` | 5 |
| X4_struct_arr | `Bag{a:[1,2,3], n:10}` → a[1]+n | 12 |
| X8_bag_arr_field | `b.a[1] = 20`；a[0]+a[1]+a[2]+n | 34 |
| X5_arr_tuple | `[(i64,i64);2]` `[0].0*10 + [1].1` | 14 |
| X6_tuple_vec | `(Vec<i64>, i64)` → `vec_len(t.0)+t.1` | 9 |
| X9_vec_ret_method | 函数返回 `Vec<i64>` for-in 求和 | 9 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`Vec<Option<i64>>`（push Some/None、for-in match、`vec_get` 取 Option）；`Option<Vec<i64>>` / `Result<Vec<i64>,i64>` match 绑定 Vec；struct 持 `[i64; 3]` 字段（读/写 `b.a[1] = 20`）；`[(i64,i64); 2]` 数组元素字段；tuple 含 Vec（`t.0` 取 Vec）；函数返回 Vec → for-in 求和。
- **限制记录**：`Vec<Vec<i64>>` → **E-UNSUPPORTED**（`Vec<Vec<i64>>` 的元素不是 Copy…`vec_get` 会复制 owned 元素（双 free）；用 `vec_pop` 取走末尾元素、`Vec<&T>` 下标/vec_get，或改 Copy 元素/纯数据枚举·结构体）；`Vec<Option<String>>` for-in 已在 B17-R6 记录 E-UNSUPPORTED。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
