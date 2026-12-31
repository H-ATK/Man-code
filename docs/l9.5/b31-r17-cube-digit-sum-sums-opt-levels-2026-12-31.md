# B31-R17（B31 十七轮；GAP-25 / GL-11j 批 661）——**立方数数位和之和（Σ_{k≤n} 数位和(k³) mod256（n=10/20/50/100/200/500/1000/2000/5000））4 O 级**（9 形状）；`miscompile_probes` 678/678；tests 2604；**B31 17/40**——2026-12-31

> **状态（B31-R17，2026-12-31）**：**B31 十七轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/17（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 661：立方数数位和之和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b31r17/`（9 `.man` + README）；新测试 `miscompile_probes::b31_r17_cube_digit_sum_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | n=10 | **82** |
  | T2_n_20 | n=20 | **252** |
  | T3_n_50 | n=50 | **141** |
  | T4_n_100 | n=100 | **122** |
  | T5_n_200 | n=200 | **194** |
  | T6_n_500 | n=500 | **205** |
  | T7_n_1000 | n=1000 | **163** |
  | T8_n_2000 | n=2000 | **115** |
  | T9_n_5000 | n=5000 | **97** |
- **可用**：立方数数位和之和：n=10→82、n=20→252、n=50→141、n=100→122、n=200→194、n=500→205、n=1000→163、n=2000→115、n=5000→97 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r732` + MD `批 661`；行数 129 不变；`miscompile_probes` 677→**678/678**；tests 2603→**2604**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B31 clean 0/17（B28 clean 0/40）；不称 clean**。
- **下一步**：B31-R18（批 662）起直至 40/40；B31 40/40 后不停、自动开 B32 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
