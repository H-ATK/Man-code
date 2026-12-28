# B19-R21（B19 第二十一轮；GAP-25 / GL-11j 批 187）——**统计与数值（均值/方差/标准差/中位数/众数/加权平均/滑动平均/分位数/最小二乘） 4 O 级**（9 形状：S1、S2、S3、S4、S5、S6、S7、S8、S9）；`miscompile_probes` 204/204；tests 2130；B19 21/40——2026-12-29

> **状态（B19-R21，2026-12-29）**：**B19 第二十一轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R21；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 187：统计与数值（均值/方差/标准差/中位数/众数/加权平均/滑动平均/分位数/最小二乘））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r21/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r21_statistics_numerics_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_mean | 均值 [4,8,6,10,2] → 30/5=6、n=5 → 65 | **65** |
  | S2_variance | 总体方差 [2,4,4,4,5,5,7,9] → 均值5、方差4、n=8 → 48 | **48** |
  | S3_stddev | 标准差 [2,4,4,4,5,5,7,9] → 方差4、标准差2 → 24 | **24** |
  | S4_median | 中位数（奇 [1,1,2,3,4,5,9]→3；偶 [1,2,3,4]→2+3=5）→ 35 | **35** |
  | S5_mode | 众数 [1,2,2,3,3,3,4] → 众数 3、次数 3 → 33 | **33** |
  | S6_weighted_mean | 加权平均（分 [80,90,70] × 权 [2,3,5]）→ 780/10=78 | **78** |
  | S7_moving_average | 滑动平均窗口 3（[1..6]）→ [2,3,4,5] 和 14、4 项 → 144 | **144** |
  | S8_percentile | nearest-rank 分位数（[4,8,15,16,23,42]）：p25→8、p75→23 → 103 | **103** |
  | S9_least_squares | 最小二乘（(1,2),(2,3),(3,5),(4,6)）→ 斜率 1.4、截距 0.5 → 145 | **145** |
- **可用**：数组和/均值；总体方差 `Σ(x-mean)²/n`、整数标准差；`vec_sort` 后中位数（奇偶分别处理）；众数（计数数组 `[i64; 8]`）；加权平均 `Σw*x/Σw`；滑动平均窗口 3；nearest-rank 分位数 `(p*n+99)/100`；最小二乘整数缩放（`b10=(nΣxy-ΣxΣy)*10/(nΣx²-Σx²)`、`a10=(10Σy-b10Σx)/n`）
- **注意**：整数算术/截断；样本 ±小；方差只测整除样本；标准差仅整数；分位数用 nearest-rank；最小二乘缩放 10 倍取整；未测浮点误差/NaN/大数
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r21` → 1 passed（203 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2134/6/2128/2130。
- **矩阵**：JSON `summary.r258` + MD `批 187`；**行数 129 不变**；**`miscompile_probes` **204/204**（203→204）**（新测试 1 passed；`--list` 计数 204）；tests 2129→**2130**；evidence OK（**131/2134/6/2128/2130**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:28–04:28`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 13 轮（R1–R13）；in_progress/queued R14–R21。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/21；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 13 轮（R1–R13）；in_progress/queued R14–R21；R1 起 push 前 `cargo fmt --check` 0；**B19 0/21 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 187 边界：整数算术/截断；样本 ±小；方差只测整除样本；标准差仅整数；分位数用 nearest-rank；最小二乘缩放 10 倍取整；未测浮点误差/NaN/大数
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r21_statistics_numerics_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r21/`（9 `.man` + README）、矩阵（r258/批 187）、B19 台账、报告、P-553、21 §788、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R22+）**：GL-11j/GAP-25 批 188+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
