# B17-R12 探针（GAP-25/GL-11j 批 101）：**布尔/循环中止条件状态机 4 O 级**——`while i<5 && !done`（5）、`while i<5 || flag`（5）、`while !done` flag 置真（4）、复杂 bool 表达式 `&&`/`||`（1）、`continue` 跳过 2/4 求和（15）、偶数累加（20）、嵌套 while + `found`/`hit` 标志跳出（23）、`while i != 7` + `if i != 3`（6）、`&&` 括号 + `||` 混合（1）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十二轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 101（错编译检测体系化；布尔/循环条件状态机 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| L1_while_and | `while i<5 && !done` | 5 |
| L2_while_or | `while i<5 \|\| flag`；i==3 置 flag=false | 5 |
| L3_flag_break | `while !done`；i==4 置 done | 4 |
| L4_bool_expr | `(a>0)&&(b>0)&&(a+b==5) \|\| c` | 1 |
| L5_continue | while 0..5；i==2/4 continue；余数求和 | 15 |
| L6_even_sum | while i<10；i%2==0 累加 | 20 |
| L7_nested_flag_break | 嵌套 while；i*j==6 → found/hit=23；break 两层 | 23 |
| L8_not_equal | `while i != 7`；`if i != 3` 计数 | 6 |
| L9_and_or_mix | `x>0 && (y>0 \|\| x==5)` | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`while` 条件含 `&&`/`||`/`!`/`!=`/`==`；`while !done` 布尔标志；循环内修改 `bool` 标志（**须 `let mut flag: bool`**，否则 E-ASSIGN-IMMUTABLE）；`break`/`continue`；嵌套 while 用 `found`/`hit` 标志跳出两层（`break` 内层后 `if found { break }`）；复杂布尔表达式优先级 `&&` > `||`。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
