# B16-R4 探针（GAP-25/GL-11j 批 87）：**早返回/嵌套循环 break/continue 4 O 级**——while 早返回 find(10)（4）、for 早返回（50）、嵌套 while 早返回（12）、内层 break（8）、嵌套 continue（8）、gcd 循环（6）、多早返回 sign(-5)+10（9）、for continue 奇数和（9）、嵌套 break+continue（12）；外层 break 标志另验（4）

> B15 40/40 收口后 D413 连续制 → **B16（2026-12-29；B16 第四轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 87（错编译检测体系化；早返回/循环控制 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E1_early_while | find(10)：i*i>10 首见 i=4 | 4 |
| E2_early_for | for i 0..10；i==5 → return 50 | 50 |
| E3_return_nested | 嵌套 while；i*j==2 → i=1,j=2 → 12 | 12 |
| E4_break_inner | 每外轮内层 j 0,1 → +2 ×4 | 8 |
| E5b_continue_nested | 内层 j=2 continue；每外轮 +2 ×4 | 8 |
| E7_gcd | gcd(48,18)=6（while + % + 交换） | 6 |
| E8_two_returns | sign(-5)+10=9 | 9 |
| E10_continue_for | for 0..6 奇数和 1+3+5 | 9 |
| E11_nested_break_continue | i==3 continue；内层 j 1,2,3 → +3 ×4 | 12 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：while/for 内 `return` 早返回（含函数内、嵌套循环内）；嵌套 while 内层 `break`/`continue`；`for _i in 0..4`（`_` 前缀避免 W-UNUSED-VARIABLE）；`continue` 跳过；**外层 break 用标志变量**（另验 4，未入 9 形——E9）；`gcd` 的 while+`%` 交换。
- 对照 R27：match 分支体不能是块/return（本批早返回用 if 体）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
