# B30-R20（B30 第二十轮；GAP-25 / GL-11j 批 624）——**Collatz 最大峰值（3n+1 轨迹峰值：n=2/3/7/27/97/703/871/6171；Σn=1..100 mod256）4 O 级**（9 形状）；`miscompile_probes` 641/641；tests 2567；**B30 20/40**——2026-12-31

> **状态（B30-R20，2026-12-31）**：**B30 第二十轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/20（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 624：Collatz 最大峰值）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r20/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r20_collatz_max_peaks_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_2 | peak(2)=2 | **2** |
  | T2_n_3 | peak(3)=16 | **16** |
  | T3_n_7 | peak(7)=52 | **52** |
  | T4_n_27 | peak(27)=9232→16 | **16** |
  | T5_n_97 | peak(97)=9232→16 | **16** |
  | T6_n_703 | peak(703)=250504→136 | **136** |
  | T7_n_871 | peak(871)=190996→20 | **20** |
  | T8_n_6171 | peak(6171)=975400→40 | **40** |
  | T9_sum_100 | Σn=1..100→239 | **239** |
- **可用**：Collatz 最大峰值：peak(2)=2、peak(3)=16、peak(7)=52、peak(27)=9232→16、peak(97)=9232→16、peak(703)=250504→136、peak(871)=190996→20、peak(6171)=975400→40；Σn=1..100 peak(n)→239（mod256）。
- **注意**：仅 n≤6171（峰值 975400 于 i64 内）；未测更大 n；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r695` + MD `批 624`；行数 129 不变；`miscompile_probes` 640→**641/641**；tests 2566→**2567**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/20（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R21（批 625）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R20）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **641 passed / 0 failed**（1513.52s）；R20 树（含 b30r1–b30r20 新测）；逐次 stderr 空。
- **clean 仍 0/20**（全量门未跑）→ 不称 clean。
