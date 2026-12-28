# B18-R14 探针（GAP-25/GL-11j 批 141）：**enum 载荷 + match + Result 综合 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 141（错编译检测体系化；enum 载荷 + match + Result 综合 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| G1_enum_tuple_payload | `Shape::Rect(3,4)` match → a*b | 12 |
| G2_enum_struct_payload | enum 持 `Pt(5,7)` → p.x*10+p.y | 57 |
| G3_enum_string_payload | enum 持 String "abcd" → string_len | 4 |
| G4_enum_vec_payload | enum 持 Vec [1,2,3] → helper `sum(xs)` | 6 |
| G5_result_enum | `Result<E,i64>`：T(6)*10 + Err(7) + Z(1) → 68 | 68 |
| G6_enum_method | `impl E { fn val(&self) }` `match self`：A(3)*10+B(5)*2 | 40 |
| G7_nested_enum | `Outer::O(Inner::I(8))` 两层 match → 8*10+3 | 83 |
| G8_enum_option_payload | enum 持 `Option<i64>`：Some(11) 与 None→5 | 115 |
| G9_enum_vec_copy | `Vec<Light>` unit enum for-in → 1+3+2 | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：enum 元组载荷 `Rect(i64,i64)`/单值载荷 `T(i64)`；`match` 解构；enum 持 struct / String / Vec<i64> / Option<i64> 载荷；`impl E { fn val(&self) i64 { return match self { E::A(x) => x, ... } } }`（`match self`）；`Result<E,i64>` 经 `?`/match 两层解包；嵌套 enum 两层 match；`Vec<Light>`（unit enum Copy）for-in + match 计分
- **注意**：match 臂 `{…}` 块 → **E-PARSE-EXPR**（用 helper 函数 `sum(xs)` 代替）；嵌套模式 `Result::Ok(E::T(x))` → **E-PARSE-TOKEN**（须两层 match）；`match self` 模式 `E::A(x)` 绑定可用（`&self` 方法）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
