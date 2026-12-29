# B23-R13（B23 第十三轮；GAP-25 / GL-11j 批 337）——**莫队算法（块排序/双指针移动/不同值计数/答案）4 O 级**（9 形状）；`miscompile_probes` 354/354；tests 2280；**B23 13/40（按用户指令本轮后暂停）**——2026-12-29

> **状态（B23-R13，2026-12-29）**：**B23 第十三轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令：本轮（B23-R13）结束后先暂停——暂停点 B23 13/40；不自动开 B23-R14/B24；恢复需用户指令**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/13（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 337：莫队算法）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r13/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r13_mos_algorithm_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；arr=[1,2,1,3,2,4,1,2]，5 查询 (l,r)：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_ans_0_3 | 3 | **3** |
  | T2_ans_2_6 | 4 | **4** |
  | T3_ans_4_7 | 3 | **3** |
  | T4_ans_1_5 | 4 | **4** |
  | T5_sum_answers | 和 18 | **18** |
  | T6_first_sorted_r | 3 | **3** |
  | T7_max_answer | 4 | **4** |
  | T8_n_queries | 5 | **5** |
  | T9_last_answer | 3 | **3** |
- **可用**：块大小 2；key = 块*100 + (偶块 ? r : 100−r)，选择排序 `ord`；`cnt[5]` 计数、`dist` 不同值数；add/remove 时 `cnt==1`/`cnt==0` 调 dist；双指针 `curL/curR` 四向移动；答案写回原 query 下标 `ans[qi]`；后缀和/最大/首排序 r/末答案。
- **注意**：仅 8 元素/5 查询/定块 2；值域 1..4 写死；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r408` + MD `批 337`；行数 129 不变；`miscompile_probes` 353→**354/354**；tests 2279→**2280**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. 暂停 / CI / 门 / 锁
- **用户指令（2026-12-29 约 21:40）：“本轮结束后先暂停”** → 完成 B23-R13（本报告 commit/push）后暂停：**B23 13/40；不自动开下一轮/不开 B24；恢复需用户明确指令**。
- **CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun；未全绿 → 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/13；不称 clean**。
- **下一步**：暂停；恢复后从 **B23-R14（批 338）** 继续至 40/40，之后不停自动开 B24 40 轮（每 40 轮自动续批）；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
