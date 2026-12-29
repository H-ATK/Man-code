# B21-R13（B21 第十三轮；GAP-25 / GL-11j 批 257）——**任务调度与优先级队列 II 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 274/274；tests 2200；B21 13/40——2026-12-29

> **状态（B21-R13，2026-12-29）**：**B21 第十三轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 success 6 轮（R1–R6）；in_progress/queued R7–R11；B20 success 39 轮（R1–R39）；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 257：任务调度与优先级队列 II）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r13/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r13_task_scheduling_priority_queue_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_fcfs_wait_sum | FCFS 等待和：arr=[0,0,0]、burst=[5,3,2] → 完成 5,8,10 → 等待 0+5+8=13 | **13** |
  | T2_fcfs_turnaround | FCFS 周转和：arr=[0,1,2]、burst=[3,2,4] → 完成 3,5,9 → 周转 3+4+7=14 | **14** |
  | T3_round_robin | RR q=2：burst=[5,4,2]（arr=0）→ 完成 11,10,6 → 等待和 6+6+4=16、makespan 11 → 171 | **171** |
  | T4_priority_order | 非抢占优先级：burst=[4,3,2]、prio=[1,3,2] → 顺序 1,2,0 → 等待 0+3+5=8 | **8** |
  | T5_edf_all_meet | EDF：burst=[2,2,2]、deadline=[3,5,6] → 完成 2,4,6 全 ≤ deadline → 按时 3 | **3** |
  | T6_edf_misses | EDF 逾期：burst=[2,2,2]、deadline=[2,3,4] → 完成 2,4,6 → 逾期 2 个 → 2 | **2** |
  | T7_priority_idle | 优先级+空闲：arr=[0,2,5]、burst=[2,2,2] → 完成 2,4,7；空闲 4–5 为 1、makespan 7 → 17 | **17** |
  | T8_throughput_by_time | 吞吐量：FCFS burst=[2,3,1,4]（arr=0），T=6 → 完成 2,5,6,10 → 6 前完成 3 个 → 3 | **3** |
  | T9_srtf_wait_makespan | SRTF：arr=[0,1,2]、burst=[6,4,2] → 完成 12,7,4 → 等待 6+2+0=8、makespan 12 → 92 | **92** |
- **可用**：FCFS 等待/周转（arrival 空闲推进 `if t<arr {t=arr}`）；RR 循环队列（q 数组/rem/时间片）；非抢占优先级（扫描最高 prio）；EDF（扫描最早 deadline + 逾期计数）；idle/makespan 统计；吞吐量（完成时刻 ≤ T）；SRTF（每步扫描 rem 最小已到达任务）
- **注意**：任务 ≤4、时间 ≤12；单位时间整数；未测真实抢占切换开销/多核/优先级反转；未测截止期非 EDF 最优与资源约束；未测大规模/随机；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r13` → 1 passed（273 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2204/6/2198/2200。
- **矩阵**：JSON `summary.r328` + MD `批 257`；**行数 129 不变**；**`miscompile_probes` **274/274**（273→274）**（新测试 1 passed；`--list` 计数 274）；tests 2199→**2200**；evidence OK（**131/2204/6/2198/2200**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:46`（Asia/Shanghai）。
- **CI**：B21 success 6 轮（R1–R6）；in_progress/queued R7–R11。
- **B20 CI**：B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 success 6 轮（R1–R6）；in_progress/queued R7–R11；R1 起 push 前 `cargo fmt --check` 0；**B21 0/13 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 257 边界：任务 ≤4、时间 ≤12；单位时间整数；未测真实抢占切换开销/多核/优先级反转；未测截止期非 EDF 最优与资源约束；未测大规模/随机；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r13_task_scheduling_priority_queue_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r13/`（9 `.man` + README）、矩阵（r328/批 257）、B21 台账、报告、P-625、21 §860、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R14+）**：GL-11j/GAP-25 批 258+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
