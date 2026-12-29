# B23-R21（B23 第二十一轮；GAP-25 / GL-11j 批 345）——**死锁检测（wait-for 图/等待链/环/环长/死锁进程数）4 O 级**（9 形状）；`miscompile_probes` 362/362；tests 2288；**B23 21/40**——2026-12-29

> **状态（B23-R21，2026-12-29）**：**B23 第二十一轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/21（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 345：死锁检测）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r21/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r21_deadlock_detection_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；owner [0,1,2,-1]；A req [1,2,0,3]；B req [1,0,3,3]；C req [1,3,3,0]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_A_deadlocked | 死锁 3 | **3** |
  | T2_A_cycle_len | 环长 3 | **3** |
  | T3_A_has_cycle | 有环 1 | **1** |
  | T4_B_deadlocked | 死锁 2 | **2** |
  | T5_B_cycle_len | 环长 2 | **2** |
  | T6_C_has_cycle | 无环 0 | **0** |
  | T7_C_deadlocked | 0 | **0** |
  | T8_A_deadlocked_sum | pid 和 3 | **3** |
  | T9_B_deadlocked_sum | pid 和 1 | **1** |
- **可用**：`owner[4]` 资源→进程（−1 空闲）；`req[4]` 进程→资源；`wait[p]=owner[req[p]]`；沿等待链走 ≤n 步，若回到 p → 在环上（steps=环长）；统计死锁数/最小 pid/环长/pid 和；`dead(owner,req,n)` 返回 `[cnt,minp,cyc,sum]`。
- **注意**：单实例资源/每进程至多 1 请求/固定 4 进程；只检测不恢复；未测多实例/资源分配图；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r416` + MD `批 345`；行数 129 不变；`miscompile_probes` 361→**362/362**；tests 2287→**2288**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/21（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R22（批 346）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
