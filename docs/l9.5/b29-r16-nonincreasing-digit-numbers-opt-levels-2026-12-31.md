# B29-R16（B29 第十六轮；GAP-25 / GL-11j 批 580）——**数位单调不增的数计数（1..N：各位左→右非递增；N=10/100/500/1000/2000/5000/10000/50000/100000；mod256）4 O 级**（9 形状）；`miscompile_probes` 597/597；tests 2523；**B29 16/40**——2026-12-31

> **状态（B29-R16，2026-12-31）**：**B29 第十六轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/16（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 580：数位单调不增的数计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r16/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r16_nonincreasing_digit_numbers_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | ≤10→10 | **10** |
  | T2_n_100 | ≤100→64 | **64** |
  | T3_n_500 | ≤500→98 | **98** |
  | T4_n_1000 | ≤1000→283→27 | **27** |
  | T5_n_2000 | ≤2000→287→31 | **31** |
  | T6_n_5000 | ≤5000→352→96 | **96** |
  | T7_n_10000 | ≤10000→997→229 | **229** |
  | T8_n_50000 | ≤50000→1122→98 | **98** |
  | T9_n_100000 | ≤100000→2998→182 | **182** |
- **可用**：数位单调不增的数（各位左→右非递增，如 3210）：≤10→10、≤100→64、≤500→98、≤1000→283→27、≤2000→287→31、≤5000→352→96、≤10000→997→229、≤50000→1122→98、≤100000→2998→182。
- **注意**：仅 N≤100000（逐数检查）；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r651` + MD `批 580`；行数 129 不变；`miscompile_probes` 596→**597/597**；tests 2522→**2523**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/16（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R17（批 581）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
