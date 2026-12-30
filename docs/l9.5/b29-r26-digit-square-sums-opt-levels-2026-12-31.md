# B29-R26（B29 第二十六轮；GAP-25 / GL-11j 批 590）——**数位平方和之和（s2(n)=Σd²；Σ_{n≤N}：N=10/100/1000/10000；mod256）4 O 级**（9 形状）；`miscompile_probes` 607/607；tests 2533；**B29 26/40**——2026-12-31

> **状态（B29-R26，2026-12-31）**：**B29 第二十六轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/26（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 590：数位平方和之和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r26/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r26_digit_square_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_1 | s2(1)=1 | **1** |
  | T2_n_9 | s2(9)=81 | **81** |
  | T3_n_12 | s2(12)=5 | **5** |
  | T4_n_99 | s2(99)=162 | **162** |
  | T5_n_123 | s2(123)=14 | **14** |
  | T6_sum_10 | Σs2(≤10)=30 | **30** |
  | T7_sum_100 | Σs2(≤100)=69 | **69** |
  | T8_sum_1000 | Σs2(≤1000)=253 | **253** |
  | T9_sum_10000 | Σs2(≤10000)=33 | **33** |
- **可用**：数位平方和 s2(n)=Σd²：s2(1)=1、s2(9)=81、s2(12)=5、s2(99)=162、s2(123)=14；和 Σ_{n≤N} s2(n)：N=10→30、100→69、1000→253、10000→33。
- **注意**：仅 N≤10000；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r661` + MD `批 590`；行数 129 不变；`miscompile_probes` 606→**607/607**；tests 2532→**2533**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/26（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R27（批 591）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
