# B19-R8（B19 第八轮；GAP-25 / GL-11j 批 174）——**回溯与枚举（全排列/组合/子集和/括号生成/N 皇后/网格单词搜索/组合总和/排列求和/岛屿计数） 4 O 级**（9 形状：R1、R2、R3、R4、R5、R6、R7、R8、R9）；`miscompile_probes` 191/191；tests 2117；B19 8/40——2026-12-29

> **状态（B19-R8，2026-12-29）**：**B19 第八轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R8；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 174：回溯与枚举（全排列/组合/子集和/括号生成/N 皇后/网格单词搜索/组合总和/排列求和/岛屿计数））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r8/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r8_backtracking_enumeration_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_permutations | 全排列 [1,2,3] → 6 个、首元素和 12 → 6*10+12=72 | **72** |
  | R2_combinations | 组合 C(5,2) → 10 个、元素总和 60 → 10*10+60=160 | **160** |
  | R3_subset_sums | 子集和 [1..5]：和为 7 的子集 3 个、全部子集 32 → 62 | **62** |
  | R4_parentheses | 括号生成 n=3 → 5 个合法序列、总左括号 15 → 65 | **65** |
  | R5_n_queens | N 皇后 n=4 → 2 解、n=6 → 4 解 → 24 | **24** |
  | R6_word_search | 3×3 网格单词搜索：3 查询命中 2、未命中 1 → 21 | **21** |
  | R7_combination_sum | 组合总和 [2,3,5] 目标和 8 → 3 种、硬币总数 9 → 39 | **39** |
  | R8_permutation_sum | [1,2,3,4] 全排列数值总和 66660 % 256 → 100 | **100** |
  | R9_islands | 3×3 网格岛屿计数 → 3 个岛、最大 3 → 33 | **33** |
- **可用**：递归回溯（`fn f(..., out: &mut [i64])` 输出累加）；`&mut [i64]` 数组 in-place 交换/还原；`&mut Vec<i64>` 路径 push/pop（`vec_pop` 结果须接住）；`&mut [bool]` 访问表；3×3 扁平网格 `[i64;9]` + 4 邻接递归；DFS 面积累加；`% 256` 校验；`out[0]` 计数 / `out[1]` 累加
- **注意**：规模写死（排列 3/4、组合 5 选 2、网格 3×3）；未测剪枝/记忆化；N 皇后 n=4/6；未测大 n 回溯爆炸；递归深度浅（≤6）；未测重复元素去重排列
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r8` → 1 passed（190 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2121/6/2115/2117。
- **矩阵**：JSON `summary.r245` + MD `批 174`；**行数 129 不变**；**`miscompile_probes` **191/191**（190→191）**（新测试 1 passed；`--list` 计数 191）；tests 2116→**2117**；evidence OK（**131/2121/6/2115/2117**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:41–03:41`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：in_progress/queued R1–R8。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/8；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R8；R1 起 push 前 `cargo fmt --check` 0；**B19 0/8 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 174 边界：规模写死（排列 3/4、组合 5 选 2、网格 3×3）；未测剪枝/记忆化；N 皇后 n=4/6；未测大 n 回溯爆炸；递归深度浅（≤6）；未测重复元素去重排列
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r8_backtracking_enumeration_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r8/`（9 `.man` + README）、矩阵（r245/批 174）、B19 台账、报告、P-540、21 §775、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R9+）**：GL-11j/GAP-25 批 175+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
