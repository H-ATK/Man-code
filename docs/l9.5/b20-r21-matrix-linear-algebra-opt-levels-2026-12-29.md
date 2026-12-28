# B20-R21（B20 第二十一轮；GAP-25 / GL-11j 批 226）——**矩阵与线性代数（2×2 矩阵乘/3×3 行列式/Cramer 2×2/矩阵快速幂 Fibonacci/迹与转置/矩阵平方/秩/点积范数/Cramer 3×3） 4 O 级**（9 形状：M1、M2、M3、M4、M5、M6、M7、M8、M9）；`miscompile_probes` 243/243；tests 2169；B20 21/40——2026-12-29

> **状态（B20-R21，2026-12-29）**：**B20 第二十一轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 12 轮（R1–R11、R13）；in_progress/queued R12、R14–R21；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 226：矩阵与线性代数（2×2 矩阵乘/3×3 行列式/Cramer 2×2/矩阵快速幂 Fibonacci/迹与转置/矩阵平方/秩/点积范数/Cramer 3×3））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r21/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r21_matrix_linear_algebra_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_matmul2 | 2×2 矩阵乘 [[1,2],[3,4]]×[[5,6],[7,8]] = [[19,22],[43,50]]，迹 69 → 69 | **69** |
  | M2_det3 | 3×3 行列式 [[6,1,1],[4,−2,5],[−2,7,2]] → −228 → %256=28 | **28** |
  | M3_cramer2 | Cramer 2×2：2x+y=5、x+3y=10 → det=5 → x=1、y=3 → 13 | **13** |
  | M4_fib_matrix_pow | 2×2 矩阵快速幂 [[1,1],[1,0]]^20 → F20=6765 → %256=109 | **109** |
  | M5_trace_transpose | 3×3 [[1..9]] 迹 15、转置加权和 261%256=5 → 155 | **155** |
  | M6_matrix_square | 矩阵平方 [[1,2],[3,4]]² = [[7,10],[15,22]]，元素和 54 → 54 | **54** |
  | M7_rank | 平铺矩阵分数免高斯消元求秩：[[1..9]]→2、[[1,2,3],[2,4,6],[3,6,9]]→1、单位阵→3 → 213 | **213** |
  | M8_dot_norm | 点积 [1,2,3]·[4,5,6]=32、平方范数 14 → (32*10+14)%256=78 | **78** |
  | M9_cramer3 | Cramer 3×3：x+2y+z=9、2x−y+3z=4、3x+y−z=8 → det 25 → x=2,y=3,z=1 → 231 | **231** |
- **可用**：`[[i64; N]; N]` / 平铺 `[i64; N*N]` 矩阵；2×2 乘 `a[i][0]*b[0][j]+a[i][1]*b[1][j]`；3×3 行列式 Sarrus/展开式；Cramer 法则 `x=(e*d-b*f)/det`；2×2 矩阵快速幂（20 次连乘得 F20=6765）；迹与转置加权；平铺矩阵高斯消元（分数免除法 `row_i*p - row_p*f` 求秩）；点积/平方范数；Cramer 3×3（detA=25 → 2,3,1）
- **注意**：规模 ≤3×3；整数矩阵；未测浮点/大数；行列式/解要求整除；秩用分数免整数消元；未测逆矩阵/LU/SVD/特征值；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r21` → 1 passed（242 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2173/6/2167/2169。
- **矩阵**：JSON `summary.r297` + MD `批 226`；**行数 129 不变**；**`miscompile_probes` **243/243**（242→243）**（新测试 1 passed；`--list` 计数 243）；tests 2168→**2169**；evidence OK（**131/2173/6/2167/2169**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:54–06:54`（Asia/Shanghai）。
- **B20 CI**：success 12 轮（R1–R11、R13）；in_progress/queued R12、R14–R21。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/21；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 12 轮（R1–R11、R13）；in_progress/queued R12、R14–R21；R1 起 push 前 `cargo fmt --check` 0；**B20 0/21 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 226 边界：规模 ≤3×3；整数矩阵；未测浮点/大数；行列式/解要求整除；秩用分数免整数消元；未测逆矩阵/LU/SVD/特征值；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r21_matrix_linear_algebra_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r21/`（9 `.man` + README）、矩阵（r297/批 226）、B20 台账、报告、P-593、21 §828、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R22+）**：GL-11j/GAP-25 批 227+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
