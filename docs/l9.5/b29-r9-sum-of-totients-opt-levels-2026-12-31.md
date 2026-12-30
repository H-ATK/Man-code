# B29-R9（B29 第九轮；GAP-25 / GL-11j 批 573）——**欧拉函数之和（φ(n) 与 Σ_{n≤N} φ(n)：N=10/100/1000/10000；mod256）4 O 级**（9 形状）；`miscompile_probes` 590/590；tests 2516；**B29 9/40**——2026-12-31

> **状态（B29-R9，2026-12-31）**：**B29 第九轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/9（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 573：欧拉函数之和 Σφ(n)）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r9/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r9_sum_of_totients_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_phi_1 | φ(1)=1 | **1** |
  | T2_phi_12 | φ(12)=4 | **4** |
  | T3_phi_100 | φ(100)=40 | **40** |
  | T4_phi_360 | φ(360)=96 | **96** |
  | T5_phi_1000 | φ(1000)=400→144 | **144** |
  | T6_sum_10 | Σφ(≤10)=32 | **32** |
  | T7_sum_100 | Σφ(≤100)=3044→228 | **228** |
  | T8_sum_1000 | Σφ(≤1000)=304192→64 | **64** |
  | T9_sum_10000 | Σφ(≤10000)=30397486→46 | **46** |
- **可用**：欧拉 φ(n)：φ(1)=1、φ(12)=4、φ(100)=40、φ(360)=96、φ(1000)=400→144；和 Σ_{n≤N} φ(n)：N=10→32、100→3044→228、1000→304192→64、10000→30397486→46。
- **注意**：仅 N≤10000（试除 φ + 求和）；未测更大 N；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r644` + MD `批 573`；行数 129 不变；`miscompile_probes` 589→**590/590**；tests 2515→**2516**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/9（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R10（批 574）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
