# B28-R21（B28 第二十一轮；GAP-25 / GL-11j 批 545）——**反序相加（n→n+rev(n) 至回文，上限 30 步：steps(19/89/1/11/196)、≤100 步数和/最大、≤1000 未收敛数/步数和）4 O 级**（9 形状）；`miscompile_probes` 562/562；tests 2488；**B28 21/40**——2026-12-30

> **状态（B28-R21，2026-12-30）**：**B28 第二十一轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/21（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 545：反序相加（回文迭代））
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r21/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r21_reverse_and_add_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_steps_19 | 19→2 步 | **2** |
  | T2_steps_89 | 89→24 步 | **24** |
  | T3_steps_1 | 1→0 步 | **0** |
  | T4_steps_11 | 11→0 步 | **0** |
  | T5_sum_100 | ≤100 步数和→178 | **178** |
  | T6_max_100 | ≤100 最大 24 | **24** |
  | T7_notok_1000 | ≤1000 未收敛 13 个 | **13** |
  | T8_sum_1000 | ≤1000 步数和→101 | **101** |
  | T9_steps_196 | 196→30（cap，未收敛） | **30** |
- **可用**：反序相加：19→2 步（19+91=110→121）、89→24 步、1/11→0 步；≤100 步数和→178、最大 24；≤1000 步数和（cap30）→101、30 步内未收敛 13 个（含 196）；196→30（cap）未收敛。
- **注意**：cap=30（i64 内最大中间值 ~1.76e16 对 ≤1000）；Lychrel 未证明；未测更大 N；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r616` + MD `批 545`；行数 129 不变；`miscompile_probes` 561→**562/562**；tests 2487→**2488**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/21（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R22（批 546）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
