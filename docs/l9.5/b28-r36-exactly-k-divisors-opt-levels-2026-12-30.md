# B28-R36（B28 第三十六轮；GAP-25 / GL-11j 批 560）——**恰好有 k 个正约数的数（≤1000 计数 mod256：k=2/3/4/5/6/8/12/16/24）4 O 级**（9 形状）；`miscompile_probes` 577/577；tests 2503；**B28 36/40**——2026-12-30

> **状态（B28-R36，2026-12-30）**：**B28 第三十六轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/36（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 560：恰好有 k 个正约数的数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r36/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r36_exactly_k_divisors_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_k_2 | k=2（素数）：168 个 | **168** |
  | T2_k_3 | k=3：11 个 | **11** |
  | T3_k_4 | k=4：292→36 个 | **36** |
  | T4_k_5 | k=5：3 个 | **3** |
  | T5_k_6 | k=6：110 个 | **110** |
  | T6_k_8 | k=8：180 个 | **180** |
  | T7_k_12 | k=12：97 个 | **97** |
  | T8_k_16 | k=16：48 个 | **48** |
  | T9_k_24 | k=24：16 个 | **16** |
- **可用**：恰好 k 个正约数（≤1000 计数）：k=2（素数）168、k=3（素平方）11、k=4 292→36、k=5 3、k=6 110、k=8 180、k=12 97、k=16 48、k=24 16；k=2 时 ≤100 为 25、k=4 时 ≤100 为 32。
- **注意**：仅 n≤1000 的试除约数计数；不证明约数个数公式；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r631` + MD `批 560`；行数 129 不变；`miscompile_probes` 576→**577/577**；tests 2502→**2503**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/36（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R37（批 561）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
