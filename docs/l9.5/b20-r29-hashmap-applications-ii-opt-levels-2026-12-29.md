# B20-R29（B20 第二十九轮；GAP-25 / GL-11j 批 234）——**哈希映射应用 II（同构字符串/两数和计数/异位词分组/最长连续序列/多数元素/首个唯一/子数组和计数/最长 0-1 等长/邻近重复） 4 O 级**（9 形状：H1、H2、H3、H4、H5、H6、H7、H8、H9）；`miscompile_probes` 251/251；tests 2177；B20 29/40——2026-12-29

> **状态（B20-R29，2026-12-29）**：**B20 第二十九轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 16 轮（R1–R16）；in_progress/queued R17–R29；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 234：哈希映射应用 II（同构字符串/两数和计数/异位词分组/最长连续序列/多数元素/首个唯一/子数组和计数/最长 0-1 等长/邻近重复））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r29/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r29_hashmap_applications_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_isomorphic | 同构字符串：egg/add 是、foo/bar 否、paper/title 是 → 101 | **101** |
  | H2_two_sum_count | 两数和计数 [1,2,3,4,3,2] target 5 → 5 对、6 元素 → 56 | **56** |
  | H3_anagram_groups | 异位词分组 [eat,tea,tan,ate,nat,bat] → 3 组（3 组、6 词）→ 36 | **36** |
  | H4_longest_consecutive | 最长连续序列 [100,4,200,1,3,2] → 长度 4、6 元素 → 46 | **46** |
  | H5_majority | 多数元素 [2,2,1,1,1,2,2] → 众数 2、出现 4 次、7 元素 → 247 | **247** |
  | H6_first_unique | 首个唯一元素 [4,1,2,1,2] → 4、5 元素 → 45 | **45** |
  | H7_subarray_sum_k | 子数组和 k=2：[1,1,1] → 2 个 → 22 | **22** |
  | H8_longest_equal_01 | 最长 0-1 等长 [0,1,0] → 2、3 元素 → 23 | **23** |
  | H9_dup_within_k | 邻近重复：[1,2,3,1] k=3 是、[1,2,3,1,2,3] k=2 否、[1,0,1,1] k=1 是 → 101 | **101** |
- **可用**：`HashMap<i64,i64>` 双向映射判同构（a→b 与 b→a 都一致）；两数和双重循环计数；异位词键=排序后字符码多项式哈希；`contains` 建集合求最长连续序列（`x-1` 不存在才起跑）；频次表求众数/首个唯一；前缀和 + HashMap 计数求子数组和 =k；0→−1/1→+1 前缀首次出现求最长等长；`i-last[x]<=k` 判邻近重复
- **注意**：数组/字符串 ≤16；键为小整数/ASCII；未测哈希碰撞攻击；异位词用哈希键（未做碰撞校验）；未测并发/大表；HashMap 迭代顺序无关；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r29` → 1 passed（250 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2181/6/2175/2177。
- **矩阵**：JSON `summary.r305` + MD `批 234`；**行数 129 不变**；**`miscompile_probes` **251/251**（250→251）**（新测试 1 passed；`--list` 计数 251）；tests 2176→**2177**；evidence OK（**131/2181/6/2175/2177**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:05–07:05`（Asia/Shanghai）。
- **B20 CI**：success 16 轮（R1–R16）；in_progress/queued R17–R29。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/29；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 16 轮（R1–R16）；in_progress/queued R17–R29；R1 起 push 前 `cargo fmt --check` 0；**B20 0/29 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 234 边界：数组/字符串 ≤16；键为小整数/ASCII；未测哈希碰撞攻击；异位词用哈希键（未做碰撞校验）；未测并发/大表；HashMap 迭代顺序无关；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r29_hashmap_applications_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r29/`（9 `.man` + README）、矩阵（r305/批 234）、B20 台账、报告、P-601、21 §836、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R30+）**：GL-11j/GAP-25 批 235+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
