# B15-R25 探针（GAP-25/GL-11j 批 71）：结构体数组算法 4 O 级——按字段 max（40）、按字段筛选求和（9）、struct 交换（41）、循环内更新字段（104）、`Vec<Item>` for 求和（60）、数组元素调方法（50）、struct 数组传参 top（4）、线性查找 id（21）、按 val 冒泡排序 struct（201）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 71（错编译检测体系化；结构体数组算法 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| H1_max_by_field | 4 个 Item 中 val 最大 40 | 40 |
| H2_sum_ids_where | val>=20 的 id 之和 2+3+4 | 9 |
| H3_swap_structs | 交换 a[0]/a[3] → 4*10+1 | 41 |
| H4_update_in_loop | 每项 val+1 → 11+31+21+41 | 104 |
| H5_vec_struct | Vec<Item> for sum val | 60 |
| H6_method_elem | a[2].score() = 3*10+20 | 50 |
| H7_top_fn | top(a) → best.id | 4 |
| H10_find_id | find_id(3)=2*10 + (-1) + 2 | 21 |
| H11b_bubble_structs | 按 val 冒泡后 a[0].id*100+a[3].id | 201 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`[Item; 4]` 数组 for 按值遍历/下标访问字段/字段赋值/struct 互换（按值拷贝）；`Vec<Item>` push/for；数组元素调 `&self` 方法；struct 数组传参；线性查找；冒泡排序 struct。
- **不支持/限制（记录；未入套件）**：`HashMap<Item>` 等非 `HashMap<i64, i64>` → **E-UNSUPPORTED**（「HashMap 第一版只支持 `HashMap<i64, i64>`；其他键/值类型、迭代与 Entry API 后续轮」）；`vec_get(&v, i)`（&Vec 参数）→ E-TYPE-MISMATCH（`vec_get` 第一参数须 `Vec<T>` **按值**；返回 `T` 而非 `Option<T>`，例如 `let it: Item = vec_get(v, 1usize)` → 40）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
