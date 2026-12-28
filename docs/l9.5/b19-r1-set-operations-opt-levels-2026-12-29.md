# B19-R1（B19 第一轮；GAP-25 / GL-11j 批 167）——**集合运算（有序并/交/差/对称差/子集判断/有序合并/多重集交/包含查询/去重） 4 O 级**（9 形状：S1、S2、S3、S4、S5、S6、S7、S8、S9）；`miscompile_probes` 184/184；tests 2110；B19 1/40——2026-12-29

> **状态（B19-R1，2026-12-29）**：**B19 第一轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1；**B18**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 167：集合运算（有序并/交/差/对称差/子集判断/有序合并/多重集交/包含查询/去重））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r1/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r1_set_operations_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_union | 有序并集去重求和（[1,3,5,7] ∪ [2,3,6,7,8]）→ 32 | **32** |
  | S2_intersection | 有序交集（[1,3,5,7,9] ∩ [3,4,5,9,10]）和 17、计数 3 → 17*10+3=173 | **173** |
  | S3_difference | 有序差集（A\B 和 18；B\A 和 12）→ 18*10+12=192 | **192** |
  | S4_symmetric_diff | 对称差（[1,2,3,4] △ [3,4,5,6] = {1,2,5,6}）和 14、计数 4 → 144 | **144** |
  | S5_subset | 子集判断（[2,4,6]⊆[1..7] 真；[1,9] 假；[3,5,7] 真）→ 2*10+1=21 | **21** |
  | S6_sorted_merge | 两有序数组合并入 Vec（[1,2,3,4,7,8,9]）加权和 → 176 | **176** |
  | S7_multiset_intersection | 多重集交集（[1,1,2,3,3,3] ∩ [1,2,2,3,3] = [1,2,3,3]）和 9、计数 4 → 94 | **94** |
  | S8_contains_queries | 包含查询（[5,2,9,6,7] 各查 [9,2,5,7]）：命中 4、缺失 1 → 41 | **41** |
  | S9_dedup_sorted | 有序去重（[1,1,2,2,2,3,4,4] → [1,2,3,4]）和 10、计数 4 → 104 | **104** |
- **可用**：有序数组双指针（`while i < 4usize || j < 5usize` + 短路 `&&`/`||` 防越界）；`&[i64]` 切片参数 + for-in；`&arr` 传参；`Vec<i64>` 归并；`vec_push`；`usize` 下标；多重集交集；去重保序；子集/包含判定
- **注意**：输入均为有序小数组（4–8 项）；未测无序输入/重复乱序；未测大集合；不含 HashMap 集合；子集判断 O(n²)；未测空切片边界
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r1` → 1 passed（183 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2114/6/2108/2110。
- **矩阵**：JSON `summary.r238` + MD `批 167`；**行数 129 不变**；**`miscompile_probes` **184/184**（183→184）**（新测试 1 passed；`--list` 计数 184）；tests 2109→**2110**；evidence OK（**131/2114/6/2108/2110**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:24–03:29`（Asia/Shanghai）。
- **B18 CI**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip。
- **B19 CI**：in_progress/queued R1。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/1；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1；R1 起 push 前 `cargo fmt --check` 0；**B19 0/1 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 167 边界：输入均为有序小数组（4–8 项）；未测无序输入/重复乱序；未测大集合；不含 HashMap 集合；子集判断 O(n²)；未测空切片边界
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r1_set_operations_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r1/`（9 `.man` + README）、矩阵（r238/批 167）、B19 台账、报告、P-533、21 §768、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R2+）**：GL-11j/GAP-25 批 168+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
