# B28-R5（B28 第五轮；GAP-25 / GL-11j 批 529）——**实践数（Stewart 判据：≤100/1000/10000 计数与和 mod256、prac(1/12/14)）4 O 级**（9 形状）；`miscompile_probes` 546/546；tests 2472；**B28 5/40**——2026-12-30

> **状态（B28-R5，2026-12-30）**：**B28 第五轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/5（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 529：实践数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r5/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r5_practical_numbers_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_cnt_100 | ≤100 实践数 30 个 | **30** |
  | T2_sum_100 | Σ→75 | **75** |
  | T3_cnt_1000 | ≤1000 198 个 | **198** |
  | T4_sum_1000 | Σ→217 | **217** |
  | T5_cnt_10000_mod256 | ≤10000 1456→176 | **176** |
  | T6_sum_10000 | Σ→139 | **139** |
  | T7_prac_1 | 1 是实践数 | **1** |
  | T8_prac_12 | 12 是实践数 | **1** |
  | T9_prac_14 | 14 不是实践数 | **0** |
- **可用**：实践数（OEIS A005153）：1,2,4,6,8,12,16,18,20,24,28,30,32,36,40,42,48,54,56,60,…；≤100：30 个和 75；≤1000：198 个和→217；≤10000：1456→176 个和→139；prac(12)=1、prac(14)=0。
- **注意**：仅 n≤10000；Stewart 判据（未证明）；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r600` + MD `批 529`；行数 129 不变；`miscompile_probes` 545→**546/546**；tests 2471→**2472**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/5（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R6（批 530）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
