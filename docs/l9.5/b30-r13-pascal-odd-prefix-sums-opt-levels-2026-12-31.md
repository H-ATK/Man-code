# B30-R13（B30 第十三轮；GAP-25 / GL-11j 批 617）——**杨辉三角前 n 行奇数总个数（Σ2^popcount(k)：n=10/15/20/30/31/50/63/100/255；mod256）4 O 级**（9 形状）；`miscompile_probes` 634/634；tests 2560；**B30 13/40**——2026-12-31

> **状态（B30-R13，2026-12-31）**：**B30 第十三轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/13（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 617：杨辉三角前 n 行奇数总个数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r13/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r13_pascal_odd_prefix_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | n=10→37 | **37** |
  | T2_n_15 | n=15→81 | **81** |
  | T3_n_20 | n=20→103 | **103** |
  | T4_n_30 | n=30→211 | **211** |
  | T5_n_31 | n=31→243 | **243** |
  | T6_n_50 | n=50→169 | **169** |
  | T7_n_63 | n=63→217 | **217** |
  | T8_n_100 | n=100→235 | **235** |
  | T9_n_255 | n=255→161 | **161** |
- **可用**：杨辉三角前 n 行（0..n）奇数总个数 Σ2^popcount(k)：n=10→37、15→81、20→103、30→211、31→243、50→169、63→217、100→235、255→161（mod256）。
- **注意**：仅 n≤255；未测更大 n；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r688` + MD `批 617`；行数 129 不变；`miscompile_probes` 633→**634/634**；tests 2559→**2560**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/13（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R14（批 618）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
