# B17-R33 探针（GAP-25/GL-11j 批 122）：**String 算法（构建/反转/回文/替换/插入删除）4 O 级**——循环 push_char + push_str 构建后 reverse 比较（1）、回文 racecar（1）、`string_pop` 计数 'a'（3）、`string_replace("banana","a","o")` 比较 bonono（1）、push_str 拼接（1）、insert/remove 后 char 校验（2）、reverse 两次还原（1）、truncate+push_char（1）、pop 全部并计 'a'（4+10=14）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十三轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 122（错编译检测体系化；String 算法 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_build_reverse | 循环 push_char 'a'×5 + push_str "bc" → reverse 比较 "cbaaaaa" | 1 |
| T2_palindrome | "racecar" reverse 后 `string_eq` | 1 |
| T3_count_a | `store="banana"`；pop 计数 'a' | 3 |
| T4_replace | `string_replace(&s,"a","o")` → "bonono" | 1 |
| T5_push_str | "ab" + "cd" → "abcd" | 1 |
| T6_insert_remove | insert 'b' → remove 返回 'b' → len 2 | 2 |
| T7_reverse_twice | reverse 两次还原 "hello" | 1 |
| T8_trunc_push | "abcdef" truncate 3 + push_char 'X' → "abcX" | 1 |
| T9_pop_count | pop 全部（4）+ 'a' 命中 +10 | 14 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：循环 `string_push_char`/`string_push_str` 构建；`string_reverse(&s)`；`string_eq(String, String)`；`string_pop(s)` 返回 char（须使用，否则 W-UNUSED-VARIABLE）；`string_replace(&s, from, to)`；`string_insert(s,i,char)`/`string_remove(s,i)->char`；`string_truncate`；`string_len`（u64，与 usize 比较）。
- **注意**：`string_pop`/`string_remove` 的返回值须被使用（否则警告 `W-UNUSED-VARIABLE`）；`string_len(s) > 0usize` 为 usize 比较。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
