# B28-R8（B28 第八轮；GAP-25 / GL-11j 批 532）——**全循环素数（period(p)=p−1：period(13/17/19/23/29/97)、≤100/1000 计数与和 mod256）4 O 级**（9 形状）；`miscompile_probes` 549/549；tests 2475；**B28 8/40**——2026-12-30

> **状态（B28-R8，2026-12-30）**：**B28 第八轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/8（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 532：全循环素数（1/p 的循环节））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r8/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r8_full_reptend_primes_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_period_13 | period(13)=6 | **6** |
  | T2_period_17 | period(17)=16 | **16** |
  | T3_period_19 | period(19)=18 | **18** |
  | T4_period_23 | period(23)=22 | **22** |
  | T5_period_29 | period(29)=28 | **28** |
  | T6_period_97 | period(97)=96 | **96** |
  | T7_cnt_100 | ≤100 全循环素数 9 个 | **9** |
  | T8_sum_100 | Σ→103 | **103** |
  | T9_cnt_1000 | ≤1000 60 个 | **60** |
- **可用**：1/p 循环节与全循环素数（OEIS A001913）：7,17,19,23,29,47,59,61,97,109,113,131,149,167,179,181,193,223,…；period(13)=6、period(17)=16、period(19)=18、period(23)=22、period(29)=28、period(97)=96；全循环素数 ≤100：9 个和→103；≤1000：60 个和→56。
- **注意**：仅 p≤1000 的 period 与全循环素数统计；未测更大 p/循环小数其它模式；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r603` + MD `批 532`；行数 129 不变；`miscompile_probes` 548→**549/549**；tests 2474→**2475**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/8（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R9（批 533）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
