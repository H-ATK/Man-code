# B21-R6（B21 第六轮；GAP-25 / GL-11j 批 250）——**数独与拉丁方 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 267/267；tests 2193；B21 6/40——2026-12-29

> **状态（B21-R6，2026-12-29）**：**B21 第六轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 250：数独与拉丁方）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r6/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r6_sudoku_latin_square_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_row_check | 行校验：合法 4×4 数独 4 行各为 1..4 → 行合法数 4 → 4*10+4=44 | **44** |
  | T2_column_check | 列校验：合法盘 4 列各为 1..4 → 列合法数 4 → 4*10+3=43 | **43** |
  | T3_box_check | 2×2 宫校验：合法盘 4 宫各为 1..4 → 宫合法数 4 → 4*10+2=42 | **42** |
  | T4_full_valid | 全盘合法：行 4/列 4/宫 4 → all_ok 1 → 1*10+1=11 | **11** |
  | T5_invalid_rows | 破坏一行：grid[0]=3 → 行 0/列 0/宫 0 冲突，其余 3 行合法 → 3*10+3=33 | **33** |
  | T6_latin_vs_sudoku | 拉丁方≠数独：行 4/列 4 合法但 4 宫全冲突 → latin 1、sudoku 0 → 10 | **10** |
  | T7_candidate_single | 候选数：谜题 (0,1) 行缺 {2,4}、列缺 {1,2}、宫缺 {2,3} → 候选 {2} → 1*10+2=12 | **12** |
  | T8_candidate_totals | 空白 8 格、候选总数 8（每格唯一候选）→ 8*10+8=88 | **88** |
  | T9_backtrack_solve | 回溯求解 4×4 数独：8 空位 → 唯一解，解后全盘合法 → 8*10+1=81 | **81** |
- **可用**：4×4 数独 flat `[i64; 16]`；位掩码行/列/宫校验（1<<v 去重）；全盘合法判定；破坏行导致行/列/宫冲突；拉丁方（行/列合法但宫冲突）与数独区分；候选数 `cand_count`（行∪列∪宫排除）；空白候选总数；回溯求解 `solve`（首个空格 + can_place + 撤销）
- **注意**：仅 4×4（2×2 宫）；未测 9×9/更大；候选唯一解由构造保证；未测多解计数/剪枝/难度；未测位运算以外的加速；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r6` → 1 passed（266 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2197/6/2191/2193。
- **矩阵**：JSON `summary.r321` + MD `批 250`；**行数 129 不变**；**`miscompile_probes` **267/267**（266→267）**（新测试 1 passed；`--list` 计数 267）；tests 2192→**2193**；evidence OK（**131/2197/6/2191/2193**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:13`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1–R5。
- **B20 CI**：B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1–R5；R1 起 push 前 `cargo fmt --check` 0；**B21 0/6 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 250 边界：仅 4×4（2×2 宫）；未测 9×9/更大；候选唯一解由构造保证；未测多解计数/剪枝/难度；未测位运算以外的加速；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r6_sudoku_latin_square_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r6/`（9 `.man` + README）、矩阵（r321/批 250）、B21 台账、报告、P-618、21 §853、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R7+）**：GL-11j/GAP-25 批 251+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
