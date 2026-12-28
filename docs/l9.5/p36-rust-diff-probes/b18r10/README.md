# B18-R10 探针（GAP-25/GL-11j 批 137）：**递归/记忆化（互递归/嵌套递归/&mut Vec memo）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 137（错编译检测体系化；递归/记忆化（互递归/嵌套递归/&mut Vec memo）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_fact_rec | 递归 fact(5)=120 | 120 |
| M2_fib_rec | 朴素递归 fib(10)=55 | 55 |
| M3_ackermann | Ackermann(2,3)=9（嵌套递归） | 9 |
| M4_digit_sum_rec | 递归数位和 dsum(12345)=15 | 15 |
| M5_pow_rec | 递归幂 3^5=243 | 243 |
| M6_memo_fib | `&mut Vec<i64>` memo 记忆化 fib(10)=55 | 55 |
| M7_mutual_rec | 互递归 is_even/is_odd：even(10)+10、odd(7)+1 | 11 |
| M8_memo_stairs | memo 化 stairs(6)=13 | 13 |
| M9_slice_sum_rec | `&[i64]` 递归求和 1+2+3+4=10 | 10 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：直接递归 `fn f(n) i64 { ... f(n-1) ... }`；嵌套递归 Ackermann（`ack(m-1, ack(m,n-1))`）；互递归 `is_even↔is_odd`（前向引用可用）；`&mut Vec<i64>` 记忆化：`memo[n as usize]` 读写、`&mut memo` 传参；`&[i64]` 切片递归：`v[i as usize] + sum_rec(v, i-1)`；递归 `i64` 乘/模/除
- **注意**：递归深度/栈溢出边界未测（不声称任意深度安全）；记忆化以 0 为未计算哨兵（值不能为 0）；互递归依赖前向声明顺序可用（is_even 调 is_odd 后定义）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
