# B23-R27（B23 第二十七轮；GAP-25 / GL-11j 批 351）——**稳定婚姻 Gale-Shapley（偏好表/提议/拒绝/换人/稳定性阻塞对检查）4 O 级**（9 形状）；`miscompile_probes` 368/368；tests 2294；**B23 27/40**——2026-12-29

> **状态（B23-R27，2026-12-29）**：**B23 第二十七轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/27（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 351：稳定婚姻 Gale-Shapley）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r27/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r27_stable_matching_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；3 男 3 女：男偏好 [0,1,2],[1,0,2],[0,1,2]；wrank [1,0,2],[0,2,1],[0,1,2]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_wife_m0 | 1 | **1** |
  | T2_wife_m1 | 0 | **0** |
  | T3_wife_m2 | 2 | **2** |
  | T4_proposals | 7 | **7** |
  | T5_blocking | 0 | **0** |
  | T6_stable | 1 | **1** |
  | T7_men_rank_sum | 4 | **4** |
  | T8_women_rank_sum | 2 | **2** |
  | T9_matched | 3 | **3** |
- **可用**：`mp[9]` 男偏好表（行×3）；`wrank[9]` 女对男的排名（行×3）；`wife[3]`/`husband[3]`/`nxt[3]`/`free[3]` 栈（fc）；循环：取栈顶男 m，向其下一选择 w 提议 prop++；w 空 → 配对；否则比 `wrank[w][m] < wrank[w][cur]` → 换人（cur 放回栈）；否则 m 回栈；统计男排名和/女排名和/配对；稳定性：对所有 m,w≠wife[m]，男更偏好 w 且 w 更偏好 m → blocking++；stable=blocking==0 且 matched==3。
- **注意**：仅 3×3 一组偏好；固定男女各 3；无不完全偏好/平手/串行/多对多；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r422` + MD `批 351`；行数 129 不变；`miscompile_probes` 367→**368/368**；tests 2293→**2294**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/27（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R28（批 352）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
