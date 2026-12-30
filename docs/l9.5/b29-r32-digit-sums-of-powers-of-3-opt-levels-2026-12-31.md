# B29-R32（B29 第三十二轮；GAP-25 / GL-11j 批 596）——**3 的幂的数位和（s(3^k)：k=0/1/2/3/10/20/30/39；Σk=0..20 mod256）4 O 级**（9 形状）；`miscompile_probes` 613/613；tests 2539；**B29 32/40**——2026-12-31

> **状态（B29-R32，2026-12-31）**：**B29 第三十二轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/32（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 596：3 的幂的数位和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r32/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r32_digit_sums_powers_of_3_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_k_0 | s(3^0)=1 | **1** |
  | T2_k_1 | s(3)=3 | **3** |
  | T3_k_2 | s(9)=9 | **9** |
  | T4_k_3 | s(27)=9 | **9** |
  | T5_k_10 | s(3^10=59049)=27 | **27** |
  | T6_k_20 | s(3^20)=45 | **45** |
  | T7_k_30 | s(3^30)=63 | **63** |
  | T8_k_39 | s(3^39)=81 | **81** |
  | T9_sum_0_20 | Σk=0..20→225 | **225** |
- **可用**：3 的幂的数位和：s(3^0)=1、s(3)=3、s(9)=9、s(27)=9、s(3^10=59049)=27、s(3^20)=45、s(3^30)=63、s(3^39)=81；Σk=0..20→225。
- **注意**：仅 k≤39（3^39≈4.05e18 于 i64 内；未测更大 k）；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r667` + MD `批 596`；行数 129 不变；`miscompile_probes` 612→**613/613**；tests 2538→**2539**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/32（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R33（批 597）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
