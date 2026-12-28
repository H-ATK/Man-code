# B20-R30（B20 第三十轮；GAP-25 / GL-11j 批 235）——**图搜索应用（最大岛屿面积/岛屿数量/腐烂橘子/被围绕区域/单词搜索 DFS/迷宫最短路/01 矩阵多源 BFS/可达格子数/邻接矩阵 BFS 距离和） 4 O 级**（9 形状：G1、G2、G3、G4、G5、G6、G7、G8、G9）；`miscompile_probes` 252/252；tests 2178；B20 30/40——2026-12-29

> **状态（B20-R30，2026-12-29）**：**B20 第三十轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 17 轮（R1–R17）；in_progress/queued R18–R30；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 235：图搜索应用（最大岛屿面积/岛屿数量/腐烂橘子/被围绕区域/单词搜索 DFS/迷宫最短路/01 矩阵多源 BFS/可达格子数/邻接矩阵 BFS 距离和））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r30/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r30_graph_search_applications_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | G1_max_island_area | 最大岛屿面积 4×4 网格（岛 3/4/1）→ 最大 4、3 岛 → 43 | **43** |
  | G2_island_count | 岛屿数量（同 4×4 网格）→ 3 岛、4×4 → 34 | **34** |
  | G3_rotting_oranges | 腐烂橘子 [[2,1,1],[1,1,0],[0,1,1]] 多源 BFS → 4 分钟、9 格 → 49 | **49** |
  | G4_surrounded_regions | 被围绕区域：4×4 边界全 0、内部 (1,1)/(2,2)=1 → 捕获 2 → 24 | **24** |
  | G5_word_search | 单词搜索 3×3 网格：abc/abe/cfi/cba 4 词找到（aei 对角不可达）→ 45 | **45** |
  | G6_maze_shortest | 5×5 迷宫 BFS（0 通路/1 墙）：(0,0)→(4,4) 最短 8 步 → 85 | **85** |
  | G7_01_matrix_sum | 01 矩阵最近 0 距离（多源 BFS）：1 格距离 1/1/2/1 → 和 5、3×3 → 53 | **53** |
  | G8_reachable_cells | 迷宫 BFS 从 (0,0) 可达 19 格、5×5 → 195 | **195** |
  | G9_adj_bfs_distance | 邻接矩阵 BFS（5 点，边 0-1/0-2/1-3/2-3/3-4）：0 到各点距离 [0,1,1,2,3]，和 7、5 点 → 75 | **75** |
- **可用**：网格 BFS（`Vec` 队列或数组队列 `q[qt]=idx`、`qh/qt`）；4 邻接 `(±1,0)/(0,±1)`；岛屿面积/数量（seen 数组）；多源 BFS 腐烂橘子（初值 2 全部入队、时间=层数）；边界 BFS 标记不被围绕的 1 → 其余 1 为被捕获；单词搜索 DFS（`&mut [i64]` 临时标记 `-1` + 回溯恢复）；迷宫最短路/可达格；01 矩阵最近 0 距离（多源）；邻接矩阵 BFS 距离和
- **注意**：网格 3×3–5×5；4 邻接；未测 8 邻接/加权图/Dijkstra；未测超大网格/递归深度；单词搜索仅 3×3 5 词；迷宫仅 5×5；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r30` → 1 passed（251 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2182/6/2176/2178。
- **矩阵**：JSON `summary.r306` + MD `批 235`；**行数 129 不变**；**`miscompile_probes` **252/252**（251→252）**（新测试 1 passed；`--list` 计数 252）；tests 2177→**2178**；evidence OK（**131/2182/6/2176/2178**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **R30 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **252 passed / 0 failed（841.18s）**（B19 222 → B20 252；R1–R30 全量）。
- **读数**：`local 07:08–07:08`（Asia/Shanghai）。
- **B20 CI**：success 17 轮（R1–R17）；in_progress/queued R18–R30。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/30；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 17 轮（R1–R17）；in_progress/queued R18–R30；R1 起 push 前 `cargo fmt --check` 0；**B20 0/30 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 235 边界：网格 3×3–5×5；4 邻接；未测 8 邻接/加权图/Dijkstra；未测超大网格/递归深度；单词搜索仅 3×3 5 词；迷宫仅 5×5；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r30_graph_search_applications_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r30/`（9 `.man` + README）、矩阵（r306/批 235）、B20 台账、报告、P-602、21 §837、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R31+）**：GL-11j/GAP-25 批 236+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
