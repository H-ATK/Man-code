# B19-R34（B19 第三十四轮；GAP-25 / GL-11j 批 200）——**动态规划变体（0/1 背包/完全背包/矩阵链/树形 DP/不同子序列/等和划分/目标和/最长公共子串/最小路径和） 4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 217/217；tests 2143；B19 34/40——2026-12-29

> **状态（B19-R34，2026-12-29）**：**B19 第三十四轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 24 轮（R1–R23、R26）；in_progress/queued R24–R25、R27–R34；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 200：动态规划变体（0/1 背包/完全背包/矩阵链/树形 DP/不同子序列/等和划分/目标和/最长公共子串/最小路径和））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r34/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r34_dp_variants_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_knapsack01 | 0/1 背包 w[2,3,4,5] v[3,4,5,6] cap 5 → 最大 7 → 75 | **75** |
  | P2_unbounded_knapsack | 完全背包 (2,3)(3,4)(4,5) cap 6 → 3+3+3=9 → 96 | **96** |
  | P3_matrix_chain | 矩阵链 [10,20,30,40] 最小代价 18000、%256 → 80 | **80** |
  | P4_tree_dp_rob | 树形 DP（打家劫舍 III）：树 [3,2,3,0,3,0,1] → 最大 7、7 节点 → 77 | **77** |
  | P5_distinct_subsequences | 不同子序列 "aba" → 含空 7、非空 6 → 63 | **63** |
  | P6_partition_equal | 等和划分：[1,5,11,5] 是、[1,2,3,5] 否（奇和）、[2,2,3,3] 是 → 是2、否1 → 21 | **21** |
  | P7_target_sum | 目标和 [1,1,1,1,1] target 3 → 5 种、个数 5 → 55 | **55** |
  | P8_longest_common_substring | 最长公共子串 "abcde"/"abfde" → 长 2、n=5 → 25 | **25** |
  | P9_min_path_sum | 最小路径和 [[1,3,1],[1,5,1],[4,2,1]] → 7、3 行 → 73 | **73** |
- **可用**：1D 背包 DP（容量倒序 `while c >= w` 0/1；正序完全背包）；区间 DP（矩阵链 3D 维度、`min over k`）；树形 DP（堆式树 `[i64;7]` + 跨层孙下标 `4i+3..4i+6`，take/skip 取 max）；不同子序列计数 `2*dp[i-1]-dp[last-1]`；`[bool; 32]` 子集和倒序；目标和偏移数组（`off=5`）；LCS 子串 `dp[i][j]=dp[i-1][j-1]+1`；网格最小路径和 `grid+min(上,左)`
- **注意**：容量/规模写死（cap 5–6、矩阵 3 个、网格 3×3、字符串 5）；整数无溢出；未测二维费用背包/树形依赖背包/区间 DP 其它；未测空间压缩说明；矩阵链返回值取 %256
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r34` → 1 passed（216 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2147/6/2141/2143。
- **矩阵**：JSON `summary.r271` + MD `批 200`；**行数 129 不变**；**`miscompile_probes` **217/217**（216→217）**（新测试 1 passed；`--list` 计数 217）；tests 2142→**2143**；evidence OK（**131/2147/6/2141/2143**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:05–05:05`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 24 轮（R1–R23、R26）；in_progress/queued R24–R25、R27–R34。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/34；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 24 轮（R1–R23、R26）；in_progress/queued R24–R25、R27–R34；R1 起 push 前 `cargo fmt --check` 0；**B19 0/34 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 200 边界：容量/规模写死（cap 5–6、矩阵 3 个、网格 3×3、字符串 5）；整数无溢出；未测二维费用背包/树形依赖背包/区间 DP 其它；未测空间压缩说明；矩阵链返回值取 %256
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r34_dp_variants_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r34/`（9 `.man` + README）、矩阵（r271/批 200）、B19 台账、报告、P-566、21 §801、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R35+）**：GL-11j/GAP-25 批 201+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
