# B30-R24（B30 第二十四轮；GAP-25 / GL-11j 批 628）——**中心二项式系数（C(2n,n) mod 256：n=0/1/2/3/4/5/6/8/10）4 O 级**（9 形状）；`miscompile_probes` 645/645；tests 2571；**B30 24/40**——2026-12-31

> **状态（B30-R24，2026-12-31）**：**B30 第二十四轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/24（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 628：中心二项式系数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r24/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r24_central_binomial_coefficients_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_0 | C(0,0)=1 | **1** |
  | T2_n_1 | C(2,1)=2 | **2** |
  | T3_n_2 | C(4,2)=6 | **6** |
  | T4_n_3 | C(6,3)=20 | **20** |
  | T5_n_4 | C(8,4)=70 | **70** |
  | T6_n_5 | C(10,5)=252 | **252** |
  | T7_n_6 | C(12,6)=924→156 | **156** |
  | T8_n_8 | C(16,8)=12870→70 | **70** |
  | T9_n_10 | C(20,10)=184756→180 | **180** |
- **可用**：中心二项式系数 C(2n,n) mod 256：n=0→1、1→2、2→6、3→20、4→70、5→252、6→924→156、8→12870→70、10→184756→180。
- **注意**：仅 n≤10（C(20,10)=184756 于 i64 内）；未测更大 n；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r699` + MD `批 628`；行数 129 不变；`miscompile_probes` 644→**645/645**；tests 2570→**2571**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/24（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R25（批 629）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
