# B22-R1 探针（GAP-25/GL-11j 批 285）：**Wordle 猜词反馈（绿/黄/灰 + 重复字母计数）4 O 级**——答案 "crane"：猜 "crane" → 5 绿；猜 "bumpy" → 5 灰；猜 "nacre" → 1 绿 4 黄；猜 "trace" → 3 绿 1 黄 1 灰；猜 "eerie" → 1 绿 1 黄 3 灰；得分 3G+Y：nacre 7 / crane 15 / eerie 4

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_greens_exact | guess "crane" = answer → greens | 5 |
| T2_grays_unrelated | guess "bumpy" → grays | 5 |
| T3_greens_nacre | guess "nacre" → greens | 1 |
| T4_yellows_nacre | guess "nacre" → yellows | 4 |
| T5_greens_trace | guess "trace" → greens | 3 |
| T6_grays_trace | guess "trace" → grays | 1 |
| T7_score_nacre | 3G+Y = 3·1+4 | 7 |
| T8_score_exact | 3·5+0 | 15 |
| T9_score_eerie | "eerie"：1 绿 1 黄 3 灰 → 4 | 4 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`fb(ans,guess)` 返回 `g*100+y*10+gray` 编码；`[i64; 5]` 字符码数组；`used[5]` 标记；先标绿（精确位）再对非绿位在剩余 answer 中查黄（重复字母只匹配一次）；`string_remove` 逐字符取码。
- **注意**：仅 5 字母小写 ASCII；硬编码答案 "crane"；`fb` 内部先绿后黄（未用 26 槽频次表但逻辑等价小串）；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
