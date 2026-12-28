# B18-R33（B18 第三十三轮；GAP-25 / GL-11j 批 160）——**tuple 容器 `Vec<(i64,i64)>`/数组/按和排序/映射/过滤 4 O 级**（9 形状：I1、I2、I3、I4、I5、I6、I7、I8、I9）；`miscompile_probes` 177/177；tests 2103；B18 33/40——2026-12-29

> **状态（B18-R33，2026-12-29）**：**B18 第三十三轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 19 轮（R5–R23）；R1–R4 failure @ Format 保留；R24 linux-full 基础设施 failure（LLVM 下载 exit 56）；R27 windows `manc` audit flake（旧有 `struct_pointer…` 测试）；R25–R26、R28–R32 in_progress；R33 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 160：tuple 容器 `Vec<(i64,i64)>`/数组/按和排序/映射/过滤）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r33/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r33_tuple_containers_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | I1_tuple_vec_sum | `Vec<(i64,i64)>` for-in 求和 1+2+3+4+5+6 | **21** |
  | I2_tuple_access | `p.0*10+p.1` → 79 | **79** |
  | I3_tuple_swap | `fn swap(p:(i64,i64)) (i64,i64)`→(8,3)→83 | **83** |
  | I4_tuple_array | `[(i64,i64);3]` for-in `t.0*t.1` 求和 2+12+30 | **44** |
  | I5_pairs_count | 数 `p.0<p.1`（3 对） | **3** |
  | I6_pair_sort_by_sum | 按和冒泡排序 pairs → f.0*10+l.1=1*10+5 | **15** |
  | I7_pair_map | `map_pair((3,4))`→(6,5)→65 | **65** |
  | I8_pair_filter_sum | filter `p.1>3` 求 p.0 和 3+5 | **8** |
  | I9_pair_abs_diff | 对差绝对值 3+0+4 | **7** |
- **可用**：`(i64,i64)` 作 `Vec` 元素、`[(i64,i64);3]` 数组元素、函数参数/返回值；`p.0`/`p.1` 访问；`vec_push(v, (x,y))`；`for p in v` 解构访问；tuple 整体赋值 `v[j]=b`（值语义）；tuple 不能直接 `<` 比较：按自定义键 `a.0+a.1` 冒泡排序；元组映射 `fn map_pair(p:(i64,i64)) (i64,i64)`；过滤求和；绝对值
- **注意**：tuple 无内建 Ord/比较（排序用自定义键 O(n²) 冒泡）；`Vec<(i64,i64)>` 长度 5 左右；未测 tuple 嵌套；未测 tuple 作 HashMap 键（HashMap 仅 i64,i64）
- **CI 观察（R33 回合读数）**：**R24 `ed2d59f7` → failure**：linux-full job step 6「LLVM 23.1.7 (host tools)」exit 56（网络下载失败；**基础设施 failure，非代码/非本轮探针**；其余 3 job success）。**R27 `3be287a5` → failure**：windows-latest step 10 Tests → `manc --test audit` `struct_pointer_reads_and_writes_the_same_memory`（`crates\manc\tests\audit.rs:837` 断言 output）失败；**已知 Windows `manc` audit flake 族（旧有测试，非本轮 lanc 探针；其余 35 passed/1 failed；linux-full/ubuntu/arm 均 success）**；如实记录、不 rerun 旧 SHA。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r33` → 1 passed（176 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2107/6/2101/2103。
- **矩阵**：JSON `summary.r231` + MD `批 160`；**行数 129 不变**；**`miscompile_probes` **177/177**（176→177）（新测试 1 passed；`--list` 计数 177）；tests 2102→**2103**；evidence OK（**131/2107/6/2101/2103**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:50–02:53`（Asia/Shanghai）。
- **B18 CI**：success 19 轮（R5–R23；R23 新 success）；R1–R4 failure @ Format 保留；**R24 `ed2d59f7` linux-full failure（step 6 LLVM 23.1.7 下载 exit 56 = 基础设施失败；其余 3 job success）**；**R27 `3be287a5` windows-latest failure @ Tests：`manc` audit `struct_pointer_reads_and_writes_the_same_memory`（audit.rs:837；旧有 Windows audit flake 族，非 lanc 探针；35 passed/1 failed）**；R25–R26、R28–R32 in_progress；R33 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/33；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 19 轮（R5–R23）；R1–R4 failure @ Format 保留；R24 linux-full 基础设施 failure（LLVM 下载 exit 56）；R27 windows `manc` audit flake（旧有 `struct_pointer…`，非本轮 lanc 探针）；R25–R26、R28–R32 in_progress；R33 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/33 clean**。
- **R24/R27 如实**：R24 非代码（下载）；R27 为已知 Windows `manc` audit flake 族（`struct_pointer_reads_and_writes_the_same_memory`）；均保留 failure、不 rerun 旧 SHA；不因此称 clean。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 160 边界：tuple 容器（Vec<(i64,i64)>/数组/按和排序/映射/过滤/绝对差）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r33_tuple_containers_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r33/`（9 `.man` + README）、矩阵（r231/批 160）、B18 台账、报告、P-525、21 §760、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R34+）**：GL-11j 批 161+（综合算法：Dijkstra/优先队列或区间合并）；跟踪 B18-R25–R33 CI（回填 R24 基础设施/R27 audit flake）；R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
