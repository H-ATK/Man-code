# B22-R22（B22 第二十二轮；GAP-25 / GL-11j 批 306）——**信号量 PV 与有界缓冲区生产者-消费者（阻塞计数）4 O 级**（9 形状）；`miscompile_probes` 323/323；tests 2249；**B22 22/40**——2026-12-29

> **状态（B22-R22，2026-12-29）**：**B22 第二十二轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）（~19:12 查询）**；clean 0/22（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 306：信号量 PV / 生产者-消费者）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r22/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r22_semaphore_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_p_from_1 | P on s=1 → 0 | **0** |
  | T2_p_blocked | P on s=0 → blocked 1 | **1** |
  | T3_sem_after_ppv | [P,P,V] s=1 → 1 | **1** |
  | T4_pv_seq_sem | [P,P,V,P] s=1 → 0 | **0** |
  | T5_pv_seq_blocked | 同序列 blocked | **1** |
  | T6_produced | cap3 序列成功产 4 | **4** |
  | T7_consumed | 成功消 4 | **4** |
  | T8_full_blocks | 满阻塞 1 | **1** |
  | T9_total_blocks | 满+空阻塞 2 | **2** |
- **可用**：`pv(ops,n,init)` 返回 `sem*100+blocked`（ops 1=P、2=V；s>0 减 1 否则 blocked++）；`prodcons(ops,n)` cap 3 返回 `produced*10000+consumed*1000+fullb*100+emptyb*10+count`（1=产、−1=消）；分段解码；`guard` 读取 a/p 防 unused。
- **注意**：顺序模拟（非并发线程）；有界缓冲 3；无调度/竞态/条件变量；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r377` + MD `批 306`；行数 129 不变；`miscompile_probes` 322→**323/323**；tests 2248→**2249**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:20`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/22（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R23（批 307）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
