# B17-R10 探针（GAP-25/GL-11j 批 99）：**char 处理 4 O 级**——`match c { 'a'=>1, 'b'=>2, _=>0 }`（1）、`'a' < 'b'`（1）、`string_pop` → match 'c'（10）、push_char 'q' → pop → match（7）、`c == 'z'` if（1）、tuple `(char,i64)` → `t.0 == 'x'`（5）、struct `Tag{c,n}` 字段 match（3）、`c != 'n'`（2）、`c >= 'a'`（1）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 99（错编译检测体系化；char 处理 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| C1_match_char_a | `match c` 'a'→1 | 1 |
| C2_char_cmp | `'a' < 'b'` → 1 | 1 |
| C3_pop_match | "abc" → `string_pop` → 'c' → 10 | 10 |
| C4_push_char_match | push_char 'q' → pop → match → 7 | 7 |
| C5_char_if | `c == 'z'` → 1 | 1 |
| C6_char_tuple | `(char,i64)` 字段 → `t.0 == 'x'` → t.1=5 | 5 |
| C7_char_struct | `Tag{c,n}` `g.c` match → g.n=3 | 3 |
| C8_char_ne | `c != 'n'` → 2 | 2 |
| C9_char_ge | `c >= 'a'` → 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`match` on `char`（字面量臂 + `_` 兜底；C1/C3/C4/C7）；char 比较 `<`/`==`/`!=`/`>=`；`string_pop`/`string_push_char` 的 char 结果；tuple 的 char 字段；struct 的 char 字段。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
