# B19-R10（B19 第十轮；GAP-25 / GL-11j 批 176）——**动态规划进阶（打家劫舍环/硬币最少/硬币组合数/编辑距离/LIS/最大乘积子数组/带障碍路径/最大正方形/最长回文子序列） 4 O 级**（9 形状：D1、D2、D3、D4、D5、D6、D7、D8、D9）；`miscompile_probes` 193/193；tests 2119；B19 10/40——2026-12-29

> **状态（B19-R10，2026-12-29）**：**B19 第十轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R10；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 176：动态规划进阶（打家劫舍环/硬币最少/硬币组合数/编辑距离/LIS/最大乘积子数组/带障碍路径/最大正方形/最长回文子序列））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r10/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r10_dp_advanced_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | D1_house_robber | 打家劫舍（[2,7,9,3,1]）：线性 12、环形 11 → 131 | **131** |
  | D2_coin_change_min | 硬币最少（[1,2,5]、amount 11）→ 3 枚、金额 11 → 41 | **41** |
  | D3_coin_change_ways | 硬币组合数（[1,2,5]、amount 10，顺序无关）→ 10 | **10** |
  | D4_edit_distance | 编辑距离：horse→ros=3、intention→execution=5 → 35 | **35** |
  | D5_lis | 最长递增子序列（[10,9,2,5,3,7,101,18]）→ 长 4、n 8 → 48 | **48** |
  | D6_max_product_subarray | 最大乘积子数组（[2,3,-2,4]→6；[-2,0,-1]→0）→ 60 | **60** |
  | D7_unique_paths_obstacle | 带障碍路径（3×3，中心障碍）→ 2 条；无障碍 6 条 → 26 | **26** |
  | D8_maximal_square | 最大正方形（4×4 矩阵）→ 边长 3、面积 9 → 93 | **93** |
  | D9_longest_palindrome_subseq | 最长回文子序列：bbbab→4、cbbd→2 → 42 | **42** |
- **可用**：滚动变量 DP（打家劫舍）；`[i64; 12]` 一维 DP 按金额/容量顺序；`[[i64; 10]; 10]` 二维 DP（编辑距离/LIS/最大正方形/LPS）；`&s[i-1..i]` 单字符切片 `str_eq` 比较；`&a[0..4]`/`&a[1..5]` 切片子区间；`min3` 辅助；棋盘障碍 `dp=0` 门；最大正方形 `1+min3(上,左,左上)`；LPS 区间 DP（`dp[i][j] = dp[i+1][j-1]+2` 或 `max(dp[i+1][j], dp[i][j-1])`）
- **注意**：规模写死（字符串 ≤9、数组 ≤8、网格 3×3/4×4）；未测大输入/记忆化；编辑距离为 9×9 上限；LPS 未测空串；未测空间优化滚动数组；未测负权
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r10` → 1 passed（192 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2123/6/2117/2119。
- **矩阵**：JSON `summary.r247` + MD `批 176`；**行数 129 不变**；**`miscompile_probes` **193/193**（192→193）**（新测试 1 passed；`--list` 计数 193）；tests 2118→**2119**；evidence OK（**131/2123/6/2117/2119**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

- **R10 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **193 passed / 0 failed（585.75s）**（含 B17 144 基线 + B18 39 + B19 R1–R10 10 个新测试）。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:45–03:45`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：in_progress/queued R1–R10。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/10；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R10；R1 起 push 前 `cargo fmt --check` 0；**B19 0/10 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 176 边界：规模写死（字符串 ≤9、数组 ≤8、网格 3×3/4×4）；未测大输入/记忆化；编辑距离为 9×9 上限；LPS 未测空串；未测空间优化滚动数组；未测负权
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r10_dp_advanced_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r10/`（9 `.man` + README）、矩阵（r247/批 176）、B19 台账、报告、P-542、21 §777、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R11+）**：GL-11j/GAP-25 批 177+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
