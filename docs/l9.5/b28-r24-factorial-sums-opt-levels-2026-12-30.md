# B28-R24（B28 第二十四轮；GAP-25 / GL-11j 批 548）——**阶乘和 Σ_{k=1..n} k! mod 256（n=1/3/5/6/7/8/10/20/50）4 O 级**（9 形状）；`miscompile_probes` 565/565；tests 2491；**B28 24/40**——2026-12-30

> **状态（B28-R24，2026-12-30）**：**B28 第二十四轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/24（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 548：阶乘和 Σk! mod 256）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r24/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r24_factorial_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_s_1 | S1=1 | **1** |
  | T2_s_3 | S3=9 | **9** |
  | T3_s_5 | S5=153 | **153** |
  | T4_s_6 | S6=105 | **105** |
  | T5_s_7 | S7=25 | **25** |
  | T6_s_8 | S8=153 | **153** |
  | T7_s_10 | S10=25 | **25** |
  | T8_s_20 | S20=25 | **25** |
  | T9_s_50 | S50=25 | **25** |
- **可用**：阶乘和 mod256：Σk!：n=1→1、3→9、5→153、6→105、7→25、8→153、9→25、n≥10→25（10! 含 2^8 → 0 mod256）；8!=40320→128、9!→128、10!→0。
- **注意**：仅 n≤50；mod256 下 k≥10 的 k!≡0；未测精确大阶乘；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r619` + MD `批 548`；行数 129 不变；`miscompile_probes` 564→**565/565**；tests 2490→**2491**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/24（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R25（批 549）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
