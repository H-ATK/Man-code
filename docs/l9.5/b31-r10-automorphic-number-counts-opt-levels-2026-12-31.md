# B31-R10（B31 十轮；GAP-25 / GL-11j 批 654）——**自守数计数（≤N）（≤N 的 n² 末尾仍为 n 的数个数（N=10/100/1000/10000/50000/100000/500000/1000000/10000000））4 O 级**（9 形状）；`miscompile_probes` 671/671；tests 2597；**B31 10/40**——2026-12-31

> **状态（B31-R10，2026-12-31）**：**B31 十轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/10（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 654：自守数计数（≤N））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b31r10/`（9 `.man` + README）；新测试 `miscompile_probes::b31_r10_automorphic_number_counts_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | N=10 | **3** |
  | T2_n_100 | N=100 | **5** |
  | T3_n_1000 | N=1000 | **7** |
  | T4_n_10000 | N=10000 | **8** |
  | T5_n_50000 | N=50000 | **8** |
  | T6_n_100000 | N=100000 | **9** |
  | T7_n_500000 | N=500000 | **10** |
  | T8_n_1000000 | N=1000000 | **11** |
  | T9_n_10000000 | N=10000000 | **13** |
- **可用**：自守数计数（≤N）：N=10→3、N=100→5、N=1000→7、N=10000→8、N=50000→8、N=100000→9、N=500000→10、N=1000000→11、N=10000000→13 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r725` + MD `批 654`；行数 129 不变；`miscompile_probes` 670→**671/671**；tests 2596→**2597**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B31 clean 0/10（B28 clean 0/40）；不称 clean**。
- **下一步**：B31-R11（批 655）起直至 40/40；B31 40/40 后不停、自动开 B32 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R10）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **671 passed / 0 failed**（1581.16s）；R10 树（含 b31r1–b31r10 新测）；逐次 stderr 空。
- **clean 仍 0/10**（全量门未跑）→ 不称 clean。
