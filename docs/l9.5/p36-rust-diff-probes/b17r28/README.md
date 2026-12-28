# B17-R28 探针（GAP-25/GL-11j 批 117）：**Vec/String 容量·保留·交换删除 4 O 级**——`vec_retain(v, |x: i64| -> bool {…})` 保留偶数（6）、`vec_swap_remove(v,1)` 返回 2 且 len=4（24）、`vec_truncate(v,2)` → len 2 + v[1]=2（22）、`vec_with_capacity(8)` ≥8（1）、`vec_reserve(v,100)` ≥100（1）、`vec_clear` len 0（0）、`vec_truncate(1)`+`vec_shrink_to_fit` len（1）、`vec_try_reserve(v,10)`→bool（1）、`string_reserve(s,50)` → `string_capacity>=50`（1）；`string_clear` len 0、`string_truncate(2)+shrink` len 2、retain 保留 x>1 len 4 另验

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第二十八轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 117（错编译检测体系化；Vec/String 容量/保留/交换删除 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| R1_retain | `vec_retain` 保留偶数（2+4） | 6 |
| R2_swap_remove | `vec_swap_remove(v,1)`=2；len=4 → 2*10+4 | 24 |
| R3_truncate | `vec_truncate(v,2)`；len*10+v[1] | 22 |
| R4_with_capacity | `vec_with_capacity(8)` → capacity>=8 | 1 |
| R5_reserve | `vec_reserve(v,100)` → capacity>=100 | 1 |
| R6_clear | `vec_clear` → len | 0 |
| R7_shrink | truncate(1)+`vec_shrink_to_fit` → len | 1 |
| R8_try_reserve | `vec_try_reserve(v,10)` → bool | 1 |
| R9_str_capacity | `string_reserve(s,50)` → `string_capacity>=50` | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。另验：`string_clear`→0；`string_truncate(2)+string_shrink_to_fit`→2；`vec_retain` 保留 `x>1` len=4。
- **可用**：`vec_retain(v, |x: i64| -> bool { return … })`（**闭包须写返回类型 `-> bool`**）；`vec_swap_remove(v, i)` 返回被删元素（末元素移入）；`vec_truncate`；`vec_with_capacity`/`vec_capacity`/`vec_reserve`/`vec_try_reserve`；`vec_clear`；`vec_shrink_to_fit`；`string_reserve`/`string_capacity`/`string_clear`/`string_truncate`/`string_shrink_to_fit`。
- **限制记录**：闭包不写返回类型（`|x: i64| x % 2i64 == 0i64`）→ **E-PARSE-TYPE**（「闭包必须写返回类型：`|x: i64| -> i64 { ... }`」）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
