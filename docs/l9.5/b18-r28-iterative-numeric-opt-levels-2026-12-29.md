# B18-R28（B18 第二十八轮；GAP-25 / GL-11j 批 155）——**迭代数值算法（素数试除/整数 sqrt/调和/gcd-lcm/矩阵快速幂/fib/Collatz）4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 172/172；tests 2098；B18 28/40——2026-12-29

> **状态（B18-R28，2026-12-29）**：**B18 第二十八轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 15 轮（R5–R19）；R1–R4 failure @ Format 保留；R20–R27 in_progress；R28 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 155：迭代数值算法（素数试除/整数 sqrt/调和/gcd-lcm/矩阵快速幂/fib/Collatz））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r28/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r28_iterative_numeric_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_primes_count | ≤50 素数计数（试除）→ 15 | **15** |
  | B2_sum_primes | ≤20 素数和 2+3+5+7+11+13+17+19 | **77** |
  | B3_isqrt | 整数平方根（Newton）144 → 12 | **12** |
  | B4_harmonic | 调和数 H10*1000=2928 → 低 8 位 112 | **112** |
  | B5_prime_factors | 360=2³·3²·5 质因数个数（含重数）→ 6 | **6** |
  | B6_gcd_lcm | gcd(48,18)=6、lcm=144 → 6*10+4 | **64** |
  | B7_matrix_pow | 2×2 矩阵快速幂 `[[1,1],[1,0]]^5`→r00*10+r11 | **83** |
  | B8_fib_iter | 迭代 fib(12)=144 → 144 | **144** |
  | B9_collatz | Collatz(27) 步数 → 111 | **111** |
- **可用**：试除素数（`d*d<=n` + `break`）；`≤50`/`≤20` 计数与求和；Newton 整数 sqrt：`y=(x+n/x)/2`、`y>=x` 停；f64 调和级数 `1.0/(i as f64)` → `(h*1000.0) as i64`；质因数分解；`fn gcd(a:i64,b:i64) i64` 欧几里得 + lcm；**struct `Mat` 值语义 + `fn mm(Mat,Mat) Mat` 返回 struct** 做矩阵快速幂（`e%2`/`e/2`）；迭代 fib；Collatz `3n+1`
- **注意**：返回值可 >255（B4=2928）；exit code = 返回值低 8 位（112）；试除 O(n√n) 小规模；未测大素数；f64 调和级数需 `as i64` 截断；未测 NaN/Inf
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r28` → 1 passed（171 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2102/6/2096/2098。
- **矩阵**：JSON `summary.r226` + MD `批 155`；**行数 129 不变**；**`miscompile_probes` **172/172**（171→172）（新测试 1 passed；`--list` 计数 172）；tests 2097→**2098**；evidence OK（**131/2102/6/2096/2098**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:31–02:33`（Asia/Shanghai）。
- **B18 CI**：**success 15 轮（R5–R19；R18 本轮新 success）**；R1–R4 failure @ Format 保留；**R20–R27 in_progress**；R28 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/28；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 15 轮（R5–R19）；R1–R4 failure @ Format 保留；R20–R27 in_progress；R28 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/28 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 155 边界：迭代数值算法（素数/整数 sqrt/调和/gcd-lcm/矩阵快速幂/fib/Collatz）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r28_iterative_numeric_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r28/`（9 `.man` + README）、矩阵（r226/批 155）、B18 台账、报告、P-520、21 §755、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R29+）**：GL-11j 批 156+（状态机/控制流：loop/break/continue/enum 状态迁移）；**R30 全量 checkpoint（`miscompile_probes` 全量 + 阶段盘点）**；跟踪 B18-R20–R28 CI；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
