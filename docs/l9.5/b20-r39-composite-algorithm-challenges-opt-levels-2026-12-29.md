# B20-R39（B20 第三十九轮；GAP-25 / GL-11j 批 244）——**综合算法挑战（成绩统计/接雨水/合并区间/约瑟夫环/螺旋矩阵/区间最大重叠/灯泡开关/最长有效括号/矩阵置零） 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 261/261；tests 2187；B20 39/40——2026-12-29

> **状态（B20-R39，2026-12-29）**：**B20 第三十九轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 28 轮（R1–R28）；in_progress/queued R29–R39；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 244：综合算法挑战（成绩统计/接雨水/合并区间/约瑟夫环/螺旋矩阵/区间最大重叠/灯泡开关/最长有效括号/矩阵置零））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r39/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r39_composite_algorithm_challenges_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_score_stats | 成绩 [88,92,75,92,60]：均分 81、最高 92、及格 5 人 → 902%256=134 | **134** |
  | T2_trapping_rain | 接雨水 [0,1,0,2,1,0,1,3,2,1,2,1] → 6、12 元素 → 72 | **72** |
  | T3_merge_intervals | 合并区间 [[1,3],[2,6],[8,10],[15,18]] → 3 段、总长 10 → 40 | **40** |
  | T4_josephus | 约瑟夫环 n=7、k=3 → 幸存者下标 3（0-based）→ 37 | **37** |
  | T5_spiral_matrix | 螺旋遍历 [[1,2,3],[4,5,6],[7,8,9]] → [1,2,3,6,9,8,7,4,5]：第 5 个 9、和 45 → 135 | **135** |
  | T6_max_overlap | 区间最大重叠 [[0,30],[5,10],[15,20]] → 峰值 2、3 段 → 23 | **23** |
  | T7_bulb_switch | 灯泡开关 n=10 → 亮灯 = 完美平方数 3 个 → 3*10+10=40 | **40** |
  | T8_longest_valid_parens | 最长有效括号："(()"→2、")()())"→4 → 24 | **24** |
  | T9_set_matrix_zero | 矩阵置零 [[1,1,1],[1,0,1],[1,1,1]] → 中心置零后 5 个 0、3×3 → 59 | **59** |
- **可用**：成绩均分/最高/及格计数；接雨水双指针 `lm/rm`（`h[l]<h[r]` 时 `w+=lm-h[l]`）；区间合并（按起点排序、`cur_end` 延展）；约瑟夫环 `r=(r+k)%i`；螺旋遍历 4 边界 `top/bottom/left/right`；区间最大重叠 O(n²)；灯泡完美平方计数；最长有效括号栈（base=-1 重置）；矩阵置零（标记行/列后计数）
- **注意**：规模小（≤12 元素、3×3 矩阵）；整数；未测大规模/随机化；未测边界输入（空数组等）；未测浮点；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r39` → 1 passed（260 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2191/6/2185/2187。
- **矩阵**：JSON `summary.r315` + MD `批 244`；**行数 129 不变**；**`miscompile_probes` **261/261**（260→261）**（新测试 1 passed；`--list` 计数 261）；tests 2186→**2187**；evidence OK（**131/2191/6/2185/2187**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:33–07:33`（Asia/Shanghai）。
- **B20 CI**：success 28 轮（R1–R28）；in_progress/queued R29–R39。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/39；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 28 轮（R1–R28）；in_progress/queued R29–R39；R1 起 push 前 `cargo fmt --check` 0；**B20 0/39 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 244 边界：规模小（≤12 元素、3×3 矩阵）；整数；未测大规模/随机化；未测边界输入（空数组等）；未测浮点；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r39_composite_algorithm_challenges_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r39/`（9 `.man` + README）、矩阵（r315/批 244）、B20 台账、报告、P-611、21 §846、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R40+）**：GL-11j/GAP-25 批 245+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
