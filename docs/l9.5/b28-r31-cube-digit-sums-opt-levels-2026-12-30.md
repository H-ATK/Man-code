# B28-R31（B28 第三十一轮；GAP-25 / GL-11j 批 555）——**立方数的数字和统计（Σs(k³) mod256：100/1000/10000；最大位和；s(1)/s(1728)/s(970299)）4 O 级**（9 形状）；`miscompile_probes` 572/572；tests 2498；**B28 31/40**——2026-12-30

> **状态（B28-R31，2026-12-30）**：**B28 第三十一轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/31（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 555：立方数的数字和统计）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r31/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r31_cube_digit_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_sum_100 | Σs(k³) k≤100 → 122 | **122** |
  | T2_max_100 | 最大 44 | **44** |
  | T3_sum_1000 | →163 | **163** |
  | T4_max_1000 | 最大 63 | **63** |
  | T5_sum_10000 | →189 | **189** |
  | T6_max_10000 | 最大 82 | **82** |
  | T7_s_1 | s(1)=1 | **1** |
  | T8_s_12 | s(1728)=18 | **18** |
  | T9_s_99 | s(970299)=36 | **36** |
- **可用**：立方数位和：Σ_{k≤100} s(k³)→122、最大 44；≤1000→163、最大 63；≤10000→189、最大 82；s(1)=1、s(1728)=18、s(970299)=36。
- **注意**：仅 k≤10000（k³≤1e12 于 i64 内）；未测更大/不证明位和分布；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r626` + MD `批 555`；行数 129 不变；`miscompile_probes` 571→**572/572**；tests 2497→**2498**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/31（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R32（批 556）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
