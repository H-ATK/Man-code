# B29-R8（B29 第八轮；GAP-25 / GL-11j 批 572）——**约数和之和（σ(n) 与 Σ_{n≤N} σ(n)：N=10/100/1000/10000；mod256）4 O 级**（9 形状）；`miscompile_probes` 589/589；tests 2515；**B29 8/40**——2026-12-31

> **状态（B29-R8，2026-12-31）**：**B29 第八轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/8（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 572：约数和之和 Σσ(n)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r8/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r8_sum_of_divisor_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sigma_1 | σ(1)=1 | **1** |
  | T2_sigma_12 | σ(12)=28 | **28** |
  | T3_sigma_100 | σ(100)=217 | **217** |
  | T4_sigma_360 | σ(360)=1170→146 | **146** |
  | T5_sigma_720 | σ(720)=2418→114 | **114** |
  | T6_sum_10 | Σσ(≤10)=87 | **87** |
  | T7_sum_100 | Σσ(≤100)=8299→107 | **107** |
  | T8_sum_1000 | Σσ(≤1000)=823081→41 | **41** |
  | T9_sum_10000 | Σσ(≤10000)=82256014→142 | **142** |
- **可用**：约数和 σ(n)：σ(1)=1、σ(12)=28、σ(100)=217、σ(360)=1170→146、σ(720)=2418→114；和 Σσ(n)：N=10→87、100→8299→107、1000→823081→41、10000→82256014→142。
- **注意**：仅 N≤10000（Σσ(n)=Σ d·⌊N/d⌋）；未测更大 N；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r643` + MD `批 572`；行数 129 不变；`miscompile_probes` 588→**589/589**；tests 2514→**2515**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/8（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R9（批 573）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
