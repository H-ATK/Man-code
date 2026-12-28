# B17-R19 探针（GAP-25/GL-11j 批 108）：**栈/队列/排序/双指针算法形态 4 O 级**——`while vec_len(v)>0` + `vec_pop` 求和（15）、`v[vec_len(v)-1usize]` 栈顶（9）、冒泡排序 `[4,1,3,2]` 后 `a[0]*10+a[3]`（14）、队列 `vec_remove(v,0)` 求和（6）、`vec_set(v,1,99)`（99）、嵌套 while 对数（6）、双指针原地反转 `[1,2,3,4]` → 41、`while i<len` + `vec_get` 求和（18）、倒计数 5..1（15）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十九轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 108（错编译检测体系化；栈/队列/排序/双指针 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| V1_stack_sum | `while vec_len(v)>0` → `vec_pop` 求和（1..5） | 15 |
| V2_top_index | `v[vec_len(v)-1usize]` 栈顶 | 9 |
| V3_bubble_sort | `[i64;4]` 冒泡排序；a[0]*10+a[3] | 14 |
| V4_queue_sum | 队列 `vec_remove(v,0)` 求和（1+2+3） | 6 |
| V5_vec_set | `vec_set(v,1usize,99)` → get(1) | 99 |
| V6_nested_pairs | 嵌套 while 对数（0+1+2+3） | 6 |
| V7_two_pointer | `[i64;4]` 双指针原地反转 → 4*10+1 | 41 |
| V8_while_get | `while i<vec_len(v)` + `vec_get(v,i)` 求和 | 18 |
| V9_countdown | 倒计数 5+4+3+2+1 | 15 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`while vec_len(v) > 0usize { let x: i64 = vec_pop(v); … }` 栈弹空；`v[vec_len(v) - 1usize]` 下标含调用/减法；`[i64;4]` 冒泡与双指针原地交换（`a[j] > a[j+1usize]`、`j + 1usize < 4usize - i`）；`vec_remove(v, 0usize)` 队列出队；`vec_set`/`vec_get`；嵌套 while 计数；倒计数。
- **限制记录**：函数参数默认**不可变**（`fn fill(v: Vec<i64>, n)` 内 `vec_push(v, …)` → **E-TYPE-MISMATCH**：须 `let mut v`；helper 传参未测通；`&mut Vec<i64>` 参数未测）；另 `#[panic_handler]` 必需（数组索引/除零检查 → E-NO-PANIC-HANDLER，若无 handler）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
