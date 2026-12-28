# B19-R13（B19 第十三轮；GAP-25 / GL-11j 批 179）——**链表模拟（数组 next：反转/合并有序/中间节点/环检测/删倒数第 k/删值/相交/奇偶重排/回文） 4 O 级**（9 形状：L1、L2、L3、L4、L5、L6、L7、L8、L9）；`miscompile_probes` 196/196；tests 2122；B19 13/40——2026-12-29

> **状态（B19-R13，2026-12-29）**：**B19 第十三轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 2 轮（R1–R2）；in_progress/queued R3–R13；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 179：链表模拟（数组 next：反转/合并有序/中间节点/环检测/删倒数第 k/删值/相交/奇偶重排/回文））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r13/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r13_linked_list_via_arrays_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | L1_reverse_list | 数组链表反转（[1,2,3,4,5] → [5,4,3,2,1]）加权和 35 | **35** |
  | L2_merge_sorted_lists | 合并两有序链表（[1,3,5]+[2,4,6]）→ 1,2,3,4,5,6 奇偶权 33 | **33** |
  | L3_middle_node | 快慢指针中间节点（6 节点→40；3 节点→20）→ 60 | **60** |
  | L4_cycle_entry | Floyd 判环 + 入口（有环入口 1、无环 -1）→ 11 | **11** |
  | L5_remove_nth_from_end | 删倒数第 2 个（[1,2,3,4,5]→[1,2,3,5]）→ 和 11、计数 4 → 114 | **114** |
  | L6_remove_value | 删所有值 3（[1,2,3,4,3,5]→[1,2,4,5]）→ 和 12、计数 4 → 124 | **124** |
  | L7_intersection | 链表相交（共享节点池，交点索引 2、值 8）→ 82 | **82** |
  | L8_odd_even_reorder | 奇偶下标重排（[2,1,3,5,6,4,7]→[2,3,6,7,1,5,4]）加权和 117 | **117** |
  | L9_palindrome_list | 回文链表（[1,2,3,2,1] 是、[1,2,3] 否）→ 11 | **11** |
- **可用**：数组 `vals` + `next`（-1 结尾）模拟链表；`prev`/`cur`/`nxt` 原地反转 `next`；双指针合并；快慢指针找中点；Floyd 判环 + 入口（`p`/`q` 同步）；长度对齐找交点；`next[prev] = next[cur]` 删节点；奇偶下标两遍拼接；`Vec<i64>` 收集做回文
- **注意**：节点数写死 4–8；节点池下标手写；未测真实堆分配/Box 链表；未测环形链表入口长链；交点测试共享同一节点池；未测重复删除链
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r13` → 1 passed（195 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2126/6/2120/2122。
- **矩阵**：JSON `summary.r250` + MD `批 179`；**行数 129 不变**；**`miscompile_probes` **196/196**（195→196）**（新测试 1 passed；`--list` 计数 196）；tests 2121→**2122**；evidence OK（**131/2126/6/2120/2122**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:01–04:01`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 2 轮（R1–R2）；in_progress/queued R3–R13。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/13；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 2 轮（R1–R2）；in_progress/queued R3–R13；R1 起 push 前 `cargo fmt --check` 0；**B19 0/13 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 179 边界：节点数写死 4–8；节点池下标手写；未测真实堆分配/Box 链表；未测环形链表入口长链；交点测试共享同一节点池；未测重复删除链
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r13_linked_list_via_arrays_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r13/`（9 `.man` + README）、矩阵（r250/批 179）、B19 台账、报告、P-545、21 §780、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R14+）**：GL-11j/GAP-25 批 180+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
