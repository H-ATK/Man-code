# B15-R38 探针（GAP-25/GL-11j 批 83）：`str_*` 谓词 + String/Vec 容量操作 4 O 级——`str_contains`（1）、`str_starts_with`（1）、`str_ends_with`（1）、`str_contains` 假（1）、`str_starts_with` 假（1）、`str_ends_with` 假（1）、`string_push_char`+len（4）、`string_reserve`+`string_push_str`（5）、`vec_drain(0,2)` 后 len（1）；`string_try_reserve`→bool 另验（1）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 83（错编译检测体系化；str 谓词/String 容量/vec_drain 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_str_contains | "hello world" 含 "wor" → 1 | 1 |
| T2_str_starts | "hello" 以 "he" 开头 → 1 | 1 |
| T3_str_ends | "hello" 以 "lo" 结尾 → 1 | 1 |
| T4_str_contains_false | "hello" 不含 "xyz" → 1 | 1 |
| T5_str_starts_false | "hello" 不以 "lo" 开头 → 1 | 1 |
| T6_str_ends_false | "hello" 不以 "he" 结尾 → 1 | 1 |
| T7c_push_char | "abc" push_char 'd' → len 4 | 4 |
| T8b_string_reserve | reserve(10u64) + push_str "de" → len 5 | 5 |
| T9c_vec_drain | [1,2,3] drain(0usize,2usize) → len 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`str_contains`/`str_starts_with`/`str_ends_with`（返回 bool）；`string_push_char(s, 'd')`（**返回 `()`**）；`string_reserve(s, u64)`；`vec_drain(v, usize, usize)`（start/end 为 **usize**；返回 `()`；len 3→1）；`string_try_reserve(s, 10u64)` → **bool**（另验 1；未入 9 形）。
- **签名/类型记录（探针实测）**：`string_len` 返回 **u64**（需 `as i64`）；`string_reserve`/`string_try_reserve` 第二参 **u64**；`vec_drain` 的 start/end 需 **usize**（用 i64 → E-TYPE-MISMATCH：`vec_drain 的起始下标需要 u64`）；`string_push_char` 返回 `()`；`string_try_reserve` 返回值必须使用（否则 E-UNUSED-RESULT；返回 bool）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
