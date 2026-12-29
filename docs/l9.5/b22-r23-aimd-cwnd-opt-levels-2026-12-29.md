# B22-R23（B22 第二十三轮；GAP-25 / GL-11j 批 307）——**TCP/AIMD 拥塞窗口（慢启动/拥塞避免/快恢复/超时）4 O 级**（9 形状）；`miscompile_probes` 324/324；tests 2250；**B22 23/40**——2026-12-29

> **状态（B22-R23，2026-12-29）**：**B22 第二十三轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）（~19:12 查询）**；clean 0/23（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 307：TCP/AIMD 拥塞窗口）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r23/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r23_aimd_cwnd_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_slow_start_3rtt | 1→2→4→8 | **8** |
  | T2_slow_start_2rtt | 1→2→4 | **4** |
  | T3_ca_step_8 | cwnd8=ssthresh → +1 | **9** |
  | T4_ca_step_9 | 9→10 | **10** |
  | T5_fast_recovery | 3 dup ACK：ss=cwnd/2；cwnd=ss | **4** |
  | T6_timeout_cwnd | 超时 cwnd=1 | **1** |
  | T7_timeout_ssthresh | 超时 ss=cwnd/2 | **4** |
  | T8_rounds_to_16 | 到 16 的 RTT 数 | **11** |
  | T9_after_timeout_3 | 超时后 (1,4) 3 轮 | **5** |
- **可用**：`next_cwnd(cwnd,ssthresh)`（cwnd<ssthresh 翻倍，否则 +1）；`after_rounds(cwnd,ss,k)`；`rounds_to(limit,ss)`；快恢复/超时 ssthresh=cwnd/2、cwnd=ssthresh/1。
- **注意**：整数 cwnd、无延迟 ACK/丢包概率/多流；单位 MSS 抽象；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r378` + MD `批 307`；行数 129 不变；`miscompile_probes` 323→**324/324**；tests 2249→**2250**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:23`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/23（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R24（批 308）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
