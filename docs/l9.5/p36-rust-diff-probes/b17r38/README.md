# B17-R38 探针（GAP-25/GL-11j 批 126）：**if / else-if 链 + 嵌套条件 + 短路布尔 4 O 级**——85 分等级链→3；`else` 单分支→2；嵌套 if→3；**短路守卫 `i < 2 && v[i as usize] > 0`（i=5，不 trap）→9**；函数 grade 链在循环中→6；`!ok`→7；比较链 a==b→2；while+if/else 累加→33；5 层 else-if 链→55

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十八轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 126（错编译检测体系化；if/else-if 链 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| I1_else_if_chain | score=85：>=90→4 / >=80→3 / >=70→2 / else→1 | 3 |
| I2_else_only | x=-3：`if x>0 {r=1} else {r=2}` | 2 |
| I3_nested_if | a=1,b=2 嵌套 if → 3 | 3 |
| I4_short_circuit_guard | `i<2 && v[i as usize]>0`，i=5 越界下标**不被求值** → else 9 | 9 |
| I5_chain_in_loop | grade 链在 while 中：50→0，70→2，90→4 → 6 | 6 |
| I6_not_if | `!ok`（false）→ 7 | 7 |
| I7_compare_chain | a=3,b=3：`<`→1 / `==`→2 / else→3 | 2 |
| I8_while_if_accum | while 0..5：偶 +10（3 次）奇 +1（2 次）→ 33（注 0,2,4→30 + 1,3→2） | 33 |
| I9_deep_chain | 5 层 else-if 链 x=5 → 55 | 55 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`if/else if/else` 语句链（**赋值 + 末尾 `return` 形式**）；嵌套 if；`&&`/`||` 短路（越界下标在 `i<2 && v[i]` 中不被求值 → 不 trap）；`!ok`；比较链；while 内 if/else；5 层 else-if。
- **（旧已知，B13/B15 已录）限制**：**`if/else if/else` 各分支直接 `return` → E-MISSING-RETURN**（「函数 main 声明了返回类型，但没有 return」；须改赋值+末尾 `return` —— 本轮探针即用该形式；语法/检查保守，非错编译）。
- 另验：`if a > 0 && (b == 0 || c == 1)`（含括号 `||` 嵌在 `&&`）→ 5。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
