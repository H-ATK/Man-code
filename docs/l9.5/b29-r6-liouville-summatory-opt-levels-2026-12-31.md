# B29-R6（B29 第六轮；GAP-25 / GL-11j 批 570）——**刘维尔函数部分和（λ(n)=(−1)^Ω(n)；部分和 N=10/100/1000/10000，mod256）4 O 级**（9 形状）；`miscompile_probes` 587/587；tests 2513；**B29 6/40**——2026-12-31

> **状态（B29-R6，2026-12-31）**：**B29 第六轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/6（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 570：刘维尔函数部分和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r6/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r6_liouville_summatory_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_lam_1 | λ(1)=1 | **1** |
  | T2_lam_2 | λ(2)=−1→255 | **255** |
  | T3_lam_6 | λ(6)=1 | **1** |
  | T4_lam_12 | λ(12)=−1→255 | **255** |
  | T5_lam_36 | λ(36)=1 | **1** |
  | T6_sum_10 | L(10)=0 | **0** |
  | T7_sum_100 | L(100)=−2→254 | **254** |
  | T8_sum_1000 | L(1000)=−14→242 | **242** |
  | T9_sum_10000 | L(10000)=−94→162 | **162** |
- **可用**：刘维尔函数 λ(n)=(−1)^Ω(n)：λ(1)=1、λ(2)=−1→255、λ(6)=1、λ(12)=−1→255、λ(36)=1；部分和 L(10)=0、L(100)=−2→254、L(1000)=−14→242、L(10000)=−94→162。
- **注意**：仅 N≤10000；负数按 mod256 归一（−1→255）；试除实现；未测更大 N；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r641` + MD `批 570`；行数 129 不变；`miscompile_probes` 586→**587/587**；tests 2512→**2513**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/6（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R7（批 571）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
