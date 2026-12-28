# B15-R23 探针（GAP-25/GL-11j 批 69）：trait impl（enum 上）+ `&dyn` + owned 载荷按值 match 4 O 级——Color trait `.size()`（3）、`&dyn Size` 强转（2）、inherent `twice` 调 trait 方法（4）、`&Color` 参数调用（3）、owned `Msg::Text(String)`（104）、`Msg::Nums(Vec)`（203）、`Boxed::B(Box)`（15）、owned roundtrip（112）、struct 载荷 `Shape::P(Point)`（34）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 69（错编译检测体系化；enum trait/dyn + owned 载荷 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| X1a_trait_color | `impl Size for Color` + `Color::Blue.size()` | 3 |
| X1b_dyn_coerce | `let o: &dyn Size = &c as &dyn Size; o.size()` | 2 |
| X2c_twice | inherent `twice` 内调 `self.size()*2` | 4 |
| X2d_trait_via_ref | `pick(&c)` 内 `c.size()` | 3 |
| X3a_owned_text | owned match `Msg::Text(s)`→len("abcd")+100 | 104 |
| X3c_owned_nums | owned match `Msg::Nums(v)`→len(v)+200 | 203 |
| X3d_boxed | `Boxed::B(Box)` → *x+10 | 15 |
| X3e_owned_roundtrip | size(Num(9))=9 + size(Text("xyz"))=103 | 112 |
| X3f_struct_payload | `Shape::P(Point(3,4))` → 3*10+4 | 34 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：enum 上实现 trait（`impl Size for Color`）；`&Color as &dyn Size` 强转 + 动态分派；inherent 方法调 trait 方法；owned 载荷（String/Vec/Box/struct）按值 `match m`；owned enum 传参/返回。
- **不支持/限制（记录；未入套件）**：`&self` 方法内 `match *self` 解引用 owned 载荷 → **E-MOVE-OUT-OF-REF**；`match self` 引用绑定 owned 载荷 → **E-UNSUPPORTED**（「引用 `match` 的 owned 载荷绑定暂不支持（Copy/纯数据载荷按值拷贝可绑定）」）；泛型函数 `<T: Size>` → E-PARSE-TOKEN（`<` 不可解析）；owned `Option<String>` match 需 `Option::Some`/`Option::None` 限定（直接 `Some` → E-VARIANT-UNKNOWN）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
