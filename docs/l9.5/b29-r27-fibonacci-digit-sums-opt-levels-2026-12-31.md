# B29-R27（B29 第二十七轮；GAP-25 / GL-11j 批 591）——**Fibonacci 数位和（s(F(n))：n=10/20/30/40/50/60/70/80/90；mod256）4 O 级**（9 形状）；`miscompile_probes` 608/608；tests 2534；**B29 27/40**——2026-12-31

> **状态（B29-R27，2026-12-31）**：**B29 第二十七轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/27（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 591：Fibonacci 数位和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r27/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r27_fibonacci_digit_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | F(10)=55→10 | **10** |
  | T2_n_20 | F(20)=6765→24 | **24** |
  | T3_n_30 | F(30)=832040→17 | **17** |
  | T4_n_40 | F(40)=102334155→24 | **24** |
  | T5_n_50 | F(50)=12586269025→46 | **46** |
  | T6_n_60 | F(60)=1548008755920→54 | **54** |
  | T7_n_70 | F(70)=190392490709135→62 | **62** |
  | T8_n_80 | F(80)=23416728348467685→84 | **84** |
  | T9_n_90 | F(90)=2880067194370816120→73 | **73** |
- **可用**：Fibonacci 数位和：s(F(10)=55)=10、s(F(20)=6765)=24、s(F(30)=832040)=17、s(F(40)=102334155)=24、s(F(50)=12586269025)=46、s(F(60)=1548008755920)=54、s(F(70)=190392490709135)=62、s(F(80)=23416728348467685)=84、s(F(90)=2880067194370816120)=73。
- **注意**：仅 n≤90（F(90)≈2.88e18 于 i64 内；未测更大 n）；递推 i64；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r662` + MD `批 591`；行数 129 不变；`miscompile_probes` 607→**608/608**；tests 2533→**2534**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/27（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R28（批 592）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
