# B29-R2（B29 第二轮；GAP-25 / GL-11j 批 566）——**菱形十二面体数（a(n)=n(2n−1)(4n−1)/3：n=1/2/3/5/10/20/50/100；Σn=1..20 mod256）4 O 级**（9 形状）；`miscompile_probes` 583/583；tests 2509；**B29 2/40**——2026-12-31

> **状态（B29-R2，2026-12-31）**：**B29 第二轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/2（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 566：菱形十二面体数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r2/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r2_rhombic_dodecahedral_numbers_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_1 | a(1)=1 | **1** |
  | T2_n_2 | a(2)=14 | **14** |
  | T3_n_3 | a(3)=55 | **55** |
  | T4_n_5 | a(5)=285→29 | **29** |
  | T5_n_10 | a(10)=2470→166 | **166** |
  | T6_n_20 | a(20)=20540→60 | **60** |
  | T7_n_50 | a(50)=328350→158 | **158** |
  | T8_n_100 | a(100)=2646700→172 | **172** |
  | T9_sum_1_20 | Σa(1..20)→58 | **58** |
- **可用**：菱形十二面体数（OEIS A005917）：1,14,55,140,285,506,819,1240,1785,2470,…；a(5)=285→29、a(10)=2470→166、a(20)=20540→60、a(50)=328350→158、a(100)=2646700→172；Σn=1..20→58。
- **注意**：仅 n≤100（i64 内）；未测更大 n/大数；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r637` + MD `批 566`；行数 129 不变；`miscompile_probes` 582→**583/583**；tests 2508→**2509**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/2（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R3（批 567）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
