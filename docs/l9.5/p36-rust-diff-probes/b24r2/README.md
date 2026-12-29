# B24-R2 探针（GAP-25/GL-11j 批 366）：**倒排索引（词项/文档位掩码 posting/AND 查询/首命中/popcount）4 O 级**——3 文档 5 词项：the=3、cat=5、sat=3、dog=6、and=4；posting 数 cat 2/the 2； AND cat&dog=1、the&sat=2、cat&sat=1；cat 首命中 0；总 posting 9

> **B24（2026-12-29 起；GL-11j/GAP-25 批 365 起；外部主线 AI 唯一 core writer；D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；用户指令 2026-12-29 “重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_terms | 5 | 5 |
| T2_docs | 3 | 3 |
| T3_post_cat | 2 | 2 |
| T4_post_the | 2 | 2 |
| T5_and_cat_dog | 1 | 1 |
| T6_and_the_sat | 2 | 2 |
| T7_and_cat_sat | 1 | 1 |
| T8_first_post_cat | 0 | 0 |
| T9_total_postings | 9 | 9 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：文档 D0="the cat sat"、D1="the dog sat"、D2="cat and dog"；词项位掩码 `masks[5]`=[3(the),5(cat),3(sat),6(dog),4(and)]；`pc(m)` 循环 `m%2` 计数后 `m/=2`；AND 查询 = `pc(m1 & m2)`；`firstbit(m)` 按位找首个 1（逐位 1<<i 用乘 2 累）；总 posting = Σ pc。
- **注意**：仅 3 文档 5 词项；位掩码限 ≤64 文档；未测分词/停用词/stemming/TF-IDF/OR 查询/排序；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
