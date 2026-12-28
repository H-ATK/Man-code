# B18-R34（B18 第三十四轮；GAP-25 / GL-11j 批 161）——**综合算法（区间合并/并集/会议重叠/拓扑/Dijkstra/贪心/活动选择/股票/旋转数组）4 O 级**（9 形状：J1、J2、J3、J4、J5、J6、J7、J8、J9）；`miscompile_probes` 178/178；tests 2104；B18 34/40——2026-12-29

> **状态（B18-R34，2026-12-29）**：**B18 第三十四轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 20 轮（R5–R23、R25）；R1–R4 failure @ Format 保留；R24 基础设施、R27 windows audit flake att2 rerun in_progress（D438/task-177 授权）；R26、R28–R33 in_progress；R34 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 161：综合算法（区间合并/并集/会议重叠/拓扑/Dijkstra/贪心/活动选择/股票/旋转数组））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r34/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r34_advanced_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | J1_interval_merge | 区间合并 → 2 段、末 end 12 → 2*10+12 | **32** |
  | J2_interval_union_len | 并集长度 (6-1)+(12-8)=5+4 | **9** |
  | J3_meeting_rooms | 最大并发（0-30 覆盖全部 3 个） | **3** |
  | J4_topological | Kahn 拓扑序长度 6 即有效 → 1 | **1** |
  | J5_dijkstra_small | 5 节点 Dijkstra 距离和 0+3+1+8+11 | **23** |
  | J6_greedy_coins | 贪心找零 63（25/10/5/1）→ 6 枚 | **6** |
  | J7_activity_selection | 活动选择按 end → 3 | **3** |
  | J8_buy_sell_stock | 买卖股票最大利润 1→6 | **5** |
  | J9_rotated_search | 旋转有序数组找 0 → 下标 4 | **4** |
- **可用**：`Vec<(i64,i64)>` 按 start/end 冒泡；区间合并/并集长度/会议重叠计数；Kahn 拓扑：`indeg` 数组 + 邻接矩阵 `[[i64;6];6]` + `Vec` 队列；O(n²) Dijkstra：`999` INF 矩阵、`vis` 数组、松弛；距离和；贪心找零；活动选择（按 end 排序）；股票最大利润（minp/gain）；旋转数组二分（`a[lo] <= a[mid]` 分支）
- **注意**：图规模写死 5/6 节点；Dijkstra O(n²) 未用堆；J3 会议重叠含自身（0-30 覆盖 3 个 → 3）；贪心找零仅对 canonical 币值（25/10/5/1）；未测一般币值
- **CI 更新（D438）**：R24 linux-full 基础设施 failure（LLVM 下载 exit 56）与 R27 windows `manc` audit flake 已获 Lead 授权免费 **att2 rerun**（verify-release task-177；att1 failure 保留、不重跑旧结论）；读数时两 run 为 **in_progress**。R25 `41b5437e` 本轮新 **success**。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r34` → 1 passed（177 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2108/6/2102/2104。
- **矩阵**：JSON `summary.r232` + MD `批 161`；**行数 129 不变**；**`miscompile_probes` **178/178**（177→178）（新测试 1 passed；`--list` 计数 178）；tests 2103→**2104**；evidence OK（**131/2108/6/2102/2104**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:54–02:56`（Asia/Shanghai）。
- **B18 CI**：success 20 轮（R5–R23、R25；R25 新 success）；R1–R4 failure @ Format 保留；**R24、R27 → att2 rerun in_progress**（D438 授权；task-177；att1 failure 保留）；R26、R28–R33 in_progress；R34 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/34；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 20 轮（R5–R23、R25）；R1–R4 failure @ Format 保留；R24/R27 att2 rerun in_progress（D438/task-177；att1 failure 保留）；R26、R28–R33 in_progress；R34 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/34 clean**。
- **R24/R27 如实**：R24 非代码（LLVM 下载）；R27 为已知 Windows `manc` audit flake 族（旧有 `struct_pointer…`）；Lead D438 授权免费 att2 rerun；att1 failure 保留、不重跑旧结论；不因此称 clean。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 161 边界：综合算法（区间/贪心/拓扑/Dijkstra/旋转二分）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r34_advanced_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r34/`（9 `.man` + README）、矩阵（r232/批 161）、B18 台账、报告、P-526、21 §761、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R35+）**：GL-11j 批 162+（边界/数值边界：checked overflow/减法/负数/整除边界）；跟踪 B18-R24/R27 att2 rerun 与 R26–R34 CI；R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
