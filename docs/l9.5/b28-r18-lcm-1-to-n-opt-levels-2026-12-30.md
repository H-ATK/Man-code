# B28-R18（B28 第十八轮；GAP-25 / GL-11j 批 542）——**lcm(1..n) mod 256（按最大素数幂乘积：n=1/3/5/7/10/20/30/50/100）4 O 级**（9 形状）；`miscompile_probes` 559/559；tests 2485；**B28 18/40**——2026-12-30

> **状态（B28-R18，2026-12-30）**：**B28 第十八轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/18（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 542：lcm(1..n) mod 256）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r18/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r18_lcm_range_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_n_1 | lcm(1)=1 | **1** |
  | T2_n_3 | lcm(1..3)=6 | **6** |
  | T3_n_5 | lcm(1..5)=60 | **60** |
  | T4_n_7 | 420→164 | **164** |
  | T5_n_10 | 2520→216 | **216** |
  | T6_n_20 | →240 | **240** |
  | T7_n_30 | →176 | **176** |
  | T8_n_50 | →96 | **96** |
  | T9_n_100 | →192 | **192** |
- **可用**：lcm(1..n) mod 256：n=1→1、3→6、5→60、7→420→164、10→2520→216、20→240、30→176、50→96、100→192。
- **注意**：仅 n≤100；按素数幂分解（i64 内）；未测更大 n（精确 lcm 超 i64）；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r613` + MD `批 542`；行数 129 不变；`miscompile_probes` 558→**559/559**；tests 2484→**2485**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/18（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R19（批 543）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
