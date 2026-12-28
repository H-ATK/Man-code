# B17-R37 探针（GAP-25/GL-11j 批 125）：**整数 `match` 分派（字面量臂/负值/取模分派/10 臂/表达式/兜底/布尔/函数/嵌套）4 O 级**——`match 2`→30；`match -1`→7；while 1..=15 取模分派→53（3 的倍数×10 + 5 的倍数×1）；10 臂→8；`match x*2`→2；`_` 兜底→42；bool match（带 `_`）→11；函数内 match 循环→132；嵌套 match→3

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十七轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 125（错编译检测体系化；整数 match 分派 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_match_literal | `match 2` → 30 | 30 |
| M2_match_negative | `match -1 { -1 => 7, _ => 0 }` | 7 |
| M3_fizz_dispatch | 1..=15 取模分派：3 倍数×10（50）+ 5 倍数×1（3） | 53 |
| M4_match_ten_arms | 10 臂 + `_`；x=7 → 8 | 8 |
| M5_match_expr | `match x*2 { 6 => 2 }` | 2 |
| M6_match_fallback | x=100 → `_` 42 | 42 |
| M7_match_bool | `match 4>3 { true=>11, false=>22, _=>0 }` | 11 |
| M8_match_fn | 函数内 match 循环 0..3：100+200+300+300=900 %256 | 132 |
| M9_nested_match | 嵌套 match（x=1,y=0 → 3） | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：i64 字面量臂 + `_` 兜底；**负字面量模式** `-1 => …`；取模分派（`match n % 3 { 0 => … }`）；10 臂；`match x*2` 表达式 scrutinee；bool match（须带 `_`）；函数内 match；**嵌套 match**（臂体为 match 表达式）。
- **限制记录**：
  - **bool match 无 `_`** → **E-MATCH-NON-EXHAUSTIVE**（「match 的字面量模式必须带 `_ => ...` 兜底（整数/char 无法静态穷举；bool 也先要求 `_`）」）。
  - **元组模式** `match (a,b) { (0,0) => … }` → **E-PARSE-TOKEN**（match 模式不支持元组模式；须用绑定后 if 比较或拆分）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
