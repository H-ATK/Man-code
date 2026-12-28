# B19-R25 探针（GAP-25/GL-11j 批 191）：**字符分类与统计（类别计数/数字和/ASCII 校验/忽略大小写回文/元音辅音/空白裁剪/词数/相邻重复/最大频次） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 191（错编译检测体系化；字符分类与统计（类别计数/数字和/ASCII 校验/忽略大小写回文/元音辅音/空白裁剪/词数/相邻重复/最大频次） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| C1_class_counts | 类别计数 "aB3 !z9"：大1、小2、数2、空1、其他1 → 大*100+小*10+数=122 | 122 |
| C2_digit_sum | 数字和 "a12b34" → 1+2+3+4=10、4 个数字 → 104 | 104 |
| C3_ascii_sum | ASCII 校验和 "abc" → 97+98+99=294，%256 → 38 | 38 |
| C4_ci_palindrome | 忽略大小写回文："RaceCar" 是、"hello" 否 → 11 | 11 |
| C5_vowels_consonants | 元音/辅音 "AEIOUxyz" → 元音 5、辅音 3 → 53 | 53 |
| C6_trim_space_counts | 空白统计 "  ab c  "：前导 2、尾随 2、内部 1 → 221 | 221 |
| C7_word_count | 词数 "a bc def  ghi" → 4 词、非空字符 9 → 49 | 49 |
| C8_adjacent_repeats | 相邻重复 "aabbccd" → 3 对、长度 7 → 37 | 37 |
| C9_max_char_frequency | 最大字符频次 "abracadabra" → 众数次数 5、不同字符 5 → 55 | 55 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`string_pop` 扫描 `char`；`c as i64`（char→i64 允许；**i64 as char 不允许 E-CAST-INVALID**）；大小写折叠用整数比较（`c as i64 + 32`）；`c >= 'A' && c <= 'Z'`；空白/标点分类；`[i64; 26]` 字符频次（`c as i64 - 97`）；左右扫描首尾空白；相邻字符比较（run 计数）；`continue`/`break`
- **注意**：ASCII 仅；字符串小样例（≤11 字符）；未测多字节 UTF-8/Unicode 大小写；不做字符构造（`i64 as char` 不支持）；未测正则/分词标点边界
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
