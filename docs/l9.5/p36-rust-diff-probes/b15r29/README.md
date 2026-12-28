# B15-R29 探针（GAP-25/GL-11j 批 75）：普通函数递归 4 O 级——fact(5)=120、fib(10)=55、gcd(48,18)=6、sum_to(10)=55、pow(3,5)=243、ack(2,3)=9、hanoi(4)=15、互递归 is_even/is_odd（10）、递归数组求和（10）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 75（错编译检测体系化；函数递归 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| R1_fact | fact(5) | 120 |
| R2_fib | fib(10)（双递归） | 55 |
| R3_gcd | gcd(48,18) | 6 |
| R4_sum_to | sum_to(10) | 55 |
| R5_pow | pow(3,5) | 243 |
| R6_ack | ack(2,3)（嵌套递归） | 9 |
| R7_hanoi | hanoi(4)=2^4-1 | 15 |
| R8_mutual | is_even(10) && is_odd(7) → 10 | 10 |
| R9_rec_array_sum | 递归 sum_arr([1,2,3,4],4) | 10 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：普通函数自递归（单/双/嵌套调用）、互递归（is_even↔is_odd）、按值传数组递归、递归返回 bool/i64。
- 对照 R12 记录：**递归 `Box<List>`/`Box<Tree>` 枚举（堆递归数据结构）不支持**；此处为普通函数递归，可用。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
