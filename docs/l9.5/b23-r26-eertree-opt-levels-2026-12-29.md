# B23-R26（B23 第二十六轮；GAP-25 / GL-11j 批 350）——**回文自动机 Eertree（奇偶根/后缀链/转移/出现次数传播/不同回文数）4 O 级**（9 形状）；`miscompile_probes` 367/367；tests 2293；**B23 26/40**——2026-12-29

> **状态（B23-R26，2026-12-29）**：**B23 第二十六轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/26（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 350：回文自动机 Eertree）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r26/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r26_eertree_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_states_ababa | 状态 7 | **7** |
  | T2_distinct_ababa | 不同回文 5 | **5** |
  | T3_lnlast_ababa | 末最长后缀 5 | **5** |
  | T4_total_ababa | 回文子串 9 | **9** |
  | T5_link_last_len_ababa | 3 | **3** |
  | T6_states_abba | 6 | **6** |
  | T7_distinct_abba | 4 | **4** |
  | T8_lnlast_abba | 4 | **4** |
  | T9_total_abba | 6 | **6** |
- **可用**：`ln[32]`（0 奇根 −1、1 偶根 0）、`link[32]`、`nxt[64]`（stride 2，−1 无转移，循环写 −1）、`cnt[32]`、`ord[32]`；字符码 a=0,b=1；添加字符：沿 `link` 回退找可扩展回文（`idx=i−ln[cur]−1`，idx≥0 且 s[idx]==c）→ 有转移则 last=q，否则新建（len=ln[cur]+2；len==1 则 link=1；否则再沿 link 找 `nxt[p][c]` 作 link）；`cnt[last]++`；按 len 降序传播 `cnt[link[v]]+=cnt[v]`；总数=Σ cnt。
- **注意**：仅 2 字母 "ababa"(5) 与 "abba"(4)；固定 32 状态上限；未测多字母/回文划分；输入写死；exit code 低 8 位。
- **教训**：同 `main` 里两段复制代码的顶层 `let` 变量重名 → `E-RESOLVE-DUPLICATE`；第二段改名 `zzB/kkB/a1B/b1B/q1B/t1B`。
- **矩阵**：JSON `summary.r421` + MD `批 350`；行数 129 不变；`miscompile_probes` 366→**367/367**；tests 2292→**2293**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/26（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R27（批 351）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
