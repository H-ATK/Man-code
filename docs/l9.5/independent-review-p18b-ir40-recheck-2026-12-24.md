# 独立评审 P18b：IR-40 残留 R1–R5 快速复核（D144 `7aad3a99`）——**R2–R5 已修；R1 未修 + R6/R7，IR-40 仍不关闭**（2026-12-24 07:3x–07:5x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-28，L2 只读）。触发：Lead 07:4x “R1–R5 已按 D144 修复并提交 `7aad3a99`；请立即领取 task-28 做 P18b 快速只读复核”。范围：只核 R1–R5 + 无新矛盾；不扩大全面复评（verify task-24/docs task-26/R16 在途，P19 再审）。
> **结论（P18b；不代签/不写 29/29/全过/发布；P0 不 waiver；L2）**：
> - **R2–R5 已修并核实**：R2 HANDOFF L3/L49/L81 已标历史（L3“历史（2026-12-23 17:35 开工，B5 批次）”；L49“AI 状态（历史，2026-12-23 17:35 恢复）”；L81“历史（2026-12-23 17:35 开工；已解除 HOLD、清单冻结）…mainline B5-R25+（历史；当前见 D142/顶部）”）✓；R3 HANDOFF L46 已改“C+3 已冻结候选（D119/D120；非 release-ready/未发布）”✓；R4 AGENTS L5 已改“**40 发现 v17（独立评审）：OPEN 9**（P0 3；P2 6：…IR-28/29/35/38/39/40；IR-40 状态滞后待 P18b）”✓；R5 manifest：`gates.install`/顶层 `install` “C+3 已冻结候选（D119/D120；非 release-ready/未发布）”；`gates.ci` 去 HOLD（B6 仅 CI/R15 CI success/release 未触发/C+3 冻结）；顶层 `ci` “B6 R1–R15 仅 ci（R15 CI success；release 未触发）…29FI 23/6/0/0…C+3 仅内部冻结候选”；`candidate_c2.note` “C+3 已冻结候选（D119/D120）”✓；F-04 未动（mtime 07:32；D143 补丁；结论/限制不变）✓；19 D144 已记（§4.67）✓。
> - **R1 未修（D144 实际未改 HANDOFF L7）**：`HANDOFF.md` L7（06:3x 晨间块）**仍写**“**39 发现 v15**：CLOSED_BY_REVIEW 22 / CLOSED_WITH_LIMITATIONS 1 / FIXED 4 / PARTIAL 4 / **OPEN 8**（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；P1 0）”；**未改** 40 发现 v17 / OPEN 9 / P2 6 含 IR-40。`git show 7aad3a99 -- HANDOFF.md` 仅改 L3/L46/L49/L81（4 行），**未触碰 L7**；19 D144 L1157 记“R1 已改 40 发现 v17/OPEN 9”与实际不符。→ **IR-40 保持 OPEN；P18b 不关闭**。
> - **R6（新小残留）**：`status/manifest.json` `public_status`（L265）仍“C+2 冻结 E2 非 release-ready；F-04 带限制关闭；**HOLD**；无发布”——HOLD 已解除（12/23 17:35/D142）；应去 HOLD 并写 C+3 内部冻结候选/未发布（与 `c3`/AGENTS 一致）。
> - **R7（程序性，随 R1 修复/关闭同步）**：HANDOFF L44 仍“IR-40（P2）状态滞后已修、待 **P18** 复核”、L77“（IR-40 待 **P18**）”；manifest `open_ir.ir40`（L812）仍“Lead fixed **D143**; pending independent **P18**”（`ir40.pending` 已写 P18b；两处不一致）；19 D144 L1157 的 R1 已修陈述需更正；关闭时 `open_ir` v17→v18（`ir40` CLOSED；CLOSED 23/OPEN 8；`open_p2` 去 IR-40；`ir40.status` CLOSED）、AGENTS/HANDOFF L44+L77/19 D145、manifest `independent_commit`/`open_ir.independent_commit` 更新为 P18b commit。
> - **新状态（非矛盾，P19 审）**：HEAD 已到 `688ca501`（B6-R16 `fix(gap-03)` 提交；门尝试1 通过 750.2s/1790/0/6/146+QEMU 8/8；R16 CI 待回填）；manifest `stage`/`mainline_round` 已更新为 B6-R16 门尝试1 通过（CI 待回填）；R16 属 P19 范围，P18b 不审其产品/证据。
> - **修后预期**：Lead 修 R1（+R6/R7 小改）→ 我做 **P18c 快速复核**（仅 R1/R6/R7）→ 通过后 **IR-40 → CLOSED_BY_REVIEW**；矩阵/状态 **v18：40 发现；CLOSED_BY_REVIEW 23；CLOSED_WITH_LIMITATIONS 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；P1 0）**。**P18b 读数：40 发现；CLOSED 22；CWL 1；FIXED 4；PARTIAL 4；OPEN 9（P0 3；P2 6：IR-28/29/35/38/39/40）——不变**。
> - **其余不变**：29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开；待用户删/决定）；IR-35/38/28 OPEN；C+3 内部冻结/未发布；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。P17/P18 后新落库仅 D143/D144 状态修复、F-04 补丁、R16 提交（P19）；verify task-24/docs task-26 未见新落库。

## 1. R1–R5 逐条核对（P18b）

| # | 文件/位置 | D144 后现状 | 判定 |
|---|---|---|---|
| R1 | `HANDOFF.md` L7（06:3x 晨间块） | **仍“39 发现 v15…OPEN 8（P2 5：IR-28/29/35/38/39）”；未提 IR-40**；`git show 7aad3a99 -- HANDOFF.md` 未改 L7 | **未修（残留，IR-40 不关闭）** |
| R2 | `HANDOFF.md` L3/L49/L81 | L3“历史（2026-12-23 17:35 开工，B5 批次）…②主线 B5-R25+”；L49“AI 状态（历史，2026-12-23 17:35 恢复）…B5-R27+ 待续”；L81“历史（…）；…mainline B5-R25+（历史；当前见 D142/顶部）” | **已修 ✓** |
| R3 | `HANDOFF.md` L46 | “C+3 已冻结候选（D119/D120；非 release-ready/未发布）；C+2 E2 保留为缺陷/证据候选…；无发布” | **已修 ✓** |
| R4 | `AGENTS.md` L5 | “**40 发现 v17（独立评审）：OPEN 9**（P0 3：IR-01/02/03；P2 6：IR-28/29/35/38/39/40；IR-40 状态滞后待 P18b）” | **已修 ✓** |
| R5 | `status/manifest.json` L32/L33/L782/L815/L816 | `gates.install`/顶层 `install`→C+3 已冻结候选；`gates.ci`→B6 仅 CI/R15 CI success/release 未触发/C+3 冻结/无发布；顶层 `ci`→**B6 R1–R15 仅 ci**、C+3 冻结、**29FI 23/6/0/0**、dev-latest R27/IR-39；`candidate_c2.note`→C+3 已冻结候选 | **已修 ✓** |
| R6 | `status/manifest.json` L265 `public_status` | 仍“C+2 冻结 E2 非 release-ready；F-04 带限制关闭；**HOLD**；无发布” | **未修（小；HOLD 残留）** |
| R7 | HANDOFF L44/L77；manifest L812；19 L1157；关闭同步 | L44“待 P18 复核”；L77“（IR-40 待 P18）”；`open_ir.ir40`“fixed D143; pending P18”；19 L1157 称 R1 已改（不实） | **程序性（随 R1/关闭同步）** |

- **无新矛盾（除 R6/R7）**：AGENTS 正文、HANDOFF 历史标注意图、F-04、19 D144 与 verify 24（23/6、4/24）、readiness、C+3 冻结、29FI、IR-39/C+3 未上传一致；manifest `stage`/`mainline_round` 更新为 B6-R16 门尝试1 通过（R16 CI 待回填；`688ca501`）——属主线新进展（P19），不判矛盾。
- **不判残留**：AGENTS L48（D140 索引“39 发现 v15”）、L60（D128 索引 22/7）等历史决策条目；HANDOFF L32–L36/L49/L81 历史段；F-04 §5 历史快照；`p14` 快照 `fi29 22/7`；`ir38.verify 1b3074a7`。

## 2. 需 Lead 修复（最小集；修后可 P18c 快速关闭）

1. **R1（必改）`HANDOFF.md` L7**：把晨间块“39 发现 v15…OPEN 8（P2 5：IR-28/29/35/38/39；P1 0）”改为“**40 发现 v17**：CLOSED_BY_REVIEW 22 / CLOSED_WITH_LIMITATIONS 1 / FIXED 4 / PARTIAL 4 / **OPEN 9**（P0 3：IR-01/02/03；P2 6：IR-28/29/35/38/39/40；P1 0）；**IR-40 状态滞后待 P18c**”；或在 L7 前加“当前计数/IR 见 L44/19（v17）”并更新 L7 旧句为历史（但 L7 是 H3 晨间现状块，建议直接改；与 L44/19 一致）。
2. **R6（建议同改）`manifest.public_status`（L265）**：去“HOLD”；“C+2 冻结 E2 非 release-ready；C+3 内部冻结候选/非 release-ready/未发布；F-04 带限制关闭；无发布”。
3. **R7（关闭时同步）**：HANDOFF L44/L77 “P18”→“P18b/P18c”；`open_ir.ir40`（L812）“Lead fixed D143; pending independent P18”→“D144 + P18b/P18c”；19 D144 L1157 更正 R1 修复陈述（或 D145 说明实际在 P18c 前修）；关闭时 `open_ir` v18（40/CLOSED 23/OPEN 8；`ir40` CLOSED；`open_p2` 去 IR-40；`ir40.status` CLOSED；`independent_commit` 更新）、AGENTS L5/HANDOFF L44+L77/19 D145、F-04 不动。
4. **不动**：F-04 结论/限制/签核；H3/E02/IR-24/29FI/readiness/F-03/F-02；C+2/C+3/归档；其他计数（40/22+1/4/4/9 至关闭前）；IR-39 现状（dev-latest R27 仍公开，待用户删/决定）；release 冻结；R16（P19）。

## 3. 计数/状态（P18b；IR-40 未关）

- **40 发现**：`CLOSED_BY_REVIEW` **22**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 9**（**P0 3**：IR-01/02/03；**P2 6**：IR-28/29/35/38/39/**40**；P1 0）。
- **关闭后（预期）**：**40 发现；CLOSED_BY_REVIEW 23；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；P1 0）**。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126）；无发布；P0 不 waiver；L2**；29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开）。

## 4. 范围/证据

- **范围**：仅 R1–R5 + 无新矛盾；未扩大（verify task-24/docs task-26 未见新落库；R16 `688ca501` 门尝试1 通过/CI 待回填属 P19；D144 只改 AGENTS/HANDOFF/manifest/19；F-04 未动）。
- **证据**：`7aad3a99` diff（HANDOFF 仅 L3/L46/L49/L81；manifest gates/install/ci/candidate_c2；AGENTS L5/D144；19 §4.67）；当前 HANDOFF L3/L7/L44/L46/L49/L77/L81；AGENTS L5/L25/L79/L83/L89；manifest L17/L32/L33/L265/L782/L812/L815/L816/L1291/L1303；19 D144；`688ca501`（R16）；F-04（07:32）。
- **未改**：被审对象/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未跑门/构建/VM/安装器；未抢/未释锁。

## 5. 签署与限制

- 本意见为独立评审 L2 只读快速复核（P18b；task-28）：**R2–R5 已修；R1 未修（D144 实际未改 HANDOFF L7）；R6/R7 小残留；IR-40 保持 OPEN，P18b 不关闭**；计数不变（40/22+1/4/4/9）；修后 P18c 关闭预期 40/23+1/4/4/8；其余结论不变；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 仅写 `docs/l9.5/independent-review-*`。
