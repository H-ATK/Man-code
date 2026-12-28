# B20-R9（B20 第九轮；GAP-25 / GL-11j 批 214）——**排列组合与枚举（next_permutation/全排列/组合枚举/子集和/去重排列/组合总和/第 k 排列/字典序排名/排列数） 4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 231/231；tests 2157；B20 9/40——2026-12-29

> **状态（B20-R9，2026-12-29）**：**B20 第九轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：in_progress/queued R1–R9；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 214：排列组合与枚举（next_permutation/全排列/组合枚举/子集和/去重排列/组合总和/第 k 排列/字典序排名/排列数））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r9/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r9_permutations_combinations_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_next_permutation | next_permutation [1,2,3] → [1,3,2] → [2,1,3]；(132*100+213)%256=101 | **101** |
  | P2_all_permutations | 全排列 [1,2,3]：6 个、拼数和 1332 → %256=52 | **52** |
  | P3_combinations | C(5,2) 枚举：10 对、对和总和 60 → 160 | **160** |
  | P4_subset_sum | 子集和 [1,2,3,4] target 5：{1,4}、{2,3} 共 2 个 / 16 子集 → 36 | **36** |
  | P5_unique_permutations | 去重排列 [0,0,1]：next_permutation 枚举得 3 个（001/010/100）→ 30 | **30** |
  | P6_combination_sum | 组合总和 [2,3,6,7] target 7 → [7]、[2,2,3] 共 2 解、总长 4 → 24 | **24** |
  | P7_kth_permutation | 第 9 个排列（n=4）：2314 → %256=10 | **10** |
  | P8_permutation_rank | 字典序排名 [2,3,1]=4、[3,1,2]=5 → 45 | **45** |
  | P9_arrangements | 排列数 A(5,2)=20、和 120 → (20*10+120)%256=64 | **64** |
- **可用**：手写 `next_permutation(a: &mut [i64], n)`（找下降点→找后继→交换→反转后缀）；全排列枚举并拼数；双重循环组合 C(n,k)；位掩码子集枚举 `1<<n`；去重排列靠 next_permutation 自然去重；递归组合总和（`go(i, rem, ...)` 可重复选）；nextp k-1 次取第 k 排列；nextp 枚举求字典序排名；A(5,2) 有序对枚举
- **注意**：n=3–5；值 0..7；未测大 n（阶乘爆炸）；未测重复元素组合（除 P5）；未测回溯剪枝/大组合和；未测模大数；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r9` → 1 passed（230 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2161/6/2155/2157。
- **矩阵**：JSON `summary.r285` + MD `批 214`；**行数 129 不变**；**`miscompile_probes` **231/231**（230→231）**（新测试 1 passed；`--list` 计数 231）；tests 2156→**2157**；evidence OK（**131/2161/6/2155/2157**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:08–06:08`（Asia/Shanghai）。
- **B20 CI**：in_progress/queued R1–R9。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/9；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：in_progress/queued R1–R9；R1 起 push 前 `cargo fmt --check` 0；**B20 0/9 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 214 边界：n=3–5；值 0..7；未测大 n（阶乘爆炸）；未测重复元素组合（除 P5）；未测回溯剪枝/大组合和；未测模大数；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r9_permutations_combinations_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r9/`（9 `.man` + README）、矩阵（r285/批 214）、B20 台账、报告、P-581、21 §816、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R10+）**：GL-11j/GAP-25 批 215+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
