# B21-R13 探针（GAP-25/GL-11j 批 257）：**任务调度与优先级队列 II 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 257（错编译检测体系化；任务调度与优先级队列 II 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_fcfs_wait_sum | FCFS 等待和：arr=[0,0,0]、burst=[5,3,2] → 完成 5,8,10 → 等待 0+5+8=13 | 13 |
| T2_fcfs_turnaround | FCFS 周转和：arr=[0,1,2]、burst=[3,2,4] → 完成 3,5,9 → 周转 3+4+7=14 | 14 |
| T3_round_robin | RR q=2：burst=[5,4,2]（arr=0）→ 完成 11,10,6 → 等待和 6+6+4=16、makespan 11 → 171 | 171 |
| T4_priority_order | 非抢占优先级：burst=[4,3,2]、prio=[1,3,2] → 顺序 1,2,0 → 等待 0+3+5=8 | 8 |
| T5_edf_all_meet | EDF：burst=[2,2,2]、deadline=[3,5,6] → 完成 2,4,6 全 ≤ deadline → 按时 3 | 3 |
| T6_edf_misses | EDF 逾期：burst=[2,2,2]、deadline=[2,3,4] → 完成 2,4,6 → 逾期 2 个 → 2 | 2 |
| T7_priority_idle | 优先级+空闲：arr=[0,2,5]、burst=[2,2,2] → 完成 2,4,7；空闲 4–5 为 1、makespan 7 → 17 | 17 |
| T8_throughput_by_time | 吞吐量：FCFS burst=[2,3,1,4]（arr=0），T=6 → 完成 2,5,6,10 → 6 前完成 3 个 → 3 | 3 |
| T9_srtf_wait_makespan | SRTF：arr=[0,1,2]、burst=[6,4,2] → 完成 12,7,4 → 等待 6+2+0=8、makespan 12 → 92 | 92 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：FCFS 等待/周转（arrival 空闲推进 `if t<arr {t=arr}`）；RR 循环队列（q 数组/rem/时间片）；非抢占优先级（扫描最高 prio）；EDF（扫描最早 deadline + 逾期计数）；idle/makespan 统计；吞吐量（完成时刻 ≤ T）；SRTF（每步扫描 rem 最小已到达任务）
- **注意**：任务 ≤4、时间 ≤12；单位时间整数；未测真实抢占切换开销/多核/优先级反转；未测截止期非 EDF 最优与资源约束；未测大规模/随机；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
