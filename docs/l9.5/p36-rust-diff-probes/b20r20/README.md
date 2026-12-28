# B20-R20 探针（GAP-25/GL-11j 批 225）：**文本排版与统计（贪心折行/右对齐/词频 Top/词长统计/大小写统计/缩进/中位数均值/居中/字符直方图） 4 O 级**

> B20 R1–R40（2026-12-29；Lead D447 派 `b20-mainline` 接 B19 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 225（错编译检测体系化；文本排版与统计（贪心折行/右对齐/词频 Top/词长统计/大小写统计/缩进/中位数均值/居中/字符直方图） 4 O 级）**；IR-83 保持 OPEN；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_word_wrap | 贪心折行（宽 16）"the quick brown fox jumps over the lazy dog" → 3 行、9 词 → 39 | 39 |
| W2_right_align | 右对齐宽 8：abc→5、hello→3、hi→6 个空格 → 和 14 | 14 |
| W3_word_freq | 词频 [a,b,a,c,b,a] → 最高频 3（a）、不同词 3 → 33 | 33 |
| W4_word_lengths | 词长 "the quick brown fox jumps" → 均值 4、最长 5、最短 3 → (4*100+5*10+3)%256=197 | 197 |
| W5_case_count | 大小写统计 "Hello World Man" → 大写 3、小写 10 → 40 | 40 |
| W6_indentation | 缩进统计 "  a\n    b\nc" → 缩进和 6、最大 4 → 64 | 64 |
| W7_median_mean | 有序分数 [15,20,35,40,50] → 中位数 35、均值 32 → 382%256=126 | 126 |
| W8_center_text | 居中宽 10：abc/hi/hello → 左 pad 总 9、右 pad 总 11 → 101 | 101 |
| W9_char_histogram | 字符直方图 "mississippi"：i 4、s 4、p 2、m 1 → 最多 4、不同 4 → 44 | 44 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`[&str; N]` 词数组 + `string_from`/`string_len` 取词长；贪心折行（`cur+1+len<=W` 否则换行）；右对齐补空格计数；`HashMap<i64,i64>` + `hashmap_keys` 词频（首字符 `char as i64` 作键）；词长 min/max/均值；大小写区间计数（65–90 / 97–122）；逐行缩进统计（行首空格、`\n` 换行）；有序分数中位数/均值；居中 `(W-len)/2` 左右 pad；`[i64;128]` 字符频次直方图
- **注意**：文本短（≤32 字符）、ASCII；未测多字节 UTF-8/中文宽度；未测两端对齐/连字符断词；词频键用首字符（重复词才同键）；直方图仅小写；未测制表符；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
