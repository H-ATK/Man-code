# B28-R25（B28 第二十五轮；GAP-25 / GL-11j 批 549）——**三素数之和表示数（p≤q≤r 素数，p+q+r=n：n=7/9/10/15/20/23/33/50/99）4 O 级**（9 形状）；`miscompile_probes` 566/566；tests 2492；**B28 25/40**——2026-12-30

> **状态（B28-R25，2026-12-30）**：**B28 第二十五轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/25（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 549：三素数之和表示计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r25/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r25_three_primes_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_7 | 7=2+2+3 → 1 | **1** |
  | T2_n_9 | 9 → 2 | **2** |
  | T3_n_10 | 10 → 1 | **1** |
  | T4_n_15 | 15 → 3 | **3** |
  | T5_n_20 | 20 → 2 | **2** |
  | T6_n_23 | 23 → 5 | **5** |
  | T7_n_33 | 33 → 9 | **9** |
  | T8_n_50 | 50 → 5 | **5** |
  | T9_n_99 | 99 → 30 | **30** |
- **可用**：三素数之和表示数（p≤q≤r）：7=2+2+3→1；9=2+2+5=3+3+3→2；10=2+3+5→1；15→3；20→2；23→5；33→9；50→5；99→30。
- **注意**：仅所列 n≤99（p≤q≤r 有序）；未测更大 n/弱哥德巴赫验证；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r620` + MD `批 549`；行数 129 不变；`miscompile_probes` 565→**566/566**；tests 2491→**2492**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/25（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R26（批 550）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
