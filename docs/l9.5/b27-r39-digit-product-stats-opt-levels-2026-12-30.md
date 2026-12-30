# B27-R39（B27 第三十九轮；GAP-25 / GL-11j 批 523）——**数位积 p(n)=∏各位数字的统计（Σp(n) mod256：≤100/1000/10000/100000；积=0/1 计数、最大数位积）4 O 级**（9 形状）；`miscompile_probes` 540/540；tests 2466；**B27 39/40**——2026-12-30

> **状态（B27-R39，2026-12-30）**：**B27 第三十九轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~14:50）：B25 success 40；B26 success 40；B27 success 19；in_progress 9；queued 1；failure 1（R3）；clean 0/39（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 523：数位积统计）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b27r39/`（9 `.man` + README）；新测试 `miscompile_probes::b27_r39_digit_product_stats_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_dpsum_100 | Σ dp(1..100) mod256（22） | **22** |
  | T2_dpsum_1000 | →11 | **11** |
  | T3_dpsum_10000 | →28 | **28** |
  | T4_dpsum_100000 | →25 | **25** |
  | T5_cnt0_1000 | 含 0 数字（积=0）的 n≤1000：181 | **181** |
  | T6_cnt1_1000 | 积=1（全为 1）的 3 个 | **3** |
  | T7_max_1000_mod256 | 最大数位积 729→217 | **217** |
  | T8_max_10000_mod256 | 最大数位积 6561→161 | **161** |
  | T9_cnt0_10000_mod256 | 积=0 的 2620→60 | **60** |
- **可用**：数位积统计：Σ p(1..100)→22、≤1000→11、≤10000→28、≤100000→25；≤1000 中含 0 数字（积=0）181 个、积=1（1,11,111）3 个；最大数位积 ≤1000=729（999）→217、≤10000=6561（9999）→161；≤10000 积=0 共 2620→60 个。
- **注意**：仅 n≤100000 的逐位乘积；不证明公式/未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r594` + MD `批 523`；行数 129 不变；`miscompile_probes` 539→**540/540**；tests 2465→**2466**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~14:50 查询）/ 门 / 锁
- **CI 查询（~14:50）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 30 run：success 19（R1、R2、R4–R20）；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；in_progress 9（R21–R29；windows-latest 挂起，其他 3 job success）；queued 1（R30）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B27 clean 0/39（B24 clean 0/40）；不称 clean**。
- **下一步**：B27-R40（批 524）起直至 40/40（R40 全量 `miscompile_probes` checkpoint）；B27 40/40 后不停、自动开 B28 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
