# B19-R3（B19 第三轮；GAP-25 / GL-11j 批 169）——**双指针与滑动窗口（定长窗口最大和/最短覆盖子数组/最长无重复/最多翻转最长1/移零/去重/两数和/三元组计数/偶奇划分） 4 O 级**（9 形状：W1、W2、W3、W4、W5、W6、W7、W8、W9）；`miscompile_probes` 186/186；tests 2112；B19 3/40——2026-12-29

> **状态（B19-R3，2026-12-29）**：**B19 第三轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R3；**B18**：success 33 轮（R5–R36、R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37、R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 169：双指针与滑动窗口（定长窗口最大和/最短覆盖子数组/最长无重复/最多翻转最长1/移零/去重/两数和/三元组计数/偶奇划分））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r3/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r3_two_pointers_sliding_window_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | W1_window_max_sum | 定长窗口 k=3 最大和（[2,1,5,1,3,2,6,1]）→ 3+2+6=11 | **11** |
  | W2_min_window_len | 最短子数组和 ≥7（[2,3,1,2,4,3]）→ 长度 2、起点 4 → 24 | **24** |
  | W3_longest_unique | 最长无重复子数组（[1,2,3,1,2,3,2,2]）→ 长度 3、n=8 → 38 | **38** |
  | W4_longest_ones_flip | 最多翻转 2 个 0 的最长 1 窗口（[1,0,1,0,1,1,0,1]）→ [1,0,1,1,0,1] 长 6 | **6** |
  | W5_move_zeroes | 原地移零（[0,1,0,3,12] → [1,3,12,0,0]）加权和 → 43 | **43** |
  | W6_remove_duplicates | 有序数组原地去重（[1,1,2,2,3,4,4] → [1,2,3,4]）→ 4*10+10=50 | **50** |
  | W7_two_sum_sorted | 有序两数和 target=18（[2,7,11,15]）→ 1-based 下标 2,3 → 23 | **23** |
  | W8_triplet_count | 三元组和 <10 计数（[1,2,3,4,5]）→ 6 | **6** |
  | W9_even_odd_partition | 稳定偶/奇划分（[5,2,8,1,9,4] → [2,8,4,5,1,9]）加权和 → 109 | **109** |
- **可用**：滑动窗口（左右指针 `l`/`r` + `while`）；定长窗口滚动和；`[bool; 8]` 判重 + `a[e] as usize`；窗口内零计数 ≤k；原地移零（交换）；有序数组去重（写指针 `w`）；有序两数和（`l`/`r` 夹逼）；三元组计数（排序后固定 i + 双指针 `cnt += r-l`）；`Vec` 分流偶/奇
- **注意**：数组长度写死 5–8；最长无重复用 O(n²) + `[bool;8]`（值域 1..3）；三元组已排序输入；未测空窗口/全零/负目标；未测字符滑动窗口
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r3` → 1 passed（185 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2116/6/2110/2112。
- **矩阵**：JSON `summary.r240` + MD `批 169`；**行数 129 不变**；**`miscompile_probes` **186/186**（185→186）**（新测试 1 passed；`--list` 计数 186）；tests 2111→**2112**；evidence OK（**131/2116/6/2110/2112**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:30–03:30`（Asia/Shanghai）。
- **B18 CI**：success 33 轮（R5–R36、R38；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37、R39；R40 skip。
- **B19 CI**：in_progress/queued R1–R3。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/3；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R3；R1 起 push 前 `cargo fmt --check` 0；**B19 0/3 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 169 边界：数组长度写死 5–8；最长无重复用 O(n²) + `[bool;8]`（值域 1..3）；三元组已排序输入；未测空窗口/全零/负目标；未测字符滑动窗口
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r3_two_pointers_sliding_window_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r3/`（9 `.man` + README）、矩阵（r240/批 169）、B19 台账、报告、P-535、21 §770、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R4+）**：GL-11j/GAP-25 批 170+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
