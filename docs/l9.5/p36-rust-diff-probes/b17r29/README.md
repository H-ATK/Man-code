# B17-R29 探针（GAP-25/GL-11j 批 118）：**`str_*` 搜索/裁剪 4 O 级**——`str_find("hello world","wor")`（6）、`str_rfind("ababa","ba")`（3）、`str_contains("hello","ell")`（1）、`str_starts_with("hello","he")`（1）、`str_ends_with("hello","lo")`（1）、`str_find("abc","z")`=-1 +10（9）、`str_find/rfind("abcabc","bc")`=1/4 → 14、`str_eq(str_trim("  xy  "),"xy")`（1）、`!str_contains("abc","z")`（5）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第二十九轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 118（错编译检测体系化；str 搜索/裁剪 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| F1_find | `str_find("hello world", "wor")` | 6 |
| F2_rfind | `str_rfind("ababa", "ba")` | 3 |
| F3_contains | `str_contains("hello", "ell")` → 1 | 1 |
| F4_starts | `str_starts_with("hello", "he")` → 1 | 1 |
| F5_ends | `str_ends_with("hello", "lo")` → 1 | 1 |
| F6_neg | `str_find("abc", "z")` = -1 → +10 | 9 |
| F8_find2 | `find("abcabc","bc")*10 + rfind` = 1*10+4 | 14 |
| F9_trim_eq | `str_eq(str_trim("  xy  "), "xy")` → 1 | 1 |
| F10_not_contains | `!str_contains("abc", "z")` → 5 | 5 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。另验：`str_trim(" \t ab \n")` 去空白后 `str_eq(...,"ab")`→1；`str_rfind("abc","z")+10`→9。
- **可用**：`str_find(hay, needle) -> i64`（未找到 -1）；`str_rfind`（最后一次匹配的字节下标）；`str_contains`/`str_starts_with`/`str_ends_with`（bool）；`str_trim(&str) -> &str`（去两端 ASCII 空白）；`str_eq(&str, &str) -> bool`；`!` 对 bool 取反。
- **限制记录**：**`str_len` 函数不存在** → **E-RESOLVE-UNDEFINED**（「找不到函数 `str_len`」；String 用 `string_len`，&str 比较用 `str_eq`；&str 长度未测到可用 builtin）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
