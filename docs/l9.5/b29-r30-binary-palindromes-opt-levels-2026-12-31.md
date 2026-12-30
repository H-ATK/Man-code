# B29-R30（B29 第三十轮；GAP-25 / GL-11j 批 594）——**二进制回文数计数（1..N：二进制回文；N=10/50/100/500/1000/5000/10000/50000/100000；mod256）4 O 级**（9 形状）；`miscompile_probes` 611/611；tests 2537；**B29 30/40**——2026-12-31

> **状态（B29-R30，2026-12-31）**：**B29 第三十轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/30（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 594：二进制回文数计数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b29r30/`（9 `.man` + README）；新测试 `miscompile_probes::b29_r30_binary_palindromes_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | ≤10→5 | **5** |
  | T2_n_50 | ≤50→12 | **12** |
  | T3_n_100 | ≤100→19 | **19** |
  | T4_n_500 | ≤500→45 | **45** |
  | T5_n_1000 | ≤1000→61 | **61** |
  | T6_n_5000 | ≤5000→140 | **140** |
  | T7_n_10000 | ≤10000→204 | **204** |
  | T8_n_50000 | ≤50000→449→193 | **193** |
  | T9_n_100000 | ≤100000→644→132 | **132** |
- **可用**：二进制回文数（OEIS A006995）：1,3,5,7,9,15,17,21,27,31,33,45,51,63,65,73,85,93,99,…；≤10→5、≤50→12、≤100→19、≤500→45、≤1000→61、≤5000→140、≤10000→204、≤50000→449→193、≤100000→644→132。
- **注意**：仅 N≤100000（逐数位反转检查）；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r665` + MD `批 594`；行数 129 不变；`miscompile_probes` 610→**611/611**；tests 2536→**2537**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B29 clean 0/30（B28 clean 0/40）；不称 clean**。
- **下一步**：B29-R31（批 595）起直至 40/40；B29 40/40 后不停、自动开 B30 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R30）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **611 passed / 0 failed**（1427.81s）；R30 树（含 b29r1–b29r30 新测）；逐次 stderr 空。
- **clean 仍 0/30**（全量门未跑）→ 不称 clean。
