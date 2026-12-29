# B21-R7 探针（GAP-25/GL-11j 批 251）：**多模式匹配与前缀函数 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 251（错编译检测体系化；多模式匹配与前缀函数 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_prefix_function | KMP 前缀函数：ababaca → pi=[0,0,1,2,3,0,1] → pi[4]*10+pi[6]=31 | 31 |
| T2_kmp_count | KMP 搜索：abababacaba 中 aba 重叠出现 4 次 → 4*10+4=44 | 44 |
| T3_multi_pattern_count | 多模式计数 he/she/his/hers × ushers → he@2、she@1、hers@2 → 3 命中 → 3*10+4=34 | 34 |
| T4_first_last_position | 首末位置：bc/cd/de 在 abcde → first 1、last 3、count 3 → 1*100+3*10+3=133 | 133 |
| T5_overlap_count | 重叠计数：aaaaa 中 aa 重叠出现 4 次 → 4*10+4=44 | 44 |
| T6_longest_match | 最长匹配：a/abc/bcde 对 abcde → 最长 4、命中模式 3 → 4*10+3=43 | 43 |
| T7_dedupe_patterns | 去重模式：ab、ab、abc、b 对 abc → distinct 3、raw 4 → 3*10+4=34 | 34 |
| T8_no_match | 无匹配：xy/zz/qq 对 abcabc → 命中 0 → 0*10+6=6 | 6 |
| T9_weighted_positions | 命中×位置：ab/ba/aba 对 ababa → 总 6 次、起点和 8 → 6*10+8=68 | 68 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：KMP 前缀函数 pi（含回溯）；KMP 搜索计数（重叠、失配回退）；朴素多模式 `at`/`occ`（ASCII 整数码）；多模式首末命中位置；重叠出现计数；最长命中模式；重复模式去重（eqp 比较）；无匹配路径；命中次数×起点和加权
- **注意**：字符为 ASCII 整数码、文本 ≤11、模式 ≤4 个；未测 Aho-Corasick 失配自动机/Trie 多模式；未测 Unicode/大小写无关；未测大文本/多模式性能；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
