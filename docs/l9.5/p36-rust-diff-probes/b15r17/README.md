# B15-R17 探针（GAP-25/GL-11j 批 64）：enum 上的 impl 方法 4 O 级——无载荷 enum `Color::code`（2/31）、`is_red` bool 方法（7）、带载荷 enum `Shape::area`（Sq 25/Rect 21）、`Op::apply(x)` 带额外参数（20）、`Vec<Color>` for 求和（6）、`&Shape` match + method（34）、`&Color` 传参（4）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 64（错编译检测体系化；enum impl 方法 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E1_color_green | Color::Green.code() | 2 |
| E2_color_blue | Blue.code()*10 + Red.code() | 31 |
| E3_shape_sq | Shape::Sq(5).area() | 25 |
| E4_shape_rect | Shape::Rect(3,7).area() | 21 |
| E5_vec_colors | Vec<Color> for c.code() 求和 1+2+3 | 6 |
| E6_shape_match_method | desc(Rect(4,6))=10 + area=24 | 34 |
| E7_color_param | weight(&Green)=2*2 | 4 |
| E8_op_apply | Add(5).apply(3)=8 + Mul(4).apply(3)=12 | 20 |
| E9_is_red | Red.is_red()=7（Blue 不成立） | 7 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- 记录：**enum 上的 `impl` 方法可用**（`&self` + `match *self`，无载荷/带载荷/多参数载荷/额外参数/bool 返回/`Vec<Enum>` for/`&Enum` 传参）；未测 enum 关联函数（trait 关联函数 R9 不支持；固有 impl 关联函数 B14-R36 覆盖 struct）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
