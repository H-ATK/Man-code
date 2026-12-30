# B30-R40（B30 第四十轮；GAP-25 / GL-11j 批 644）——**素数之和（Σ_{p≤N} p：N=10/20/50/100/500/1000/5000/10000/100000；mod256）4 O 级**（9 形状）；`miscompile_probes` 661/661；tests 2587；**B30 40/40**——2026-12-31

> **状态（B30-R40，2026-12-31）**：**B30 第四十轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/40（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 644：素数之和（≤N））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r40/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r40_sum_of_primes_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | ≤10→17 | **17** |
  | T2_n_20 | ≤20→77 | **77** |
  | T3_n_50 | ≤50→72 | **72** |
  | T4_n_100 | ≤100→1060→36 | **36** |
  | T5_n_500 | ≤500→32 | **32** |
  | T6_n_1000 | ≤1000→76127→95 | **95** |
  | T7_n_5000 | ≤5000→104 | **104** |
  | T8_n_10000 | ≤10000→5736396→204 | **204** |
  | T9_n_100000 | ≤100000→454396537→121 | **121** |
- **可用**：素数之和：≤10→17、≤20→77、≤50→72、≤100→1060→36、≤500→32、≤1000→76127→95、≤5000→104、≤10000→5736396→204、≤100000→454396537→121。
- **注意**：仅 N≤100000；is_prime 试除；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r715` + MD `批 644`；行数 129 不变；`miscompile_probes` 660→**661/661**；tests 2586→**2587**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/40（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R41（批 645）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R40）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **661 passed / 0 failed**（1548.39s）；R40 树（含 b30r1–b30r40 新测）；逐次 stderr 空。
- **clean 仍 0/40**（全量门未跑）→ 不称 clean。

## 4. CI 回填（~06:50 查询）
- success 29（R1–R25、R27–R30）；in_progress 10（R31–R40）；failure 1。
- 判读：未全绿 → 不称 clean；B30 clean 0/40。
