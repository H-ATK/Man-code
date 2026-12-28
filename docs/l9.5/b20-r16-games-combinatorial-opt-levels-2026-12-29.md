# B20-R16（B20 第十六轮；GAP-25 / GL-11j 批 221）——**博弈与棋类（Nim/取石子 DP/取 1·3·4/两堆 Wythoff/两端取硬币/井字棋 minimax/Nim 必胜手计数/取 1·2/爬楼梯） 4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 238/238；tests 2164；B20 16/40——2026-12-29

> **状态（B20-R16，2026-12-29）**：**B20 第十六轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R16；**B19**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 221：博弈与棋类（Nim/取石子 DP/取 1·3·4/两堆 Wythoff/两端取硬币/井字棋 minimax/Nim 必胜手计数/取 1·2/爬楼梯））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r16/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r16_games_combinatorial_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_nim_xor | Nim：3^4^5=2（先手胜）、1^2^3=0（先手败）→ 20 | **20** |
  | B2_take_1_2_3 | 取 1–3 石子 DP（n=10）：1..10 中必胜 8 个、n=10 必胜 → 81 | **81** |
  | B3_take_1_3_4 | 取 {1,3,4} 石子 DP（n=15）：必胜位 11 个、n=15 必胜 → 111 | **111** |
  | B4_two_pile_wythoff | 两堆取石（任意取/同取）DP：[4,5] 胜、[3,5] 败、[2,2] 胜 → 101 | **101** |
  | B5_coin_row | 两端取硬币 minimax 区间 DP：[8,15,3,7]→22、[2,2,1,2]→4 → 224 | **224** |
  | B6_tictactoe_minimax | 井字棋 minimax（X 走）：胜局 +1、和局 0、负局 −1 → (s+1) 编码 210 | **210** |
  | B7_nim_winning_moves | Nim 必胜手计数：[3,4,5] 1 个、[1,2,3] 0 个、[2,2] 0 个 → 100 | **100** |
  | B8_take_1_2 | 取 {1,2} 石子 DP（n=10）：必胜位 7 个、n=10 必胜 → 71 | **71** |
  | B9_stair_ways | 爬楼梯（每步 1 或 2 格）n=10 方法数 DP → 89 | **89** |
- **可用**：Nim xor `x^=pile`；取石子胜负 DP `win[i]=any(win[i-m]==0)`；两堆（任意取/同取）64 格 DP；两端取硬币区间 minimax `a[l]+min(best(l+2,r),best(l+1,r-1))`（memo `[i64;64]` 初始 −1）；井字棋 8 线 winner + minimax（X 最大 / O 最小，`&mut [i64]` 递归落子/撤销）；Nim 必胜手计数 `(p^x)<p`；爬楼梯 Fibonacci DP
- **注意**：规模小（堆 ≤5、石子 ≤15、棋 9 格）；未测 α-β 剪枝/记忆化盘面；未测五子棋/跳棋；未测一般图博弈；井字棋仅 3 个局面；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r16` → 1 passed（237 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2168/6/2162/2164。
- **矩阵**：JSON `summary.r292` + MD `批 221`；**行数 129 不变**；**`miscompile_probes` **238/238**（237→238）**（新测试 1 passed；`--list` 计数 238）；tests 2163→**2164**；evidence OK（**131/2168/6/2162/2164**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:35–06:35`（Asia/Shanghai）。
- **B20 CI**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R16。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/16；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 7 轮（R1–R3、R5–R8）；in_progress/queued R4、R9–R16；R1 起 push 前 `cargo fmt --check` 0；**B20 0/16 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 221 边界：规模小（堆 ≤5、石子 ≤15、棋 9 格）；未测 α-β 剪枝/记忆化盘面；未测五子棋/跳棋；未测一般图博弈；井字棋仅 3 个局面；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r16_games_combinatorial_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r16/`（9 `.man` + README）、矩阵（r292/批 221）、B20 台账、报告、P-588、21 §823、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R17+）**：GL-11j/GAP-25 批 222+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
