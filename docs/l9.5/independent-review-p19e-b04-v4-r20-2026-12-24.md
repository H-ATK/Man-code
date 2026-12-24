# 独立评审 P19e：B04 v4 A/B 独立复核（P1 确证）+ R20 门/提交/CI 状态 + v23（2026-12-24 12:15–12:35）

> 角色：独立评审 AI `independent-review`（task-6；L2 只读）。触发：Lead 12:2x “B04 v4 已跑完（A/B，均无挂起）…请审 v4 A/B、R20 CI/回填、v22/状态 → P19e 报告/矩阵（v23? 无新 IR 则 41/CLOSED 24/OPEN 8：P0 3；P1 1 IR-41；P2 4 IR-28/29/35/38）”；随后 Lead 指示以 **verify `5e6fece9`（B04 v4 raw 复核 §7）** + 归档 raw 为准。注：**task 板未见 P19e 任务**（task-36 为 repair FI-FIND-05，task-35 repair 图标；cursor 40 后为空）→ 本评审按 Lead 指令执行，汇报中列明；未自行创建/占用任务。**verify `5e6fece9` 复核与 P19e 独立结论一致**（A/B 真实路径均 P1 条件；B04 PARTIAL；P0 不成立；不写“产品卸载失败/重装未修复”）。
> **结论（P19e；不代签/不发布/P0 不 waiver/L2）**：
> - **B04 v4 A/B 独立复核：P1 确证**（A 33s / B 25s；均无挂起；`phase=done`；final 全清；pre-clean 干净）。**A**：中断态 `unins000.dat` **0 字节** + `unins000.exe` 4,452,610 B（manifest 缺）→重装 exit0（attempt1）：`unins000.dat(0)+unins000.exe+unins001.dat(103,541)+unins001.exe`，注册表 `UninstallString=unins001`→陈旧 `unins000` 对照 **exit1/8s/残留全在**（4 个 unins* + path/menu/reg）→**真实注册表 `unins001` exit0**（日志 `Failed to delete directory (145)` ×2；`Uninstallation process succeeded`/`Removed all? Yes`）、**prefix=true、残留 `unins000.dat(0B)+unins000.exe`**（path/menu/reg 空）。**B**：同样中断/重装；**Start Menu Uninstall 快捷方式 target=`unins001.exe`**（silent；`interactive_click=false`）→**exit0、prefix=true、残留 `unins000.dat(0B)+unins000.exe`**；日志同样 `Failed to delete directory (145)`/`Uninstallation process succeeded`/`Removed all? Yes`。**A/B 真实用户路径均 exit0 但静默残留陈旧 `unins000*`+目录 → 违反 D61 零残留；满足 P1 条件**；**B04 保持 PARTIAL+候选**；**FI-FIND-05/IR-41 P1 OPEN（不关闭）**；**P0 不成立**（卸载成功、无数据丢失/安全/启动阻断）；修复后须 A/B/fresh 复测零残留。
> - **fresh 对照边界**：v4 **未重跑 fresh**（结果 notes：fresh clean 已由 v3.1 partial/v2 partial 建立：install rc0、registry uninstall exit0/1s/prefix false）；v4 A/B 各自 `pre_clean` 干净（prefix/unins/path/menu/reg 空）；B 为 **shortcut target silent**（未做交互点击），target 已证=`unins001`；A-stale 无 /LOG（`log_exists=false`），A/B registry 日志已落（`unins-A-registry.log`/`unins-B-startmenu.log`）。**不写“交互点击已验证”**。
> - **R20**：`ff6bc1b3` 已提交；门尝试1 **976.5s/1794/0/6/146+QEMU 8/8**（11:57:44–12:14:00）；**CI 待回填**（manifest；无 R20 backfill 提交；R21 待续）→ **不计已核收口**；仅 core writer；GAP-03/GL-11c OPEN；B6 不入 C+3；H3 非性能基准；release 未触发；P19e/后续核 CI。
> - **状态**：Lead `3313171d`（D155/D156）已同步 v22：manifest `open_ir` v22、`ir41` **P1 OPEN**、R20 `ff6bc1b3`/CI 待回填、B04 v4 P1、repair task-36、fi29 27/2、readiness 4/24；AGENTS/HANDOFF/19 D155/D156 同步（AGENTS 12:2x）。**v23：41 发现/CLOSED 24/OPEN 8（P0 3；P1 1：IR-41；P2 4：IR-28/29/35/38）**；无新 IR；IR-41 P1 OPEN 确认（不关闭）；B04 PARTIAL；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；dev-latest 已删/无 Release（API releases=[]/tags=[] 复核）；C+3/C+2 归档完整；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
> - **WIP 不计**：R20 CI/回填（待）；repair task-36（dist 修改未提交；board pending）、task-35 图标接入（dist 修改未提交）；docs task-33（docs manual/examples/gl-05-r16-r19 未提交）；verify v4 review/归档（`verify-winfi-b04-repro-v4-progress-A.txt` 未跟踪；v4 raw 尚在 `C:\ManVM\winfi-b04-repro-v4\final\`，**未归档**）；R21 未起；P20 待。

## 1. B04 v4 独立审（raw/日志/哈希）

### 1.1 原始文件/哈希（独立复算；`C:\ManVM\winfi-b04-repro-v4\final\`）
| 文件 | 大小 | SHA256 |
|---|---|---|
| `result-A.json` | 29,568 B | `f73107dab1c88a4ea5b71c381f17f8a125d564b0f51fc3fe7394a08dd8d69ce9` |
| `result-B.json` | 24,592 B | `8166ffcbc0209ced649b6e8142b1eaa1fe2c619718d7786ec8f85c5d5f3e11c0` |
| `unins-A-registry.log` | 61,493 B | `b23fad030f2883d3efce0d436e2f46fed386857b670e30996fc91c9648be139d` |
| `unins-B-startmenu.log` | 61,494 B | `b2c9bc8e3e0573e74a7ef12b0692a6b1e611a9b03a6ba3eeffda5d8b3804c2d3` |
| `progress-A.log` | 2,192 B | `9fddc7b62c77cb33e7b7aeee7573c7e624823215d9f00960cace281bd891a26d` |
| `progress-B.log` | 1,906 B | `63849806ff549c6537b4ed281aa3f79d42f21922f2ad6faa7d5b5c025502a7a1` |
| `console-A.out.log` / `console-B.out.log` | 2,158 / 1,876 B | `6cfe291a…` / `6d12e1ee…`（err 0B） |

- raw **已归档**（verify `5e6fece9`）：`Man大文件\winfi-round2-2026-12-24\b04-repro-v4\final\`（13 文件 + `SHA256SUMS`；上表哈希与归档 `SHA256SUMS` 一致）；docs 副本 `verify-winfi-b04-repro-v4-result-A/B.json`、`verify-winfi-b04-repro-v4-progress-A/B.txt`；verify review §7。P19e 独立复算与归档一致。

### 1.2 Mode A（33s；12:16:01–12:16:34；admin=true；`phase=done`；final 全清）
| 步骤 | 实测 |
|---|---|
| pre-clean | residual 空（prefix/uninsFiles/pathMan/menu/reg 均空） |
| interrupted | `sawUninsBeforeKill=true`；killed `ManLang-Setup-C3-0.1.0-x64:5200`+`.tmp:5240`；snap：prefix/lanc=true、**manifest=false**、**`unins000.dat` 0 B**（SHA `e3b0c442…`=空文件）+ **`unins000.exe` 4,452,610 B**（SHA `53bc37b9…`）、version rc0（LLVM 未找到）、registry 空 |
| reinstall | **exit=0**（attempts=1）；snap：manifest 0.1.0/完整；unins* = **`unins000.dat`(0)+`unins000.exe`(4,452,610)+`unins001.dat`(103,541)+`unins001.exe`(4,452,610)**；**注册表 `UninstallString`=`unins001.exe`** |
| stale_unins000_control | `unins000.exe` → **exit=1**、8s 轮询（`timedOut=false`；无 /LOG，`log_exists=false`）；residual：prefix=true、4 个 unins* 全在、pathMan/menu/reg 全在 |
| **registry_real_path** | 注册表 target=`unins001.exe` → **exit=0**（`timedOut=false`；`unins-A-registry.log` 12:16:29.854–12:16:30.786）→ **prefix=true、残留 `unins000.dat`(0B)+`unins000.exe`(4,452,610)**；pathMan/menu/reg 空 |
| log | `Original Uninstall EXE: unins001.exe`；`Failed to delete directory (145)`（Start Menu 目录重试后成功；`...\Programs\Man` L521/L525 两次失败）；**`Uninstallation process succeeded.` / `Removed all? Yes`** |
| cleanup/final | 移动 prefix → `Man-b04-leftover-121634`；final 全清 |

- 说明：Lead 口径“exit0/20s”中 20s 为**等待预算**（`wait=20s`）；实际 unins001 日志约 1s、脚本步骤约 6s（残留轮询 8×0.5s）；A 总耗时 33s 与 raw 一致。

### 1.3 Mode B（25s；12:16:39–12:17:04；admin=true；`phase=done`；final 全清）
| 步骤 | 实测 |
|---|---|
| interrupted/reinstall | 同 A：`unins000.dat` 0B+`unins000.exe`；manifest 缺；重装 exit0（attempt1）→ `unins000`+`unins001`（`unins001.dat` 103,541）；注册表 `unins001` |
| **startmenu_target_silent** | 快捷方式 `...\Start Menu\Programs\Man Language\Uninstall Man Language.lnk` → **target=`unins001.exe`**（args 空）→ **exit=0**（`timedOut=false`；`unins-B-startmenu.log` 12:16:59.535–12:17:00.314）→ **prefix=true、残留 `unins000.dat`(0B)+`unins000.exe`(4,452,610)**；pathMan/menu/reg 空 |
| 限制 | `interactive_click=false`；v4 运行 target 加 `/VERYSILENT`（未做 UI 点击）；日志同样 `Failed to delete directory (145)` ×2、`Uninstallation process succeeded`/`Removed all? Yes`；`Original Uninstall EXE: unins001.exe` |
| cleanup/final | 移动 prefix；final 全清 |

### 1.4 判断/定级
- **A/B 均满足 P1 条件**：真实用户路径（注册表 `UninstallString`=unins001；开始菜单 Uninstall 快捷方式 target=unins001）**exit0 却静默残留陈旧 `unins000.dat`(0B)/`unins000.exe`(4,452,610B)+prefix 目录**；Inno 日志 **`Failed to delete directory (145)` ×3**（Start Menu 目录重试 1 + `...\Programs\Man` 2）、随后 `Uninstallation process succeeded.`/`Removed all? Yes`；reg/menu/PATH 均清；D61 零残留违反；clean VM；fresh 对照 clean（v3.1 partial；v4 未重跑）；非环境/脚本；**根因清晰**：中断留下 **0 字节 `unins000.dat` + 部分 `unins000.exe`**；重装新建 `unins001.dat`/`unins001.exe` 并更新注册表，但**未清理陈旧 unins000**；`unins001` 卸载日志不含陈旧 unins000 → 删目录失败（145）→ 残留。**不写“产品卸载失败/重装未修复”**（`unins001` 卸载成功、应用/注册表/菜单/PATH 正常；缺陷=恢复/卸载未清理陈旧 `unins000*`，零残留违反）。
- **定级**：**P1 确证**（FI-FIND-05 / IR-41 **P1 OPEN**；不关闭；repair task-36 修复后须 verify/independent 复测 A/B/fresh 零残留方可关闭）；**P0 不成立**（卸载成功、应用功能正常、无数据丢失/安全/启动阻断）；**B04 保持 PARTIAL+候选**；29FI 27/2；readiness 4/24（notes 记 IR-41 P1；DEFECT 计数不变，verify/Lead 定）；F-03/F-02 OPEN；P0 不 waiver。
- **修复建议（给 repair task-36；不改结论）**：重装/卸载时清理或接管陈旧 `unins000.*`（0 字节 dat/部分 exe）；目标：A/B（注册表/开始菜单 target）→ `prefix/unins*/menu/reg/path` 全清，且 fresh 对照仍通过、无数据丢失/误删；可用 v4 raw/脚本复测；**不得以“陈旧 unins000 不可见/不可达”轻放**（A/B 真实路径已证残留）。
- **证据保全（已落）**：verify `5e6fece9` 已归档 v4 raw 至 `Man大文件\winfi-round2-2026-12-24\b04-repro-v4\final\` + `SHA256SUMS`，docs 副本 + review §7；29FI/readiness 已并入（27/2；4/24）；P19e 独立复算哈希与归档一致（§1.1）。
- **限制**：fresh 为 v3.1/v2 既有证据（v4 未重跑）；B 为 shortcut target silent（无交互点击）；A-stale 无 /LOG；单 VM/单次；B04 静默强杀非断电/快照；不写 29/29/不写“交互点击已验证/产品全部路径通过”。

## 2. R20 / R18 / R19 / 状态

- **R20**：`ff6bc1b3`（GAP-03 双重/多重引用链；`check.rs`+158/-?；`borrow_soundness` +1=**62**；测试 **1794**；`gap-03-double-ref-chain`；rounds/evidence/KNOWN_PITFALLS/HANDOFF）；manifest：门尝试1 **976.5s/1794/0/6/146+QEMU 8/8**（11:57:44–12:14:00）；**CI 待回填**（无 backfill 提交；R21 待续）→ **不计已核收口**；GAP-03/GL-11c OPEN；B6 不入 C+3；H3 非性能；仅 core writer；release 未触发；P19e/后续核 CI/回填。
- **R18/R19**：已核（P19d）；CI `6a657255`/`70f38784` 仅 ci；release 未触发；dev-latest 已删。
- **IR/发布**：IR-39/40 CLOSED；IR-28/29/35/38 OPEN；API 复核 `releases=[]`/`tags=[]`；release.yml 停用；C+3/C+2 归档完整（10/10 `98d3fd81`；9/9 `88ff6f05`）；无发布；发布冻结；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
- **Lead 同步（3313171d；D155/D156）**：manifest `open_ir` v22/`ir41` P1 OPEN/R20 `ff6bc1b3` CI 待回填/B04 v4 P1/repair task-36；fi29 27/2；readiness 4/24；AGENTS 12:2x；HANDOFF；19 D155/D156。**P19e 后需 Lead 同步**：manifest `open_ir` v23（总数/组合不变：41/CLOSED 24/OPEN 8；P0 3；P1 1 IR-41；P2 4）/`ir41` 证据加 v4 A/B/`independent_commit`=P19e；19 **D157**；AGENTS/HANDOFF（B04 v4 P1 确证；R20 CI 待；WIP 说明）；verify 归档 + v4 review/29FI/readiness notes；repair task-36；docs task-33；R20 CI/回填；R21+；F-04 不动；发布冻结；无发布。
- **WIP（不计）**：repair task-36（`dist/package.ps1`、`dist/windows/inno*.iss/ps1` 修改未提交；board pending；无修复验证）；task-35 图标接入（dist WIP）；docs task-33（docs manual/examples/gl-05-r16-r19 JSON 未提交）；R21 未起；P20 待。**verify v4 复核已落 `5e6fece9`**（review §7/29FI/readiness/raw 归档）；A/B 结论与本评审一致。

## 3. 计数（v23）

- **41 发现**：`CLOSED_BY_REVIEW` **24**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P1 1**：**IR-41**；**P2 4**：IR-28/29/35/38）。
- 校验：24+1+4+4+8=41；P0 4（1/3）；P1 12（7/2/1/1/1）；P2 25（16/2/3/4）。**无新 IR**；IR-41 P1 OPEN 确认（v4 A/B）；B04 PARTIAL。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126）；dev-latest 已删/无 Release；无发布；P0 不 waiver；L2**；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；R18/R19 通过；R20 门通过/CI 待回填（不计收口）；D153 图标定稿未接入；B04 PARTIAL+候选；IR-41 P1 OPEN（不关闭）。

## 4. 已核/待核/需 Lead·verify·repair

- **已核**：B04 v4 A/B raw/日志/哈希/时序/残留/根因；verify `5e6fece9` §7/归档/29FI/readiness 一致性；fresh 边界；A-stale/B 限制；R20 提交/门/CI 状态；v22/manifest/AGENTS/HANDOFF/19 D155/D156；R18/R19 CI；IR-39/40；C+3/C+2；API；D153；F-03/F-02；29FI/readiness。
- **v4 raw 归档哈希核对**：`SHA256SUMS`（13 行）与 P19e 独立复算一致（result-A `f73107da…`、result-B `8166ffcb…`、unins-A `b23fad03…`、unins-B `b2c9bc8e…`）；docs 副本同哈希。
- **待核（P20/后续）**：B04 修复（repair task-36）后 A/B/fresh 复测零残留（verify/independent 复核）→ 方可关 IR-41/FI-FIND-05/B04；R20 CI/回填；R21+；docs R16–R19 提交；repair 图标接入（task-35）；IR-28/29/35/38；F-03/F-02；P0 GAP-25/GL-11；F-04 不动。
- **需 Lead/verify/repair**：
  1. **Lead**：`open_ir` v23/`ir41` 证据（v4 A/B）/`independent_commit`=P19e；19 **D157**；AGENTS/HANDOFF（B04 v4 P1；R20 CI 待；WIP）；**登记 P19e 任务/SLA 说明**（board 无 P19e 任务）；verify 归档/复核；repair task-36；docs；R20 CI/回填；R21+；F-04 不动；发布冻结；无发布；P0 不 waiver；L2。
  2. **verify**：`5e6fece9` 已落（v4 raw 归档+SHA256SUMS；review §7；29FI/readiness 并入）；余项：P20 在 repair 修复后复跑 v4 Mode A/B + fresh 并归档；B04 保持 PARTIAL；不写 29/29/产品卸载失败/重装未修复/不关闭 F-03/F-02。
  3. **repair**：task-36 根因已精确（`unins000.dat` 0B/部分 exe；unins001 不清理陈旧 unins000；`Failed to delete directory 145`）；修复后 A/B（注册表/开始菜单 target）+ fresh 零残留复测；C+3 冻结/不发布。
  4. **用户**：无新增（B04 修复/复测窗口由 Lead/repair/verify 安排）；IR-39 已关；其余无。
  5. **不动**：F-04 结论/限制/签核；29FI 27/2；readiness 计数；C+2/C+3/归档；F-03/F-02；发布冻结；P0 不 waiver；L2。

## 5. 证据

- B04 v4：`C:\ManVM\winfi-b04-repro-v4\final\{result-A.json,result-B.json,progress-A.log,progress-B.log,unins-A-registry.log,unins-B-startmenu.log,console-A/B.out/err.log}`（§1.1 哈希）；归档 `Man大文件\winfi-round2-2026-12-24\b04-repro-v4\final\`（+SHA256SUMS；docs 副本 `verify-winfi-b04-repro-v4-result-A/B.json`/`progress-A/B.txt`）；`mode-A/`、`mode-B/`；verify `5e6fece9`（review §7）；v3.1 partial（`C:\ManVM\winfi-b04-repro-v31\`）；v2 partial 归档（`Man大文件\winfi-round2-2026-12-24\b04-repro-v2-partial\`，SHA256SUMS）；19 D151/D152/D156；verify `5b8a4c64`/`verify-winfi-round2-v2-review-2026-12-24.*`；`verify-29fi-execution-plan-2026-12-24.*`（27/2）；`verify-release-readiness-2026-12-24-c3.*`（4/24）。
- R20/R18/R19：`ff6bc1b3`；`681d8c10`/`6a657255`；`94fd5592`/`70f38784`；`gap-03-double-ref-chain-2026-12-24.md`（committed in ff6bc1b3）、`gap-03-field-to-field-{vec,array}-move-2026-12-24.md`；`mainline-40-rounds-2026-12-23-b6.md`；manifest stage/fi29/readiness/open_ir/ir41。
- 状态：`3313171d`（D155/D156）；AGENTS 12:2x；HANDOFF；19 D155/D156；C+3 10/10（`98d3fd81`）；C+2 9/9（`88ff6f05`）；API `releases=[]`/`tags=[]`；release.yml 停用。
- WIP：`dist/{package.ps1,windows/inno*.ps1,windows/inno.iss}`（repair）；`docs/manual/*` + `docs/l9.5/gl-05-*-r16-r19.json` + `examples/19-gap03-move-rehome.man` 等（docs）。
- 范围：只读；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未跑门/构建/VM；未干扰 VM/repair/docs；锁 12:14:25 未抢/未释；仅写 independent-review-*。

## 6. 签署与限制

- 本意见为独立评审 L2 只读复核（P19e）：**B04 v4 A/B P1 确证**（真实注册表/开始菜单 target `unins001` exit0 但残留陈旧 `unins000.dat`(0B)/`unins000.exe`+prefix；`Failed to delete directory (145)`；D61 违反；P0 不成立）；**B04 保持 PARTIAL；FI-FIND-05/IR-41 P1 OPEN（不关闭；repair task-36 + A/B/fresh 复测后复核）**；**v23：41 发现；CLOSED_BY_REVIEW 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P1 1：IR-41；P2 4：IR-28/29/35/38）**；R20 门通过/已提交/CI 待回填（不计收口）；R18/R19 通过；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成。
- 仅写 `docs/l9.5/independent-review-*`。
