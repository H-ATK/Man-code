# B19-R6（B19 第六轮；GAP-25 / GL-11j 批 172）——**并查集（连通分量计数/冗余边检测/连通查询/合并次数/朋友圈/按大小合并/图连通分量/环检测/连通对数） 4 O 级**（9 形状：F1、F2、F3、F4、F5、F6、F7、F8、F9）；`miscompile_probes` 189/189；tests 2115；B19 6/40——2026-12-29

> **状态（B19-R6，2026-12-29）**：**B19 第六轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R6；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 172：并查集（连通分量计数/冗余边检测/连通查询/合并次数/朋友圈/按大小合并/图连通分量/环检测/连通对数））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r6/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r6_union_find_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | F1_component_count | 连通分量计数 n=6 边 (0,1),(1,2),(3,4) → 分量 3、合并 3 → 33 | **33** |
  | F2_redundant_edge | 冗余边检测（(0,1),(1,2),(2,0),(3,4)）→ 下标 2、u=2 → 22 | **22** |
  | F3_connectivity_queries | 连通查询（n=8：0-1-2-3、5-6-7；(0,3) 是、(0,7) 否、(5,7) 是、(3,4) 否）→ 是2、否2、合并5 → 225 | **225** |
  | F4_merge_count | 合并次数（n=10、7 条边全合并）→ 分量 3、成功合并 7 → 37 | **37** |
  | F5_friend_circles | 朋友圈（n=5 边 (0,1),(1,2),(3,4)）→ 圈数 2、最大 3、合并 3 → 233 | **233** |
  | F6_union_by_size | 按大小合并（n=6 链式 union(0..5)）→ 根尺寸 6、合并 5 → 65 | **65** |
  | F7_graph_components | 图连通分量（n=5 边 (0,1),(2,3),(3,4)）→ 分量 2、最大 3、合并 3 → 23 | **23** |
  | F8_cycle_detect | 并查集环检测（(0,1),(1,2),(2,3),(3,1)）→ 冗余 1、首个下标 3 → 13 | **13** |
  | F9_connected_pairs | 连通对数（n=8 → 两个 4 元分量）→ 对数 12、合并 6 → 126 | **126** |
- **可用**：`&mut [i64]` 父数组 + `find` 路径压缩（两段 `while`）；`union` 返回 i64（1=合并、0=已同根）；`&mut [i64]` 传 `&mut parent`；`[i64; 10]` 初始化 `p[i]=i`；按大小合并 `sz` 数组；连通分量计数 / 根尺寸统计 `cnt[r]`；冗余边（`union == 0`）
- **注意**：节点数写死 5–10；未测 rank 按秩合并；未测大规模/递归 find；未测带权并查集；`sz` 仅在 F6 单独使用；未测动态增边
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r6` → 1 passed（188 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2119/6/2113/2115。
- **矩阵**：JSON `summary.r243` + MD `批 172`；**行数 129 不变**；**`miscompile_probes` **189/189**（188→189）**（新测试 1 passed；`--list` 计数 189）；tests 2114→**2115**；evidence OK（**131/2119/6/2113/2115**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:36–03:36`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：in_progress/queued R1–R6。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/6；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R6；R1 起 push 前 `cargo fmt --check` 0；**B19 0/6 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 172 边界：节点数写死 5–10；未测 rank 按秩合并；未测大规模/递归 find；未测带权并查集；`sz` 仅在 F6 单独使用；未测动态增边
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r6_union_find_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r6/`（9 `.man` + README）、矩阵（r243/批 172）、B19 台账、报告、P-538、21 §773、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R7+）**：GL-11j/GAP-25 批 173+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
