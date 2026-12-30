# B28-R37（B28 第三十七轮；GAP-25 / GL-11j 批 561）——**数位和为完全平方数（≤100/1000/10000 计数与和 mod256；dssq(9)/dssq(2)/dssq(11)）4 O 级**（9 形状）；`miscompile_probes` 578/578；tests 2504；**B28 37/40**——2026-12-30

> **状态（B28-R37，2026-12-30）**：**B28 第三十七轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/37（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 561：数位和为完全平方数的数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r37/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r37_digit_sum_squares_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_cnt_100 | ≤100 21 个 | **21** |
  | T2_sum_100 | Σ→212 | **212** |
  | T3_cnt_1000 | ≤1000 149 个 | **149** |
  | T4_sum_1000 | Σ→204 | **204** |
  | T5_cnt_10000_mod256 | ≤10000 1242→218 | **218** |
  | T6_sum_10000 | Σ→57 | **57** |
  | T7_ok_9 | 9 位和 9=3² | **1** |
  | T8_ok_2 | 2 位和 2 非平方 | **0** |
  | T9_ok_11 | 11 位和 2 非平方 | **0** |
- **可用**：数位和为完全平方数：≤100：21 个和→212；≤1000：149 个和→204；≤10000：1242→218 个和→57；9 位和 9 是平方、2/11 位和 2 非平方。
- **注意**：仅 n≤10000 的位和+平方判定；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r632` + MD `批 561`；行数 129 不变；`miscompile_probes` 577→**578/578**；tests 2503→**2504**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/37（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R38（批 562）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
