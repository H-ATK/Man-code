# B15-R19 探针（GAP-25/GL-11j 批 66）：控制流组合 4 O 级——while+continue 奇数和（25）、loop+break（10）、嵌套 for 搜索+break（13）、for+break（15）、嵌套 while+break（6）、循环内 early return（5）、for+continue 3 的倍数（18）、嵌套 while+continue+break（8）、while && 复合条件（21）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 66（错编译检测体系化；控制流组合 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| C1_while_continue | 1..10 奇数和（continue 跳偶数） | 25 |
| C2_loop_break | loop 累计 1..4 到 i==5 break | 10 |
| C3_nested_for_search | i*4+j==7 → i=1,j=3 → 13（内层 break） | 13 |
| C4_for_break | for 0..10，i==6 break | 15 |
| C5_nested_while_break | 3×每轮 2 次（j==2 break） | 6 |
| C6_early_return | f(10): 首个 i*i>20 → i=5 | 5 |
| C8_for_continue | 0..10 中 3 的倍数 0+3+6+9 | 18 |
| C9_nested_while_continue | 4×每轮 2 次（j==2 continue; j==4 break） | 8 |
| C10_while_and | while i<10 && s<20：1..6 和 | 21 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **不支持（记录）**：`if` 作为表达式（`let x = if b { 10 } else { 20 }`）→ E-PARSE-EXPR（`if` 仅语句/块；需用 `let mut x = …; if b { x = 10 } else { x = 20 }`）。
- **⚠ 瞬态 rc=1 复现（非错编译；不登记 FN）**：C9 首次探测在 `-O2` 返回 1；**复跑 `-O0/-O1/-O2/-O3/-Os` 各 4 次全部 8、stderr 空** → 判定瞬态（同 R2 `-Os` 一次 rc=1、R18 `lld-link permission denied`；均系 `--run` 临时构建/链接失败，非 miscompile）。**累计 3 次瞬态类同观测**；后续 probe 已捕获 stderr 以区分。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
