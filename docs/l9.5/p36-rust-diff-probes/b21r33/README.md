# B21-R33 探针（GAP-25/GL-11j 批 277）：**Boyer-Moore 字符串搜索（坏字符启发/末次出现/计数/比较次数）4 O 级**——"abc" in "xxabcxx"→3（索引+1）；"abc" in "xabx"→0；"ab" in "abc"→1；"bc" in "abc"→2；"abcd" in "abc"→0；last 'a' in "abac"→3；last 'z'→0；"aa" in "aaaa"→2；比较次数 4

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_found | `bm("xxabcxx","abc")+1` → 索引 2+1 | 3 |
| T2_not_found | `bm("xabx","abc")+1` → -1+1 | 0 |
| T3_found_start | `bm("abc","ab")+1` → 0+1 | 1 |
| T4_found_end | `bm("abc","bc")+1` → 1+1 | 2 |
| T5_pattern_longer | `bm("abc","abcd")+1` | 0 |
| T6_last_occ | `last_in("abac",'a')+1` → 2+1 | 3 |
| T7_last_occ_absent | `last_in("abc",'z')+1` | 0 |
| T8_count_pattern | `bm_count("aaaa","aa")` 非重叠 → 2 | 2 |
| T9_comparisons | bm("xxabcxx","abc") 字符比较次数 | 4 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`char_at(s, idx)`（`string_remove` 顺序丢弃 + `skip` 累加避免 W-UNUSED-VARIABLE）；`last_in(p, ch)` 末次出现；`bm` 从右向左比较 + 坏字符位移 `shift += max(1, j - last)`；`bm_count` 非重叠计数；`idx+1` 编码避免负退出码。
- **注意**：未建 256 项坏字符表（`last_in` 现算，小串）；仅 ASCII 小写；未测好后缀规则；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
