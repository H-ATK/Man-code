# B18-R29（B18 第二十九轮；GAP-25 / GL-11j 批 156）——**状态机/控制流（红绿灯/闸机/DFA/continue-break/retry/enum 折叠）4 O 级**（9 形状：E1、E2、E3、E4、E5、E6、E7、E8、E9）；`miscompile_probes` 173/173；tests 2099；B18 29/40——2026-12-29

> **状态（B18-R29，2026-12-29）**：**B18 第二十九轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 15 轮（R5–R19）；R1–R4 failure @ Format 保留；R20–R28 in_progress；R29 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 156：状态机/控制流（红绿灯/闸机/DFA/continue-break/retry/enum 折叠））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r29/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r29_state_machine_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | E1_traffic_light | 红绿灯 9 次迁移 → Green 计 3 | **3** |
  | E2_turnstile | 闸机（coin=0/push=1）→ unlock 2 次*10 | **20** |
  | E3_dfa_even_ones | 奇偶 DFA（bits 1,0,1,1,0,1）even 访问→2 | **2** |
  | E4_continue_odd_sum | continue 奇数和 1..19 → 100 | **100** |
  | E5_break_triangular | break 三角和 >100 的最小 n → 14 | **14** |
  | E6_nested_break_count | 嵌套 break 计数（j>i break）→ 10 | **10** |
  | E7_retry_attempts | 重试 3 次成功 → attempts*10+1=31 | **31** |
  | E8_mode_accumulator | enum 载荷 Mode::Add/Mul 折叠 acc → 32 | **32** |
  | E9_fizzbuzz_sum | continue 跳过 3 的倍数（1..15）→ 75 | **75** |
- **可用**：enum 状态 + `fn next(Light) Light { return match l {...} }`；`fn is_locked(State) bool` 辅助；`if`/`else` 分支状态迁移；`greens = greens + match l {...}`；`while` 中 `continue`/`break`；嵌套内层 `break` 只跳出内层；`bool` 翻转 `!even`；`if success` / `!is_locked(st)`；`Vec<Mode>`（enum 载荷）+ for-in + `acc = match m { Mode::Add(x)=>..., Mode::Mul(x)=>... }` 折叠
- **注意**：enum 状态为 unit 变体 + 载荷变体（见 E8）；状态迁移写显式函数；未测 `loop {}` 无限循环（用 while 条件）；控制流无 goto/label（v1 边界）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r29` → 1 passed（172 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2103/6/2097/2099。
- **矩阵**：JSON `summary.r227` + MD `批 156`；**行数 129 不变**；**`miscompile_probes` **173/173**（172→173）（新测试 1 passed；`--list` 计数 173）；tests 2098→**2099**；evidence OK（**131/2103/6/2097/2099**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:33–02:35`（Asia/Shanghai）。
- **B18 CI**：success 15 轮（R5–R19）；R1–R4 failure @ Format 保留；**R20–R28 in_progress**；R29 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/29；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 15 轮（R5–R19）；R1–R4 failure @ Format 保留；R20–R28 in_progress；R29 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/29 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 156 边界：状态机/控制流（红绿灯/闸机/DFA/continue-break/retry/enum 折叠/fizzbuzz）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r29_state_machine_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r29/`（9 `.man` + README）、矩阵（r227/批 156）、B18 台账、报告、P-521、21 §756、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R30+）**：**R30 全量 checkpoint（批 157；`miscompile_probes` 全量 + 阶段盘点）**；跟踪 B18-R20–R29 CI；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
