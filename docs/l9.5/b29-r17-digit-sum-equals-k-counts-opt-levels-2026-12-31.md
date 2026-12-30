# B29-R17（B29 第十七轮；GAP-25 / GL-11j 批 581）——**数位和等于 k 的数计数（1..N：数位和=k；(100,9)/(100,18)/(100,1)/(1000,9)/(1000,18)/(1000,27)/(10000,9)/(10000,18)/(10000,36)）4 O 级**（9 形状）；`miscompile_probes` 598/598；tests 2524；**B29 17/40**——2026-12-31

> **状态（B29-R17，2026-12-31）**：**B29 第十七轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/17（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 581：数位和等于 k 的数计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r17/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r17_digit_sum_equals_k_counts_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n100_k9 | (100,9)→10 | **10** |
  | T2_n100_k18 | (100,18)→1 | **1** |
  | T3_n100_k1 | (100,1)→3 | **3** |
  | T4_n1000_k9 | (1000,9)→55 | **55** |
  | T5_n1000_k18 | (1000,18)→55 | **55** |
  | T6_n1000_k27 | (1000,27)→1 | **1** |
  | T7_n10000_k9 | (10000,9)→220 | **220** |
  | T8_n10000_k18 | (10000,18)→670→158 | **158** |
  | T9_n10000_k36 | (10000,36)→1 | **1** |
- **可用**：数位和恰为 k：≤100 且和 9→10、和 18→1、和 1→3；≤1000 且和 9→55、和 18→55、和 27→1；≤10000 且和 9→220、和 18→670→158、和 36→1。
- **注意**：仅 N≤10000；逐数扫描；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r652` + MD `批 581`；行数 129 不变；`miscompile_probes` 597→**598/598**；tests 2523→**2524**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/17（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R18（批 582）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
