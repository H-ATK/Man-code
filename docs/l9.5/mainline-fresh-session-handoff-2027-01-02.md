# 主线下一次接班：新顶层会话 + 精简交接（D530；2027-01-02）

> **用户 2027-01-02 11:04 决定**：① 推理档位维持不变（主线 High、Lead Max 都不动）；② 下次 40 轮用尽或上下文耗尽重开时，按本文件用**新顶层会话 + 精简交接**，不再在旧会话里堆历史。自动巡查仍关闭（用户 06:49 叫停）。
> **触发已到（2027-01-02 12:15）**：旧 goal 在第 14/40 轮因会话上下文/工具额度耗尽被标记 `blocked`（第 10、12、13 轮仅提交续点）。现按 §3–§4 启动新顶层会话。本文件由 Lead 维护；下次边界再刷新 §2 快照。当前状态以 git + 大环节计划 + D528/D529/D530 为准。

## 1. 触发与红线

- **触发**：旧 goal 到 40/40 blocked、上下文耗尽停止、或用户明确要求重开。当前 goal 仍 active 时**不要**新开，避免双写。
- **不恢复旧 goal、不联系/恢复旧会话、不用 subagent 建 goal**（`create_goal` 需顶层真人回合；必须 DSH UI 新建顶层会话）；新会话是唯一 compiler core writer。
- 不 reset/clean 不明 WIP；D517 路径限定；D525 教程后置；D514 最终验证不提前；不关 Gate/GL/IR；P0 不 waiver；不称 clean；不发布。
- **不恢复自动巡查**：只在接班时做一次启动确认，不设 schedule/不每 30 分钟检查。

## 2. 接班快照（2027-01-02 12:15，换会话前实际值）

| 项 | 参考值 |
|---|---|
| 旧会话 | `session-5d7d1dab-0403-4822-b1d9-09a2aae69110`（标题“Man主线 Gate-L 清单自动推进”） |
| 旧 goal | `goal-44440174-36c4-4e81-81ea-080a33eb873f`，**blocked**（`model-reported`），14/40，max 40，turn 108；旧会话已停，不 resume |
| HEAD / origin | `562f63cb6` / `562f63cb6`（已同步；HEAD 是第 13 轮续点 docs） |
| 最新代码提交 | `df8789271`（12:12:26，match 元组/元组结构体/结构体模式仅明确 `E-UNSUPPORTED` 过渡诊断；语义未实现） |
| 阶段计划 | `docs/l9.5/mainline-big-stage-plan-2027-01-02.md`：阶段 1–7 已收口（至 GL-04d 语言层）；**阶段 8（GL-04f match 元组/元组结构体/结构体模式语义）进行中**；下一步从 parser `MatchPat`/arm→`Pat`、resolve 复用 `expand_pattern_binding`/`expand_struct_bindings` 去糖、测试+05 继续；保持过渡诊断直至语义完成 |
| 上下文 | 约 548k / 1,048,576；第 10/12/13 轮因上下文/工具额度无法改代码，仅提交续点（`f8ebf3707` / `3fcb30a1b` / `562f63cb6`） |
| 工作区 | 主线自有文件无未提交修改；工作区另有既存非主线 WIP/未跟踪（gl-05 文档、dist/__pycache__ 等），**不要 reset/clean，不要提交** |
| 权限 | 旧会话 `danger-full-access` / approval `never`；新会话默认 `workspace-write`，首次 push 可能需用户批准或切完全权限（Lead 不代改） |

> 已按 12:15 实际值刷新。下次边界时按实际值更新旧 goal 状态、HEAD/origin、阶段计划“当前进度”和最后续点。

**本次接班执行（2027-01-02 12:16）**：已通过 DSH UI 新建顶层会话 **`session-07172667-61f7-497a-9a2a-63d966aa67c2`**（标题“编译器主线第 8 阶段续作”），已发送 §4 交接消息；它自建 **`goal-8e908c5e-d65b-478c-ab06-61a09873cbaf`**（active、max 40）。新会话初始权限 `workspace-write`，需用户切“完全权限”或首次 push 时点允许（Lead 不代改）。旧会话保持 blocked，不双写；自动巡查未恢复。

## 3. 接班操作（边界时）

1. **确认旧会话已停**：读投影缓存（§2 旧会话对应 `session-5d7d…json`）的 `goal.phase`/`blockedReason`、`turnBoundary`、mtime；查 git HEAD/origin；确认无 cargo/rustc/lanc 在跑；不再 resume 旧 goal。
2. **刷新快照**：`git log -6 --format='%h %ad %s' --date=format:'%H:%M:%S'`、`git status --short`、`git rev-parse --short HEAD origin/main`、读阶段计划“当前进度”。若旧会话留 dirty WIP：不 reset、不提交别人的文件；先等其干净收尾或如实报告。
3. **新建顶层会话**：DSH UI → “新会话”（工作区 `Man语言开发`、标准模式；不要 fork 旧会话/不要 subagent）。新会话默认权限可能拦住首次 push，需请用户把新会话切“完全权限”或批准一次（权限设置只能用户操作）。
4. **发首条消息**：用 §4 模板，先替换快照占位；这条是真人回合，顶层 AI 才可 `create_goal`。
5. **一次启动核对**：新会话 `goal.phase=active`、`maxGoalRounds=40`、rounds 开始递增；首轮有 commit+push 且 origin/HEAD 同步；旧 goal 保持 stopped/blocked。记录新 session id/goal/HEAD 到 D530 或本文件。之后不自动巡查。
6. 若它没建成 goal/未自动续轮：先发消息纠正（让它 `create_goal`、确认 active）；仍不行再报告。不得与旧主线双写；旧 goal 已 blocked 不要 resume。

## 4. 新会话首条消息模板（复制并填好 `<…>`）

```text
你是新的 Man 主线 AI，也是唯一 compiler core writer。旧主线会话 `session-5d7d1dab-0403-4822-b1d9-09a2aae69110` 已停止/到 40 轮上限（边界快照：旧 goal <…>；HEAD <…>；origin <…>；工作区 <…>）。旧会话不会再写；不要联系/恢复它，不要双写。

先读：AGENTS.md、docs/l9.5/mainline-auto-loop-2027-01-01.md（D514/D517/D525/D528/D529/D530）、docs/l9.5/mainline-fresh-session-handoff-2027-01-02.md、docs/l9.5/mainline-big-stage-plan-2027-01-02.md；再 `git log -5` / `git status --short` 确认最新状态。D525 教程仍后置；不整读 19/21/旧报告。

第一件事：调用 create_goal（max_goal_rounds: 40），objective 按 D528：每一轮必须直接跑完一个完整大环节（完整 GL 项/大章/阶段），实现+测试+规范/必要手册+提交/推送+自检/收口+总结更新全部完成才结束本轮；40 轮一直跑到整个语言清单全部写完并收口；上下文压缩不影响继续，极限时先干净提交+写续点、下一轮接着同一环节；全部清单完成后自动进入最终验证。不要建第二个 goal；get_goal 确认 active 后，立即从阶段计划的下一未完成大环节开始第 1 轮，之后每轮结束自动下一轮。

D529 效率：独立读写/搜索尽量合批；每批一次 fmt+编译+定向测试；最小充分回归，较宽回归阶段收尾一次；全量门/conformance/QEMU/probes/CI/性能留最终验证；限读取/输出；文档阶段收尾合并。D514/D517/D519 与质量/证据红线不变。不要自行开新会话/新 AI/自动巡查；不关 Gate/GL/IR、P0 不 waiver、不称 clean、不发布。
```

## 5. 说明

- 新会话会创建**新的 goal**，不能继承旧 goal id；这是用户批准的“边界新会话”例外。当前 goal 仍按 D528 继续，直到边界。
- 若 40 轮内整个语言清单已写完并收口，则不需要提前换会话；按最终验证/用户决定处理。
- 旧会话日志/证据保留，不删；本文件只是 Lead 操作说明，不是验收或通过声明。
