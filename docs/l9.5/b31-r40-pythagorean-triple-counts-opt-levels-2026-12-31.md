# B31-R40（B31 四十轮；GAP-25 / GL-11j 批 684）——**勾股三元组计数（c≤N）（a≤b≤c≤N 且 a²+b²=c² 的三元组个数 mod256（N=10/20/30/50/100/200/300/500/1000））4 O 级**（9 形状）；`miscompile_probes` 701/701；tests 2627；**B31 40/40**——2026-12-31

> **状态（B31-R40，2026-12-31）**：**B31 四十轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/40（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 684：勾股三元组计数（c≤N））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b31r40/`（9 `.man` + README）；新测试 `miscompile_probes::b31_r40_pythagorean_triple_counts_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_10 | N=10 | **2** |
  | T2_n_20 | N=20 | **6** |
  | T3_n_30 | N=30 | **11** |
  | T4_n_50 | N=50 | **20** |
  | T5_n_100 | N=100 | **52** |
  | T6_n_200 | N=200 | **127** |
  | T7_n_300 | N=300 | **209** |
  | T8_n_500 | N=500 | **130** |
  | T9_n_1000 | N=1000 | **113** |
- **可用**：勾股三元组计数（c≤N）：N=10→2、N=20→6、N=30→11、N=50→20、N=100→52、N=200→127、N=300→209、N=500→130、N=1000→113 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r755` + MD `批 684`；行数 129 不变；`miscompile_probes` 700→**701/701**；tests 2626→**2627**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B31 clean 0/40（B28 clean 0/40）；不称 clean**。
- **下一步**：B31-R41（批 685）起直至 40/40；B31 40/40 后不停、自动开 B32 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R40）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **701 passed / 0 failed**（1540.59s）；R40 树（含 b31r1–b31r40 新测）；逐次 stderr 空。
- **clean 仍 0/40**（全量门未跑）→ 不称 clean。

## 4. CI 回填（~12:40 查询）
- success 28（R1–R11、R13–R17、R19–R30）；in_progress 10（R31–R40）；failure 2。
- 判读：未全绿 → 不称 clean；B31 clean 0/40。
