# B20-R22（B20 第二十二轮；GAP-25 / GL-11j 批 227）——**数据聚合与报表（分组求和/总均值/竞赛排名/分桶直方图/中位数与 p90/运行和/二维透视/移动平均/Top-3） 4 O 级**（9 形状：A1、A2、A3、A4、A5、A6、A7、A8、A9）；`miscompile_probes` 244/244；tests 2170；B20 22/40——2026-12-29

> **状态（B20-R22，2026-12-29）**：**B20 第二十二轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 12 轮（R1–R11、R13）；in_progress/queued R12、R14–R22；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 227：数据聚合与报表（分组求和/总均值/竞赛排名/分桶直方图/中位数与 p90/运行和/二维透视/移动平均/Top-3））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r22/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r22_data_aggregation_reports_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | A1_group_sum | 分组求和：A=25、B=27、C=5 → 最大 27、3 组 → 273%256=17 | **17** |
  | A2_group_mean | 总均值：A[10,20,30]、B[5,15] → 80/5=16、5 条 → 165 | **165** |
  | A3_competition_rank | 竞赛排名 [90,85,85,70,95] → 秩 [2,3,3,5,1]，秩和 14、5 人 → 145 | **145** |
  | A4_histogram_buckets | 分桶直方图 ages[12,23,35,47,18,29,55] /20 → [2,3,2] → 232 | **232** |
  | A5_percentile | 中位数 55（(50+60)/2）、p90 下标 8 → 90 → (55*10+90)%256=128 | **128** |
  | A6_running_sum | 运行和 [3,1,4,1,5] → [3,4,8,9,14]：和 38、最大 14 → 138 | **138** |
  | A7_pivot | 3×2 透视 [[5,7],[3,8],[6,2]]：总和 31、最大行和 12 → 322%256=66 | **66** |
  | A8_moving_average | 滑窗 3 均值 [2,4,6,8,10] → 4/6/8（3 窗）→ 18*10+3=183 | **183** |
  | A9_top3 | Top-3：[5,9,2,8,7,1] → 9+8+7=24、3 个 → 243 | **243** |
- **可用**：`HashMap<i64,i64>` 分组累加（键=部门码 65/66/67）；数组分组求和/总均值；竞赛排名 `1 + 严格大于计数`；分桶 `age/20` 计数；中位数 `(a[4]+a[5])/2`、p90 下标 `(90*(n-1))/100`；运行和；3×2 透视行和/列和/总；滑窗 3 均值；降序冒泡 Top-3 和
- **注意**：数据 5–10 条、整数；未测浮点均值/NaN；未测多级分组/排序稳定性；p90 线性插值未用（取最近秩）；透视仅 3×2；未测大表/表连接；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r22` → 1 passed（243 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2174/6/2168/2170。
- **矩阵**：JSON `summary.r298` + MD `批 227`；**行数 129 不变**；**`miscompile_probes` **244/244**（243→244）**（新测试 1 passed；`--list` 计数 244）；tests 2169→**2170**；evidence OK（**131/2174/6/2168/2170**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:56–06:56`（Asia/Shanghai）。
- **B20 CI**：success 12 轮（R1–R11、R13）；in_progress/queued R12、R14–R22。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/22；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 12 轮（R1–R11、R13）；in_progress/queued R12、R14–R22；R1 起 push 前 `cargo fmt --check` 0；**B20 0/22 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 227 边界：数据 5–10 条、整数；未测浮点均值/NaN；未测多级分组/排序稳定性；p90 线性插值未用（取最近秩）；透视仅 3×2；未测大表/表连接；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r22_data_aggregation_reports_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r22/`（9 `.man` + README）、矩阵（r298/批 227）、B20 台账、报告、P-594、21 §829、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R23+）**：GL-11j/GAP-25 批 228+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
