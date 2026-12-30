# B30-R25（B30 第二十五轮；GAP-25 / GL-11j 批 629）——**卡迈克尔函数 λ(n) 部分和（λ(n) 与 Σ_{n≤N} λ(n)：N=10/100/1000/2000；mod256）4 O 级**（9 形状）；`miscompile_probes` 646/646；tests 2572；**B30 25/40**——2026-12-31

> **状态（B30-R25，2026-12-31）**：**B30 第二十五轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/25（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 629：卡迈克尔函数 λ(n) 部分和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r25/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r25_carmichael_lambda_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_lam_1 | λ(1)=1 | **1** |
  | T2_lam_8 | λ(8)=2 | **2** |
  | T3_lam_12 | λ(12)=2 | **2** |
  | T4_lam_16 | λ(16)=4 | **4** |
  | T5_lam_100 | λ(100)=20 | **20** |
  | T6_sum_10 | Σλ(≤10)=30 | **30** |
  | T7_sum_100 | Σλ(≤100)=136 | **136** |
  | T8_sum_1000 | Σλ(≤1000)=78 | **78** |
  | T9_sum_2000 | Σλ(≤2000)=220 | **220** |
- **可用**：卡迈克尔函数 λ(n)：λ(1)=1、λ(8)=2、λ(12)=2、λ(16)=4、λ(100)=20；和 Σ_{n≤N} λ(n)：N=10→30、100→136、1000→78、2000→220（mod256）。
- **注意**：仅 N≤2000（试除分解 + lcm）；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r700` + MD `批 629`；行数 129 不变；`miscompile_probes` 645→**646/646**；tests 2571→**2572**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/25（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R26（批 630）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
