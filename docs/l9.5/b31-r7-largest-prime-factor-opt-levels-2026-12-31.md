# B31-R7（B31 七轮；GAP-25 / GL-11j 批 651）——**最大质因数（n 的最大质因数 mod256（n=10/50/100/210/1000/5000/10000/99991/100000））4 O 级**（9 形状）；`miscompile_probes` 668/668；tests 2594；**B31 7/40**——2026-12-31

> **状态（B31-R7，2026-12-31）**：**B31 七轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/7（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 651：最大质因数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b31r7/`（9 `.man` + README）；新测试 `miscompile_probes::b31_r7_largest_prime_factor_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | n=10 | **5** |
  | T2_n_50 | n=50 | **5** |
  | T3_n_100 | n=100 | **5** |
  | T4_n_210 | n=210 | **7** |
  | T5_n_1000 | n=1000 | **5** |
  | T6_n_5000 | n=5000 | **5** |
  | T7_n_10000 | n=10000 | **5** |
  | T8_n_99991 | n=99991 | **151** |
  | T9_n_100000 | n=100000 | **5** |
- **可用**：最大质因数：n=10→5、n=50→5、n=100→5、n=210→7、n=1000→5、n=5000→5、n=10000→5、n=99991→151、n=100000→5 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r722` + MD `批 651`；行数 129 不变；`miscompile_probes` 667→**668/668**；tests 2593→**2594**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B31 clean 0/7（B28 clean 0/40）；不称 clean**。
- **下一步**：B31-R8（批 652）起直至 40/40；B31 40/40 后不停、自动开 B32 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
