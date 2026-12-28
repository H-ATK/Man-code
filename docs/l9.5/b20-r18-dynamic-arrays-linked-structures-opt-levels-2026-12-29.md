# B20-R18（B20 第十八轮；GAP-25 / GL-11j 批 223）——**手写动态数组与链式结构（扩容/环形缓冲/双向链表/最小栈/环形队列/数组增删/LRU/合并有序链表/Floyd 判环） 4 O 级**（9 形状：D1、D2、D3、D4、D5、D6、D7、D8、D9）；`miscompile_probes` 240/240；tests 2166；B20 18/40——2026-12-29

> **状态（B20-R18，2026-12-29）**：**B20 第十八轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R18；**B19**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 223：手写动态数组与链式结构（扩容/环形缓冲/双向链表/最小栈/环形队列/数组增删/LRU/合并有序链表/Floyd 判环））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r18/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r18_dynamic_arrays_linked_structures_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | D1_dynamic_array_grow | 动态数组 cap 2→4→8 推 7 个（1..7）→ 容量 8、和 28 → 108 | **108** |
  | D2_ring_buffer | 环形缓冲 cap4 写 1..6 → 覆盖 2 次、读回 [3,4,5,6] 和 18 → 182 | **182** |
  | D3_doubly_linked | 双向链表：尾插 1,2,3；头插 0；删 2；尾插 9 → [0,1,3,9]，和 13、4 个 → 134 | **134** |
  | D4_min_stack | 最小栈：push 5,2,7 → min 2；pop → min 2；pop → min 5 → 225 | **225** |
  | D5_circular_queue | 环形队列 cap4：入 10,20,30,40,50 → 出队 10,20,30,40,50；和 150、5 次 → 155 | **155** |
  | D6_array_insert_remove | 动态数组：insert 99@2、remove@1、insert 7@0 → [7,1,99,3,4,5]，和 119 → 119 | **119** |
  | D7_lru_cache | LRU cap3 访问 [1,2,3,1,4,2,5] → 命中 1、未中 6 → 16 | **16** |
  | D8_merge_sorted_lists | 合并两有序链表 [1,3,5]+[2,4,6] → [1..6] 和 21、6 个 → 216 | **216** |
  | D9_floyd_cycle | Floyd 判环：链尾→节点 3（值 30）环起点值 30；无环链 0 → 300%256=44 | **44** |
- **可用**：手写动态数组 `[i64;16]` + `size/cap`（`size==cap` 时 `cap*=2`）；环形缓冲 `w=(w+1)%4` 覆盖计数与旋转读回；双向链表 `val/prv/nxt` 数组 + head/tail（头插/尾插/按值删除/遍历）；最小栈 `st/mn` 并行数组；环形队列 `head/tail/cnt`；数组 insert/remove 的右移/左移；LRU 缓存（MRU→LRU 数组 + 命中前移/满删尾）；归并两有序数组；Floyd 快慢指针判环 + 找环起点
- **注意**：容量 4–16、节点 ≤8；未测真实分配器/内存管理；未测通用链表删除指针回收；LRU 仅 7 次访问；未测双向链表反转；Floyd 仅两链；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r18` → 1 passed（239 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2170/6/2164/2166。
- **矩阵**：JSON `summary.r294` + MD `批 223`；**行数 129 不变**；**`miscompile_probes` **240/240**（239→240）**（新测试 1 passed；`--list` 计数 240）；tests 2165→**2166**；evidence OK（**131/2170/6/2164/2166**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:37–06:37`（Asia/Shanghai）。
- **B20 CI**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R18。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/18；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R18；R1 起 push 前 `cargo fmt --check` 0；**B20 0/18 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 223 边界：容量 4–16、节点 ≤8；未测真实分配器/内存管理；未测通用链表删除指针回收；LRU 仅 7 次访问；未测双向链表反转；Floyd 仅两链；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r18_dynamic_arrays_linked_structures_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r18/`（9 `.man` + README）、矩阵（r294/批 223）、B20 台账、报告、P-590、21 §825、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R19+）**：GL-11j/GAP-25 批 224+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
