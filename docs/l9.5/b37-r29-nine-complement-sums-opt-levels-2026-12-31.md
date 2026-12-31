# B37-R29（B37 二十九轮；GAP-25 / GL-11j 批 913）——**Σ 9 的补数（每位 9−d）之和（≤N）（Σ_{n≤N} (各位数字 d 换成 9−d 拼成的数) mod256（N=10/20/50/100/200/500/1000/2000/5000））4 O 级**（9 形状）；`miscompile_probes` 930/930；tests 2856；**B37 29/40**——2026-12-31

> **状态（B37-R29，2026-12-31）**：**B37 二十九轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/29（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 913：Σ 9 的补数（每位 9−d）之和（≤N））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b37r29/`（9 `.man` + README）；新测试 `miscompile_probes::b37_r29_nine_complement_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | N=10 | **125** |
  | T2_n_20 | N=20 | **192** |
  | T3_n_50 | N=50 | **49** |
  | T4_n_100 | N=100 | **76** |
  | T5_n_200 | N=200 | **190** |
  | T6_n_500 | N=500 | **180** |
  | T7_n_1000 | N=1000 | **54** |
  | T8_n_2000 | N=2000 | **122** |
  | T9_n_5000 | N=5000 | **198** |
- **可用**：Σ 9 的补数（每位 9−d）之和（≤N）：N=10→125、N=20→192、N=50→49、N=100→76、N=200→190、N=500→180、N=1000→54、N=2000→122、N=5000→198 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r984` + MD `批 913`；行数 129 不变；`miscompile_probes` 929→**930/930**；tests 2855→**2856**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B37 clean 0/29（B28 clean 0/40）；不称 clean**。
- **下一步**：B37-R30（批 914）起直至 40/40；B37 40/40 后不停、自动开 B38 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
