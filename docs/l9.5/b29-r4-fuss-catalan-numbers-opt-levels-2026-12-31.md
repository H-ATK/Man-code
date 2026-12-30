# B29-R4（B29 第四轮；GAP-25 / GL-11j 批 568）——**Fuss–Catalan 数（C_n^(3)=C(3n,n)/(2n+1)：n=0/1/2/3/4/5/6/8/10；Σn=0..10 mod256）4 O 级**（9 形状）；`miscompile_probes` 585/585；tests 2511；**B29 4/40**——2026-12-31

> **状态（B29-R4，2026-12-31）**：**B29 第四轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/4（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 568：Fuss–Catalan 数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r4/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r4_fuss_catalan_numbers_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_0 | C_0=1 | **1** |
  | T2_n_1 | C_1=1 | **1** |
  | T3_n_2 | C_2=3 | **3** |
  | T4_n_3 | C_3=12 | **12** |
  | T5_n_4 | C_4=55 | **55** |
  | T6_n_5 | C_5=273→17 | **17** |
  | T7_n_6 | C_6=1428→148 | **148** |
  | T8_n_8 | C_8=43263→255 | **255** |
  | T9_sum_0_10 | Σn=0..10→130 | **130** |
- **可用**：Fuss–Catalan 数（OEIS A001764）：1,1,3,12,55,273,1428,7752,43263,246675,1430715,…；C_5^(3)=273→17、C_6=1428→148、C_8=43263→255、C_10=1430715→187；Σn=0..10 mod256→130。
- **注意**：仅 n≤10（C(30,10)=30045015 于 i64 内）；精确整除；未测更大 n；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r639` + MD `批 568`；行数 129 不变；`miscompile_probes` 584→**585/585**；tests 2510→**2511**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/4（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R5（批 569）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
