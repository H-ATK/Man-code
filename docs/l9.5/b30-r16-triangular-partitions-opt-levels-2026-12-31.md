# B30-R16（B30 第十六轮；GAP-25 / GL-11j 批 620）——**分拆为三角数（无序可重复：n=10/20/30/40/50/60/70/80/100；mod256）4 O 级**（9 形状）；`miscompile_probes` 637/637；tests 2563；**B30 16/40**——2026-12-31

> **状态（B30-R16，2026-12-31）**：**B30 第十六轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/16（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 620：分拆为三角数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r16/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r16_triangular_partitions_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | n=10→7 | **7** |
  | T2_n_20 | n=20→25 | **25** |
  | T3_n_30 | n=30→81 | **81** |
  | T4_n_40 | n=40→197 | **197** |
  | T5_n_50 | n=50→417→161 | **161** |
  | T6_n_60 | n=60→869→101 | **101** |
  | T7_n_70 | n=70→1654→118 | **118** |
  | T8_n_80 | n=80→2934→118 | **118** |
  | T9_n_100 | n=100→8676→228 | **228** |
- **可用**：分拆为三角数（OEIS A007294）：q(10)=7、q(20)=25、q(30)=81、q(40)=197、q(50)=417→161、q(60)=869→101、q(70)=1654→118、q(80)=2934→118、q(100)=8676→228。
- **注意**：仅 n≤100（DP 数组 101；三角数可重复）；未测更大 n；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r691` + MD `批 620`；行数 129 不变；`miscompile_probes` 636→**637/637**；tests 2562→**2563**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/16（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R17（批 621）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
