# B19-R15（B19 第十五轮；GAP-25 / GL-11j 批 181）——**BST 与有序集合（插入/查找/中序有序/高度/合法性验证/最小最大/floor-ceil/第 k 小/范围计数/前驱后继） 4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 198/198；tests 2124；B19 15/40——2026-12-29

> **状态（B19-R15，2026-12-29）**：**B19 第十五轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 4 轮（R1–R4）；in_progress/queued R5–R15；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 181：BST 与有序集合（插入/查找/中序有序/高度/合法性验证/最小最大/floor-ceil/第 k 小/范围计数/前驱后继））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r15/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r15_bst_ordered_set_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_insert_search | BST 插入 [5,3,7,1,4,6,8] 查找 4/8 命中、9 未命中 → 21 | **21** |
  | B2_inorder_sorted | BST 中序 [5,3,7,1,4,6,8] → [1,3,4,5,6,7,8] 加权和 167 | **167** |
  | B3_bst_height | BST 高度（节点数）→ 3、节点 7 → 37 | **37** |
  | B4_validate_bst | BST 合法性：有效树真、左子树含 6 的树假 → 11 | **11** |
  | B5_min_max | BST 最小 1、最大 8 → 18 | **18** |
  | B6_floor_ceil | BST floor/ceil：floor(6)=6、ceil(6)=6、floor(2)=1、ceil(2)=3 → 16 | **16** |
  | B7_kth_smallest | BST 第 3 小 → 4、k=3 → 43 | **43** |
  | B8_range_count | BST 范围 [3,7] 计数 5、和 25 → 75 | **75** |
  | B9_pred_succ | BST 前驱/后继（5 的前驱 4、后继 6）→ 46 | **46** |
- **可用**：数组节点池 BST（`vals`/`left`/`right` 各 16，-1 空；`meta[0]=n`、`meta[1]=root`）；迭代插入/查找/floor/ceil/pred/succ；递归中序（`&mut Vec<i64>` 收集）；递归高度/合法性（值域 `lo/hi` 边界）；`vals[cur]` 比较分支 `x < v`；查找走 `left`/`right`
- **注意**：节点数 ≤8（池 16）；未测删除/平衡/重复键；未测退化链的迭代深度（递归高度仅 3）；floor/ceil 以 -1 表示无；未测大量随机插入
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r15` → 1 passed（197 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2128/6/2122/2124。
- **矩阵**：JSON `summary.r252` + MD `批 181`；**行数 129 不变**；**`miscompile_probes` **198/198**（197→198）**（新测试 1 passed；`--list` 计数 198）；tests 2123→**2124**；evidence OK（**131/2128/6/2122/2124**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:05–04:05`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 4 轮（R1–R4）；in_progress/queued R5–R15。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/15；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 4 轮（R1–R4）；in_progress/queued R5–R15；R1 起 push 前 `cargo fmt --check` 0；**B19 0/15 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 181 边界：节点数 ≤8（池 16）；未测删除/平衡/重复键；未测退化链的迭代深度（递归高度仅 3）；floor/ceil 以 -1 表示无；未测大量随机插入
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r15_bst_ordered_set_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r15/`（9 `.man` + README）、矩阵（r252/批 181）、B19 台账、报告、P-547、21 §782、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R16+）**：GL-11j/GAP-25 批 182+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
