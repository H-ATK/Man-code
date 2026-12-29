# B21-R3（B21 第三轮；GAP-25 / GL-11j 批 247）——**扑克牌型判定 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 264/264；tests 2190；B21 3/40——2026-12-29

> **状态（B21-R3，2026-12-29）**：**B21 第三轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 247：扑克牌型判定）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r3/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r3_poker_hand_evaluation_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_high_card_no_pair | 高牌手：点数 [0,2,4,6,8] 互异 → 对子数 0、distinct 5 → 0*10+5=5 | **5** |
  | T2_one_pair | 一对：点数 [0,2,4,6,6] → 对子组 1、distinct 4 → 1*10+4=14 | **14** |
  | T3_two_pair | 两对：点数 [0,0,3,3,8] → 对子组 2、distinct 3 → 2*10+3=23 | **23** |
  | T4_three_of_a_kind | 三条：点数 [0,0,0,2,5] → 三条 1 组、对子 0 → 1*10+0=10 | **10** |
  | T5_straight_window | 顺子窗口：点数 [0,1,2,3,4] → 顺子 1、最高 4 → 1*10+4=14 | **14** |
  | T6_flush | 同花：4 手中 2 手全同花色 → 2*10+4=24 | **24** |
  | T7_full_house | 葫芦：3 手中 [0,0,0,2,2] 为葫芦 → 1 组 → 1*10+3=13 | **13** |
  | T8_four_of_a_kind | 四条：2 手中 [0,0,0,0,5] 为四条 → 1 组 → 1*10+2=12 | **12** |
  | T9_straight_flush | 同花顺：3 手中仅同花 0–4 为同花顺 → 1 组 → 1*100+3=103 | **103** |
- **可用**：牌编码 `suit*13+rank` 与 `%13`/`/13` 解码；13 槽点数计数表；对子/三条/四条判定；两对；顺子窗口扫描（0–8 起连续 5 点）；同花（全同花色）；葫芦（三条+对子）；同花顺（顺子且同花）；多手牌循环计数
- **注意**：5 张手牌；A 仅作高点 12（未测 A-2-3-4-5 轮转顺子）；未测 7 张选 5、踢脚比较、平局/分池、花色比较；未测 52 张牌堆/洗牌；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r3` → 1 passed（263 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2194/6/2188/2190。
- **矩阵**：JSON `summary.r318` + MD `批 247`；**行数 129 不变**；**`miscompile_probes` **264/264**（263→264）**（新测试 1 passed；`--list` 计数 264）；tests 2189→**2190**；evidence OK（**131/2194/6/2188/2190**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:05`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1。
- **B20 CI**：B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1；R1 起 push 前 `cargo fmt --check` 0；**B21 0/3 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 247 边界：5 张手牌；A 仅作高点 12（未测 A-2-3-4-5 轮转顺子）；未测 7 张选 5、踢脚比较、平局/分池、花色比较；未测 52 张牌堆/洗牌；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r3_poker_hand_evaluation_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r3/`（9 `.man` + README）、矩阵（r318/批 247）、B21 台账、报告、P-615、21 §850、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R4+）**：GL-11j/GAP-25 批 248+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
