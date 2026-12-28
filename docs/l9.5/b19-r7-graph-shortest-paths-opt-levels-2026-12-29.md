# B19-R7（B19 第七轮；GAP-25 / GL-11j 批 173）——**图最短路与可达性（Floyd 全源/传递闭包/三色环检测/二分图/Kahn 拓扑/朴素 Dijkstra/Bellman-Ford/最短路计数/不可达对） 4 O 级**（9 形状：G1、G2、G3、G4、G5、G6、G7、G8、G9）；`miscompile_probes` 190/190；tests 2116；B19 7/40——2026-12-29

> **状态（B19-R7，2026-12-29）**：**B19 第七轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R7；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 173：图最短路与可达性（Floyd 全源/传递闭包/三色环检测/二分图/Kahn 拓扑/朴素 Dijkstra/Bellman-Ford/最短路计数/不可达对））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r7/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r7_graph_shortest_paths_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | G1_floyd_all_pairs | Floyd 全源最短路（4 节点）→ d[0][3]=6、d[1][3]=4 → 64 | **64** |
  | G2_transitive_closure | 传递闭包可达对（0→1→2→3、1→3、4→0）→ 10 对 | **10** |
  | G3_cycle_detect_three_color | 三色 DFS 环检测：有环图判环、无环图不判环 → 11 | **11** |
  | G4_bipartite | 二分图判定：4 环可二分、三角形不可 → 31 | **31** |
  | G5_toposort_kahn | Kahn 拓扑（2→0,2→1,0→3,1→3,3→4）→ 序 [2,0,1,3,4] 校验和 52 | **52** |
  | G6_dijkstra_small | 朴素 Dijkstra（5 节点加权图，源 0）→ 距离 [0,3,1,8,11] 和 23 | **23** |
  | G7_bellman_ford | Bellman-Ford 负边（4 节点 5 边）→ d[2]=1、d[3]=3 → 13 | **13** |
  | G8_shortest_path_count | DAG 最短路计数（6 节点 8 边）→ 路径 4 条、边 8 → 48 | **48** |
  | G9_unreachable_pairs | 可达/不可达对（4 节点仅 0→1、2→3）→ 可达 2、不可达 10 → 102 | **102** |
- **可用**：`[[i64; 4]; 4]` 邻接矩阵 + Floyd 三重循环（`999` INF）；`[i64; 16]` 扁平邻接矩阵作 `&[i64]` 参数；递归 DFS 三色（0/1/2）+ `&mut [i64]` color；BFS 二分图着色（`Vec<i64>` 队列 + `&mut [i64]` color）；Kahn 入度数组 + 队列；朴素 Dijkstra（`vis` 数组 + 松弛）；Bellman-Ford 边表 `&[i64]`；DAG 路径计数按拓扑序 DP
- **注意**：节点 4–6 写死；Floyd INF=999 小规模；未测负环/溢出；Dijkstra 未用堆；二分图用矩阵对称边；拓扑序队列顺序决定（返回校验和）；未测多源/大图
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r7` → 1 passed（189 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2120/6/2114/2116。
- **矩阵**：JSON `summary.r244` + MD `批 173`；**行数 129 不变**；**`miscompile_probes` **190/190**（189→190）**（新测试 1 passed；`--list` 计数 190）；tests 2115→**2116**；evidence OK（**131/2120/6/2114/2116**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:40–03:40`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：in_progress/queued R1–R7。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/7；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R7；R1 起 push 前 `cargo fmt --check` 0；**B19 0/7 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 173 边界：节点 4–6 写死；Floyd INF=999 小规模；未测负环/溢出；Dijkstra 未用堆；二分图用矩阵对称边；拓扑序队列顺序决定（返回校验和）；未测多源/大图
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r7_graph_shortest_paths_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r7/`（9 `.man` + README）、矩阵（r244/批 173）、B19 台账、报告、P-539、21 §774、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R8+）**：GL-11j/GAP-25 批 174+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
