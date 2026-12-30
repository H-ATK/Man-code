# B28-R10（B28 第十轮；GAP-25 / GL-11j 批 534）——**平方三角数（递推 a_n=34a_{n−1}−a_{n−2}+2：第 1/3/5 个、≤100/100000/1e9 计数与和 mod256）4 O 级**（9 形状）；`miscompile_probes` 551/551；tests 2477；**B28 10/40**——2026-12-30

> **状态（B28-R10，2026-12-30）**：**B28 第十轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~19:05）：B25 success 40；B26 success 40；B27 success 29；in_progress 10；failure 1（R3）；clean 0/10（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 534：平方三角数）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b28r10/`（9 `.man` + README）；新测试 `miscompile_probes::b28_r10_square_triangular_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_st_1 | 第 1 个平方三角数=1 | **1** |
  | T2_st_3_mod256 | 第 3 个=1225→201 | **201** |
  | T3_st_5_mod256 | 第 5 个=1413721→89 | **89** |
  | T4_cnt_100 | ≤100 2 个 | **2** |
  | T5_sum_100 | Σ→37 | **37** |
  | T6_cnt_100000 | ≤100000 4 个 | **4** |
  | T7_sum_100000 | Σ→126 | **126** |
  | T8_cnt_1e9 | ≤1e9 6 个 | **6** |
  | T9_sum_1e9 | Σ→27 | **27** |
- **可用**：平方三角数（OEIS A001110）：1,36,1225,41616,1413721,48024900,1631432881,…；递推 a_n=34a_{n−1}−a_{n−2}+2；第 1/3/5 个=1/1225→201/1413721→89；≤100：2 个和→37；≤100000：4 个和→126；≤1e9：6 个和→27。
- **注意**：仅 ≤1e9 的递推序列（i64 内）；未测更大项/不证明递推；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r605` + MD `批 534`；行数 129 不变；`miscompile_probes` 550→**551/551**；tests 2476→**2477**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~19:05 查询）/ 门 / 锁
- **CI 查询（~19:05）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40；windows-latest 挂起；R35–R40 另 linux-full in_progress）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B28 clean 0/10（B24 clean 0/40）；不称 clean**。
- **下一步**：B28-R11（批 535）起直至 40/40；B28 40/40 后不停、自动开 B29 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R10）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **551 passed / 0 failed**（1648.25s）；R10 树（含 b28r1–b28r10 新测）；逐次 stderr 空。
- **clean 仍 0/10**（全量门未跑）→ 不称 clean。
