# B20-R32（B20 第三十二轮；GAP-25 / GL-11j 批 237）——**约束满足与回溯（括号生成/N 皇后/子集和/组合数 Pascal 三角/第 k 个排列/数独校验/数独求解/幂集/有效括号） 4 O 级**（9 形状：C1、C2、C3、C4、C5、C6、C7、C8、C9）；`miscompile_probes` 254/254；tests 2180；B20 32/40——2026-12-29

> **状态（B20-R32，2026-12-29）**：**B20 第三十二轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R32；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 237：约束满足与回溯（括号生成/N 皇后/子集和/组合数 Pascal 三角/第 k 个排列/数独校验/数独求解/幂集/有效括号））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r32/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r32_constraint_backtracking_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_bracket_generation | 括号生成计数：n=3→5、n=4→14 → 64 | **64** |
  | C2_subset_sum_count | 子集和计数 [1,2,3,4,5] target 5 → 3 组（5/1+4/2+3）、5 元素 → 35 | **35** |
  | C3_combinations | 组合数 Pascal：C(5,2)=10、C(6,3)=20 → 120 | **120** |
  | C4_kth_permutation | 第 k 个排列：[1,2,3] 第 3 个字典序（1-based）→ [2,1,3] → 213 | **213** |
  | C5_n_queens | N 皇后计数：4→2、5→10、6→4 → 304%256=48 | **48** |
  | C6_sudoku_validate | 数独校验：合法终盘有 9 有效行、9 有效列、9 有效宫 → 999%256=231 | **231** |
  | C7_sudoku_solve | 数独回溯求解（经典题）→ (0,0)=5、(8,8)=9 → 59 | **59** |
  | C8_power_set | 幂集：{1,2,3} 8 个子集、子集元素和总计 24 → 104 | **104** |
  | C9_valid_brackets | 有效括号：()[]{} 是、([)] 否、{[]} 是 → 101 | **101** |
- **可用**：递归回溯模板（`fn bt(...) i64` 统计/求解）；括号生成 `o<n`/`c<o`；N 皇后位掩码 `cols|d1|d2` 三个 i64；子集枚举 2^n mask 求和计数；Pascal 三角 `C[n][k]=C[n-1][k-1]+C[n-1][k]`；next_permutation（找升序尾、交换、反转后缀）；数独 `can`（行/列/3×3 宫）+ 回溯填数；幂集和；有效括号栈（开括号入栈、闭括号匹配）
- **注意**：规模小（N≤6、数独 9×9 经典题、括号 ≤4 对）；整数；未测剪枝优化/记忆化；未测多解数独；数独题依赖唯一解；未测超时性能；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r32` → 1 passed（253 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2184/6/2178/2180。
- **矩阵**：JSON `summary.r308` + MD `批 237`；**行数 129 不变**；**`miscompile_probes` **254/254**（253→254）**（新测试 1 passed；`--list` 计数 254）；tests 2179→**2180**；evidence OK（**131/2184/6/2178/2180**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:24–07:24`（Asia/Shanghai）。
- **B20 CI**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R32。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/32；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R32；R1 起 push 前 `cargo fmt --check` 0；**B20 0/32 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 237 边界：规模小（N≤6、数独 9×9 经典题、括号 ≤4 对）；整数；未测剪枝优化/记忆化；未测多解数独；数独题依赖唯一解；未测超时性能；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r32_constraint_backtracking_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r32/`（9 `.man` + README）、矩阵（r308/批 237）、B20 台账、报告、P-604、21 §839、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R33+）**：GL-11j/GAP-25 批 238+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
