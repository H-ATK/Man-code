# B20-R7 探针（GAP-25/GL-11j 批 212）：**字典树 Trie（插入查询/前缀计数/最长公共前缀/节点数/单词拆分/二进制异或/删除/字典序/最小前缀替换） 4 O 级**

> B20 R1–R40（2026-12-29；Lead D447 派 `b20-mainline` 接 B19 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 212（错编译检测体系化；字典树 Trie（插入查询/前缀计数/最长公共前缀/节点数/单词拆分/二进制异或/删除/字典序/最小前缀替换） 4 O 级）**；IR-83 保持 OPEN；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_insert_query | Trie 插入 cat/car/dog/do，查询 cat/can/do/dog → 命中 3/4 → 34 | 34 |
| T2_prefix_count | Trie 前缀计数 apple/app/apricot/banana/band/bandit：app=2 ban=3 band=2 x=0 → 和 7、命中 3 → 73 | 73 |
| T3_longest_common_prefix | 最长公共前缀 [flower,flow,flight] → "fl" 长 2、3 词 → 23 | 23 |
| T4_node_count | Trie 插入 cat/car/dog → 非根节点 7（含根 8）、单词 3 → 73 | 73 |
| T5_word_break | Trie/DP 单词拆分 "applepenapple" + [apple,pen] → 可拆（dp[13]=1）、长 13 → 23 | 23 |
| T6_binary_trie_xor | 5 位二进制 Trie 最大异或 [3,10,5,25,2,8] → 5^25=28 | 28 |
| T7_delete | Trie 插入 cat/car/dog 后删除 car：命中 2/3、删除成功 1 → 21 | 21 |
| T8_lexicographic | Trie 字典序 DFS [abc,ab,ac,b] → ab,abc,ac,b；加权和 18、4 词 → 184 | 184 |
| T9_min_prefix_replace | Trie 最小前缀替换 roots cat/bat/rat：7 词中替换 3 个（cattle→cat、rattled→rat、battery→bat），前缀长和 9 → 39 | 39 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：手写 Trie：`first/nxt/cd/term` 兄弟链表（`nodes=0` 为根、0 为无子）；`string_from` + `string_remove(s,0)` + `char as i64` 正向取字符；逐字符查子节点；前缀计数 DFS `count_sub`；`str_eq(&s[i..i+1],...)` 求 LCP；Trie+DP 单词拆分；5 位二进制 Trie 求最大异或（`c0/c1`）；删除=清 `term`；字典序 DFS（a/b/c 三字母 `ch[node*3+c]`）；最小前缀替换（沿 Trie 找首个 terminal）
- **注意**：单词短（≤7 字符）、节点 ≤32；字母表小写；未测 Unicode/UTF-8 多字节；未测压缩 Trie/大量词；二进制 Trie 仅 5 位（数值 <32）；删除未剪枝；T9 仅 3 个 root；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
