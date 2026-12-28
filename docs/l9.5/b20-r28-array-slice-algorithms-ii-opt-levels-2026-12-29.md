# B20-R28（B20 第二十八轮；GAP-25 / GL-11j 批 233）——**数组与切片算法 II（旋转数组/合并有序数组/移除元素/二分插入/有序交集/奇偶重排/移动零/旋转查找/有序平方） 4 O 级**（9 形状：A1、A2、A3、A4、A5、A6、A7、A8、A9）；`miscompile_probes` 250/250；tests 2176；B20 28/40——2026-12-29

> **状态（B20-R28，2026-12-29）**：**B20 第二十八轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 15 轮（R1–R14、R16）；in_progress/queued R15、R17–R28；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 233：数组与切片算法 II（旋转数组/合并有序数组/移除元素/二分插入/有序交集/奇偶重排/移动零/旋转查找/有序平方））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r28/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r28_array_slice_algorithms_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | A1_rotate_array | 旋转数组 [1..7] 右旋 3 → [5,6,7,1,2,3,4] 加权和 98 → 98 | **98** |
  | A2_merge_sorted | 原地合并有序数组 [1,2,3,0,0,0]+[2,5,6] → [1,2,2,3,5,6] 和 19 → 19 | **19** |
  | A3_remove_element | 移除元素 [3,2,2,3] 删 3 → [2,2]：2 个、和 4 → 24 | **24** |
  | A4_binary_insert | 二分插入位置 [1,3,5,6]：5→2、2→1、7→4、0→0，位置和 7 → 74 | **74** |
  | A5_sorted_intersection | 有序交集 [1,2,2,3]∩[2,2,4] → [2,2]：2 个、和 4 → 24 | **24** |
  | A6_even_odd_reorder | 奇偶重排 [1,2,3,4,5] → [2,4,1,3,5] 加权和 50 → 50 | **50** |
  | A7_move_zeros | 移动零 [0,1,0,3,12] → [1,3,12,0,0] 加权和 43 → 43 | **43** |
  | A8_rotated_search | 旋转数组二分查找 [4,5,6,7,0,1,2]：0→4、5→1 → 41 | **41** |
  | A9_sorted_squares | 有序平方 [-4,-1,0,3,10] → [0,1,9,16,100] 和 126 → 126 | **126** |
- **可用**：旋转映射 `out[i]=a[(i+n-k)%n]`；有序数组合并从尾 `i/j/k` 三指针原地写；双指针原地移除 `a[k]=a[i]`；lower_bound 二分插入位置；有序交集双指针（重复保留）；偶数/奇数两趟收集；移零（前移非零+尾部补零）；旋转数组二分查找（`a[lo]<=a[mid]` 判哪半有序）；有序平方双指针从大端填
- **注意**：数组 5–8；整数（含负）；未测泛型切片/`&mut [i64]` 原地接口（本轮全数组）；未测超长/性能；未测多关键字；旋转 k 仅 3；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r28` → 1 passed（249 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2180/6/2174/2176。
- **矩阵**：JSON `summary.r304` + MD `批 233`；**行数 129 不变**；**`miscompile_probes` **250/250**（249→250）**（新测试 1 passed；`--list` 计数 250）；tests 2175→**2176**；evidence OK（**131/2180/6/2174/2176**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:04–07:04`（Asia/Shanghai）。
- **B20 CI**：success 15 轮（R1–R14、R16）；in_progress/queued R15、R17–R28。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/28；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 15 轮（R1–R14、R16）；in_progress/queued R15、R17–R28；R1 起 push 前 `cargo fmt --check` 0；**B20 0/28 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 233 边界：数组 5–8；整数（含负）；未测泛型切片/`&mut [i64]` 原地接口（本轮全数组）；未测超长/性能；未测多关键字；旋转 k 仅 3；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r28_array_slice_algorithms_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r28/`（9 `.man` + README）、矩阵（r304/批 233）、B20 台账、报告、P-600、21 §835、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R29+）**：GL-11j/GAP-25 批 234+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
