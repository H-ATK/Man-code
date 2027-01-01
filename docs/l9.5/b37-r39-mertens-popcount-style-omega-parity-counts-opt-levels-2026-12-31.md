# B37-R39（B37 三十九轮；GAP-25 / GL-11j 批 923）——**ω(n) 为奇数的计数（n≤N）（#{n≤N: ω(n) 为奇数} mod256（N=10/20/50/100/200/500/1000/2000/5000））4 O 级**（9 形状）；`miscompile_probes` 940/940；tests 2866；**B37 39/40**——2026-12-31

> **状态（B37-R39，2026-12-31）**：**B37 三十九轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/39（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 923：ω(n) 为奇数的计数（n≤N））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b37r39/`（9 `.man` + README）；新测试 `miscompile_probes::b37_r39_mertens_popcount_style_omega_parity_counts_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | N=10 | **7** |
  | T2_n_20 | N=20 | **12** |
  | T3_n_50 | N=50 | **25** |
  | T4_n_100 | N=100 | **43** |
  | T5_n_200 | N=200 | **91** |
  | T6_n_500 | N=500 | **228** |
  | T7_n_1000 | N=1000 | **212** |
  | T8_n_2000 | N=2000 | **192** |
  | T9_n_5000 | N=5000 | **172** |
- **可用**：ω(n) 为奇数的计数（n≤N）：N=10→7、N=20→12、N=50→25、N=100→43、N=200→91、N=500→228、N=1000→212、N=2000→192、N=5000→172 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r994` + MD `批 923`；行数 129 不变；`miscompile_probes` 939→**940/940**；tests 2865→**2866**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B37 clean 0/39（B28 clean 0/40）；不称 clean**。
- **下一步**：B37-R40（批 924）起直至 40/40（R40 全量 `miscompile_probes` checkpoint）；B37 40/40 后不停、自动开 B38 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
