# B31-R6（B31 六轮；GAP-25 / GL-11j 批 650）——**不同质因子之和（n 的不同质因子之和 mod256（n=12/30/60/100/210/360/1000/2310/30030））4 O 级**（9 形状）；`miscompile_probes` 667/667；tests 2593；**B31 6/40**——2026-12-31

> **状态（B31-R6，2026-12-31）**：**B31 六轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/6（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 650：不同质因子之和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b31r6/`（9 `.man` + README）；新测试 `miscompile_probes::b31_r6_distinct_prime_factor_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_12 | n=12 | **5** |
  | T2_n_30 | n=30 | **10** |
  | T3_n_60 | n=60 | **10** |
  | T4_n_100 | n=100 | **7** |
  | T5_n_210 | n=210 | **17** |
  | T6_n_360 | n=360 | **10** |
  | T7_n_1000 | n=1000 | **7** |
  | T8_n_2310 | n=2310 | **28** |
  | T9_n_30030 | n=30030 | **41** |
- **可用**：不同质因子之和：n=12→5、n=30→10、n=60→10、n=100→7、n=210→17、n=360→10、n=1000→7、n=2310→28、n=30030→41 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r721` + MD `批 650`；行数 129 不变；`miscompile_probes` 666→**667/667**；tests 2592→**2593**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B31 clean 0/6（B28 clean 0/40）；不称 clean**。
- **下一步**：B31-R7（批 651）起直至 40/40；B31 40/40 后不停、自动开 B32 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
