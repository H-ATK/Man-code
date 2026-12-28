# B20-R31 探针（GAP-25/GL-11j 批 236）：**字符串匹配与编辑距离 II（编辑距离/通配符匹配/最长公共前缀/最长公共子串/重复子串/atoi/回文子串计数/最长回文/字符串相乘） 4 O 级**

> B20 R1–R40（2026-12-29；Lead D447 派 `b20-mainline` 接 B19 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 236（错编译检测体系化；字符串匹配与编辑距离 II（编辑距离/通配符匹配/最长公共前缀/最长公共子串/重复子串/atoi/回文子串计数/最长回文/字符串相乘） 4 O 级）**；IR-83 保持 OPEN；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| P1_edit_distance | 编辑距离：horse→ros 为 3、intention→execution 为 5 → 35 | 35 |
| P2_wildcard_match | 通配符匹配：aa/a 否、aa/* 是、cb/?a 否、adceb/*a*b 是 → 101 | 101 |
| P3_longest_common_prefix | 最长公共前缀 [flower,flow,flight] → "fl" 长 2、3 词 → 23 | 23 |
| P4_longest_common_substring | 最长公共子串 abcde / abfde → 长度 2、5 字符 → 25 | 25 |
| P5_repeated_substring | 重复子串：abab 是、aba 否、abcabcabc 是 → 101 | 101 |
| P6_atoi_sum | atoi："42"→42、"-13"→−13、"  -2 "→−2 → 和 27 | 27 |
| P7_palindrome_substrings | 回文子串计数：aaa→6、abc→3 → 63 | 63 |
| P8_longest_palindrome | 最长回文子串：babad→3、cbbd→2 → 32 | 32 |
| P9_multiply_strings | 字符串相乘 "123"×"456"=56088 → %256=24 | 24 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：Levenshtein DP 1D `prev/cur` 滚动；通配符 `*`/`?` DP（`dp[i][j]=dp[i-1][j]||dp[i][j-1]` / `dp[i-1][j-1]&&(p=='?'||s==p)`）；`[&str; N]` 逐列比较最长公共前缀；公共子串双起点延展；重复子串 `n%len==0 && s[i]==s[i%len]`；atoi 跳过空格/符号/数字累加；回文子串计数与最长回文（双起点判回文）；数字字符串解析后相乘 `%256`
- **注意**：字符串 ≤11；ASCII；未测 KMP/Z/后缀数组（B19 已覆盖）；未测超大串/性能；回文判为 O(n^3) 小规模；atoi 未测溢出/非法字符；通配符仅 `*`/`?`；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
