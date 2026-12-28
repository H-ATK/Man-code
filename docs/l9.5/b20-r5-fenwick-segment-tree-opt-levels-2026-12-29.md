# B20-R5（B20 第五轮；GAP-25 / GL-11j 批 210）——**树状数组与线段树（Fenwick 前缀/区间和/点更新/逆序对/第 k 小/区间最大/区间最小/点更新求和/懒标记区间加） 4 O 级**（9 形状：S1、S2、S3、S4、S5、S6、S7、S8、S9）；`miscompile_probes` 227/227；tests 2153；B20 5/40——2026-12-29

> **状态（B20-R5，2026-12-29）**：**B20 第五轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：in_progress/queued R1–R5；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 210：树状数组与线段树（Fenwick 前缀/区间和/点更新/逆序对/第 k 小/区间最大/区间最小/点更新求和/懒标记区间加））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r5/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r5_fenwick_segment_tree_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_bit_prefix | Fenwick 建 [3,1,4,1,5,9,2,6]：前缀 4=9、前缀 8=31 → 121 | **121** |
  | S2_bit_range_update | Fenwick 区间和 [2,5]=11；点 4 加 3 后 [2,5]=14 → 124 | **124** |
  | S3_seg_max | 迭代段树 max：max[0,3]=8、max[4,7]=9、max[2,5]=9 → 899%256=131 | **131** |
  | S4_seg_min | 迭代段树 min：min[0,3]=2、min[4,7]=1、min[2,5]=1 → 211 | **211** |
  | S5_seg_sum_update | 迭代段树 sum [1,6]=27；点 2 改 13 后 [1,6]=37 → (27*100+37)%256=177 | **177** |
  | S6_seg_lazy | 懒标记段树：[1,2,3,4,5] 加 [1,3]+3、[2,4]+2 → 总和 30、[1,3] 和 22 → 66 | **66** |
  | S7_bit_inversions | Fenwick 逆序对 [2,4,1,3,5] → 3 个、n=5 → 35 | **35** |
  | S8_bit_kth | Fenwick 第 k 小（频次 1:2,2:1,3:3,5:2）：第 3=2、第 5=3、第 7=5 → 235 | **235** |
  | S9_seg_point_updates | 段树点更新 [4,1,7,3,9,2]→idx1=8、idx4=0：max[0,2]=8、[3,5]=3、[0,5]=8 → 838%256=70 | **70** |
- **可用**：Fenwick 1-indexed `bit: [i64; n+1]`：`k += k & -k` 更新、`k -= k & -k` 前缀查询；区间和 = 两前缀之差；`kth` 二进制提升找第 k 小；Fenwick 逆序对；迭代底向上段树 `t[n+i]`、`t[i]=max/min/sum(2i,2i+1)`；区间查询 `l+=n, r+=n+1` 双向收缩；点更新向上重算；递归懒标记段树（`build`/`add`/`qry` + `carry/lz` 不变式）
- **注意**：n=5–8；值域小（1..9）；未测大 n/性能；未测区间赋值/区间反转；懒标记只测区间加+区间和；未测动态开点/持久化；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r5` → 1 passed（226 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2157/6/2151/2153。
- **矩阵**：JSON `summary.r281` + MD `批 210`；**行数 129 不变**；**`miscompile_probes` **227/227**（226→227）**（新测试 1 passed；`--list` 计数 227）；tests 2152→**2153**；evidence OK（**131/2157/6/2151/2153**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:57–05:57`（Asia/Shanghai）。
- **B20 CI**：in_progress/queued R1–R5。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/5；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：in_progress/queued R1–R5；R1 起 push 前 `cargo fmt --check` 0；**B20 0/5 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 210 边界：n=5–8；值域小（1..9）；未测大 n/性能；未测区间赋值/区间反转；懒标记只测区间加+区间和；未测动态开点/持久化；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r5_fenwick_segment_tree_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r5/`（9 `.man` + README）、矩阵（r281/批 210）、B20 台账、报告、P-577、21 §812、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R6+）**：GL-11j/GAP-25 批 211+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
