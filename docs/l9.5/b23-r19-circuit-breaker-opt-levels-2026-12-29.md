# B23-R19（B23 第十九轮；GAP-25 / GL-11j 批 343）——**熔断器状态机（CLOSED/OPEN/HALF_OPEN、阈值 3、冷却 2、短路拒绝、半开试探）4 O 级**（9 形状）；`miscompile_probes` 360/360；tests 2286；**B23 19/40**——2026-12-29

> **状态（B23-R19，2026-12-29）**：**B23 第十九轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/19（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 343：熔断器状态机）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r19/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r19_circuit_breaker_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；12 步 S,F,F,F,F,S,F,F,F,F,F,F：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_successes | 成功 2 | **2** |
  | T2_failures | 失败 7 | **7** |
  | T3_rejected | 拒绝 3 | **3** |
  | T4_opens | 打开 3 | **3** |
  | T5_trials | 试探 2 | **2** |
  | T6_final_state | OPEN 1 | **1** |
  | T7_first_open_t | 3 | **3** |
  | T8_state_after_t5 | CLOSED 0 | **0** |
  | T9_final_open_until | 12 | **12** |
- **可用**：状态码 CLOSED=0/OPEN=1/HALF=2；`oc[12]`（1 成功/0 失败）；OPEN 时 `t<until` → rejected++（`handled=1` 跳过）；`t>=until` → HALF、trials++；HALF 成功→CLOSED，失败→OPEN（`until=t+2`，opens++）；CLOSED 连续失败 `cf>=3` → OPEN；记录 firstopen/state5/until。
- **注意**：固定阈值 3/冷却 2/12 步；单实例；无并发/时钟抖动/半开限流；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r414` + MD `批 343`；行数 129 不变；`miscompile_probes` 359→**360/360**；tests 2285→**2286**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:58`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/19（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R20（批 344；**20/40 里程碑**）→ 里程碑 CI 查询；B23-R21 起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
