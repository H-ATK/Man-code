# B15-R35 探针（GAP-25/GL-11j 批 81）：循环 + match 状态机/组合 4 O 级——整数状态机（10）、for 内 match i%3（18）、循环内 Option match（22）、循环内 break + match（4）、match 后 continue（6）、递减 while（30）、enum 状态机 `c = match c`（3）、bool match 循环（22）、嵌套循环 match（13）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 81（错编译检测体系化；循环+match 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| L1_state_machine | 0→1→2→0 循环 6 步后 state=0；+10 | 10 |
| L2_for_match_mod | for 0..8，match i%3 → 1/2/3 和 = 18 | 18 |
| L3_option_loop | i 偶数 Some(i)，奇数 None→10；0+10+2+10 | 22 |
| L4_break_in_match_loop | i==4 break；1+2+1 → 4 | 4 |
| L5_match_then_continue | i%3==0 → k=3；continue 否则 0 → 3+3 | 6 |
| L6_reverse_loop | 10+8+6+4+2 | 30 |
| L7_enum_state | c 循环 Red→G→B→R→G→B = Blue → 3 | 3 |
| L8_bool_match_loop | 偶数 10，奇数 1：10+1+10+1 | 22 |
| L9_nested_loop_match | 3×3：(i+j)%2 → 1/2 和 | 13 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`state = match state {…}` 整数状态机；`c = match c {…}` enum 状态机（返回 enum）；for/while 内 match/`break`/`continue`；循环内 `Option` 构造与 match；递减 while；bool match（带 `_`）；嵌套循环 match。
- 对照 R30：bool match 需 `_`；String 不能作 match 对象；match 分支体不能是块/return（R27）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
