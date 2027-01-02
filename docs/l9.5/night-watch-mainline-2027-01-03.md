# 主线夜巡：同 AI 续开 40 轮（2027-01-03 凌晨；D534）

> **用户 2027-01-02 21:34**：“晚上一点后每半个小时检查一次。如果主线停了就继续开40轮让他推。别开新的ai。半夜我不在。没法给权限”
> **用户 2027-01-02 21:36 补充**：“如果确认主线稳定每轮自动下一轮的情况下就不用每半小时自动检查了。”
> **结果（21:37）**：已确认主线自动续轮稳定（goal 从 20:43 建后自动到 Round 10/40，21:36 自动进入新轮；期间 21:23/21:31 软件崩溃已恢复）。按 21:36 补充，**本次不建每半小时日程、夜巡未启用**（active schedules=0）；本文件仅留作以后停摆/续轮时的应急操作说明。
> **若之后由 Lead 执行续轮（用户手动要求或另行启用）**：只让当前同一个主线 AI/会话续开 40 轮；**禁止新建顶层会话、禁止派 subagent、禁止换 AI**；当前主线 `session-203435fb-9650-4ab7-a16d-acc1cf1c1379` 是 `danger-full-access`/approval=`never`，同一会话续 goal 不需权限审批。**不要改权限设置。**

## 当前主线（21:34 快照）

- 会话：`session-203435fb-9650-4ab7-a16d-acc1cf1c1379`（“Man 主线第三轮 R8 至后续清单实现”）。
- goal：`goal-5186f70f-59fd-45a5-a593-a2878d178933`，active、9/40、turn 14；HEAD `9e905f11d`（21:33），origin 同步。计划停在 R8（GL-08/GL-11c host std），新会话正在续跑。
- 投影缓存：`C:\Users\20823\.dsh\storages\session_projcache\sessions\session-203435fb-9650-4ab7-a16d-acc1cf1c1379.json`。
- 规则：D528/D531/D532；D533 已取消（关键字保持 let/mut 共 27）；不关 Gate/GL/IR、不称 clean、不发布；不自动开新 AI/新会话。

## 续轮操作流程（本次未启用；仅应急/用户要求时用，便宜、少读）

1. 读该会话投影缓存：`goal.phase`、`goal.id`、`goal.maxGoalRounds`、`goal.roundsStarted`、`goal.blockedReason`、`turnBoundary`、`sessionStats.pendingCalls`、缓存 mtime；再 `git log -3` / `HEAD` / `origin/main`、是否有 cargo/lanc 进程。**不整读大会话日志。**
2. 若 goal `active` 且仍在推进（rounds/轮次或 turn/新提交在变）：**不打扰、不发消息、不重置**。只在 §记录追加一行。
3. 若 goal `blocked` 或确认已停止：
   - 确认无活跃 turn/进程；**不要新开 AI/新会话/子代理**。
   - 在 DSH UI 打开**同一个主线会话**；在底部目标栏清除已 blocked 的旧 goal（垃圾桶/clear；如有确认则确认；这一步是为了让同一 AI 能重新 `create_goal`，不涉及权限设置）。
   - 在同一会话输入框发送：
     ```text
     继续。再开40轮，每轮结束自动下一轮。仍用你自己这一个主线，不新开会话、不新开 AI、不派子代理。按 docs/l9.5/mainline-big-stage-plan-2027-01-02.md 当前进度继续，不重启 R1；每轮大归类长任务（D528/D531/D532）；D533 已取消，不改关键字；D514/D517/D519/D525/D529；不关 Gate/GL/IR、不称 clean、不发布。先 create_goal(max_goal_rounds=40)，get_goal 确认 active，再继续当前未完成的大归类。
     ```
   - 核对新 goal：`phase=active`、`maxGoalRounds=40`、`roundsStarted` 开始增长；有新的提交/继续推进。**记录新 goal id 与时间**。
   - 若清除旧 goal 或新建 goal 失败：记录准确现象；**不要新开 AI**；等下个 30 分钟再试（若仍是同样硬故障，报告用户）。
4. 记录一行到 §记录（时间/旧 goal/rounds/HEAD/动作）。不跑全量测试、不改 Man 代码、不做额外审计；用户不在，只做夜巡必须动作。

## 记录

- 2027-01-02 21:34：用户要求 01:00 后每半小时夜巡；若停则同 AI 续开 40 轮、不新开 AI。当时主线 goal `goal-5186f70f…` active 9/40、turn 14、HEAD `9e905f11d`，权限 full/never。
- 2027-01-02 21:37：确认自动续轮稳定——goal 20:43 建立后自动推进到 **Round 10/40**（turn 15，21:36 自动进入；21:23/21:31 软件崩溃已恢复）。用户 21:36 补充“稳定就不用每半小时检查”，故**不建夜巡 schedule、未启用**；active schedules=0。到 40/40 会自动停，因未设夜巡不会自动续开；之后需要续轮时用同一 AI 会话重开 goal（不新开 AI），按本文件/ D534 执行。
