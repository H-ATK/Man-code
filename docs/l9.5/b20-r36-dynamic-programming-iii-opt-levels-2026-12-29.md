# B20-R36（B20 第三十六轮；GAP-25 / GL-11j 批 241）——**动态规划 III（打家劫舍/买卖股票一次/多次/LIS/零钱兑换/零钱组合数/LCS/01 背包/三角形最小路径和） 4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 258/258；tests 2184；B20 36/40——2026-12-29

> **状态（B20-R36，2026-12-29）**：**B20 第三十六轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 24 轮（R1–R22、R24、R27）；in_progress/queued R23、R25–R26、R28–R36；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 241：动态规划 III（打家劫舍/买卖股票一次/多次/LIS/零钱兑换/零钱组合数/LCS/01 背包/三角形最小路径和））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r36/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r36_dynamic_programming_iii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_house_robber | 打家劫舍：[2,7,9,3,1]→12、[2,1,1,2]→4 → 124 | **124** |
  | P2_stock_once | 买卖股票一次：[7,1,5,3,6,4]→5、[7,6,4,3,1]→0 → 50 | **50** |
  | P3_stock_multi | 买卖股票多次：[7,1,5,3,6,4]→7、[1,2,3,4,5]→4 → 74 | **74** |
  | P4_lis | 最长递增子序列 [10,9,2,5,3,7,101,18] → 长 4、8 元素 → 48 | **48** |
  | P5_coin_change_min | 零钱兑换 coins[1,2,5] amount 11 → 3 枚、11 → 41 | **41** |
  | P6_coin_combinations | 零钱组合数 coins[1,2,5] amount 5 → 4 种、5 → 45 | **45** |
  | P7_lcs | LCS：abcde/ace→3、abc/def→0 → 30 | **30** |
  | P8_knapsack01 | 01 背包 weights[1,3,4,5] values[1,4,5,7] cap7 → 最优 9、cap 7 → 97 | **97** |
  | P9_triangle_min_path | 三角形最小路径和 [[2],[3,4],[6,5,7],[4,1,8,3]] → 11、4 层 → 114 | **114** |
- **可用**：滚动变量 DP（`p2/p1` 打家劫舍、`min` 股票）；`dp[i]=max(dp[j]+1)` LIS；完全背包（正向 `for x in c..=amt`）最小硬币/组合计数；LCS 二维表（`a[i-1]==b[j-1] ? dp[i-1][j-1]+1 : max(dp[i-1][j],dp[i][j-1])`）；01 背包逆序 `x` 更新；三角形自底向上 `dp[j]=tri[i][j]+min(dp[j],dp[j+1])`
- **注意**：数组 ≤8、容量 ≤11；整数；未测树形 DP/区间 DP/状压 DP（前批已覆盖）；未测大容量/性能；未测滚动数组优化；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r36` → 1 passed（257 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2188/6/2182/2184。
- **矩阵**：JSON `summary.r312` + MD `批 241`；**行数 129 不变**；**`miscompile_probes` **258/258**（257→258）**（新测试 1 passed；`--list` 计数 258）；tests 2183→**2184**；evidence OK（**131/2188/6/2182/2184**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:28–07:28`（Asia/Shanghai）。
- **B20 CI**：success 24 轮（R1–R22、R24、R27）；in_progress/queued R23、R25–R26、R28–R36。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/36；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 24 轮（R1–R22、R24、R27）；in_progress/queued R23、R25–R26、R28–R36；R1 起 push 前 `cargo fmt --check` 0；**B20 0/36 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 241 边界：数组 ≤8、容量 ≤11；整数；未测树形 DP/区间 DP/状压 DP（前批已覆盖）；未测大容量/性能；未测滚动数组优化；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r36_dynamic_programming_iii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r36/`（9 `.man` + README）、矩阵（r312/批 241）、B20 台账、报告、P-608、21 §843、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R37+）**：GL-11j/GAP-25 批 242+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
