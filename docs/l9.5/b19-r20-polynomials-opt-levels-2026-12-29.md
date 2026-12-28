# B19-R20（B19 第二十轮；GAP-25 / GL-11j 批 186）——**多项式运算（Horner 求值/加法/乘法/导数/积分系数/幂/综合除法/系数和/多点求值） 4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 203/203；tests 2129；B19 20/40——2026-12-29

> **状态（B19-R20，2026-12-29）**：**B19 第二十轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R20；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 186：多项式运算（Horner 求值/加法/乘法/导数/积分系数/幂/综合除法/系数和/多点求值））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r20/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r20_polynomials_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_horner_eval | Horner 求值 2x³+3x²−x+5 在 x=2 → 16+12−2+5=31 | **31** |
  | P2_add | 多项式加法 (1+2x+3x²)+(4+5x+6x²) = 5+7x+9x² → 系数和 21 | **21** |
  | P3_mul | 多项式乘法 (1+2x)(3+4x)=3+10x+8x² → 系数和 21、二次项 8 → 218 | **218** |
  | P4_derivative | 导数 d/dx(5+3x+4x²+2x³)=3+8x+6x² 在 x=2 → 43 | **43** |
  | P5_integral_coeff | 积分系数 3+4x+6x² → 3x+2x²+2x³；x=2 → 6+8+16=30 | **30** |
  | P6_poly_power | (1+x)^3 = 1+3x+3x²+x³ → 系数和 8、次数 3 → 83 | **83** |
  | P7_synthetic_division | 综合除法 (2x³−3x²+4x−5)÷(x−2) → 商 [2,1,6]、余 7 → 7*10+9=79 | **79** |
  | P8_coeff_sums | 系数和 p(1)=10、交错和 |p(−1)|=2 → 102 | **102** |
  | P9_multipoint | 多点求值 3x²+2x+1 在 x=0,1,2,3 → 1+6+17+34=58 | **58** |
- **可用**：系数数组（低次在前）+ Horner `r = r*x + c[i]`（逆序 while）；多项式加法/卷积乘法（`r[i+j] += a[i]*b[j]`）；导数 `i*c[i]`、积分 `c[i]/(i+1)`（整除）；`(1+x)^k` 迭代乘；综合除法 `rem = rem*x + c[i]`（商/余数）；系数和 `p(1)`、交错和 `p(-1)`；多点求值
- **注意**：次数 ≤4、系数小整数；积分仅整除系数；负系数用 `0i64 - k` 字面量（未测试负数除）；未测多项式除法一般式/取模/有理系数；未测大次数
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r20` → 1 passed（202 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2133/6/2127/2129。
- **矩阵**：JSON `summary.r257` + MD `批 186`；**行数 129 不变**；**`miscompile_probes` **203/203**（202→203）**（新测试 1 passed；`--list` 计数 203）；tests 2128→**2129**；evidence OK（**131/2133/6/2127/2129**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

- **R20 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **203 passed / 0 failed（636.48s）**（含 B17 144 基线 + B18 39 + B19 R1–R20 20 个新测试）。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:16–04:16`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R20。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/20；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 8 轮（R1–R6、R8–R9）；in_progress/queued R7、R10–R20；R1 起 push 前 `cargo fmt --check` 0；**B19 0/20 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 186 边界：次数 ≤4、系数小整数；积分仅整除系数；负系数用 `0i64 - k` 字面量（未测试负数除）；未测多项式除法一般式/取模/有理系数；未测大次数
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r20_polynomials_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r20/`（9 `.man` + README）、矩阵（r257/批 186）、B19 台账、报告、P-552、21 §787、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R21+）**：GL-11j/GAP-25 批 187+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
