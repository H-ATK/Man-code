# B17-R2 探针（GAP-25/GL-11j 批 91）：**struct 方法组合（self 方法互调/多实例/循环调用）4 O 级**——inc×3（3）、inc+add(10)（16）、方法内调 `self.inc()`×2 两轮（5）、is_even（1）、pair 返回 tuple（36）、while 内 inc×5（5）、add(3)+add(4) 后 ×2（18）、`doubled()` 调 `self.get()`（10）、两 Counter 实例（14）；M10 混合调用另验（5）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ **用户 21:45/21:51“继续…重新开40轮从第一轮开始”→ B17（2026-12-29；B17 第二轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 91（错编译检测体系化；struct 方法组合 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_inc3 | inc×3 → get | 3 |
| M2_two_methods | Counter(5)；inc；add(10) | 16 |
| M3_method_calls_method | `bump_twice()` 内 `self.inc()`×2；两次 → 1+4 | 5 |
| M4_is_even | 4.is_even() → 1 | 1 |
| M5_pair | `pair()` 返回 (3,6)；3*10+6 | 36 |
| M6_loop_method | while 内 inc ×5 | 5 |
| M7_return_struct_method | Counter(2)；add(3)；add(4)；×2 | 18 |
| M8_doubled_call | `doubled()` 内 `self.get()*2`；4+1=5 → 10 | 10 |
| M9_two_counters | a=1,bump_twice→3；b=10+1=11；3+11 | 14 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。M10（bump_twice/inc/bump_twice → 5）另验。
- **可用**：`impl` 内 `&mut self` 方法（inc/add）与 `&self` 方法（get/is_even/pair）；**方法体内调用另一 `self` 方法**（`self.inc()`、`self.get()`）；同类型多个实例独立状态（M9）；循环内调用方法；方法返回 tuple；方法带参数。
- 对照 R12/R27（方法组合/`&mut self`）：本批新增 **self 方法互调、两实例、loop 内方法** 形状。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
