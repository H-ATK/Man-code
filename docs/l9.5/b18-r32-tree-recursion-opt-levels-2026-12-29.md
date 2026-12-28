# B18-R32（B18 第三十二轮；GAP-25 / GL-11j 批 159）——**递归数据结构（堆式数组二叉树/BST 搜索/最小堆 heapify+提取）4 O 级**（9 形状：H1、H2、H3、H4、H5、H6、H7、H8、H9）；`miscompile_probes` 176/176；tests 2102；B18 32/40——2026-12-29

> **状态（B18-R32，2026-12-29）**：**B18 第三十二轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 18 轮（R5–R22）；R1–R4 failure @ Format 保留；R23–R30 in_progress；R31/R32 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 159：递归数据结构（堆式数组二叉树/BST 搜索/最小堆 heapify+提取））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r32/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r32_tree_recursion_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_tree_sum | 堆式数组树节点和 [5,3,8,1,4,7,9] | **37** |
  | H2_inorder | 递归中序 `&mut Vec<i64>` → out[6]*10+out[0]=9*10+1 | **91** |
  | H3_preorder | 递归前序 → out[0]*10+out[4]=5*10+8 | **58** |
  | H4_height | 递归树高 → 3 | **3** |
  | H5_leaves | 叶子数 → 4 | **4** |
  | H6_count_nodes | 节点数 → 7 | **7** |
  | H7_bst_search_depth | BST 搜索深度 depth(7)*10+depth(3)=20+1 | **21** |
  | H8_min_heap_extract | 最小堆 heapify + 提取 3 次（1+3+4） | **8** |
  | H9_max_root_leaf | 最大根叶路径和 5+8+9 | **22** |
- **可用**：堆式数组树 `[i64;8]`（i 的子 2i/2i+1；`i>=8` 空）；**递归函数收 `t: &[i64]`、`i: usize`、`out: &mut Vec<i64>`**（`&t` 传切片）；递归中序/前序往 `&mut Vec<i64>` push；递归树高/叶子/节点/最大路径；BST 迭代搜索（`x<t[i]` 走 2i）及深度；最小堆 `sift-down`（`l<=size` 边界）+ heapify 循环 + 提取 3 次
- **注意**：树节点数固定 7（堆式数组 `[i64;8]`）；未测超深递归栈；BST 搜索假设 5/3/8/1/4/7/9 的堆式 BST 形状；最小堆用 1-indexed 数组；h[0] 占位
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r32` → 1 passed（175 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2106/6/2100/2102。
- **矩阵**：JSON `summary.r230` + MD `批 159`；**行数 129 不变**；**`miscompile_probes` **176/176**（175→176）（新测试 1 passed；`--list` 计数 176）；tests 2101→**2102**；evidence OK（**131/2106/6/2100/2102**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:49–02:51`（Asia/Shanghai）。
- **B18 CI**：success 18 轮（R5–R22）；R1–R4 failure @ Format 保留；**R23–R30 in_progress**；R31/R32 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/32；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 18 轮（R5–R22）；R1–R4 failure @ Format 保留；R23–R30 in_progress；R31/R32 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/32 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 159 边界：递归数据结构（堆式数组二叉树/BST 搜索/最小堆）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r32_tree_recursion_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r32/`（9 `.man` + README）、矩阵（r230/批 159）、B18 台账、报告、P-524、21 §759、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R33+）**：GL-11j 批 160+（Vec<(i64,i64)> tuple 容器 + 排序/查找）；跟踪 B18-R23–R32 CI；R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
