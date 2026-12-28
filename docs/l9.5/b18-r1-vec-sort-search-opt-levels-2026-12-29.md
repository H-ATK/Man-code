# B18-R1（B18 第一轮；GAP-25 / GL-11j 批 128）——**Vec 排序 + 二分查找 + 查找/位置 + 排序后去重 4 O 级**（9 形状：V1、V2、V3、V4、V5、V6、V7、V8、V9）；`miscompile_probes` 145/145；tests 2071；B18 1/40——2026-12-29

> **状态（B18-R1，2026-12-29）**：**B18 第一轮**（Lead D431 派 `b18-mainline` 接 B17 40/40 进度；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 回填（本轮）：R30/R32–R35 → 5 轮新 success（R31 已计入 28）→ B17 success 28→33 轮（含 R35 P-462 修复 run）；仍 in_progress R36–R39（4 轮）→ B17 未全绿、不称 clean**；**P-462（D429 P1 codegen bug）B17-R35 已修 l-mir + V1–V7（`c2f4d960`；FIXED（限定；D434：task-175 verify + task-176 accepted；不关 P-462/IR-83）；未关 IR-83、未 waiver；B18 不重开 P0/IR）**；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 128：Vec 排序 + 二分查找 + 查找/位置 + 排序后去重）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r1/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r1_vec_sort_search_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | V1_sort_basic | `[5,1,4,2,3]` 原地 `vec_sort` → v[0]*10+v[4] | **15** |
  | V2_sort_duplicates | `[3,1,2,3,1,2]` 排序保留重复 → v[0]+v[2]+v[4] | **6** |
  | V3_binary_search_found | `[2,4,6,8,10]`：`vec_binary_search(v,8)*10+bs(v,2)` | **30** |
  | V4_binary_search_missing | 未命中返回 **-1**：`(bs(v,7)+2)*10+(bs(v,11)+2)` | **11** |
  | V5_contains_position | `vec_position` 首匹配 1；未命中 -1；`vec_contains` 30 真/31 假 | **111** |
  | V6_sort_then_bsearch | 乱序 `[9,3,7,1,5]` 排序后二分：bs(7)*10+bs(1) | **30** |
  | V7_negative_sort | `[3,-1,2,-5,0]` 排序：(-5+6)*100+(0+1)*10+(3+2) | **115** |
  | V8_dedup_sorted | 排序后相邻去重（while+usize 下标）→ len*10+末元素 | **33** |
  | V9_sort_reverse_roundtrip | sort→reverse→sort 后 bs(4)*10+position(5) | **34** |
- **可用**：`vec_sort(v)`（i64 升序、原地）；`vec_binary_search(v, x)` → 下标或 **-1**；`vec_position(v, x)` → 首个匹配下标或 -1；`vec_contains(v, x)` → bool；`vec_reverse(v)`；`usize` 循环变量与 `vec_len(v)` 比较 + `v[i]` 下标；`while` 内 `vec_push` 去重
- **注意**：`vec_binary_search` 要求升序（先 `vec_sort`）；`vec_position` 线性首匹配（未排序也可）；未命中 -1；负数排序正确、重复保留
- **P-462 回归复跑**：`cargo test -p lanc --test miscompile_probes b17_r35` → `b17_r35_p462_field_index_regression` 1 passed（4 O 级 V1–V7）；`FIXED（限定；D434：task-175 verify + task-176 accepted；不关 P-462/IR-83）` 不变。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r1` → 1 passed（144 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2075/6/2069/2071。
- **矩阵**：JSON `summary.r199` + MD `批 128`；**行数 129 不变**；**`miscompile_probes` **145/145**（144→145）（新测试 1 passed；`--list` 计数 145）；tests 2070→**2071**；evidence OK（**131/2075/6/2069/2071**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11（D433 重跑当前 `A663570B…`，本轮未重跑）。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 00:39–00:45`（Asia/Shanghai）。
- **B17 CI 回填（本轮）**：**R30 `d02539e2`、R32 `e4f2c1e1`、R33 `0b28e5a9`、R34 `2e1356b9`、R35 `c2f4d960` → **均 4/4 success**（逐 job 核对；R31 `644de459` 已计入 28）→ **B17 success 28→33 轮**（R1、R3、R5–R35；含 R11-att2、R12-att2、R22-att2；**R35 P-462 修复 run 4/4 success**）。
- **att1 failure 保留**：R11（manc audit P-18 同族）、R12（QEMU choco）、R22（linux-full `lanc` cli `Text file busy` ETXTBSY 测试竞态；本地通过；att2 success）。
- **in_progress（4 轮）**：R36 `edcb1681`、R37 `69d99147`、R38 `26bbf7df`、R39 `dce7c77c`；**B17 仍非全绿 → 不称 clean**。
- **B17 R2**（docs/state）无 CI；**R4** 无独立 run（push-head 为 `[skip ci]`；测试随 R5 run 覆盖）；**R40** 终稿 docs-only `[skip ci]`。**B18-R1** 提交/推送后产生 B18-R1 run（下一轮回填）。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 先例不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/1；不称 clean。
- **并行 Lead**：无双写（唯一 core writer `b18-mainline`）；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10。

## 3. 未做 / 边界
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；本轮复跑 V1–V7 回归 1 passed；**FIXED（限定；D434：task-175 verify + task-176 accepted；不关 P-462/IR-83）**；未重开 P0/IR；未关 IR-83、未 waiver。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；§9-6 Lead 文档同步待；不关闭 GL-04c。
- 批 128 边界：Vec<i64> 排序/二分/contains/position/reverse/排序后去重；未新增语言特性；Vec<String>/float 排序历史已有（B6/B15），本轮不重复。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r1_vec_sort_search_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r1/`（9 `.man` + README）、矩阵（r199/批 128）、B18 台账、报告、P-493、21 §728、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R2+）**：GL-11j 批 129+（Vec 插入/删除/extend/drain 等）；继续回填 B17 CI（R35–R39）；锁窗口全量门；P-462 独立复核（Lead）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
