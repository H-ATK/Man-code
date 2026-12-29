# B23-R2 探针（GAP-25/GL-11j 批 326）：**后缀自动机 SAM（扩展/克隆/链接/状态数/不同子串数/转移数）4 O 级**——"ababa"：状态 6、不同子串 9、转移 6；"abbb"：状态 7、不同子串 7、克隆 2、末态 len 4、转移 7、末态 link 6

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_states_ababa | 状态 6 | 6 |
| T2_distinct_ababa | 不同子串 9 | 9 |
| T3_trans_ababa | 转移 6 | 6 |
| T4_states_abbb | 状态 7 | 7 |
| T5_distinct_abbb | 不同子串 7 | 7 |
| T6_clones_abbb | 克隆 2 | 2 |
| T7_len_last_abbb | 末态 len 4 | 4 |
| T8_trans_abbb | 转移 7 | 7 |
| T9_link_last_abbb | 末态 link 6 | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`sam(t,n)` 返回 `[states, distinct, trans, clones, len_last, link_last]`；数组 `nxt[64×2]`（字母 0/1，stride=2）、`ln[64]`、`link[64]`（−1 哨兵，循环写 −1）；标准扩展：`while p!=-1 && nxt==-1` 填 cur → p==−1 则 link=0 → else q：`len[p]+1==len[q]` 直链；否则 **clone** 复制 nxt、改 link、`while p!=-1 && nxt[p][c]==q` 改指 clone；不同子串 `Σ(ln[v]−ln[link[v]])`；转移计数。
- **注意**：仅 2 字母/短串 "ababa"(5)、"abbb"(4)；固定数组 64 态上限；未测多字母/最长重复子串/匹配；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
