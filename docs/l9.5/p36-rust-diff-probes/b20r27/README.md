# B20-R27 探针（GAP-25/GL-11j 批 232）：**字符串格式化 II（表格对齐 pad/千分位/模板替换/分隔连接/压缩空白/回文排列/行程解码/相邻去重/旋转查找） 4 O 级**

> B20 R1–R40（2026-12-29；Lead D447 派 `b20-mainline` 接 B19 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 232（错编译检测体系化；字符串格式化 II（表格对齐 pad/千分位/模板替换/分隔连接/压缩空白/回文排列/行程解码/相邻去重/旋转查找） 4 O 级）**；IR-83 保持 OPEN；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| S1_table_padding | 表格对齐（列宽 4/8/4；3 行 9 格）pad 总和 26 → 26 | 26 |
| S2_thousands | 千分位 12345678 → 12,345,678：2 逗号、8 位 → 28 | 28 |
| S3_template_replace | 模板替换 "hello NAME, you are AGE" → "hello Man, you are 20" 相等 → 31 | 31 |
| S4_split_join | 分隔连接 "a,b,c,d" → "a|b|c|d" 长 7、4 段 → 74 | 74 |
| S5_collapse_spaces | 压缩空白 "  hello   world  " → "hello world" 长 11、2 词 → 112 | 112 |
| S6_palindrome_permutation | 回文排列：aab 可、abc 否、aabb 可 → 101 | 101 |
| S7_rle_decode | 行程解码 a2b3 → aabbb 长 5、2 段 → 52 | 52 |
| S8_adjacent_dedupe | 相邻去重 abbaca → ca（2 字符）、6 输入 → 26 | 26 |
| S9_rotation_find | 旋转串：cdeab 在 abcdeabcde 位置 2；abced 找不到(−1) → 2*10+0=20 | 20 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：列宽 pad 计数 `width-len`；千分位 `commas=(digits-1)/3`；`string_replace(&src, from, to)` 链式模板替换 + `string_eq_str` 断言；`string_from("")` + `string_push_char` 构造输出；逐字符替换 `,`→`|` 并计段；压缩空白（前导/尾随/多空格折叠）；`[i64;128]` 频次 + 奇频 ≤1 判回文排列；`a2b3` 行程解码（`char as i64 - 48` 计数）；栈去相邻重复；`str_find` 旋转串查找
- **注意**：短 ASCII 文本；未测 Unicode 宽度/多字节；未测格式说明符宽度/精度；未测 CSV 转义；千分位仅正数；模板仅字面替换；未测大字符串性能；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
