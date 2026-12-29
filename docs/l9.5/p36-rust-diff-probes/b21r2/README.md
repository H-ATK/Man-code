# B21-R2 探针（GAP-25/GL-11j 批 246）：**正则表达式与通配符匹配 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 246（错编译检测体系化；正则表达式与通配符匹配 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_wildcard_star_dp | 通配 '*' DP：a*b 对 aaab → 匹配 → 10+4=14 | 14 |
| T2_single_char_question | 单字符 '?'：a?c 对 abc→匹配、ac→长度不符 → 1*10+3=13 | 13 |
| T3_char_class | 字符类 [abc]d 对 ad、bd、ed → 命中 2/3 → 2*100+3=203 | 203 |
| T4_dot_star_regex | 正则 '.'/'*'：a.*c 对 abbbc→1、abbb→0 → 1*10+5=15 | 15 |
| T5_anchors_start_end | 锚点 ^/$：^ab 对 abc、ab$ 对 cab → 2 命中 → 2*10+3=23 | 23 |
| T6_case_insensitive | 大小写忽略 he*lo 对 HELLO→1、hello!→0 → 1*10+0*100+2=12 | 12 |
| T7_multi_pattern_count | 多模式计数 a?c、*b*、x × abc、xbc → 3 命中 → 3*10+2=32 | 32 |
| T8_escaped_literal | 转义字面 \*：a\*b 对 a*b→1、aab→0、aaab→0 → 1*10+3=13 | 13 |
| T9_substring_wildcard | 子串通配 b*c 在 abbc 的起点 → i=1、2 命中 → 2*10+4=24 | 24 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：通配 '*' DP（匹配任意序列）；'?' 单字符；字符类 [abc] 扫描；LeetCode 式 '.'+'*' 递归（零次/一次继续）；^/$ 锚点（startsWith/endsWith）；大小写折叠（ASCII 大写→小写）；多模式×多文本计数；反斜杠转义字面量；子串起点通配计数
- **注意**：字符为 ASCII 整数码；模式/文本长度 ≤6；未测 UTF-8/非 ASCII/字符类范围 [a-z]/取反 [^a]/分组/或/花括号量词；未测回溯爆炸/长文本性能；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
