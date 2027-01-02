# 主线交接（第二轮 40 轮；D531；2027-01-02 14:15）

> 用户 14:15：“交接。并且还是开40轮每轮结束自动下一轮。你安排一下工作。并且还是每一轮都跑大归类长任务。再看看有没有出现什么文件膨胀浪费token的情况”
> 本文件是本次交接的**当前状态源**；工作安排见 `docs/l9.5/mainline-big-stage-plan-2027-01-02.md`（新，40 轮）。`HANDOFF.md` 已由 Lead 精简同步。旧 66KB 阶段计划已归档；旧“阶段收口/阶段核验收口”全部作废。

## 1. 停止/交接状态（截至 2027-01-02 14:15）

- 旧主线会话 `session-07172667-61f7-497a-9a2a-63d966aa67c2`（“编译器主线第 8 阶段续作”）的 goal `goal-8e908c5e-d65b-478c-ab06-61a09873cbaf` 已于 **40/40** 达 `round-limit` blocked（turn 41）；旧会话已停、不会再写。**不要 resume/联系旧会话，不要双写。**
- HEAD = origin/main = `43f9b007b`（14:13:15，第 40 轮交班提交）；最新代码提交 `d4d6a1bae`（`std::fs::read_dir`），`b85884e05` 修复 ISS-20270101-09。旧会话第 39–40 轮有上述两项实际工作及交班收尾。
- **Gate-L NOT_PASSED；1.0 未完成；GL/GAP/IR 未关闭；不称 clean；不发布；P0 不 waiver。** 阶段 30 只跑了 `cargo fmt --all -- --check` + `cargo check --workspace`；阶段 31 只跑 1 项 Man↔C 差分 smoke；D91 全量门、完整 conformance/差分/probes、全量 QEMU/CI/性能/独立复核均**未运行/未通过**。真实未完成/未验证清单见 `docs/l9.5/mainline-handoff-2027-01-02.md`（**只按需查行，不整读**）。
- 工作区有既有**非主线** WIP/未跟踪文件（`docs/l9.5/gl-05-*`、`docs/manual/00-*`、`dist/linux/__pycache__/` 等）：**不 reset/clean、不提交**；主线自有文件已干净。
- 重要：旧 handoff 中“GL-04b 未完成/GL-04e 未完成”等表述可能过时——仓库已有 `generics.rs`、`const_generics*`、`package_visibility.rs` 等实现/测试。R1 必须用代码/测试核实后修正清单，**不要盲目重做已完成项**。

## 2. 读什么、不读什么（省 token）

- 必读：`AGENTS.md`、本文件、`docs/l9.5/mainline-big-stage-plan-2027-01-02.md`；再 `git log -3`、`git status --short`。
- **不整读**：旧 66KB 计划（已归档）、旧 `mainline-handoff-2027-01-02.md`、旧 `mainline-fresh-session-handoff-*`、`night-watch-*`、`mainline-auto-loop-*`、`19`（1MB）、`21`、`17`（189KB）、`22`（82KB）、`status/manifest.json`。需要规则/缺口时用 grep/按行查。
- `open-issues-2027-01-01.md` 只按 ID 查；`mainline-handoff-2027-01-02.md` 只在某 GL 缺口不清时读对应表中行。
- 不要每轮重读本交接/计划全文之外的历史文档；当前状态以本交接 + 新计划 + git 为准。

## 3. 本次第二轮工作安排（详见新计划）

- 每轮 = **一个大归类长任务**；未真正完成则下一轮继续同一大类，不换题、不拆小节。
- R1–R35：实现/证据/审计（顺序见新计划：泛型与语法 → 编译期/借用/Drop → host std/FFI → 系统 std → 并发/内存模型 → Cap/UserSpace → 调试/工具链/硬件 → 正确性/稳定性 → 文档/dogfood/契约/证据）。**现状核查/轻量回归/文档收口不算完成**。
- R36–R40：**条件性最终验证**（D91 全量门 → 完整 conformance/差分/probes → 全量 QEMU/跨目标/真机/性能 → CI/独立复核/verify/L2 → 外部审计/试用/决策）。**只有 R1–R35 全部强制项真实完成才启动**；否则顺延继续实现/修复；40 轮用尽仍未完成则按 D530 再交接，**不假称完成**。
- D514：实现阶段只做编译+fmt+定向/相关回归；全量门/conformance/QEMU/probes/CI/性能留最终验证，不提前跑。D517 路径限定；D525 教程最后；不关 Gate/GL/IR；不自行开新会话/新 AI/自动巡查。
- 每轮只在计划末尾更新一行状态，详细写 commit message；**禁止把每轮长总结堆进计划**。

## 4. 文件膨胀/Token 检查（Lead 2027-01-02 14:15）

- 旧 `mainline-big-stage-plan-2027-01-02.md` 已膨胀到 **66,466B / 97 行**（每轮长进度堆叠），是每轮重复读取的主要浪费；已归档 `docs/l9.5/archive/round-logs/mainline-big-stage-plan-2027-01-02-r40.md`，原路径换成**紧凑新计划**（不再追加长日志）。
- 旧 `HANDOFF.md` 8,183B 且滞后（01-01 15:10）；已归档 `docs/l9.5/archive/round-logs/HANDOFF-2027-01-01.md`，原路径换成精简的当前交接指针。
- `status/manifest.json` **30,406B**（01-01 21:35 旧基线，近 30KB 上限）：本轮**不读**，以本交接+git 为准；最终验证时由 Lead/验收对齐，不用它做月度读数。
- `设计文档/19` **1,015,051B** 为历史决策总账、`22` 82KB：只用 grep，禁止整读；历史归档文件不是运行读取源，保留证据不删。
- `open-issues` 37KB、旧详细 handoff 12KB：按需查行，禁止每轮整读。以上保持证据不删；不再让计划/状态文件逐轮膨胀。

## 5. 接班步骤

1. 新顶层会话（DSH UI 新建，非 subagent/fork）先 `create_goal(max_goal_rounds: 40)`，objective 按 D528：每轮完整大归类，40 轮持续到清单真正写完；上下文压缩不影响；极限先干净提交+续点，下一轮继续；全部完成后才最终验证。`get_goal` 确认 active 后从 **R1（基线对账 + GL-04b/GL-04e 核实）** 开始。
2. 每轮自动下一轮；不自行新开 goal/会话/自动巡查。旧 goal 已 blocked，**不 resume**。
3. 到 40 轮边界或上下文耗尽（按 D530）由 Lead 再开新顶层会话+精简交接；若清单在本轮 40 内真正完成，按用户决定进入发布/下一阶段，不自行发布。

**本次接班执行（2027-01-02 14:20）**：Lead 已通过 DSH UI 新建顶层会话 **`session-a8fa436f-fa3b-4b98-a06e-95dad4ee7775`**（“Man 主线第二轮实现推进”），已发送 D531 交接；它自建 **`goal-4495017e-709b-4c12-940e-9e04b7691831`**（active、max 40、rounds 0），已开始读交接/R1。新会话初始 `workspace-write`，需用户切“完全权限”或首次 push 时批准（Lead 不代改）；旧会话保持 blocked，不双写；自动巡查未恢复。
