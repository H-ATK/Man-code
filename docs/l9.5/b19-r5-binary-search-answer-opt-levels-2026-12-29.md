# B19-R5（B19 第五轮；GAP-25 / GL-11j 批 171）——**二分答案（整数 sqrt/最小速率/分割数组/运载能力/首个坏版本/插入位置/计数≤x/旋转数组最小/峰值下标） 4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 188/188；tests 2114；B19 5/40——2026-12-29

> **状态（B19-R5，2026-12-29）**：**B19 第五轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R5；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 171：二分答案（整数 sqrt/最小速率/分割数组/运载能力/首个坏版本/插入位置/计数≤x/旋转数组最小/峰值下标））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r5/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r5_binary_search_answer_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_integer_sqrt | 二分整数 sqrt(50) → 7（7²=49≤50，8²>50） | **7** |
  | B2_min_eating_speed | 最低吃香蕉速率（piles [3,6,7,11]、h=8）→ 速率 4、总时 8 → 48 | **48** |
  | B3_split_array | 分割数组最小最大和（[7,2,5,10,8]、m=2）→ 18、首段 3 个 → 183 | **183** |
  | B4_ship_capacity | 运载能力（[1..10]、D=5）→ 容量 15、天数 5 → 155 | **155** |
  | B5_first_bad_version | 首个坏版本（good 1..6、bad 7..10）→ 7 | **7** |
  | B6_search_insert | lower_bound [1,3,5,6]：target 5→2、2→1、7→4 → 2*100+1*10+4=214 | **214** |
  | B7_count_le | 计数 ≤x（[1,2,2,3,5,8,13]：x=2→3、x=5→5）→ 35 | **35** |
  | B8_rotated_min_index | 旋转有序数组 [4,5,6,7,0,1,2] 最小值下标 → 4 | **4** |
  | B9_peak_index | 峰值下标（[1,2,1,3,5,6,4]）→ 下标 5、值 6 → 56 | **56** |
- **可用**：二分答案模板（`lo`/`hi` 闭区间 + `while lo < hi` + `mid = (lo + hi) / 2i64` + 单调 `feasible` 辅助函数）；`&[i64]` 切片 + for-in；`(p + speed - 1i64) / speed` 上取整；贪心计数；`lo = mid + 1i64` / `hi = mid` 分支；旋转数组/峰值 `a[mid]` 比较
- **注意**：数组长度写死；二分答案单调性由题目保证；未测溢出（lo+hi 在 i64 内）；未测 x<0 的 sqrt；`hours`/`days` 辅助函数按值切片；未测重复峰值
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r5` → 1 passed（187 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2118/6/2112/2114。
- **矩阵**：JSON `summary.r242` + MD `批 171`；**行数 129 不变**；**`miscompile_probes` **188/188**（187→188）**（新测试 1 passed；`--list` 计数 188）；tests 2113→**2114**；evidence OK（**131/2118/6/2112/2114**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:35–03:35`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：in_progress/queued R1–R5。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/5；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R5；R1 起 push 前 `cargo fmt --check` 0；**B19 0/5 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 171 边界：数组长度写死；二分答案单调性由题目保证；未测溢出（lo+hi 在 i64 内）；未测 x<0 的 sqrt；`hours`/`days` 辅助函数按值切片；未测重复峰值
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r5_binary_search_answer_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r5/`（9 `.man` + README）、矩阵（r242/批 171）、B19 台账、报告、P-537、21 §772、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R6+）**：GL-11j/GAP-25 批 172+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
