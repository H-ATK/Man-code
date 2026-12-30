# B28-R30（B28 第三十轮；GAP-25 / GL-11j 批 554）——**平方数的数字和统计（Σs(k²) mod256：100/1000/10000；最大位和；s(1)/s(144)/s(9801)）4 O 级**（9 形状）；`miscompile_probes` 571/571；tests 2497；**B28 30/40**——2026-12-30

> **状态（B28-R30，2026-12-30）**：**B28 第三十轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/30（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 554：平方数的数字和统计）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r30/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r30_square_digit_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sum_100 | Σs(k²) k≤100 → 200 | **200** |
  | T2_max_100 | 最大 31 | **31** |
  | T3_sum_1000 | →105 | **105** |
  | T4_max_1000 | 最大 46 | **46** |
  | T5_sum_10000 | →78 | **78** |
  | T6_max_10000 | 最大 63 | **63** |
  | T7_s_1 | s(1)=1 | **1** |
  | T8_s_12 | s(144)=9 | **9** |
  | T9_s_99 | s(9801)=18 | **18** |
- **可用**：平方数位和：Σ_{k≤100} s(k²)→200、最大 31；≤1000→105、最大 46；≤10000→78、最大 63；s(1²)=1、s(12²=144)=9、s(99²=9801)=18。
- **注意**：仅 k≤10000（k²≤1e8 于 i64 内）；未测更大/不证明位和分布；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r625` + MD `批 554`；行数 129 不变；`miscompile_probes` 570→**571/571**；tests 2496→**2497**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/30（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R31（批 555）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R30）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **571 passed / 0 failed**（1842.21s）；R30 树（含 b28r1–b28r30 新测）；逐次 stderr 空。
- **clean 仍 0/30**（全量门未跑）→ 不称 clean。
