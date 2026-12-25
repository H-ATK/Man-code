# Token 瘦身记录（2026-12-25）

## 为什么
- 2026-12-25 前：`AGENTS.md` 54.6KB（含 81 行决策表，19 已全文重复）；`HANDOFF.md` 124.5KB（堆积多轮状态）；`status/manifest.json` 448.8KB / 161 keys / 2017 行（历史/明细）。
- 每个 agent/每轮开工/状态同步都会加载/读取这些文件，token 主要浪费在**重复上下文**，不是用户提问或回复。

## 已做（Lead；证据/规则不删，历史归档）
- **AGENTS**：54.6KB → **13.2KB**（规则/当前阶段/红线/角色/锁/门；81 行决策表移出，全文以 `19` 为准；新增 token/上下文规则）。
- **HANDOFF**：124.5KB → **约 4.3KB** 当前状态（历史在 B7 台账/19/git/archive）。
- **manifest**：448.8KB → 约 28–30KB 当前值（`known_impl_gaps`/`worktree_notes`/历史批次等移出；`tests`/`commit`/`release_status`/`open_ir`/`gates`/`c4`/`c5`/`tasks` 等脚本/状态字段保留）。
- **旧版归档**：`C:\Users\20823\Desktop\Man大文件\token-slim-2026-12-25\`（`AGENTS.pre-slim.md`、`HANDOFF.pre-slim.md`、`manifest.pre-slim.json`）；原文件也在 git 历史（`e4b5273b` 之前）。
- **已落（`e5fd867f`）**：HANDOFF 124.5KB→4.4KB；manifest 448.8KB→约 26.4KB（保留 tests/commit/release_status/open_ir/gates/c4/c5/tasks/b7 等）；R19/IR-63/v39/暂停令（D191）已写入；R19 CI/回填待（主线暂停）。

## 后续规则（已写入 AGENTS §2）
- **复核/verify 每 5–10 轮或批次**（P27 已批 R1–R18；R19+ 按批 P28）。
- **docs 每 5–10 轮/里程碑**同步（不逐轮重建 HTML/归档）；HTML/归档按里程碑。
- **Lead 状态同步只在批次/里程碑**；AGENTS 只在规则/阶段变；README/BOMB 只在范围变；不再每轮改 6 个文件。
- **agent 最终消息 ≤12 行**（commit/门/CI/计数/风险/更正/待办/文件路径）；长报告只放文件。
- 不 fork 长上下文（新 subagent 短 brief + 文件）；docs/格式/同步可用便宜模型；主线/independent 用强模型。
- 读文件只取需要的段/字段；19 决策按需查；不整篇 dump 历史。
- **不省证据/不降质量/P0 不 waiver/L2/不发布**；独立复核与门/CI 不可省。

## 当前状态（2026-12-25 09:2x；暂停中）
- B7 19/40=47.5%；R1–R18 收口/IR-48..62 CLOSED；R19 `aa2cdc55`/门过；IR-63 OPEN/v39（63/CLOSED 46/OPEN 8；P0 4）；R19 CI/回填待；R20–R40 暂停；docs task-73 0d200df3（Lead 收尾）；verify task-72 f8274337；P27 b4dd78e5；docs/verify/independent/repair 已暂停；C+4 冻结/C+5=A；D185/D186；无发布/P0 不 waiver/L2；Gate-L 未过；1.0 未完成。
