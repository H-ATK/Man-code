# B19-R19（B19 第十九轮；GAP-25 / GL-11j 批 185）——**分数与有理数（约分/加法/减法/乘法/除法/比较/小数转分数/连分数求和/幂） 4 O 级**（9 形状：Q1、Q2、Q3、Q4、Q5、Q6、Q7、Q8、Q9）；`miscompile_probes` 202/202；tests 2128；B19 19/40——2026-12-29

> **状态（B19-R19，2026-12-29）**：**B19 第十九轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R19；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 185：分数与有理数（约分/加法/减法/乘法/除法/比较/小数转分数/连分数求和/幂））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r19/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r19_rational_arithmetic_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | Q1_reduce | 约分 18/24 → gcd 6 → 3/4 → 34 | **34** |
  | Q2_add | 分数加法 1/2 + 1/3 = 5/6 → 56 | **56** |
  | Q3_sub | 分数减法 3/4 - 1/6 = 7/12 → 82 | **82** |
  | Q4_mul | 分数乘法 2/3 × 9/4 = 3/2 → 32 | **32** |
  | Q5_div | 分数除法 (3/4) ÷ (9/8) = 2/3 → 23 | **23** |
  | Q6_compare | 分数比较（2/3 vs 3/5 大；7/12 vs 3/5 小；1/2 vs 2/4 等）→ 123 | **123** |
  | Q7_decimal_to_fraction | 小数转分数 0.75 = 75/100 → 3/4 → 34（另 0.125 → 1/8） | **34** |
  | Q8_harmonic_sum | 分数求和 1/2 + 1/3 + 1/4 + 1/6 = 5/4 → 54 | **54** |
  | Q9_rational_power | 分数幂 (2/3)^3 = 8/27 → 107 | **107** |
- **可用**：struct `Frac { num: i64, den: i64 }` + 归一（gcd 约分、`den<0` 翻号）；`gcd(abs)`；加法 `n1*d2+n2*d1` / 乘法 / 除法 `n1*d2/(d1*n2)`；比较交叉乘 `n1*d2` vs `n2*d1`（返回 greater/less/equal 编码）；小数转分数 `75/100` 约分；连分数通分求和；分数幂（分子分母各自乘方）
- **注意**：小整数分子分母（≤100），未测 i64 溢出保护（乘法交叉积可能越界）；分母恒正（归一保证）；未测负数小数/循环小数；比较用交叉乘未用 i128；未测大分母/浮点误差
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r19` → 1 passed（201 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2132/6/2126/2128。
- **矩阵**：JSON `summary.r256` + MD `批 185`；**行数 129 不变**；**`miscompile_probes` **202/202**（201→202）**（新测试 1 passed；`--list` 计数 202）；tests 2127→**2128**；evidence OK（**131/2132/6/2126/2128**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:15–04:15`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R19。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **⚠ B19-R7 failure（旧 `manc` e2e 偶发，非代码/非 B19 探针；att1 保留；Lead D444 授权免费 att2 rerun，verify task-180）**：`45c2db47` run `52370982628`；linux-full「cargo test --workspace (linux full v1)」失败，FAILNAMES `end_to_end_functions,end_to_end_for_and_break`（`crates/manc/tests/cli.rs:260/335`；`cli.rs:351`「编译失败」）；**Windows/ubuntu/ubuntu-arm 3 job success**；**R8/R9 同树含 R7 探针均 success（R10 全量 checkpoint 193/0）→ 非 R7 探针/代码回归**；未改 manc/lanc 编译器；**att1 failure 保留；D444 授权 att2 rerun（仅 failed job；$0；task-180）**；不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/19；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R19；R1 起 push 前 `cargo fmt --check` 0；**B19 0/19 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 185 边界：小整数分子分母（≤100），未测 i64 溢出保护（乘法交叉积可能越界）；分母恒正（归一保证）；未测负数小数/循环小数；比较用交叉乘未用 i128；未测大分母/浮点误差
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r19_rational_arithmetic_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r19/`（9 `.man` + README）、矩阵（r256/批 185）、B19 台账、报告、P-551、21 §786、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R20+）**：GL-11j/GAP-25 批 186+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
