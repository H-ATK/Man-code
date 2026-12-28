# B20-R10（B20 第十轮；GAP-25 / GL-11j 批 215）——**状态压缩 DP（TSP/哈密顿路径/集合覆盖/等和划分/子集和计数/皇后计数/任务分配/独立集计数/最大权独立集） 4 O 级**（9 形状：D1、D2、D3、D4、D5、D6、D7、D8、D9）；`miscompile_probes` 232/232；tests 2158；B20 10/40——2026-12-29

> **状态（B20-R10，2026-12-29）**：**B20 第十轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 2 轮（R1、R3）；in_progress/queued R2、R4–R10；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 215：状态压缩 DP（TSP/哈密顿路径/集合覆盖/等和划分/子集和计数/皇后计数/任务分配/独立集计数/最大权独立集））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r10/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r10_bitmask_dp_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | D1_tsp | TSP 4 城距离矩阵 bitmask DP → 最短回路 21 | **21** |
  | D2_hamilton_paths | 哈密顿路径（从 0 出发，4 节点图）共 4 条、终点 3 有 2 条 → 42 | **42** |
  | D3_set_cover | 集合覆盖（6 元素、5 个集合掩码）：最小 2 个、可行对 1 组 → 21 | **21** |
  | D4_equal_partition | 等和划分：[1,5,11,5] 可（half 11）、[1,2,3,5] 奇数和不可 → 10 | **10** |
  | D5_subset_sum_count | 位掩码子集和计数 [1..5] 和为 7 → 3 个（{2,5},{3,4},{1,2,4}）、5 元素 → 35 | **35** |
  | D6_n_queens_bitmask | 位掩码 N 皇后计数：n=5 → 10、n=4 → 2 → 102 | **102** |
  | D7_task_assign | 4 工人 4 任务 bitmask/枚举最小最大负载 = 2、4 任务 → 24 | **24** |
  | D8_independent_sets | C5 环位掩码独立集计数 → 11 个、5 节点 → 115 | **115** |
  | D9_max_weight_independent | C5 最大权独立集 权重 [3,4,5,2,7] → 12（{2,4}）、5 节点 → 125 | **125** |
- **可用**：位掩码 DP `dp:[i64; 2^n*n]` 用 `m*4+u` 索引；`if ((m>>v)&1)==0 { nm=m|(1<<v) }` 转移；TSP 回程收尾；哈密顿路径计数；集合覆盖 `dp[m|s]=min(dp[m]+1)`；等和划分子集和（倒序 0/1）；位掩码子集枚举计数；位运算 N 皇后 `cols/d1/d2` 递归；4 重循环枚举任务分配；C5 独立集/最大权独立集（边表判定）
- **注意**：n≤6（位掩码 ≤32 或 64）；权值小；未测 n>20；未测 64 位以上大状态；未测带浮点权；未测剪枝优化；TSP 仅 4 城；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r10` → 1 passed（231 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2162/6/2156/2158。
- **矩阵**：JSON `summary.r286` + MD `批 215`；**行数 129 不变**；**`miscompile_probes` **232/232**（231→232）**（新测试 1 passed；`--list` 计数 232）；tests 2157→**2158**；evidence OK（**131/2162/6/2156/2158**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **R10 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **232 passed / 0 failed（753.40s）**（B19 222 → B20 232；R1–R10 全量）。
- **读数**：`local 06:10–06:10`（Asia/Shanghai）。
- **B20 CI**：success 2 轮（R1、R3）；in_progress/queued R2、R4–R10。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/10；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 2 轮（R1、R3）；in_progress/queued R2、R4–R10；R1 起 push 前 `cargo fmt --check` 0；**B20 0/10 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 215 边界：n≤6（位掩码 ≤32 或 64）；权值小；未测 n>20；未测 64 位以上大状态；未测带浮点权；未测剪枝优化；TSP 仅 4 城；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r10_bitmask_dp_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r10/`（9 `.man` + README）、矩阵（r286/批 215）、B20 台账、报告、P-582、21 §817、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R11+）**：GL-11j/GAP-25 批 216+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
