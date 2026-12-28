# B17-R8 探针（GAP-25/GL-11j 批 97）：**嵌套 struct 字段 + 方法 4 O 级**——`o.inner.x`（7）、`o.inner.x*10+o.y`（73）、方法 `total()`（9）、`bump()` 两次（`self.inner.x = …`；11）、`o.inner_get()` 调 `self.inner.get()`（9）、`struct Pair { p: (i64,i64) }` 字段 `pp.p.0`（23）、`struct Arr { a: [i64;3] }` 字段 `ar.a[1]`（2）、`Inner` 方法直调（9）、`o.inner.x = 5` 显式赋值（15）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第八轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 97（错编译检测体系化；嵌套 struct 字段 + 方法 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| N1_field_access | `o.inner.x` | 7 |
| N2_field_sum | `o.inner.x*10+o.y` | 73 |
| N3_method_total | `total()` = inner.x+y | 9 |
| N4_method_bump | `bump()`（`self.inner.x = self.inner.x+1`）×2 → 4+2+5 | 11 |
| N5_method_inner_get | `inner_get()` 调 `self.inner.get()` | 9 |
| N6_pair_field | `struct Pair { p: (i64,i64) }` → `pp.p.0*10+pp.p.1` | 23 |
| N7_arr_field | `struct Arr { a: [i64; 3] }` → `ar.a[1]` | 2 |
| N8_inner_method_direct | `Inner::get()` 直调 → 8+1 | 9 |
| N9_nested_mut_field | `o.inner.x = 5` → total 5+10 | 15 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：嵌套 struct（`struct Outer { inner: Inner, y: i64 }`）字段链访问 `o.inner.x`；`&mut self` 方法改 `self.inner.x`；`&self` 方法读 `self.inner.x` 并调 `self.inner.get()`（内层方法）；struct 字段为 tuple（`pp.p.0`）或数组（`ar.a[1]`）；直接构造 `Outer(Inner(7i64), 3i64)` 与 `o.inner.x = 5i64` 赋值。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
