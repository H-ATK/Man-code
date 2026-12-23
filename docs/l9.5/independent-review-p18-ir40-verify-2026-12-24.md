# 独立评审 P18：IR-40 修复 targeted 复核（D143 `d8a9e610`）——**未关闭：残留 R1–R5**（2026-12-24 07:3x–07:5x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-27，L2 只读）。触发：Lead 07:3x “IR-40 已按 D143 修复并提交 `d8a9e610`；请做 P18 targeted 复核”。范围：**只做 IR-40 + 状态面**（不扩大全面复评；verify task-24/docs task-26/R16 门/CI 在途，P19 再审）。
> **结论（P18；不代签/不写 29/29/全过/发布；P0 不 waiver；L2）**：
> - **四类主项大部分已修**：manifest 核心字段（`stage=B6-R16/40`、`verify_commit=1d880b94`、`independent_commit=2413164a`、`mainline_round=B6-R16/40`、`mainline_40_rounds` 标 B5 历史/当前 B6、`b6_batch` R1–R15 + R16、`open_ir` v17/40 发现/OPEN 9+IR-40、`ir40`、`ir39`/`ir35`/`ir38`、`readiness_c3` 4/24、`f04` CWL/`f03` OPEN、`c3` 冻结）✓；AGENTS 横幅/当前阶段/主线与修复 AI/并行/环境（L5/L25/L79/L83/L89）✓（正文无 H3 22:00/HOLD/B5-R25+ 当前态残留）；HANDOFF readiness v17（L44）、不收尾项（L77）、历史说明（L12）、B5-R28 标历史（L32）✓；F-04 当前状态补丁（L25：F-04 CWL 不变；H3/E02/IR-24/29FI 更新；F-03/F-02 OPEN；限制不变）、F-03 当前（L17）、§5 历史快照（L41）✓、F-04 结论/限制未改 ✓；19 D143 ✓；**F-04 类通过**。
> - **但仍有残留（P17 IR-40 明确点名的 HANDOFF 项未清净 + manifest 漏改 + AGENTS 横幅笔误）→ IR-40 保持 `OPEN`，P18 不关闭**：
>   - **R1（HANDOFF L7，P17 IR-40 点名的 v15 项）**：晨间块仍写“**39 发现 v15**：… OPEN 8（P0 3：…；P2 5：IR-28/29/35/38/39；P1 0）”；当前为 **40 发现 v17、OPEN 9（P2 6：…IR-28/29/35/38/39/40）**。D143 只更新了 L44，未更新 L7；与 L44/AGENTS/19 不一致。
>   - **R2（HANDOFF L3/L49/L81）**：L3 顶部仍“**当前：17:35**…②主线 **B5-R25+**（主线会话恢复）…”；L49 “AI 状态（17:35 恢复）…B5-R25 E01/E02…B5-R27+ 待续”；L81 “已解除 HOLD…mainline B5-R25+”。D143 的 L12 历史说明只覆盖“下文 B5-R25–R28 段”，**L3 的“当前”标签在 L12 之前**，与“当前主线 B6-R16”冲突；L49/L81 未标历史（L32 已标“历史 B5-R28”）。
>   - **R3（HANDOFF L46）**：仍“**C+3 待 Lead/用户定**→verify/independent P11”；与 C+3 已冻结候选（D119/D120；`c3.status=frozen_candidate_p13_verified`）矛盾。
>   - **R4（AGENTS L5 横幅笔误）**：写“**39 发现 v17：40 发现/OPEN 9**”——v17 为 **40 发现**（39 为 v16）；应为“40 发现 v17：…”（或“独立评审 v17：40 发现/OPEN 9”）；后续数字/清单正确。
>   - **R5（manifest 漏改字段；新矛盾/漏改）**：`gates.install`（L32）“**C+3 待定**”；`gates.ci`（L33）“**HOLD**；无发布”；顶层 `install`（L815）“**C+3 待定**”；顶层 `ci`（L816）“**R28 只跑 ci**…**29FI 22/7/0/0**…C+3 仅内部冻结”；`candidate_c2.note`（L782）“**C+3 待 Lead/用户定**”——与同文件 `c3`（冻结候选）、`fi29`（23/6）、D119/D120、AGENTS/HANDOFF、verify 24 矛盾。另：`p14` 快照内 `fi29: "22/7/0/0"` 属历史快照（不判残留）；`ir38.verify` 引用 `1b3074a7` 属历史 verify（不判残留）。
> - **处置**：上述 R1–R5 均为小改（文字/字段同步；不动产品/证据/F-04 结论/计数）；Lead 修后（建议 D144）→ **P18b/P19 复核**，届时若清净：**IR-40 → `CLOSED_BY_REVIEW`**，计数 **40 发现；CLOSED 23；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；P1 0）**；`open_ir` 升 v18（`ir40` CLOSED；AGENTS/HANDOFF/19 的“IR-40 待 P18”同步）。**P18 读数：40 发现；CLOSED 22；CWL 1；FIXED 4；PARTIAL 4；OPEN 9（P0 3；P2 6：IR-28/29/35/38/39/40）——不变**。
> - **其余（未扩大）**：29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开；待用户删/决定）；C+3 冻结/未发布；Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2。P17 后新落库仅 F-04 补丁（已审）；verify task-24/docs task-26/R16 门/CI 未见新落库（P19 再审）。

## 1. IR-40 四类逐项核对（P18）

| IR-40 类别 | 核对项 | P18 判定 |
|---|---|---|
| **1. manifest** | `stage`=B6-R16/40；`verify_commit`=1d880b94；`independent_commit`=2413164a；`mainline_round`=B6-R16/40；`mainline_40_rounds`=B5 历史+当前 B6；`b6_batch` R1–R15+R16；`open_ir` v17/40/OPEN 9/`open_p2` 含 IR-40；`ir40` OPEN；`ir39`/`ir35`/`ir38` OPEN；`readiness_c3` 4/24；`f04` CWL/`f03` OPEN；`c3` 冻结候选；`release_policy` | **核心 ✓**；**残留 R5**：`gates.install`/顶层 `install` “C+3 待定”；`gates.ci` “HOLD”；顶层 `ci` “R28…29FI 22/7/0/0”；`candidate_c2.note` “C+3 待 Lead/用户定” |
| **2. AGENTS** | 横幅（2026-12-24 07:3x；B6-R16；H3 已收；D142；C+3 冻结；发布冻结；IR-39；F-03/F-02；F-04；P0 不 waiver；L2；不再写 H3 22:00/HOLD/B5-R25+ 当前态）；当前阶段 L25；主线/修复 AI L79；并行 L83；环境 L89 | **正文 ✓**；**残留 R4**：L5 横幅“39 发现 v17：40 发现/OPEN 9”（应为 40 发现 v17）；“IR-40 状态滞后待 P18”在 P18 后需随关闭更新（程序性，不计残留） |
| **3. HANDOFF** | readiness v17（L44）；不收尾项（L77）；历史说明（L12）；B5-R28 标历史（L32）；R25–R28 段由 L12 覆盖；F-03/F-02 行 | **部分 ✓**；**残留 R1**（L7 v15/39/OPEN 8）、**R2**（L3 顶部“当前 17:35/B5-R25+”；L49/L81 未标历史）、**R3**（L46 C+3 待定） |
| **4. F-04** | L1–L2 状态/签核/P9 不变；L25 当前补丁（F-04 CWL 不变；H3/E02/IR-24/29FI；F-03/F-02 OPEN；限制不变；历史快照说明）；L17 F-03 当前；L41 §5 历史快照（L43/L48–L50 旧 15/11/2/0 等）；F-04 结论/限制/非全过未改 | **✓ 通过**（无残留） |

## 2. 残留明细（修后即可关闭 IR-40；均小改，不动产品/证据/结论）

| # | 文件/位置 | 现状（P18 实测） | 建议修复 |
|---|---|---|---|
| R1 | `HANDOFF.md` L7（06:3x 晨间块） | “**39 发现 v15**…OPEN 8（P0 3…；P2 5：IR-28/29/35/38/39；P1 0）”；未提 IR-40 | 改“**40 发现 v17**：CLOSED 22 / CWL 1 / FIXED 4 / PARTIAL 4 / **OPEN 9**（P0 3：IR-01/02/03；P2 6：IR-28/29/35/38/39/40）”，或加“当前计数见 L44/19”并更新 P2 IR-40；与 L44 一致 |
| R2 | `HANDOFF.md` L3、L49、L81 | L3“**当前：17:35**…②主线 **B5-R25+**”；L49“AI 状态（17:35 恢复）…B5-R27+ 待续”；L81“已解除 HOLD…mainline B5-R25+” | L3 改“**历史（17:35 开工）**…”或移入历史段；当前头部以 L7/L9/L12 为准；L49/L81 标“历史”或按 D142 更新；确保“当前”只指向 B6-R16 |
| R3 | `HANDOFF.md` L46 | “**C+3 待 Lead/用户定**→verify/independent P11” | 改“C+3 已冻结候选（D119/D120；非 release-ready/未发布）；P11/P12/P13 已收；IR-35/38/39/40 OPEN” |
| R4 | `AGENTS.md` L5 横幅 | “**39 发现 v17：40 发现/OPEN 9**” | 改“**40 发现 v17：…OPEN 9**”（或“独立评审 v17：40 发现/OPEN 9”）；保留 P2 6 含 IR-40 |
| R5 | `status/manifest.json` L32/L33/L782/L815/L816 | `gates.install`/顶层 `install`“**C+3 待定**”；`gates.ci`“**HOLD**；无发布”；顶层 `ci`“**R28 只跑 ci**…**29FI 22/7/0/0**…C+3 仅内部冻结”；`candidate_c2.note`“**C+3 待 Lead/用户定**” | 同步：C+3 冻结候选（D119/D120；非 release-ready/未发布）；`ci`→B6/R15+ 仅 ci（release 未触发；dev-latest R27/IR-39；C+3 未上传）；29FI 23/6/0/0；`gates.ci` 去“HOLD”；`candidate_c2.note` 改“C+3 已冻结候选/D119–D120”（C+2 历史可留，但“C+3 待定”去掉）；如字段属历史，改名/标注 `history` |

- **不判残留**：`p14` 历史快照内 `fi29:"22/7/0/0"`、`ir38.verify` 的 `1b3074a7`（历史 verify）；`HANDOFF` L32/L34–L36（B5 历史段，L12 已说明）；F-04 §5 历史快照（L41/L43/L48–L50）；AGENTS D140 索引“39 发现 v15”（历史决策条目）。
- **程序性（关闭时同步）**：`open_ir` v17→v18（`ir40` CLOSED；CLOSED 23/OPEN 8）；AGENTS“IR-40 状态滞后待 P18”→CLOSED；HANDOFF L44“待 P18 复核”、L77“（IR-40 待 P18）”；19 D143“待 P18 复核后关闭”+ 新增 D144；manifest `ir40.status`→CLOSED；`open_ir.ir40`。
- **不动**：F-04 结论/限制/签核；H3/E02/IR-24/29FI/readiness/F-03/F-02；C+2/C+3/归档；计数其他各项（40/22+1/4/4/9）；IR-39 现状（dev-latest R27 仍公开，待用户删/决定）；release 冻结。

## 3. 计数与状态（P18；IR-40 未关，计数不变）

- **40 发现**：`CLOSED_BY_REVIEW` **22**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 9**（**P0 3**：IR-01/02/03；**P2 6**：IR-28/29/35/38/39/**40**；P1 0）。
- **修后预期**：IR-40→CLOSED_BY_REVIEW（P2）→ **40 发现；CLOSED_BY_REVIEW 23；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；P1 0）**；矩阵 v18（或 v19 视 P19 合并）；本次 P18 记录为“40/CLOSED 22/OPEN 9（IR-40 未关）”。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126）；无发布；P0 不 waiver；L2**；29FI 23/6/0/0（非 29/29）；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开）。

## 4. 范围/未扩大

- P18 只做 IR-40+状态面：19 D143、AGENTS、HANDOFF、manifest、F-04；verify 24 版（29FI 23/6、readiness 4/24）与 19/AGENTS/HANDOFF 已交叉核对一致；未再审 verify task-24（6 PARTIAL/F-03/F-02/C03）、docs task-26、R16 门/CI（在途；P17 后仅 F-04 补丁落库）；P19 待其落库后再审。
- 未改被审对象/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未跑全量门/构建/VM/安装器；未抢/未释锁；未重跑 H3/R15。

## 5. 证据索引

- D143：`d8a9e610`（`2413164a..d8a9e610`）；`git show d8a9e610`（AGENTS/HANDOFF/F-04/manifest/19）。
- 当前文件：`status/manifest.json`（L32/L33/L782/L815/L816 残留；`c3`/`fi29`/`open_ir`/`ir40` 等已同步）；`AGENTS.md` L5（R4）/L25/L44/L79/L83/L89；`HANDOFF.md` L3/L7/L12/L44/L46/L49/L77/L81（L12/L32/L44/L77 已修；R1–R3 残留）；`docs/l9.5/f04-closure-with-limitations-2026-12-23.md` L1–L2/L17/L25/L41（通过）；`设计文档/19` D143（§4.66）。
- 交叉一致：verify `verify-29fi-execution-plan-2026-12-24`（23/6/0/0）、`verify-release-readiness-2026-12-24-c3`（4/24/0/4/1/0）、`verify-h3-overnight-c2-2026-12-24.*`；`h3-soak-night-c2-2026-12-23-summary.*`（混合编码）；P17 `2413164a`；P15/P16。
- P18 独立核：四类逐项；残留 R1–R5；非残留项（p14 快照/历史 verify/B5 历史段/F-04 §5/AGENTS D140 历史条目）；未扩大范围（仅 F-04 新落库）。

## 6. 签署与限制

- 本意见为独立评审 L2 只读 targeted 复核（P18；task-27）：**IR-40 不关闭（残留 R1–R5；均小改；F-04 类通过）**；计数不变（40/22+1/4/4/9）；修后预期 40/23+1/4/4/8；其余结论不变（H3/E02/IR-24/29FI 23/6/readiness 4/24/F-03/F-02/F-04/IR-39/C+3/发布冻结）；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未抢/未释锁。
