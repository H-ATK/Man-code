# B20-R26（B20 第二十六轮；GAP-25 / GL-11j 批 231）——**并查集应用 II（省份数量/冗余连接/等式方程/岛屿数量/连通块大小/分组权重和/离线连通时间/连通对数/冗余边统计） 4 O 级**（9 形状：U1、U2、U3、U4、U5、U6、U7、U8、U9）；`miscompile_probes` 248/248；tests 2174；B20 26/40——2026-12-29

> **状态（B20-R26，2026-12-29）**：**B20 第二十六轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 14 轮（R1–R14）；in_progress/queued R15–R26；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 231：并查集应用 II（省份数量/冗余连接/等式方程/岛屿数量/连通块大小/分组权重和/离线连通时间/连通对数/冗余边统计））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r26/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r26_union_find_applications_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | U1_provinces | 省份数量（3×3 邻接矩阵 [[1,1,0],[1,1,0],[0,0,1]]）→ 2 省、3 点 → 23 | **23** |
  | U2_redundant_edge | 冗余连接 edges (1,2)(2,3)(3,4)(1,4)(1,5) → 首条冗余 (1,4) → 14 | **14** |
  | U3_equations | 等式方程可满足性：三组分别 否/是/否 → 0,1,0 → 10 | **10** |
  | U4_islands | 4×4 网格并查集岛屿数 3（含孤立 (3,0)）→ 3*10+4=34 | **34** |
  | U5_component_sizes | 连通块大小（7 点，边 0-1、1-2、4-5）→ [3,2,1,1]：最大 3、4 块、7 点 → 91 | **91** |
  | U6_group_weights | 分组权重和：权 [3,1,4,1,5]、边 (0-1)(2-3) → 组和 4/5/5，最大 5、3 组 → 53 | **53** |
  | U7_offline_time | 离线连通时间：边 (0-1,2)(1-2,3)(0-2,10) → 0 与 2 最早在 t=3 连通 → 3 | **3** |
  | U8_connected_pairs | 连通对数：组大小 [2,3,5] → 1+3+10=14 对、3 组 → 143 | **143** |
  | U9_components_redundant | 6 点 6 边并查集：1 分量、冗余 1 条 → 11 | **11** |
- **可用**：路径压缩 `find(par,x)`（找根+压平）+ `unite` 返回是否合并；邻接矩阵省份计数；按边并查集找第一条冗余边；等式/不等式可满足性（先并等式再查不等式）；4×4 网格并查集岛屿（右/下合并）；连通块大小（`size[root]++`）；分组权重和（`sum[find(i)]+=w[i]`）；按时间顺序 union 得最早连通时刻；连通对数 `s*(s-1)/2`；成功合并/冗余计数
- **注意**：节点 ≤16；未测带权/可撤销并查集；未测离线 LCA/按秩合并/按大小合并（用简单挂根）；未测动态加边删边；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r26` → 1 passed（247 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2178/6/2172/2174。
- **矩阵**：JSON `summary.r302` + MD `批 231`；**行数 129 不变**；**`miscompile_probes` **248/248**（247→248）**（新测试 1 passed；`--list` 计数 248）；tests 2173→**2174**；evidence OK（**131/2178/6/2172/2174**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:00–07:00`（Asia/Shanghai）。
- **B20 CI**：success 14 轮（R1–R14）；in_progress/queued R15–R26。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/26；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 14 轮（R1–R14）；in_progress/queued R15–R26；R1 起 push 前 `cargo fmt --check` 0；**B20 0/26 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 231 边界：节点 ≤16；未测带权/可撤销并查集；未测离线 LCA/按秩合并/按大小合并（用简单挂根）；未测动态加边删边；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r26_union_find_applications_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r26/`（9 `.man` + README）、矩阵（r302/批 231）、B20 台账、报告、P-598、21 §833、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R27+）**：GL-11j/GAP-25 批 232+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
