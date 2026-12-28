# B19-R11 探针（GAP-25/GL-11j 批 177）：**字符串匹配（朴素计数/str_find/str_rfind/KMP 前缀函数/KMP 搜索/Z 函数/重叠计数/最小周期/旋转判断/变位词） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 177（错编译检测体系化；字符串匹配（朴素计数/str_find/str_rfind/KMP 前缀函数/KMP 搜索/Z 函数/重叠计数/最小周期/旋转判断/变位词） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_naive_count | 朴素匹配计数 "aba" in "abababa" → 3 次、n=7 → 37 | 37 |
| M2_str_find_rfind | str_find / str_rfind "bc" in "xxabcabc" → 3 与 6 → 36 | 36 |
| M3_kmp_prefix_fn | KMP 前缀函数 "ababcabab" → pi 和 13、末值 4 → 134 | 134 |
| M4_kmp_search | KMP 搜索 "aba" in "ababaaba" → 3 次、n=8 → 38 | 38 |
| M5_z_function | Z 函数 "aabxaabx" → Z=[8,1,0,0,4,1,0,0] 和 14、z[4]=4 → 144 | 144 |
| M6_overlap_count | 重叠计数 "aa" in "aaaaa" → 4 次、n=5 → 45 | 45 |
| M7_min_period | 最小周期：ababab→2、abcabcabc→3 → 23 | 23 |
| M8_rotation_check | 旋转判断：abcde 是 cdeab 的旋转；不是 abced 的旋转 → 11 | 11 |
| M9_anagram_pairs | 变位词 3 对（listen/silent 是；abc/abd 否；aab/aba 是）→ 21 | 21 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`&s[i..i+1usize]` 单字符切片 + `str_eq` 比较（KMP/Z 前缀函数）；`str_find(a, pat)` → 首下标或 -1；`str_rfind`；`str_contains`；朴素 `&s[i..i+m]` 切片比较；`&mut [i64]` pi 数组；最小周期 `n % p == 0` + `s[i] == s[i % p]`；旋转用 `str_find(doubled, a) >= 0`；变位词 `Vec<char>` + `vec_sort` + 下标比较
- **注意**：ASCII/字节级；串长 ≤10；未测多字节 UTF-8；未测空模式；KMP 用小 pi 数组（8）；变位词限小写字母；未测多模式/大文本
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
