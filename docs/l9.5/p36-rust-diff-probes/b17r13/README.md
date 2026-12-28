# B17-R13 探针（GAP-25/GL-11j 批 102）：**关联函数（无 self 的 `P::fn`）+ 方法链 4 O 级**——`P::zero()+5`（5）、`P::new(3).sum()`（9）、`P::new(4).sum()+10`（22）、`P::plus(5)`（内部调 `P::base()`；15）、`P::from_sum(3,4)` 字段（82）、`P::is_even(4)`（1）、`P::total(v)`（Vec 参数；6）、loop 内 `P::new(i).sum()` i=1..3（18）、`P::from_sum(1,2).sum()`（5）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十三轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 102（错编译检测体系化；关联函数 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| A1_zero | `P::zero() + 5` | 5 |
| A2_new_sum | `P::new(3)` → `p.sum()` | 9 |
| A3_make_chain | `P::new(4).sum() + 10` | 22 |
| A5_plus_base | `P::plus(5)` 内部调 `P::base()` | 15 |
| A6_from_sum | `P::from_sum(3,4)` → `q.x*10+q.y` | 82 |
| A7_is_even | `P::is_even(4)` → 1 | 1 |
| A8_total_vec | `P::total(v)`（Vec 参数求和） | 6 |
| A9_loop_new | while 内 `P::new(i).sum()`（i=1..3） | 18 |
| A10_nested_chain | `P::from_sum(1,2).sum()` | 5 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`impl P { fn zero() i64 {…} }` 以 **`P::zero()`** 调用（无 `self` 关联函数）；`P::new(x) -> P` 返回结构体后接方法链（`P::new(4).sum()`）；关联函数内部调另一关联函数（`P::base()`）；关联函数带 `Vec<i64>` 参数；关联函数返回 `bool` 用于 if；循环内调用关联函数。
- **签名记录**：关联函数无 `self` 形参；`fn new(x: i64) P { return P(x, x * 2i64) }`；调用形如 `P::new(3i64)`（`Struct::fn` 路径）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
