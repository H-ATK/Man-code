# 独立评审 P19：并行线复核（R16 `688ca501` + docs task-26 + verify task-24 + IR/状态；v19）（2026-12-24 07:4x–08:1x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-30，L2 只读）。触发：Lead 07:4x “IR-40 已按 D146 关闭（`10627bca`）；P19 并行线复核”。范围：R16、docs task-26、verify task-24、IR-39/35/38/28、C+3/发布冻结、v18 状态一致性；**未落库项标 pending，不阻塞**；不扩大/不代签；不跑门/构建/VM。
> **结论（P19；不代签/不写 29/29/全过/发布；P0 不 waiver；L2）**：
> - **R16 `688ca501`（已提交）口径核对通过（CI 待回填 = pending）**：GAP-03 移动/字段移动重挂；`borrow_soundness` 57→**58**；测试 1789→**1790**；门尝试1 **07:22:24–07:34:55 / 750.2s / 1790/0/6/146 + QEMU 8/8**（`QUALITY GATE PASSED`/`EVIDENCE COUNTS OK`）；**GAP-03 仍 OPEN；GL-11c 仍 OPEN；P0 不 waiver；H3 非性能基准；B6 不入 C+3；仅 core writer**；**R16 CI 待回填**（P19 读时未回填；release 未触发/dev-latest 未新增待 CI/回填后核，P19b）；R17+ 待续；`688ca501` 仅含主线范围（+门生成的 `gl-05-qemu-verify-2026-12-22.json` 更新：QEMU 8/8、git_head `d8a9e610`；非 docs/verify 手工 WIP）。
> - **docs task-26（工作树新文件；未 commit = pending；内容审阅通过、不代签）**：`gl-05-b6-manual-sync-2026-12-24.md` 明示 **GL-05 未关闭、GL-06 未完成、GL-07 0 fail/有 warn、不发布**；GL-05 示例 29/29（18 正例+11 负例；`lanc` 07:19:09，R16 未重建）、教程完整块 19/19（--check）、片段 66 块不变量 6/6（片段逐例类型检查未做/ENV_BLOCKED 已列）；GL-06 **D0 only**（18 模块 5355 行/91 tests；D1/D4/10k/双端/工具链/D5 未做；**不写 GL-06 完成**）；GL-07 contract 0 fail/2 warn（`termcheck` 不进 --help=R-03；`binary_stale` 瞬态）、BI 0 fail/1 warn/3 info（`hashmap_entries` 仅 03；BI-30 4 cells；非单一源生成器已声明）；**未 commit → pending**（P19b 以 commit 版本复核）。
> - **verify task-24（工作树新文件；未 commit = pending；内容审阅通过、不代签）**：`verify-f02-f03-remaining-2026-12-24.md` 明示 **F-03/F-02 仍 OPEN、不关；F-04 CWL 不变；29FI 23/6/0/0（非 29/29；余 B01/B02/B03/B04/D01/E03）；不写 29/29**；B01/B02/B03/B04/D01/E03 仍 **PARTIAL**（Windows 窗口项；0.1.1 verify-only 夹具 `9856abc1…` 不进 C+3/不发布；脚本/runbook 已备，**需 Lead/用户 Windows 窗口约 3–6 分钟**）；B04 强杀非断电/快照、B01 UAC 以用户观察为准、E03 Windows 无独立 DLL（static CRT）等限制已如实列；C03 clean VM 抓包 + E03-Linux 注入“**执行中**”（结果未落库 → pending）；物理/arm64/真实断电 ENV_BLOCKED/需用户签；**未 commit → pending**（P19b 复核 commit + C03/E03-Linux 结果 + 窗口结果）。
> - **IR-39/35/38/28 不变**：**IR-39 OPEN**（P19 API：`dev-latest` R27 仍公开；9 资产；updated 20:20:59+08；非 C+3；用户未删除/决定；**不写已删**）；IR-35 OPEN（余项：C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM、clean-SDK、0.1.0↔0.1.1、B04、D01、E03、B01 UAC、快照/离线）；IR-38 OPEN（D03 诊断）；IR-28 OPEN（flake）；均非阻断。
> - **C+3/发布/状态**：C+3 归档 10/10 bad=0（sums `98d3fd81…`）；C+2 9/9 bad=0（`88ff6f05…`）；C+3 内部冻结候选/未发布；发布冻结 D121–D126；`release.yml` 停用 `56b9f52b`；`dev-latest` 无新增（R27）；**v18 同步一致**：`open_ir` v18/CLOSED 23/OPEN 8/`ir40` CLOSED（manifest `10627bca`）、AGENTS/HANDOFF/19 D146、verify 24（23/6；4/24/0/4/1/0）、F-04 CWL 未动；**未发现新真问题 → 不新增 IR**；**v19 计数不变：40 发现；CLOSED_BY_REVIEW 23；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；P1 0）**。
> - **需 Lead/用户/verify/docs**：①**用户/Lead Windows 窗口**跑 round2（B01/B02/B03/B04/D01/E03；脚本/夹具已备，3–6 分钟；用户醒着）；②verify 落库 commit + C03/E03-Linux 结果（P19b）；③docs task-26 commit（P19b 以 git 版本复核）；④R16 CI 回填（仅 ci/release 未触发/dev-latest 未新增）；⑤用户 IR-39 删除/决定；⑥verify 清理未跟踪 `*.pre-p10.bak`（不入库）；⑦P19b 待办。
> - **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结；无发布；P0 不 waiver；L2**；29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开）；R16 CI 待回填。

## 1. 范围/方法

- 只读核对：git log/status/diff、`688ca501`/`10627bca`；R16 gap/round 文档；docs task-26 新文件（工作树，未 commit）；verify task-24 新文件（工作树，未 commit）；manifest/AGENTS/HANDOFF/19 D146/verify 24/F-04；C+2/C+3 ARCHIVE 复算；GitHub Releases API；进程/锁。
- 未跑门/构建/VM/安装器；未抢/未释锁（锁 07:35:39 非本线；QEMU 1 个运行中——verify C03/E03-Linux 在途，未干扰）；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3。

## 2. 主线 B6-R16（`688ca501`）——已提交；CI 待回填（pending）

| 项 | P19 核 |
|---|---|
| 提交 | `688ca501`（`fix(gap-03): B6-R16/40`；`crates/l-borrow/src/check.rs` +243、`borrow_soundness.rs` +81；gap 文档 48 行；rounds/evidence/KNOWN_PITFALLS/三环/manifest/HANDOFF/gl-05-qemu 门生成；无 C+2/C+3） |
| 行为/测试 | GAP-03 移动/字段移动——贷款持有者重挂；`borrow_soundness` 57→**58**（+1 移动重挂测试）；测试 1789→**1790**（1794 tests/6 ignored/cargo-passed 1788/+2 rerun）；`checks` 406；bins 129；诊断码 102 |
| 门 | 尝试1 **07:22:24–07:34:55 / 750.2s / 1790/0/6/146 + QEMU 8/8**；`QUALITY GATE PASSED`/`EVIDENCE COUNTS OK`/孤儿 0；窗口含并行只读/文档，无主线代码冲突 |
| 口径 | **GAP-03 仍 OPEN、GL-11c 仍 OPEN、P0 不 waiver、L2**；H3 已验收但**非性能基准**；B6 不入 C+3；仅 core writer（D142）；R16 边界/未覆盖项在 gap §6 如实列（`s=S(v2)`/计数传递/多级链/Holder 聚合等未单测；FnOnce 等余项） |
| CI | **待回填**（P19 读时 manifest `stage`/`mainline_round`/`b6_batch`/`ci` 均“R16 CI 待回填”；无 R16 CI backfill 提交）；**R15 仅 ci success**；release 未触发/dev-latest 无新增待 R16 CI 回填后核（P19b）；R17+ 待续 |
| 观察 | R16 提交含门生成的 `gl-05-qemu-verify-2026-12-22.json`（QEMU 8/8；`git_head d8a9e610`）——门产物，非 docs/verify 手工 WIP；docs sync 已注明；不判异常 |

- **结论**：R16 证据/口径**通过**（未写 GAP-03/Gate-L/1.0 关闭；未把 H3 当性能基准；未入 C+3）；**CI 回填 pending**。

## 3. docs task-26（新文件未 commit → pending；内容审阅通过、不代签）

- **新文件（工作树）**：`gl-05-b6-manual-sync-2026-12-24.md`、`gl-05-manual-verify/tutorial-blocks/fragments/fragments-check-2026-12-24.json`、`gl-06-dogfood-d0-2026-12-24.json`、`gl-07-bi-contract-2026-12-24.{md,json}`、`gl-07-contract-diff-2026-12-24.{md,json}`；manual 修改：`00-零基础教程.md`、`14-可运行示例集.md`、`15-不变量清单.md`、`examples.json` + 新示例 `18-vec-sort-search.man`、`negative/neg-borrow-reassign.man`、`negative/neg-borrow-runtime-index.man`。
- **如实性核**：
  - `gl-05-b6-manual-sync` 状态“🟡 文档同步完成；**GL-05 未关闭；GL-06 未完成；GL-07 0 fail/有 warn；不发布**”；只写 R9–R15 已实现/已验证；**R16 在途未写入手册保证**；未写（未实现）清单明确；GL-06 未完成阻塞项（D1/D4/10k/双端/工具链/D5）与 GL-05 未关闭原因（干净 VM 教程实跑缺、01–13 骨架、D112/D113 未实现、真机/arm64 ENV_BLOCKED）明确；发布/C+3 口径与 19 一致。overclaim 扫描（GL-05/06/07 关闭、release-ready、已发布、29/29、全过、Gate-L/1.0 完成）**0 实质命中**（仅“不表示 Gate-L 通过/未发布”等否定句）。
  - GL-05：示例 **29/29**（18 正例+11 负例；`lanc` 07:19:09；R16 未重建）；教程完整块 **19/19**（--check only；无输出比对）；片段 66 块/不变量 6/6（**不做逐片段类型检查**；QEMU 另证）；open items 明列。**GL-05 未关闭**。
  - GL-06：**D0 only**（18 模块 **5355 行**/91 tests；纯内存模块；无 GL-08 IO/QEMU/cargo）；**不写 GL-06 完成/≥5k 完成**；D1/D4/10k/双端/D5 未做。P19 记录：5355 行为 D0 规模数字，不等于 GL-06 验收完成。
  - GL-07：contract-all **0 fail / 2 warn / 5 info**（warn：`termcheck` 不在 --help=R-03；`binary_stale` 瞬态）；contract-bi **0 fail / 1 warn / 3 info**（warn：`hashmap_entries` 仅 03）；如实声明“非单一源生成器/只读/16 章未改/binary_stale/未接 CI”；**有 warn、非全绿**；不宣称 GL-07 关闭。P19 未新增 IR（warn 已登记/已声明，属 R-03/既有差异）。
- **pending**：全部未 commit；`gl-05-manual-verify.git_head=52ca5668`（非当前 HEAD；重跑/提交时更新）；P19b 以 commit 版本复核（含 `gl-05-fragments-check-2026-12-24.json`、`gl-05-b6-manual-sync`）。

## 4. verify task-24（新文件未 commit → pending；内容审阅通过、不代签）

- **新文件（工作树）**：`verify-f02-f03-remaining-2026-12-24.md`、`verify-winfi-round2-runbook-2026-12-24.md`、`scripts/verify-winfi-round2.ps1`（+ `run-winfi-round2.cmd` 在 runbook 描述；夹具 `Man大文件\winfi-round2-2026-12-24\` 6 文件+SHA；0.1.1 verify-only `9856abc1…`；不进 C+3/不发布）。
- **口径核**：**F-03/F-02 仍 OPEN、不关**；F-04 CWL 不变；**29FI 23/6/0/0（非 29/29）**；**6 PARTIAL 仍 PARTIAL**（B01 交互双击/UAC；B02/B03 0.1.0↔0.1.1 夹具；B04 Windows 中断；D01 Windows 回滚失败；E03 Windows DLL/CRT/入口注入）；**不写 29/29、不代签关闭**；P19 未新增 IR。
- **可执行/阻塞**：Windows 窗口项（B01/B02/B03/B04/D01/E03）**脚本/夹具已备，需 Lead/用户窗口约 3–6 分钟**（用户醒着）；B04 强杀非断电/快照；B01 UAC 以用户观察为准；B02/B03 同 payload 仅版本号；D01 损坏 C2/缺失旧资产/合法回滚；E03 Windows 无独立 DLL（static CRT）如实记录；**物理/arm64/真实断电 ENV_BLOCKED/需用户签**；Inno 内部限制；**C03 clean VM 抓包 + E03-Linux 注入“执行中”**（P19 读时结果未落库；QEMU 运行中；pending）；C03 前次限定 PASS（非绝对零外连）口径保持。
- **pending**：未 commit；`verify-f02-f03-remaining` 仍写“供 Lead/independent P18”（应为 P19；轻微文字，不阻断）；P19b 复核 commit + C03/E03-Linux 结果 + Windows round2 结果（若窗口执行）。
- **结论**：verify 继续如实推进；**不关闭 F-02/F-03、不写 29/29、不代签**；P19 记录窗口需求与 pending。

## 5. IR-39/35/38/28、C+3/发布、v18 状态

- **IR-39 OPEN**：P19 GitHub Releases API（只读）——`dev-latest` prerelease 仍公开（R27/B5；9 资产；id 479127198；updated 2026-12-23T12:20:59Z=20:20:59+08；tag `dev-latest`；非 C+3）；用户未删除/未决定；**不写已删**；C+3 未上传；`release.yml` 停用（`56b9f52b`）；R15 仅 ci；R16 CI 待回填；dev-latest 无新增。
- **IR-35 OPEN**（余项：C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM、clean-SDK、0.1.0↔0.1.1、B04、D01、E03、B01 UAC、快照/离线）；**IR-38 OPEN**（D03 诊断；owner）；**IR-28 OPEN**（flake；triage）；均非阻断。
- **C+3/C+2**：C+3 ARCHIVE **10/10 bad=0**（sums `98d3fd81…`）；C+2 **9/9 bad=0**（`88ff6f05…`）；C+3 内部冻结候选/非 release-ready/未发布；发布冻结 D121–D126；F-04 CWL 未动；F-03/F-02 OPEN；29FI 23/6；readiness 4/24/0/4/1/0。
- **v18 状态一致**：manifest `open_ir` v18（CLOSED 23/OPEN 8；`open_p2` 无 IR-40；`ir40` CLOSED；`independent_commit=adb4a4a3`）、`10627bca`（D146）；AGENTS L5/HANDOFF L7/L44/L77/19 D146；verify 24；R16 CI pending；F-04 未动；**未发现新矛盾**。
- **housekeeping（非 IR）**：verify 未跟踪 `docs/l9.5/verify-release-readiness-2026-12-23-c2.json.pre-p10.bak` 不应入库（verify 清理/保留本地）；`dist/linux/__pycache__/` 未跟踪（不入库）；`gl-05-fragments-check-2026-12-22.json` 工作树有更新（tracked；docs task-26 旧文件，pending 时一并说明/还原）；`docs/l9.5/gl-05-fragments-check-2026-12-24.json` 新文件 pending。

## 6. 计数/状态（v19；不新增 IR）

- **40 发现**（不变）：`CLOSED_BY_REVIEW` **23**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 15：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P2 5**：IR-28/29/35/38/39；P1 0）。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结；无发布；P0 不 waiver；L2**；29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开）；R16 CI 待回填；R17+ 待续。

## 7. 已核 / 待核（P19b） / 需 Lead/用户项

- **已核**：R16 `688ca501` 证据/口径/门（CI 待回填 pending）；docs task-26 内容（pending commit）；verify task-24 内容（pending commit）；IR-39 API/35/38/28；C+3/C+2 归档；v18 状态一致；29FI/readiness；F-04 未动。
- **待核（P19b）**：docs task-26 commit 后以 git 版本复核（含 `gl-05-b6-manual-sync`、manual diff、示例重跑/`git_head` 更新、`gl-05-fragments-check`）；verify task-24 commit + **C03/E03-Linux 结果** + 夹具/runbook commit；**Windows round2 结果**（若用户窗口执行；B01/B02/B03/B04/D01/E03 归并）；**R16 CI 回填**（仅 ci/release 未触发/dev-latest 未新增）；R17+；IR-39 删除/决定；`.bak`/`__pycache__` 清理。
- **需 Lead/用户**：**Windows 窗口**（round2：B01 交互 UAC；B02/B03；B04；D01；E03；约 3–6 分钟；脚本/夹具已备）；IR-39 dev-latest 删除/保留决定；物理/arm64/真实断电限制/签核（如需）；C+3/发布（发布冻结；当前不发布）；R16 CI 回填；P19b 触发。
- **需 docs/verify**：尽快 commit（只 add 自己文件；不带 `.bak`/`__pycache__`）；verify 更新 `verify-f02-f03-remaining` 的“P18”引用与 C03/E03-Linux 结果；docs 更新手动验证 `git_head`/重跑（当前 52ca5668；R16 后 lanc 未重建的 caveat 保留）。

## 8. 证据

- R16：`688ca501`；`docs/l9.5/gap-03-move-rehome-loans-2026-12-24.md`（§5/§6）；`mainline-40-rounds-2026-12-23-b6.md`（R16 行）；manifest `stage`/`mainline_round`/`b6_batch`（R16 CI 待回填）。
- docs：`gl-05-b6-manual-sync-2026-12-24.md`；`gl-05-manual-verify/tutorial-blocks/fragments/fragments-check-2026-12-24.json`；`gl-06-dogfood-d0-2026-12-24.json`；`gl-07-bi-contract/contract-diff-2026-12-24.{md,json}`；manual 修改（工作树）。
- verify：`verify-f02-f03-remaining-2026-12-24.md`；`verify-winfi-round2-runbook-2026-12-24.md`；`scripts/verify-winfi-round2.ps1`；`verify-29fi-execution-plan-2026-12-24.md`（23/6）；`verify-release-readiness-2026-12-24-c3.json`（4/24）。
- 状态/API：manifest `open_ir` v18/`ir40` CLOSED；AGENTS L5/HANDOFF L7/L44/L77；19 D146（§4.69）；F-04（07:32 未动）；GitHub Releases API（dev-latest R27）；C+2/C+3 ARCHIVE 复算；`git status`/`git log`（HEAD `10627bca`；未 commit 清单）；锁/进程（锁 07:35:39；QEMU 1 运行中）。
- 范围：只读；未扩大（R16 产品/CI 回填后 P19b 抽样；docs/verify commit 后 P19b 以 git 版本复核）；未代签；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未跑门/构建/VM/安装器；未抢/未释锁。

## 9. 签署与限制

- 本意见为独立评审 L2 只读复核（P19；task-30）：R16 证据/口径通过（**CI 待回填 pending**）；docs task-26 内容审阅通过但**未 commit → pending**；verify task-24 内容审阅通过但**未 commit → pending**（C03/E03-Linux 执行中、Windows 窗口待用户）；IR-39 R27 仍公开；IR-35/38/28 OPEN；C+3/C+2 完整；v18 一致；**未新增 IR**；**v19 计数不变：40 发现；CLOSED 23；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）**；P19b 待 docs/verify 落库 + C03/E03-Linux + R16 CI 回填 + 可选 Windows round2；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 仅写 `docs/l9.5/independent-review-*`。
