# B18-R15（B18 第十五轮；GAP-25 / GL-11j 批 142）——**浮点算法 4 O 级**（9 形状：Z1、Z2、Z3、Z4、Z5、Z6、Z7、Z8、Z9）；`miscompile_probes` 159/159；tests 2085；B18 15/40——2026-12-29

> **状态（B18-R15，2026-12-29）**：**B18 第十五轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1–R4 → failure @ Format 步（保留）；R5 3/4 job success，windows-latest in_progress（17:05Z 起 ~29min；慢 runner）；R6–R14 in_progress；R15 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 142：浮点算法）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r15/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r15_float_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | Z1_f64_mean | 均值 `(1+2+3)/3 == 2.0` → 1 | **1** |
  | Z2_f64_loop_sum | while 1..=10 累加 f64 → 55 | **55** |
  | Z3_newton_sqrt2 | Newton `x=0.5*(x+2.0/x)` 6 次 → *100 截断 | **141** |
  | Z4_f64_pow | 循环 1.5^3=3.375 → *10 截断 | **33** |
  | Z5_f64_neg | `0.0 - (-2.5)` → *2 | **5** |
  | Z6_minmax | fmin/fmax(-1.5,2.5) 差 → 4.0 | **4** |
  | Z7_array_sum | `[f64;4]` for-in 求和 7.5*2 | **15** |
  | Z8_count_gt | 统计 >1.5 的个数（2 个）*10+1 | **21** |
  | Z9_struct_avg | `Stat{sum:f64,n:i64}` 均值 3.0*10 | **30** |
- **可用**：f64 字面量 `1.5`/`-2.5`/`0.0`；`+ - * /`、`==`/`<`/`>`；while 循环 f64 累加；`i64 as f64` 与 `f64 as i64`（截断）；Newton 迭代 `0.5 * (x + 2.0 / x)`（4 O 级一致）；`fn fmin(a: f64, b: f64) f64` 参数/返回 f64；`[f64; 4]` 数组 for-in 累加；比较计数；struct 字段 f64 + `s.n as f64` 除法
- **注意**：浮点比较用 `==`/`<`/`>`（未测 NaN/Inf/负零特殊值）；`f64 as i64` 为截断（未测越界/饱和行为）；无内建 sqrt/pow；用 Newton/循环实现
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r15` → 1 passed（158 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2089/6/2083/2085。
- **矩阵**：JSON `summary.r213` + MD `批 142`；**行数 129 不变**；**`miscompile_probes` **159/159**（158→159）（新测试 1 passed；`--list` 计数 159）；tests 2084→**2085**；evidence OK（**131/2089/6/2083/2085**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:32–01:35`（Asia/Shanghai）。
- **B18 CI**：R1–R4 failure @ Format 步（保留）；**R5 `f1df03ff`：3/4 job success，windows-latest in_progress**（17:05Z 起 ~29min；慢 runner）；**R6–R14 in_progress**；R15 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/15；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1–R4 failure @ Format（保留；已 fmt 于 R5）；R5 3/4 job success（windows in_progress）；R6–R14 in_progress；R15 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/15 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 142 边界：浮点算法（均值/循环和/Newton sqrt/幂/取负/fmin-max/数组/计数/struct 均值）；未测 NaN/Inf；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r15_float_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r15/`（9 `.man` + README）、矩阵（r213/批 142）、B18 台账、报告、P-507、21 §742、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R16+）**：GL-11j 批 143+（多重循环/矩阵算法）；跟踪 B18-R5–R15 CI；R20 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
