# B23-R26 探针（GAP-25/GL-11j 批 350）：**回文自动机 Eertree（奇偶根/后缀链/转移/出现次数传播/不同回文数）4 O 级**——"ababa"：状态 7、不同回文 5、末最长后缀 5、回文子串总数 9、末态 link 长 3；"abba"：状态 6、不同回文 4、末最长后缀 4、总数 6

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；用户指令 2026-12-29 “重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_states_ababa | 状态 7 | 7 |
| T2_distinct_ababa | 不同回文 5 | 5 |
| T3_lnlast_ababa | 末最长后缀 5 | 5 |
| T4_total_ababa | 回文子串 9 | 9 |
| T5_link_last_len_ababa | 3 | 3 |
| T6_states_abba | 6 | 6 |
| T7_distinct_abba | 4 | 4 |
| T8_lnlast_abba | 4 | 4 |
| T9_total_abba | 6 | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`ln[32]`（0 奇根 −1、1 偶根 0）、`link[32]`、`nxt[64]`（stride 2，−1 无转移，循环写 −1）、`cnt[32]`、`ord[32]`；字符码 a=0,b=1；添加字符：沿 `link` 回退找可扩展回文（`idx=i−ln[cur]−1`，idx≥0 且 s[idx]==c）→ 有转移则 last=q，否则新建（len=ln[cur]+2；len==1 则 link=1；否则再沿 link 找 `nxt[p][c]` 作 link）；`cnt[last]++`；按 len 降序传播 `cnt[link[v]]+=cnt[v]`；总数=Σ cnt。
- **注意**：仅 2 字母 "ababa"(5) 与 "abba"(4)；固定 32 状态上限；未测多字母/回文划分；输入写死；exit code 低 8 位。
- **教训**：同 `main` 里两段复制代码的顶层 `let` 变量重名 → `E-RESOLVE-DUPLICATE`；第二段改名 `zzB/kkB/a1B/b1B/q1B/t1B`。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
