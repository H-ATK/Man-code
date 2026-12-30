# B30-R32（B30 第三十二轮；GAP-25 / GL-11j 批 636）——**素数间隙最大值（≤N 相邻素数最大间隙：N=100/500/1000/5000/10000/20000/30000/50000/100000）4 O 级**（9 形状）；`miscompile_probes` 653/653；tests 2579；**B30 32/40**——2026-12-31

> **状态（B30-R32，2026-12-31）**：**B30 第三十二轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/32（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 636：素数间隙最大值）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r32/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r32_max_prime_gap_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_100 | ≤100→8 | **8** |
  | T2_n_500 | ≤500→14 | **14** |
  | T3_n_1000 | ≤1000→20 | **20** |
  | T4_n_5000 | ≤5000→34 | **34** |
  | T5_n_10000 | ≤10000→36 | **36** |
  | T6_n_20000 | ≤20000→52 | **52** |
  | T7_n_30000 | ≤30000→52 | **52** |
  | T8_n_50000 | ≤50000→72 | **72** |
  | T9_n_100000 | ≤100000→72 | **72** |
- **可用**：素数间隙最大值（相邻素数差）：≤100→8、≤500→14、≤1000→20、≤5000→34、≤10000→36、≤20000→52、≤30000→52、≤50000→72、≤100000→72。
- **注意**：仅 N≤100000；is_prime 试除；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r707` + MD `批 636`；行数 129 不变；`miscompile_probes` 652→**653/653**；tests 2578→**2579**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/32（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R33（批 637）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
