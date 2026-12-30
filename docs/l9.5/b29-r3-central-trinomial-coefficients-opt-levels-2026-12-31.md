# B29-R3（B29 第三轮；GAP-25 / GL-11j 批 567）——**中心三项式系数（递推 T(n)=((2n−1)T(n−1)+3(n−1)T(n−2))/n：n=0/2/4/6/8/10/12/20；Σn=0..20 mod256）4 O 级**（9 形状）；`miscompile_probes` 584/584；tests 2510；**B29 3/40**——2026-12-31

> **状态（B29-R3，2026-12-31）**：**B29 第三轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/3（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 567：中心三项式系数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r3/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r3_central_trinomial_coefficients_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_0 | T(0)=1 | **1** |
  | T2_n_2 | T(2)=3 | **3** |
  | T3_n_4 | T(4)=19 | **19** |
  | T4_n_6 | T(6)=141 | **141** |
  | T5_n_8 | T(8)=1107→83 | **83** |
  | T6_n_10 | T(10)=8953→249 | **249** |
  | T7_n_12 | T(12)=73789→61 | **61** |
  | T8_n_20 | T(20)=377379369→41 | **41** |
  | T9_sum_0_20 | ΣT(0..20)→93 | **93** |
- **可用**：中心三项式系数（OEIS A002426）：1,1,3,7,19,51,141,393,1107,3139,8953,…；T(6)=141、T(8)=1107→83、T(10)=8953→249、T(12)=73789→61；T(20)=377379369→41；Σn=0..20→93。
- **注意**：仅 n≤20（i64 内，T(20)≈3.77e8；未测更大 n）；精确整除；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r638` + MD `批 567`；行数 129 不变；`miscompile_probes` 583→**584/584**；tests 2509→**2510**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/3（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R4（批 568）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
