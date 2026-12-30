# B29-R25（B29 第二十五轮；GAP-25 / GL-11j 批 589）——**四次方数位和（s4(n)=Σd⁴；四阶自幂数：1634/8208/9474；≤10000 计数）4 O 级**（9 形状）；`miscompile_probes` 606/606；tests 2532；**B29 25/40**——2026-12-31

> **状态（B29-R25，2026-12-31）**：**B29 第二十五轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/25（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 589：四次方数位和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r25/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r25_fourth_power_digit_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_1 | s4(1)=1 | **1** |
  | T2_n_2 | s4(2)=16 | **16** |
  | T3_n_3 | s4(3)=81 | **81** |
  | T4_n_9 | s4(9)=6561→161 | **161** |
  | T5_n_123 | s4(123)=98 | **98** |
  | T6_n_1634 | s4(1634)=1634→98 | **98** |
  | T7_n_8208 | s4(8208)=8208→16 | **16** |
  | T8_n_9474 | s4(9474)=9474→2 | **2** |
  | T9_count_10000 | 四阶自幂数 ≤10000→4 | **4** |
- **可用**：四次方数位和：s4(1)=1、s4(2)=16、s4(3)=81、s4(9)=6561→161、s4(123)=98、s4(1634)=1634→98、s4(8208)=8208→16、s4(9474)=9474→2；四阶自幂数 ≤10000：1、1634、8208、9474 共 4 个。
- **注意**：仅 n≤10000（计数扫描）；未测更大 n；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r660` + MD `批 589`；行数 129 不变；`miscompile_probes` 605→**606/606**；tests 2531→**2532**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/25（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R26（批 590）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
