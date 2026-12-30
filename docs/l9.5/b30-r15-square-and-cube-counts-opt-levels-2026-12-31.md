# B30-R15（B30 第十五轮；GAP-25 / GL-11j 批 619）——**完全平方数与完全立方数计数（≤N：平方数 / 立方数；N=10/100/1000/10000/100000）4 O 级**（9 形状）；`miscompile_probes` 636/636；tests 2562；**B30 15/40**——2026-12-31

> **状态（B30-R15，2026-12-31）**：**B30 第十五轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/15（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 619：完全平方数与完全立方数计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r15/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r15_square_and_cube_counts_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sq_10 | ≤10→3 | **3** |
  | T2_sq_100 | ≤100→10 | **10** |
  | T3_sq_1000 | ≤1000→31 | **31** |
  | T4_sq_10000 | ≤10000→100 | **100** |
  | T5_sq_100000 | ≤100000→316→60 | **60** |
  | T6_cu_10 | ≤10→2 | **2** |
  | T7_cu_100 | ≤100→4 | **4** |
  | T8_cu_1000 | ≤1000→10 | **10** |
  | T9_cu_10000 | ≤10000→21 | **21** |
- **可用**：≤N 完全平方数计数：≤10→3、≤100→10、≤1000→31、≤10000→100、≤100000→316→60；完全立方数计数：≤10→2、≤100→4、≤1000→10、≤10000→21。
- **注意**：仅 N≤100000；整数递增计数；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r690` + MD `批 619`；行数 129 不变；`miscompile_probes` 635→**636/636**；tests 2561→**2562**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/15（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R16（批 620）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
