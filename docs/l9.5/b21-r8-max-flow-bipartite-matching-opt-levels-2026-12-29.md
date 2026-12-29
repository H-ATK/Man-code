# B21-R8（B21 第八轮；GAP-25 / GL-11j 批 252）——**最大流与二分图匹配 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 269/269；tests 2195；B21 8/40——2026-12-29

> **状态（B21-R8，2026-12-29）**：**B21 第八轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1–R7；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 252：最大流与二分图匹配）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r8/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r8_max_flow_bipartite_matching_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_edmonds_karp_flow | Edmonds-Karp 最大流：4 节点网（0→1:3、0→2:2、1→2:1、1→3:2、2→3:3）→ 5 | **5** |
  | T2_bipartite_matching | 二分图最大匹配（流归约）：L0{R0,R1}、L1{R0}、L2{R1,R2} → 3 | **3** |
  | T3_min_cut_value | 最小割：net4 最大流 5、残量可达集割容量 5（max-flow=min-cut）→ 5*10+5=55 | **55** |
  | T4_augment_path_count | 增广路计数：net4 用 BFS 增广 3 次（2、2、1）得流 5 → 3*10+5=35 | **35** |
  | T5_matching_two | 二分图匹配（流归约）：L0{R0}、L1{R0,R1}、L2{R1} → 2 → 2*10+3=23 | **23** |
  | T6_five_node_flow | 5 节点网最大流：0→1:10、0→2:10、1→2:2、1→3:4、2→3:9、2→4:8、3→4:6 → 14 | **14** |
  | T7_min_cut_edges | 最小割边数：net4 最小割 {0}|{1,2,3} 为 0→1、0→2 两条边，容量和 5 → 2*10+5=25 | **25** |
  | T8_no_path_flow | 无通路：0→1:5，无 1→2 边 → 最大流 0、增广 0 次 → 0 | **0** |
  | T9_residual_reachability | 残量网络：net4 最大流后从 0 可达集 {0}（1 个），t 不可达 → reach_cnt=11、流 5 → 11*10+5=115 | **115** |
- **可用**：邻接矩阵容量 flat `n*n`；Edmonds-Karp BFS 增广（parent/queue）+ 瓶颈 + 残量更新；增广次数计数；最小割（残量可达集 + 割容量/割边数）；二分图匹配归约（s→L→R→t 单位容量）；无通路提前终止；残量网络可达顶点数
- **注意**：节点 ≤8、容量 ≤10；整数容量；未测 Dinic/HLPP/多源汇/带费用流；未测大规模稀疏图；未测上下界；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r8` → 1 passed（268 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2199/6/2193/2195。
- **矩阵**：JSON `summary.r323` + MD `批 252`；**行数 129 不变**；**`miscompile_probes` **269/269**（268→269）**（新测试 1 passed；`--list` 计数 269）；tests 2194→**2195**；evidence OK（**131/2199/6/2193/2195**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:19`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1–R7。
- **B20 CI**：B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1–R7；R1 起 push 前 `cargo fmt --check` 0；**B21 0/8 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 252 边界：节点 ≤8、容量 ≤10；整数容量；未测 Dinic/HLPP/多源汇/带费用流；未测大规模稀疏图；未测上下界；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r8_max_flow_bipartite_matching_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r8/`（9 `.man` + README）、矩阵（r323/批 252）、B21 台账、报告、P-620、21 §855、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R9+）**：GL-11j/GAP-25 批 253+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
