# B23-R15（B23 第十五轮；GAP-25 / GL-11j 批 339）——**两阶段提交 2PC 协调者状态机（投票/决定/超时/准备数/提交与中止）4 O 级**（9 形状）；`miscompile_probes` 356/356；tests 2282；**B23 15/40**——2026-12-29

> **状态（B23-R15，2026-12-29）**：**B23 第十五轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/15（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 339：两阶段提交 2PC）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r15/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r15_two_phase_commit_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；5 事务票 (yes,yes),(yes,no),(yes,timeout),(no,yes),(yes,yes)：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_commits | 提交 2 | **2** |
  | T2_aborts | 中止 3 | **3** |
  | T3_timeouts | 超时 1 | **1** |
  | T4_txs | 事务 5 | **5** |
  | T5_prepared | 准备票 7 | **7** |
  | T6_commit_idx_sum | 4 | **4** |
  | T7_abort_idx_sum | 6 | **6** |
  | T8_commit_flag_tx0 | 1 | **1** |
  | T9_abort_flag_tx2 | 1 | **1** |
- **可用**：票数组 `v[10]`（每事务 2 参与者：1 yes/0 no/2 timeout）；协调者决定：两票皆 1 → commit，否则 abort；任一票 2 → timeouts++；prepared=yes 票数；提交/中止分别累加下标和与标志；`tx` 循环。
- **注意**：简化协调者决策（未建真实日志/恢复/参与者状态机）；无网络/崩溃/重传；仅 5 事务固定票；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r410` + MD `批 339`；行数 129 不变；`miscompile_probes` 355→**356/356**；tests 2281→**2282**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:45`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/15（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R16（批 340）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
