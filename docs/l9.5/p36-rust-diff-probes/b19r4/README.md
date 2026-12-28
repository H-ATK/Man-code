# B19-R4 探针（GAP-25/GL-11j 批 170）：**字符串分词与词处理（词数/元音计数/首字母前缀/反序词/词长统计/回文词/公共前缀/字符计数/词频/字符分类） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 170（错编译检测体系化；字符串分词与词处理（词数/元音计数/首字母前缀/反序词/词长统计/回文词/公共前缀/字符计数/词频/字符分类） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_word_count_vowels | 词数/元音数（"the quick brown fox jumps"）→ 5*10+6=56 | 56 |
| T2_word_starts_with | 首字母查询（"alpha beta gamma delta apple"）：a 开头 2、b 开头 1 → 21 | 21 |
| T3_reverse_word_order | 反序词（"one two three" → "three two one"）比较相等 → 31 | 31 |
| T4_word_length_stats | 词长统计（"red green blue"）：和 12、最长 5 → 12*10+5=125 | 125 |
| T5_palindrome_words | 回文词计数（level/civic/hello/noon/world）→ 3 个回文、5 词 → 35 | 35 |
| T6_longest_common_prefix | 最长公共前缀（flower/flow/flight）→ 前缀长 2、3 词 → 23 | 23 |
| T7_count_letters | 字符计数（"banana"：a=3、n=2）→ 32 | 32 |
| T8_word_frequency | 词频（go/stop/go/go/stop/up）：众数 3、不同词 3 → 33 | 33 |
| T9_char_classes | 字符分类（"Ab3xY9!"）：大写 2、小写 2、数字 2 → 222 | 222 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`string_pop(s)` 逐字符扫描（`let mut s`）；`string_len(s)`；`string_from(&str)`；`string_push_char`；`string_reverse(&s)` 返回新 String；`string_eq(String,String)`；`str_eq(&String,&str)` / `str_eq(&str,&str)`；`&str` 数组 + `for w in words`；`str_find(word, prefix) == 0` 判前缀；`first[0..l]` 字节切片；`char` 比较（`'A'..'Z'`/`'a'..'z'`/`'0'..'9'`）
- **注意**：ASCII 仅（未测多字节 UTF-8）；单词以单个空格分隔（未测多空格/标点）；词频用 `&str` 数组 O(n²)（未用 HashMap）；字符串切片按字节；未测空串分词
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
