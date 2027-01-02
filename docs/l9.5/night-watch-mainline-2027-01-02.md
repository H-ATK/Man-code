# 主线夜巡与接班（2027-01-02 凌晨；D526；Lead 操作记录）

> 用户（2027-01-01 21:30）：“主线我让他重开了40轮。因为上限最高40轮就会被限制。你晚上一点后每半个小时看一次。如果主线停了没动了你就派个新的ai开40轮并每轮结束后自动下一轮。继续接手主线ai的工作。等新的ai能稳定自动下一轮继续推的时候就不用每半小时检查了。”
>
> 本文件只用于 Lead 夜巡/接班，不是主线状态源。D525 教程后置仍有效；D524 自动续轮、D514/D517/D519 红线不变。

## 0. 巡查任务

- **日程**：`schedule-63b72d9e-ed57-49fd-a30f-c56fb048bf5d`（“主线夜巡（01:00 起每 30 分钟）”）；首次 **2027-01-02 01:00**（Asia/Shanghai），之后每 30 分钟；target=本 Lead session `session-db3a51ac-1a03-443a-8725-7608783c6fa6`。
- **停巡条件**：新接班 AI 已稳定自动续轮（连续 2 次巡查：goal rounds 递增 + 新提交/推进）→ 删除该 schedule 并在本文件记录、简短报告用户；或主线在 40 轮内完成全部 Gate-L 清单、无需接班；或用户明确叫停。
- 删除命令：`schedule_edit(id="schedule-63b72d9e-ed57-49fd-a30f-c56fb048bf5d", action="delete")`。
- **05:01 接班完成**：旧主线 `session-ca8f…` 于 04:42 达 40/40 blocked、idle；新 AI 顶层会话 **`session-5d7d1dab-0403-4822-b1d9-09a2aae69110`**（标题“Man主线 Gate-L 清单自动推进”）已建并自建目标 **`goal-619a4a2e-e42b-4452-a318-2f537bce082f`**（max 40，active）。**巡查改为盯新会话**；稳定判定=连续 2 次巡查 rounds 递增 + 新提交/推进。
- **06:30 状态**：审批已解决（06:24:44 allowed-once；06:25:10 权限已切 `danger-full-access`/approval=`never`）；新 AI 自动完成 Round 1 并提交 `fb695356d`，Round 2/40 已自动开始；待 07:00 连续第 2 次确认后停巡。
- **06:49 用户叫停**：“不用自动检查了。” 已删除巡查日程 `schedule-63b72d9e-ed57-49fd-a30f-c56fb048bf5d`；**不再自动巡查/不再每 30 分钟检查**。新 AI 的 40 轮 goal 不受影响，继续自动推进（06:49 快照：active，12/40）。

## 1. 基线（2027-01-01 21:34）

- 当前主线 DSH session：`session-ca8f84c1-b91e-4ce1-8049-2df3d5b181f9`（标题“Man主线”）。
- 目标：`goal-2ae9c68d-331a-4061-a174-62eacb11dea2`，`maxGoalRounds=40`，`roundsStarted=1`，`phase=active`，创建于 21:27:04；21:25 用户“再开40轮继续推”后主线自建。
- HEAD `74ab99607`（21:25:23）；21:34 主线仍有 WIP，正在推进中。
- 口径：Gate-L NOT_PASSED；1.0 未完成；不称 clean；教程后置（D525）。
- **05:01 接班快照**：旧主线 blocked 40/40（04:42；最新代码提交 `cbc0bc420`，04:41:35，origin 同步；旧 latest HEAD 含 D526 巡查 commit 前的 cbc0bc420 代码提交），idle；新顶层会话 `session-5d7d1dab…` 的 goal `goal-619a4a2e…` active、max 40（05:01:37 rounds=0，初始轮进行中）；**当前唯一写者=新顶层会话**。子代理 `mainline-night-1`（f7e708fe…）因 `create_goal` 仅允许顶层/真人回合失败，已停手、未改任何文件。

## 2. 每次速查（低成本，先查缓存，不扫 200MB 会话日志）

1. **Goal/回合状态**：读主线投影缓存（见下）。`phase=active`、`roundsStarted < 40`、`cache mtime` 最近更新 = 还在推进。
2. **实际产出**：在仓库 `git log -1`、`git rev-parse --short origin/main`，对比上次 HEAD/时间；看是否有新提交及 origin 同步。
3. **仅异常时**才读会话日志、查进程或切到“Man主线”看 UI；优先读缓存。
4. **当前目标（05:01 起）缓存路径**：`C:\Users\20823\.dsh\storages\session_projcache\sessions\session-5d7d1dab-0403-4822-b1d9-09a2aae69110.json`。旧主线缓存 `session-ca8f…json` 仅用于核对旧目标 blocked（不要再把旧会话的 blocked 当作新 AI 停摆）。
5. 读缓存的 Python 片段（复制时把路径写全；新 AI 时换上面的新路径）：

```python
import json, datetime
from pathlib import Path
p = Path(r'C:\Users\20823\.dsh\storages\session_projcache\sessions\session-ca8f84c1-b91e-4ce1-8049-2df3d5b181f9.json')
m = json.loads(p.read_text(encoding='utf-8'))
rows = m['record']['rows']; g = rows['goal']['val']['current']; goal = g['goal']
print('cache mtime', datetime.datetime.fromtimestamp(p.stat().st_mtime).strftime('%Y-%m-%d %H:%M:%S'))
print('phase', goal['phase'], 'rounds', g['roundsStarted'], 'max', goal['maxGoalRounds'], 'rev', goal['revision'], 'id', goal['id'])
print('turnBoundary', rows['turnBoundary']['val'])
```

> 若 cache 缺失/不更新，回退：读主会话投影或看 UI；不要仅凭旧缓存判定停摆。

## 3. 判定与动作

- **继续观察**：`phase=active` 且 `roundsStarted < 40`，且 30 分钟内有自动 round 推进或新提交/会话写入 → 只记一行，不打扰主线。
- **达到上限/已停**：`phase=blocked`（`round-limit`）或旧主线已停止且无活跃写入（blocked / 无 goal / 确认 idle）→ 确认旧主线无正在运行的 turn/进程后，按 §4 派新 AI。旧 goal 已 blocked 时不要 resume/再开 goal，避免双写。
- **用户主动暂停**：若会话尾部有用户明确的“暂停/先停”等指令，或目标由用户 pause，**不要违背用户暂停**；只记录，待下次巡查/用户醒来处理。
- **active 但卡住**：连续 2 次巡查无新提交、cache mtime 无更新、roundsStarted 不增，且确认无后台回归任务 → 先让旧主线停止（暂停 goal/turn 结束，不能双写）再派新 AI；若无法确认旧主线停止，不派，记录并继续观察/报告。
- **等待审批 ≠ 停摆（05:30 遇到）**：新顶层会话默认权限是 `workspace-write`；它提交后 `git push` 因沙箱下 `ssh.exe` 无法创建信号管道失败，正停在 DSH 审批卡片（请求 `danger-full-access` 推送）。此时 cache 不动、rounds=0、pending approval 是**正常等待用户批准**：**禁止重复派新 AI、禁止代点审批/改权限**；记录并等待用户批准（或用户明确授权）。批准后继续按 §5 观察自动 rounds；若一直未批，保持巡查/写明阻塞即可。
- **巡查记录**：每次向 §6 追加一行（时间 / goal phase+rounds / HEAD / 动作）；不要动主线 WIP、不要改代码。

## 4. 接班模板（用 subagent 派新 AI）

> **2027-01-02 11:05（D530）更新**：本节是 D526 夜巡历史模板（subagent 建 goal 已实测不可行）。用户已批准在下次 40 轮边界/上下文耗尽时改用**新顶层会话 + 精简交接**，当前操作以 `docs/l9.5/mainline-fresh-session-handoff-2027-01-02.md` 为准；自动巡查仍关闭。

> **2027-01-02 05:01 实测限制**：用 `subagent` 子代理调用 `create_goal` 失败：`this goal operation requires a direct human turn on a top-level agent`（子代理 depth=1 不行）。**必须通过 DSH UI 点击“新会话”创建顶层会话**（当前工作区 `Man语言开发`、标准模式），再把下面提示作为首条用户消息发给它，让顶层 AI 自己 `create_goal(max_goal_rounds=40)`；首条消息来自 UI 真人回合才可建 goal。子代理（如 `mainline-night-1`）只作失败记录，已停手且未改文件；不要再用子代理建 goal。

确认旧主线已停后，通过 DSH UI 新建顶层会话并发以下提示（可按当时状态补 HEAD/WIP；不要 fork 旧会话的大上下文）：

```text
你是新的 Man 主线 AI（唯一 compiler core writer），接手已停止/达到 40 轮上限的原主线（DSH session-ca8f84c1-b91e-4ce1-8049-2df3d5b181f9）的工作。原主线已停，不要双写；不要 reset/clean 不明 WIP（先看 git status）；按 D517 路径限定提交。

先只读：AGENTS.md、HANDOFF.md、status/manifest.json、设计文档/19（D514/D517/D524/D525/D526）、docs/l9.5/night-watch-mainline-2027-01-02.md、当前项计划；再 git log -5 / git status。D525：教程先不管，等整个 Gate-L 语言清单全部写完再一次性补完；参考手册/规范/诊断仅做最小必要同步。

第一件事：调用 create_goal（max_goal_rounds: 40），objective 写明：
“按 D514/D517/D524/D525 自动推进 Man 语言 Gate-L 语言设计清单全部项；每切片轻量自检→干净 commit+push→自动下一轮；每 GL 项完成一次性 ≤30 行总结并更新计划/HANDOFF/manifest；教程后置到整个清单全部写完后一次性补完；全部清单完成后自动进入最终验证/性能/优化（D91 全量门/conformance/QEMU/probes/CI/性能/真机/独立验证），直到完成或只剩外部依赖/用户决策；不关 Gate/GL/IR、P0 不 waiver、不称 clean、不发布。”
用 get_goal 确认 active，然后立即开始第 1 轮；每轮结束自动下一轮直到完成或 40 轮上限。不要建第二个 goal、不要给别的 AI 派活；遇到上下文/工具极限先干净提交+push 并写清续点，真正阻塞才停。
```

**派发后确认**：

- 从新顶层会话的 session header / 投影缓存确认新 session id 与 `delegationDepth=0`，记录到 §6；
- 检查新会话缓存 `goal.phase=active`、`maxGoalRounds=40`、`roundsStarted` 开始递增；检查新提交与 origin；
- 若它没建成 goal/未自动续轮：先发消息纠正（让它 create_goal、确认 active）；仍不行再考虑 UI 新会话兜底；不得与旧主线双写；
- 旧主线 blocked 后不要 resume/再开 goal；只让新 AI 写。新 AI 若也到 40 轮/停止，继续按 §4 接班（若巡查仍开着）。

## 5. 稳定判定与停巡

- **稳定**：新 AI 连续 **2 次** 30 分钟巡查中：`goal.phase=active`、`roundsStarted` 递增（自动 goal round 正常进入）、有新 commit 且 origin/HEAD 推进。
- 满足后：删除巡查日程 → 本文件追加结论 → 给用户简短报告（新 AI session、当前 round、HEAD、巡查已停）。
- 只满足 1 次/仍在继续 → 继续巡查；若新 AI 卡住/未自动续轮，先纠正或再接班。
- 若主线在 40 轮前完成全部 Gate-L 清单、无需接班 → 停巡并报告。

## 6. 巡查记录

- 2027-01-01 21:34 baseline：mainline `goal-2ae9c68d…` active，roundsStarted=1/40；HEAD `74ab99607`；21:34 仍在推进；巡查任务已建（首 2027-01-02 01:00）；未做接班。
- 2027-01-02 01:00：mainline goal active 22/40（cache mtime 01:00:03；lastTurn 727）；HEAD `f65f145e8`（00:56:29，origin 同步），00:14–00:56 有连续新提交 → 仍在自动推进，不打扰；未接班。下次巡查 01:30。
- 2027-01-02 01:30：mainline goal active 25/40（cache mtime 01:29:16；lastTurn 730）；HEAD `249bdb71e`（01:24:52，origin 同步），01:06–01:24 有新提交 → 仍在自动推进，不打扰；未接班。下次巡查 02:00。
- 2027-01-02 02:00：mainline goal active 28/40（cache mtime 01:59:58；lastTurn 733）；HEAD `7632c4517`（01:56:17，origin 同步），01:34–01:56 有新提交 → 仍在自动推进，不打扰；未接班。下次巡查 02:30。
- 2027-01-02 02:30：mainline goal active 31/40（cache mtime 02:28:42；lastTurn 736）；HEAD `f9b5878fd`（02:22:53，origin 同步），02:05–02:22 有新提交 → 仍在自动推进，不打扰；未接班。下次巡查 03:00。
- 2027-01-02 03:00：mainline goal active 33/40（cache mtime 02:59:55；lastTurn 738）；HEAD `9172cf05a`（03:00:00，刚提交，origin 尚在 `ec8147949`），02:35–03:00 有新提交 → 仍在自动推进，不打扰；未接班。下次巡查 03:30。
- 2027-01-02 03:30：mainline goal active 36/40（cache mtime 03:29:26；lastTurn 741）；HEAD `eed12b70f`（03:20:34，origin 同步），03:10–03:20 有新提交 → 仍在自动推进，不打扰；未接班。下次巡查 04:00。
- 2027-01-02 04:00：mainline goal active 39/40（cache mtime 03:59:44；lastTurn 744）；HEAD `57a97497e`（03:55:51，origin 同步），03:35–03:55 有新提交 → 仍在最后阶段，不打扰；未接班。下次巡查 04:30（预计 40/40 blocked，准备按 §4 接班）。
- 2027-01-02 04:30：mainline goal active 39/40（cache mtime 04:29:59；lastTurn 744）；最新代码提交仍 `57a97497e`（03:55:51；origin 已同步，本半小时无新提交），但 lastStep 176569→176686、pendingCalls 有运行中调用、会话文件 04:29:57 仍在写 → 仍在长轮中推进，**未停摆**，不打扰、不接班。下次巡查 05:00。
- 2027-01-02 05:00：旧主线 goal **blocked 40/40**（`round-limit`，04:42；cache 04:42:35；idle）。05:01 先尝试 `subagent` 派 `mainline-night-1`（f7e708fe…），其 `create_goal` 报错（需顶层/真人回合），已停手且未改文件；改用 DSH UI 新建顶层会话 **`session-5d7d1dab-0403-4822-b1d9-09a2aae69110`**（标题“Man主线 Gate-L 清单自动推进”，作用域 `Man语言开发`，权限 workspace-write）并发送 D526/D525 接班指令；它已自建 `goal-619a4a2e…`（active、max 40；05:01:37 rounds=0，初始轮进行中）。旧主线保持 blocked，不再写；新顶层会话为唯一写者。下次巡查 05:30（查新会话 rounds 递增 + 新提交，验证自动续轮）。
- 2027-01-02 05:30：新 AI goal 仍 active、**roundsStarted=0**（turn 1/step 84 进行中）；05:07:18 已提交 `298b8219e`（12 个自有文件，gl-04f 结构体 let 解构），但 `git push origin main` 因沙箱下 `ssh.exe` 创建信号管道被拒（Win32 error 5），正在等待用户批准 `danger-full-access` 审批卡（`approval/asked` seq 657，05:07:26）；origin 仍 `fa9cce7f0`。**这是等待用户审批，不是停摆**，未重复派 AI、未代点审批；待用户批准后继续观察自动 rounds。下次巡查 06:00。
- 2027-01-02 06:00：新 AI goal 仍 active、roundsStarted=0；cache/会话文件仍停在 05:07:28/05:07:26（turn 1/step 84，待审批 `danger-full-access` push），审批未决；HEAD=origin `fb6b62263`（已含新 AI 的 `298b8219e`）；无 cargo/rustc/lanc 进程、无运行中命令 → **仍等待用户审批，非停摆**，未重复派 AI。下次巡查 06:30。
- 2027-01-02 06:30：**审批已通过**（`approval/decided` allowed-once 06:24:44；06:25:10 新会话权限切为 `danger-full-access`、approval=`never`）。新 AI 自动轮已启动并连续运行：turn 1 收尾后 auto **Round 1/40**（turn 2，06:24:58–06:30:13）完成，产出新提交 **`fb695356d`**（06:30:04，origin 同步）；`<goal_round> Round 2/40` 已自动开始（turn 3，06:30:13），cache `roundsStarted=1`（Round 2 刚入 turn 3，缓存可能稍后才 +1），cache mtime 06:30:13。**这是第 1 次自动续轮确认**；按 runbook 还需 07:00 连续第 2 次确认（rounds≥2 + 新提交 + origin 推进）才停巡。下次巡查 07:00。
- 2027-01-02 06:49：用户指示“不用自动检查了”；已删除巡查 schedule（`deleted:true`），active 日程 0；停止夜巡，不再自动检查。新 AI goal active、12/40，继续自动推进，未受影响。
