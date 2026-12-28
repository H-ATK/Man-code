# B19-R2（B19 第二轮；GAP-25 / GL-11j 批 168）——**前缀和与差分（区间和/前缀计数/前缀最值/差分区间加/二维前缀和/零和最长段/最低前缀） 4 O 级**（9 形状：A1、A2、A3、A4、A5、A6、A7、A8、A9）；`miscompile_probes` 185/185；tests 2111；B19 2/40——2026-12-29

> **状态（B19-R2，2026-12-29）**：**B19 第二轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：in_progress/queued R1–R2；**B18**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 168：前缀和与差分（区间和/前缀计数/前缀最值/差分区间加/二维前缀和/零和最长段/最低前缀））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r2/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r2_prefix_sums_difference_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | A1_prefix_range_sum | 前缀和数组，区间和 sum[1,4)=6、sum[2,5)=10 → 6*10+10=70 | **70** |
  | A2_prefix_multi_query | 多组区间和（[0,3)=8、[1,5)=11、[2,6)=19）→ 8*10+11+19=110 | **110** |
  | A3_prefix_max_growth | 前缀最值递增：4→7→9 共 3 次，新最大值和 20 → 3*10+20=50 | **50** |
  | A4_prefix_zero_positive | 前缀和 [0,2,-1,0,4,2,0]：零前缀 2、正前缀 3 → 23 | **23** |
  | A5_diff_range_add | 差分区间加（[1,4)+5、[0,3)+2、[2,6)+1）→ 数组 [2,7,8,6,1,1] 和 25 | **25** |
  | A6_diff_range_sum | 差分更新后区间和 [1,5)=19、总和 26 → 19*10+26=216 | **216** |
  | A7_2d_prefix_rect | 二维前缀和：矩形 [0,2)×[1,3) 和 16、[1,3)×[1,3) 和 28 → 188 | **188** |
  | A8_zero_sum_longest | 前缀和 [0,1,0,2,0,3,0,4]：零和最长段 6、零前缀 3 → 63 | **63** |
  | A9_prefix_min_drawdown | 前缀 [0,5,3,-1,2,1,-2,0]：最低 -2、最大回撤 7 → 2*10+7=27 | **27** |
- **可用**：前缀数组 `[i64; n+1]`（`pre[i+1] = pre[i] + a[i]`）；`pre[r] - pre[l]` 区间和；2D 前缀和 `[[i64;4];4]` 容斥（`p[i][j] + p[i+1][j] + p[i][j+1] - p[i][j]`）；差分数组区间加（`d[l]+=v; d[r]-=v`）；前缀计数；前缀最值递增计数；零和最长段；最低前缀/最大回撤
- **注意**：数组长度写死（5–7）；未测大 n 溢出；二维前缀和 3×3；未测负数差分边界以外情况；未测多组查询 I/O；区间下标为 usize 右开
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r2` → 1 passed（184 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2115/6/2109/2111。
- **矩阵**：JSON `summary.r239` + MD `批 168`；**行数 129 不变**；**`miscompile_probes` **185/185**（184→185）**（新测试 1 passed；`--list` 计数 185）；tests 2110→**2111**；evidence OK（**131/2115/6/2109/2111**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:26–03:26`（Asia/Shanghai）。
- **B18 CI**：success 32 轮（R5–R36；R24/R27 att2）；failure 保留 R1–R4（Format）；in_progress R37–R39；R40 skip。
- **B19 CI**：in_progress/queued R1–R2。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/2；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：in_progress/queued R1–R2；R1 起 push 前 `cargo fmt --check` 0；**B19 0/2 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 168 边界：数组长度写死（5–7）；未测大 n 溢出；二维前缀和 3×3；未测负数差分边界以外情况；未测多组查询 I/O；区间下标为 usize 右开
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r2_prefix_sums_difference_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r2/`（9 `.man` + README）、矩阵（r239/批 168）、B19 台账、报告、P-534、21 §769、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R3+）**：GL-11j/GAP-25 批 169+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
