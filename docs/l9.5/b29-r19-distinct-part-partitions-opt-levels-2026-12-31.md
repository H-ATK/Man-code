# B29-R19（B29 第十九轮；GAP-25 / GL-11j 批 583）——**分拆为不同部分数 q(n)（不同部分分拆：n=10/20/30/40/50/60/70/80/100；mod256）4 O 级**（9 形状）；`miscompile_probes` 600/600；tests 2526；**B29 19/40**——2026-12-31

> **状态（B29-R19，2026-12-31）**：**B29 第十九轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/19（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 583：分拆为不同部分数 q(n)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r19/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r19_distinct_part_partitions_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | q(10)=10 | **10** |
  | T2_n_20 | q(20)=64 | **64** |
  | T3_n_30 | q(30)=296→40 | **40** |
  | T4_n_40 | q(40)=1113→89 | **89** |
  | T5_n_50 | q(50)=3658→74 | **74** |
  | T6_n_60 | q(60)=10880→128 | **128** |
  | T7_n_70 | q(70)=29927→231 | **231** |
  | T8_n_80 | q(80)=77312→0 | **0** |
  | T9_n_100 | q(100)=444793→121 | **121** |
- **可用**：分拆为不同部分数（OEIS A000009）：q(10)=10、q(20)=64、q(30)=296→40、q(40)=1113→89、q(50)=3658→74、q(60)=10880→128、q(70)=29927→231、q(80)=77312→0、q(100)=444793→121。
- **注意**：仅 n≤100（DP 数组 101）；未测更大 n；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r654` + MD `批 583`；行数 129 不变；`miscompile_probes` 599→**600/600**；tests 2525→**2526**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/19（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R20（批 584）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
