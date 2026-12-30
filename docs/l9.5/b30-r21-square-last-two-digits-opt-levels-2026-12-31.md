# B30-R21（B30 第二十一轮；GAP-25 / GL-11j 批 625）——**平方数末两位统计（n=1..100：n² mod 100 的 0/1/4/9/16/25/36/49/11 计数）4 O 级**（9 形状）；`miscompile_probes` 642/642；tests 2568；**B30 21/40**——2026-12-31

> **状态（B30-R21，2026-12-31）**：**B30 第二十一轮**（**b29-takeover 接管唯一 core writer（D473；旧主线停手不写；`b25-takeover` 暂停）**；**B29 40/40 后不停、自动开 B30 40 轮**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；CI 查询（~00:00）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；B28 success 29；in_progress 10；failure 1（R22 windows-latest）；clean 0/21（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 625：平方数末两位统计）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b30r21/`（9 `.man` + README）；新测试 `miscompile_probes::b30_r21_square_last_two_digits_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_r_0 | 余数 0→10 | **10** |
  | T2_r_1 | 余数 1→4 | **4** |
  | T3_r_4 | 余数 4→4 | **4** |
  | T4_r_9 | 余数 9→4 | **4** |
  | T5_r_16 | 余数 16→4 | **4** |
  | T6_r_25 | 余数 25→10 | **10** |
  | T7_r_36 | 余数 36→4 | **4** |
  | T8_r_49 | 余数 49→4 | **4** |
  | T9_r_11 | 余数 11→0 | **0** |
- **可用**：1..100 的 n² mod 100 计数：0→10、1→4、4→4、9→4、16→4、25→10、36→4、49→4、11→0。
- **注意**：仅 N=100（逐数算 n²%100）；未测更大 N；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r696` + MD `批 625`；行数 129 不变；`miscompile_probes` 641→**642/642**；tests 2567→**2568**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~00:00 查询）/ 门 / 锁
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B30 clean 0/21（B28 clean 0/40）；不称 clean**。
- **下一步**：B30-R22（批 626）起直至 40/40；B30 40/40 后不停、自动开 B31 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
