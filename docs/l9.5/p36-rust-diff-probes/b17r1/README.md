# B17-R1 探针（GAP-25/GL-11j 批 90；**B17 首轮**）：**String 循环构建 + 变更 4 O 级**——循环 push_str（8）、循环 push_char（5）、构建后 reverse+eq（1）、构建后 eq（1）、truncate（2）、remove+len（3）、insert+len（5）、pop+char eq（12）、交替 0/1 构建+eq（1）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 后按用户指示暂停）→ **用户 21:45 指示继续并重新开 40 轮：B17（2026-12-29；B17 首轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 90（错编译检测体系化；String 循环构建/变更 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| S1_loop_pushstr | 循环 4× push_str "ab" → len 8 | 8 |
| S2_loop_pushchar | 循环 5× push_char 'x' → len 5 | 5 |
| S3b_reverse_built | 构建 "aaaaa"；`string_reverse(&s)`；`string_eq(r, string_from("aaaaa"))` → 1 | 1 |
| S4b_eq_built | 循环 3× "ab" → "ababab"；`string_eq(s, string_from("ababab"))` → 1 | 1 |
| S5b_truncate_built | 4×'z' → `string_truncate(s, 2u64)` → len 2 | 2 |
| S6b_remove_built | "abcd" → `let _d: char = string_remove(s, 1usize)` → len 3 | 3 |
| S7b_insert_built | "abcd" → `string_insert(s, 1u64, 'X')` → len 5 | 5 |
| S8b_pop_built | "abc" → `let c: char = string_pop(s)`；c=='c' → len 2 + 10 | 12 |
| S9b_alternate_build | 循环交替 push '0'/'1' → "010101" → eq → 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：循环 `string_push_str`/`string_push_char` 构建；`string_eq(a, b)`（两参均 **String**；需 `string_from`）；`string_reverse(&s)`（参 **&str**；返回 String）；`string_truncate(s, u64)`；`string_remove(s, usize)` 返回 **char**（须绑定，如 `let _d: char`）；`string_insert(s, u64, char)`；`string_pop` 返回 char（须使用/比较）。
- **签名/类型记录（探针实测）**：`string_eq` 参必须 String（传 &str → E-TYPE-MISMATCH）；`string_reverse` 参需 `&str`（传 String → E-TYPE-MISMATCH）；`string_truncate` 新长度 u64；`string_remove` 位置 u64/usize（字节下标）；`string_insert` 位置 u64、第三参 char；`string_remove` 返回值必须使用（否则 E-UNUSED-RESULT）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
