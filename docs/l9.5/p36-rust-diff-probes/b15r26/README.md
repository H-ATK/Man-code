# B15-R26 探针（GAP-25/GL-11j 批 72）：Option/Result 作为字段/数组/Vec 元素 4 O 级——`W{v:Option}` 方法（7）、`R{r:Result}` 方法（13）、`[Option<i64>;3]` for（15）、`Vec<Option<i64>>` for（8）、Option 字段循环赋值（3）、`Vec<Result<i64,i64>>` for（16）、Option 传参（11）、返回 Option 的 fn（17）、`Vec<W>` for 调方法（14）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 72（错编译检测体系化；Option/Result 容器/字段 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| P1_option_struct | W(Some(7)).get()+W(None).get() | 7 |
| P2_result_struct | R(Ok(5)).val()+R(Err(2)).val()+10 → 5-2+10 | 13 |
| P3_array_option | [Some(1),None,Some(4)] sum +10 | 15 |
| P4_vec_option | Vec<Option> for match sum 2+6 | 8 |
| P5_option_field_set | w.v 循环改 3 次 → 3 | 3 |
| P6_vec_result | Ok3+Err1+Ok4 sum=6 +10 | 16 |
| P7_option_arg | unwrap_or(Some(9))+unwrap_or(None,2) | 11 |
| P8_option_return_fn | maybe(5)=10 + maybe(1)=None→7 | 17 |
| P9_vec_w | Vec<W> for w.get() 4 + 10 | 14 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`Option<i64>`/`Result<i64,i64>` 作 struct 字段 + `&self` 方法 `match self.v`（Copy）；`[Option<i64>;3]`/`Vec<Option<i64>>`/`Vec<Result<…>>` for 按值 match；Option 字段循环赋值；Option 传参/返回；`Vec<W>` 元素调方法；`Option<W>` match（P10 额外 6；`[R;2]` P11 额外 16，未入 9 形）。
- 记录：match 必须用 **`Option::Some`/`Option::None`**、**`Result::Ok`/`Result::Err`** 限定（直接 `Some`/`Ok` → E-VARIANT-UNKNOWN；见 R23）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
