# B23-R18（B23 第十八轮；GAP-25 / GL-11j 批 342）——**令牌桶限流（容量 10/速率 2/加令牌/封顶/允许与拒绝/消耗）4 O 级**（9 形状）；`miscompile_probes` 359/359；tests 2285；**B23 18/40**——2026-12-29

> **状态（B23-R18，2026-12-29）**：**B23 第十八轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/18（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 342：令牌桶限流）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r18/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r18_token_bucket_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；9 请求 t=0..8 cost [5,4,6,3,6,2,1,4,5]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_allowed | 允许 7 | **7** |
  | T2_denied | 拒绝 2 | **2** |
  | T3_requests | 请求 9 | **9** |
  | T4_final_tokens | 末令牌 0 | **0** |
  | T5_consumed | 消耗 26 | **26** |
  | T6_first_denied_t | 2 | **2** |
  | T7_tokens_after_t4 | 0 | **0** |
  | T8_allowed_t6 | 1 | **1** |
  | T9_denied_t7 | 1 | **1** |
- **可用**：`tokens += rate*(t−last)`；`if tokens>cap tokens=cap`；`last=t`；`tokens>=c` → 扣减、allow++、consumed+=c；否则 deny++ 记 firstdeny（不扣令牌）。逐请求数组 `ts[9]`/`cs[9]`。
- **注意**：仅容量 10/速率 2/9 请求固定；无突发窗口/并发/分布式；整数秒；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r413` + MD `批 342`；行数 129 不变；`miscompile_probes` 358→**359/359**；tests 2284→**2285**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:55`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/18（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R19（批 343）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
