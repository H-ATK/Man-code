# B19-R35（B19 第三十五轮；GAP-25 / GL-11j 批 201）——**图论综合（Kruskal MST/Prim MST/Kahn 课程表/网络延迟 Dijkstra/一维点集 MST/BFS 分量/拓扑序位置/二分图匹配/Kruskal 5 节点） 4 O 级**（9 形状：G1、G2、G3、G4、G5、G6、G7、G8、G9）；`miscompile_probes` 218/218；tests 2144；B19 35/40——2026-12-29

> **状态（B19-R35，2026-12-29）**：**B19 第三十五轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 27 轮（R1–R27）；in_progress/queued R28–R35；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 201：图论综合（Kruskal MST/Prim MST/Kahn 课程表/网络延迟 Dijkstra/一维点集 MST/BFS 分量/拓扑序位置/二分图匹配/Kruskal 5 节点））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r35/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r35_graph_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | G1_kruskal_mst | Kruskal MST 4 节点 4 边（1,2,3,4）→ 选 1+2+3=6、3 边 → 63 | **63** |
  | G2_prim_mst | Prim MST 5 节点 6 边 → 1+2+2+4=9、4 边 → 94 | **94** |
  | G3_course_schedule | Kahn 课程表：可行图可行(10)、环图判不可行(1) → 11 | **11** |
  | G4_network_delay | 网络延迟（Dijkstra 源 0）：距离 [0,1,2,3] 和 6、最远 3 → 63 | **63** |
  | G5_points_mst | 一维点集 MST [0,2,5,9] → 相邻差 2+3+4=9、4 点 → 94 | **94** |
  | G6_bfs_components | BFS 分量 n=6 边 (0,1),(1,2),(3,4) → 分量 3、最大 3 → 33 | **33** |
  | G7_toposort_position | Kahn 拓扑序 [2,0,1,3]：3 位于位置 3、n=4 → 34 | **34** |
  | G8_bipartite_matching | Kuhn 二分图匹配：左 3 右 3（5 条边）→ 最大匹配 3、3 点 → 33 | **33** |
  | G9_kruskal_five | Kruskal 5 节点 7 边 → 选 3+4+5+8=20、4 边 → 204 | **204** |
- **可用**：边表 + 冒泡排序 + 并查集 Kruskal（`union` 返回 bool 判断环）；邻接矩阵 Prim（`key`/`used`/`parent` 数组，选最小 key）；Kahn 入度 + 队列判环；朴素 Dijkstra 最远距离/总和；一维点集 MST = 排序后相邻差；BFS/并查集分量；拓扑序位置扫描；Kuhn 二分图最大匹配（`matchR` + `seen` + 递归 dfs）；边表排序 + 5 节点 MST
- **注意**：节点 4–6、边 ≤8；未测负权/多源/大图；Dijkstra 未用堆；匹配左右各 3；MST 假设连通（G1 4 节点、G9 5 节点）；未测最小生成森林；返回值 ≤255
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r35` → 1 passed（217 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2148/6/2142/2144。
- **矩阵**：JSON `summary.r272` + MD `批 201`；**行数 129 不变**；**`miscompile_probes` **218/218**（217→218）**（新测试 1 passed；`--list` 计数 218）；tests 2143→**2144**；evidence OK（**131/2148/6/2142/2144**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:07–05:07`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 27 轮（R1–R27）；in_progress/queued R28–R35。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/35；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 27 轮（R1–R27）；in_progress/queued R28–R35；R1 起 push 前 `cargo fmt --check` 0；**B19 0/35 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 201 边界：节点 4–6、边 ≤8；未测负权/多源/大图；Dijkstra 未用堆；匹配左右各 3；MST 假设连通（G1 4 节点、G9 5 节点）；未测最小生成森林；返回值 ≤255
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r35_graph_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r35/`（9 `.man` + README）、矩阵（r272/批 201）、B19 台账、报告、P-567、21 §802、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R36+）**：GL-11j/GAP-25 批 202+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
