# B23-R23（B23 第二十三轮；GAP-25 / GL-11j 批 347）——**多级反馈队列 MLFQ（Q0/Q1/Q2 量子 1/2/4、到达入 Q0、未完成降级、最高非空队列优先）4 O 级**（9 形状）；`miscompile_probes` 364/364；tests 2290；**B23 23/40**——2026-12-29

> **状态（B23-R23，2026-12-29）**：**B23 第二十三轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/23（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 347：多级反馈队列 MLFQ）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r23/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r23_mlfq_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；4 进程 arr [0,1,2,3] burst [5,3,2,1]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_makespan | 11 | **11** |
  | T2_fin_p0 | 11 | **11** |
  | T3_fin_p1 | 8 | **8** |
  | T4_fin_p2 | 9 | **9** |
  | T5_fin_p3 | 4 | **4** |
  | T6_sum_wait | 15 | **15** |
  | T7_switches | 8 | **8** |
  | T8_first_run_sum | 6 | **6** |
  | T9_wait_p0 | 6 | **6** |
- **可用**：3 队列平铺 `q[12]`（每队列 4 槽）+ `qc[3]`；pop 队首左移；`qz=[1,2,4]`；到达 `arr[i]<=t` 入 Q0；找最小非空队列 `found`；运行 `min(qz, rem[p])`；未完成降级 `min(found+1,2)`；完成记 `fin[p]=t`、done++；空转 t++；统计等待 `fin−burst−arr`、切换数、首次运行和。
- **注意**：4 进程/arr 0..3/固定 burst；无新到达抢占细节分支（到达只在每步开始入队）；无优先级提升/公平性；输入写死；exit code 低 8 位。
- **异常记录（如实）**：首次运行 T5_fin_p3 时 -O0 曾返回 1（其余 3 级 4）；随后 15 次复跑（4 级各 5 次）与整轮重生成均稳定 4 → **未复现的一次性异常**，不称 miscompile 证据；继续观察。
- **矩阵**：JSON `summary.r418` + MD `批 347`；行数 129 不变；`miscompile_probes` 363→**364/364**；tests 2289→**2290**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/23（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R24（批 348）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
