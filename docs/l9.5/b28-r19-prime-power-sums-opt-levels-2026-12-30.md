# B28-R19（B28 第十九轮；GAP-25 / GL-11j 批 543）——**素数的平方和与立方和（mod256：≤50/100/1000/10000/100000 的 Σp²、Σp³）4 O 级**（9 形状）；`miscompile_probes` 560/560；tests 2486；**B28 19/40**——2026-12-30

> **状态（B28-R19，2026-12-30）**：**B28 第十九轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/19（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 543：素数平方和与立方和）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r19/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r19_prime_power_sums_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_psq_50 | Σp²≤50 → 226 | **226** |
  | T2_psq_100 | →4 | **4** |
  | T3_psq_1000 | →99 | **99** |
  | T4_psq_10000 | →248 | **248** |
  | T5_psq_100000 | →171 | **171** |
  | T6_pcube_100 | Σp³≤100 → 130 | **130** |
  | T7_pcube_1000 | →61 | **61** |
  | T8_pcube_10000 | →74 | **74** |
  | T9_pcube_100000 | →191 | **191** |
- **可用**：素数的幂和 mod256：Σp²：≤50→226、≤100→4、≤1000→99、≤10000→248、≤100000→171；Σp³：≤100→130、≤1000→61、≤10000→74、≤100000→191。
- **注意**：仅 p≤100000 的试除+幂和；不证明素数幂和公式；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r614` + MD `批 543`；行数 129 不变；`miscompile_probes` 559→**560/560**；tests 2485→**2486**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/19（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R20（批 544）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
