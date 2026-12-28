# B15-R28 探针（GAP-25/GL-11j 批 74）：String 所有权/容器 4 O 级——`Shelf{Vec<String>}` &mut self add+count（22）、`Book{String,i64}` 方法（13）、`Option<String>` Some（14）/None（7）、`(String,i64)` 解构（7）、返回 String 的 fn（5）、push_str 累加 eq（16）、`Vec<String>` len（31）/pop（13）；**记录：`Vec<String>` for 遍历/vec_get 不支持（E-UNSUPPORTED）**

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 74（错编译检测体系化；String 所有权/容器 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| S4_shelf | Shelf Vec<String> add×2 → 2*10+2 | 22 |
| S5_book | Book("abc",10).size()=3+10 | 13 |
| S6_option_string | Option::Some("abcd") match→4+10 | 14 |
| S7_tuple_string | (String,i64) 解构 3+4 | 7 |
| S8_return_string | greet()="hello" len | 5 |
| S9_string_concat_var | "ab"+"cde"+"f" == "abcdef" → 6+10 | 16 |
| S10_vec_string_len | Vec<String> 3 元素 → 3*10+1 | 31 |
| S11_vec_string_pop | Vec<String> pop → "abc" len 3+10 | 13 |
| S14_option_string_none | Option<String>::None → 7 | 7 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`Shelf{Vec<String>}` 字段 + `&mut self` `vec_push`；`Book{String,i64}` `&self` 方法；`Option<String>` match（Some/None 限定）；`(String,i64)` 元组解构；返回 String 的 fn；String 变量 push_str + `str_eq`；`Vec<String>` `vec_len`/`vec_push`/`vec_pop`；`Book` 按值传参（move；S12=14 额外）、`Rec{t:(String,i64)}` 字段访问（S13=17 额外）、`Vec<String>` pop 后 len（S15=12 额外）。
- **不支持/限制（记录；未入套件）**：**`for x in Vec<String>` → E-UNSUPPORTED**（「for-each 是元素复制；元素类型 String 不是 Copy（也不是无所有权的纯数据枚举/结构体）」）；**`vec_get(v, i)` on `Vec<String>` → E-UNSUPPORTED**（「Vec<String> 的元素不是 Copy；vec_get 会复制 owned 元素（双 free）」）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
