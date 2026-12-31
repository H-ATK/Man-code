# B36-R14（B36 十四轮；GAP-25 / GL-11j 批 858）——**Σ n⁻¹ mod 257（1≤n≤N≤256）（Σ_{n=1..N} n⁻¹ mod257 之和 mod256（N=10/20/50/100/150/200/250/255/256；n⁻¹=n²⁵⁵ mod 257））4 O 级**（9 形状）；`miscompile_probes` 875/875；tests 2801；**B36 14/40**——2026-12-31

> **状态（B36-R14，2026-12-31）**：**B36 十四轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/14（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 858：Σ n⁻¹ mod 257（1≤n≤N≤256））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b36r14/`（9 `.man` + README）；新测试 `miscompile_probes::b36_r14_modular_inverse_sums_mod_257_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | N=10 | **27** |
  | T2_n_20 | N=20 | **110** |
  | T3_n_50 | N=50 | **34** |
  | T4_n_100 | N=100 | **101** |
  | T5_n_150 | N=150 | **7** |
  | T6_n_200 | N=200 | **19** |
  | T7_n_250 | N=250 | **165** |
  | T8_n_255 | N=255 | **128** |
  | T9_n_256 | N=256 | **128** |
- **可用**：Σ n⁻¹ mod 257（1≤n≤N≤256）：N=10→27、N=20→110、N=50→34、N=100→101、N=150→7、N=200→19、N=250→165、N=255→128、N=256→128 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r929` + MD `批 858`；行数 129 不变；`miscompile_probes` 874→**875/875**；tests 2800→**2801**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B36 clean 0/14（B28 clean 0/40）；不称 clean**。
- **下一步**：B36-R15（批 859）起直至 40/40；B36 40/40 后不停、自动开 B37 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
