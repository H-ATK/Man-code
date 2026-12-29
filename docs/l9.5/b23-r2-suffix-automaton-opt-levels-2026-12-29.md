# B23-R2（B23 第二轮；GAP-25 / GL-11j 批 326）——**后缀自动机 SAM（扩展/克隆/链接/状态数/不同子串数/转移数）4 O 级**（9 形状）；`miscompile_probes` 343/343；tests 2269；**B23 2/40**——2026-12-29

> **状态（B23-R2，2026-12-29）**：**B23 第二轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d`、终稿 `b22-final-2026-12-29.md` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/2（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 326：后缀自动机 SAM）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r2/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r2_suffix_automaton_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；"ababa"（5）与 "abbb"（4）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_states_ababa | 状态 6 | **6** |
  | T2_distinct_ababa | 不同子串 9 | **9** |
  | T3_trans_ababa | 转移 6 | **6** |
  | T4_states_abbb | 状态 7 | **7** |
  | T5_distinct_abbb | 不同子串 7 | **7** |
  | T6_clones_abbb | 克隆 2 | **2** |
  | T7_len_last_abbb | 末态 len 4 | **4** |
  | T8_trans_abbb | 转移 7 | **7** |
  | T9_link_last_abbb | 末态 link 6 | **6** |
- **可用**：`sam(t,n)` 返回 `[states, distinct, trans, clones, len_last, link_last]`；`nxt[64×2]`（字母 0/1，stride=2）、`ln[64]`、`link[64]`（−1 哨兵，循环写 −1）；标准扩展（填 cur → link=0 或直链或 **clone** 复制 nxt/改 link/改指）；不同子串 `Σ(ln[v]−ln[link[v]])`；转移计数。
- **注意**：仅 2 字母/短串 "ababa"(5)、"abbb"(4)；固定数组 64 态上限；未测多字母/最长重复子串/匹配；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r397` + MD `批 326`；行数 129 不变；`miscompile_probes` 342→**343/343**；tests 2268→**2269**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:44`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/2（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R3（批 327）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
