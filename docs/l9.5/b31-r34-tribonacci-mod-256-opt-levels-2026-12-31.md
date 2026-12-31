# B31-R34（B31 三十四轮；GAP-25 / GL-11j 批 678）——**Tribonacci 数模 256（T(n) mod256（T0=0,T1=0,T2=1；n=5/10/20/30/50/100/200/500/1000））4 O 级**（9 形状）；`miscompile_probes` 695/695；tests 2621；**B31 34/40**——2026-12-31

> **状态（B31-R34，2026-12-31）**：**B31 三十四轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/34（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 678：Tribonacci 数模 256）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b31r34/`（9 `.man` + README）；新测试 `miscompile_probes::b31_r34_tribonacci_mod_256_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_5 | n=5 | **4** |
  | T2_n_10 | n=10 | **81** |
  | T3_n_20 | n=20 | **50** |
  | T4_n_30 | n=30 | **127** |
  | T5_n_50 | n=50 | **17** |
  | T6_n_100 | n=100 | **226** |
  | T7_n_200 | n=200 | **24** |
  | T8_n_500 | n=500 | **18** |
  | T9_n_1000 | n=1000 | **24** |
- **可用**：Tribonacci 数模 256：n=5→4、n=10→81、n=20→50、n=30→127、n=50→17、n=100→226、n=200→24、n=500→18、n=1000→24 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r749` + MD `批 678`；行数 129 不变；`miscompile_probes` 694→**695/695**；tests 2620→**2621**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B31 clean 0/34（B28 clean 0/40）；不称 clean**。
- **下一步**：B31-R35（批 679）起直至 40/40；B31 40/40 后不停、自动开 B32 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
