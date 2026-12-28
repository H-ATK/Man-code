# B19-R33（B19 第三十三轮；GAP-25 / GL-11j 批 199）——**哈希映射应用（两数和/同构模式/异位词分组/子数组和计数/多数元素/最长连续序列/首个唯一/交集去重/两数和计数） 4 O 级**（9 形状：H1、H2、H3、H4、H5、H6、H7、H8、H9）；`miscompile_probes` 216/216；tests 2142；B19 33/40——2026-12-29

> **状态（B19-R33，2026-12-29）**：**B19 第三十三轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 24 轮（R1–R23、R26）；in_progress/queued R24–R25、R27–R33；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 199：哈希映射应用（两数和/同构模式/异位词分组/子数组和计数/多数元素/最长连续序列/首个唯一/交集去重/两数和计数））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r33/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r33_hashmap_applications_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_two_sum | 两数和 [2,7,11,15] target 9 → 下标 (0,1) 1-based 1,2 → 21 | **21** |
  | H2_isomorphic | 同构模式：[1,2,2,1]~[3,4,4,3] 是、[1,1,2]~[1,2,2] 否、[5,5,6,6]~[7,7,8,8] 是 → 21 | **21** |
  | H3_group_pairs | 异位分组 [1,2],[2,1],[3,4],[4,3],[5,6] → 3 组、5 对 → 35 | **35** |
  | H4_subarray_sum | 子数组和=3（[1,2,3,-2,2]）→ 4 个、n=5 → 45 | **45** |
  | H5_majority | 多数元素 [2,2,1,1,1,2,2] → 2 出现 4 次 → 24 | **24** |
  | H6_longest_consecutive | 最长连续序列 [100,4,200,1,3,2] → 长 4、n=6 → 46 | **46** |
  | H7_first_unique | 首个唯一 [2,3,2,4,3,5] → 4（下标 3）→ 43 | **43** |
  | H8_intersection | 交集去重 [1,2,2,3]∩[2,3,3,4] → {2,3} 计数 2、和 5 → 25 | **25** |
  | H9_pair_sum_count | 对数和=5 计数 [1,4,2,3,2,3] → 5 对、n=6 → 56 | **56** |
- **可用**：`HashMap<i64,i64> = hashmap_new()`；`hashmap_contains`/`hashmap_insert`/`hashmap_get` 安全模式（先 contains 再 get；缺键 get=panic 旧已知）；双 map 同构匹配；排序对 key `min*10+max` 分组计数；前缀和 + HashMap 计数（`insert(m,pre,get+1)` 分支）；多数元素计数；连续序列起点 `!contains(x-1)` + 向上走；交集标记 map；对数和边扫边计数
- **注意**：HashMap 仅 <i64,i64>；键为小整数；未测 HashMap 迭代顺序依赖（所有结果与顺序无关）；字符串键不支持（用 int 编码）；未测大数组/容量压力
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r33` → 1 passed（215 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2146/6/2140/2142。
- **矩阵**：JSON `summary.r270` + MD `批 199`；**行数 129 不变**；**`miscompile_probes` **216/216**（215→216）**（新测试 1 passed；`--list` 计数 216）；tests 2141→**2142**；evidence OK（**131/2146/6/2140/2142**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:03–05:03`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 24 轮（R1–R23、R26）；in_progress/queued R24–R25、R27–R33。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/33；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 24 轮（R1–R23、R26）；in_progress/queued R24–R25、R27–R33；R1 起 push 前 `cargo fmt --check` 0；**B19 0/33 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 199 边界：HashMap 仅 <i64,i64>；键为小整数；未测 HashMap 迭代顺序依赖（所有结果与顺序无关）；字符串键不支持（用 int 编码）；未测大数组/容量压力
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r33_hashmap_applications_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r33/`（9 `.man` + README）、矩阵（r270/批 199）、B19 台账、报告、P-565、21 §800、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R34+）**：GL-11j/GAP-25 批 200+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
