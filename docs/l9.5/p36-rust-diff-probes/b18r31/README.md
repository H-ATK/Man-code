# B18-R31 探针（GAP-25/GL-11j 批 158）：**结构体值语义：嵌套 struct/Option/Result 字段/Vec<Pt>/嵌套 &mut self/按值传参 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 158（错编译检测体系化；结构体值语义：嵌套 struct/Option/Result 字段/Vec<Pt>/嵌套 &mut self/按值传参 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| G1_struct_copy | `let mut b = a; b.x=9` 不改 a → 1*10+9 | 19 |
| G2_nested_struct | Outer{i:Inner(2,3),n:4} → 2+3+4 | 9 |
| G3_option_field | `Option<i64>` 字段 match：5 + None→7 | 12 |
| G4_result_field | `Result<i64,i64>` 字段 match：10+3 | 13 |
| G5_option_struct | `Option<Pt>` Some(Pt(3,4)) → 34 | 34 |
| G6_result_struct | `Result<Pt,i64>`：Ok 12 + Err 5 | 17 |
| G7_struct_in_vec | `Vec<Pt>` for-in 求和 1+2+3+4 | 10 |
| G8_nested_mut_method | `o.i.shift(3,4)` → (4,6) → 46 | 46 |
| G9_struct_pass_value | 按值传 `swap(a)` 原值不变 → 1*10+2 | 12 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：**struct 值语义（拷贝）**：`let mut b = a; b.x = 9` 不影响 a；按值传 struct 返回新 struct；嵌套 struct 字段读写 `o.i.x`；`&mut self` 经嵌套字段 `o.i.shift(...)`；`Option<i64>`/`Result<i64,i64>` 作 struct 字段并 match（字段移动）；`Option<Pt>` / `Result<Pt,i64>` 泛型载荷 struct + match；`Vec<Pt>` 元素 for-in；struct 方法 `fn shift(&mut self, dx, dy)`
- **注意**：struct 字段 match 为 move 语义（未在 match 后再用该字段）；未测 Copy 派生/显式 derive；值语义按语言默认；未测 struct 数组字段之外的自引用
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
