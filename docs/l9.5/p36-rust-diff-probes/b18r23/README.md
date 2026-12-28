# B18-R23 探针（GAP-25/GL-11j 批 150）：**栈/队列（Vec 实现；括号匹配/双栈队列/环形队列/RPN/最小栈）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 150（错编译检测体系化；栈/队列（Vec 实现；括号匹配/双栈队列/环形队列/RPN/最小栈）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_stack_push_pop | push 1,2,3；pop 3、2 → 3*10+2 | 32 |
| W2_brackets_stack | 括号匹配（`&s[i..i+1]` 切片）：`(()())` 真 +10；`(()` 假 | 10 |
| W3_queue_two_stacks | 双栈队列（b 空才转移）：1,2,3→enq4；deq 1、2 | 12 |
| W4_ring_queue | 环形队列 cap4 回绕：入 1..4，出 1,2，入 5,6，出 3,4,5,6 | 41 |
| W5_stack_reverse | 栈反转 Vec → out[0]*10+out[4]=5*10+1 | 51 |
| W6_min_stack | 最小栈两栈：min=2；pop 后 min=3 → 23 | 23 |
| W7_rpn_eval | RPN [3,4,+,2,*] → 14 | 14 |
| W8_binary_stack | 13 的二进制 1101 入栈；位和 3 | 3 |
| W9_max_depth | `(()(()))` 括号最大深度 3 | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`Vec<i64>`/`Vec<char>` 栈：`vec_push`/`vec_pop`/`vec_len`；栈顶 `st[vec_len(st)-1usize]`；双栈队列需「b 空才转移」；`&s[i..i+1]` 切片遍历括号；环形队列 `[i64;4]` + head/tail/cnt + `%4` 回绕；cap4 满后回绕；最小栈用 vals/min 两并行栈；RPN 求值（负数编码运算符 -1=+、-2=*）；栈反转 Vec、十进制→二进制入栈
- **注意**：未读局部变量 → **W-UNUSED-VARIABLE**（`e1/e2` 被使用后消除）；`string_pop` 从尾部取字符，按原序扫描用 `&s[i..i+1]` 切片；环形队列满/空未做溢出保护（本批容量 4 界内）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
