# 独立评审 P17：H3 收口后状态一致性审计（task-25；IR-40）与 B6-R15 抽样（2026-12-24 07:3x–08:0x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-25，L2 只读）。触发：Lead 07:2x “能并行的直接并行；请立即领取 task-25 做 P17 只读独立审计”。依据：19（D139–D142）、AGENTS、HANDOFF、`status/manifest.json`、verify `verify-29fi-execution-plan-2026-12-24`/`verify-release-readiness-2026-12-24-c3`/`verify-h3-overnight-c2-2026-12-24`、`h3-soak-night-c2-2026-12-23-summary.*`、F-04 记录、B6-R15/R16 台账与 gap 文档、GitHub Releases API、C+3/C+2 归档、`status` 未改。
> **结论（P17；不代签/不写 29/29/全过/发布；P0 不 waiver；L2）**：
> - **H3 收口后的核心结论在 19/verify/summary/backfill 一致**：E02 EXECUTED、IR-24 CLOSED、29FI 23/6/0/0、39 发现 v16（CLOSED 22 / OPEN 8）、readiness 4/24/0/4/1/0；H3 限制（单次 8h、C+2 E2、并发非静默、200-deep 预期、启动失败、非 clean VM；H3 不关 IR-29）与 P16 日志混合编码更正在 19 D139–D141、verify、summary JSON/MD、HANDOFF 晨间块、manifest `h3`/`ir24`/`fi29`/`open_ir` 均已体现；R15 backfill/台账口径正确（仅 ci、release 未触发、dev-latest 未新增、P0 未关、H3 非性能基准）。
> - **新 IR-40 [P2] OPEN（状态面一致性；非产品/非阻断）**：H3 收口后**权威状态面仍有滞后/冲突**——（a）`manifest.stage` 仍 `B5-R28/40（…E01/E02 见 29FI 22/7/0/0；H3 已跑待收口；B5-R29+ 待续）`、`verify_commit=1b3074a7`、`mainline_round`/`mainline_40_rounds`/`b6_batch` 未随 B6-R15/R16 更新（与 `fi29=23/6`、`h3=completed_passed_verified`、`ir24=CLOSED`、`open_ir=v16` 自相矛盾）；（b）**AGENTS 正文**仍 `H3 8h 今晚 22:00`（L5 横幅）、`当前阶段（17:35 开工）…B5-R24/B5-R25+ 待恢复`（L25）、`主线 B5-R24…B5-R25+ HOLD` + 修复 AI `C+3 待 Lead/用户定`（L78）、`环境/CI（HOLD）…C+2 非 release-ready`（L88）——虽有 D140–D142 关键索引，但正文规则/状态仍与 C+3 冻结、H3 完成、B6 不符；（c）**HANDOFF** 晨间/并行块正确，但 L7 仍写“39 发现 **v15**”（P16 已 v16）、L76 仍 `F-03/F-02/FI/H3/29 FI/P0 OPEN`、旧 B5 R27/R28 段与当前 B6 并存易误读；（d）**F-04 记录 L27/L44 未随 H3 更新**（仍 `H3-overnight（IR-24；今晚 22:00 已重排，未启动）`、`29 FI（16/11/2/0…E01/E02 P0 仍 NEEDS_MAINLINE/H3）`、`IR-31/32/33`、`P11 待`）——与 D140/29FI 23/6/IR-24 CLOSED 矛盾（F-04 状态本身不变：仍 `CLOSED_WITH_LIMITATIONS`）。**处置**：Lead/docs 同步 manifest `stage`/`verify_commit`/`mainline_*`/`b6_batch`、AGENTS 正文（横幅/§1/§2/§5）、HANDOFF（v16+ 清理旧状态行）、F-04 L27/L44（更新 H3/29FI/E01/E02/IR 状态，保持 F-04 带限制关闭与限制不变）；P18 复核；**不改变 H3/E02/IR-24/29FI/readiness/FI 闭合/C+3 冻结结论**。
> - **6 PARTIAL 与 F-03/F-02**：**B01/B02/B03/B04/D01/E03 仍 PARTIAL**（P17 读 verify 29FI 24 版；task-24 在途、尚无新证据落库）：B01 交互双击/UAC（Lead/用户窗口）；B02/B03 0.1.0↔0.1.1 版本夹具；B04 Windows 中断/快照；D01 Windows 回滚失败注入；E03 DLL/CRT/入口注入；B04/D01 的 Linux 侧已有限覆盖；**不得把未执行写通过**；**F-03 保持 OPEN**（F-02 余项、6 PARTIAL、P0、IR-22/29/35/38/39/40、签核；H3 已完成使 F-03 的 H3 前置项消除但 F-03 仍不关闭）；**F-02 余项 OPEN**；**F-04 不变**；**IR-29 OPEN**（H3 不关）。
> - **IR-39/35/38/28**：**IR-39 OPEN**——P17 经 GitHub Releases API 复核：`dev-latest` prerelease（R27/B5；非 C+3；id 479127198；updated 2026-12-23T12:20:59Z=20:20:59+08；tag `dev-latest`→`ad1369bb`）**仍公开存在**；用户尚未删除/决定；按 D128 写“将删除/尚未删/历史存在、不新增、不宣传”，**不写已删**；C+3 未上传；`release.yml` 保持停用；R15 CI 仅 `ci`、release 未触发、dev-latest 未新增。**IR-35 OPEN**（Windows FI 已做；仍缺 C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM、clean-SDK env、0.1.0↔0.1.1、B04、D01、E03 注入、B01 UAC、全新快照/离线）；**IR-38 OPEN**（D03 诊断缺口；Linux/C+3 已复现；待 owner 修复/决定）；**IR-28 OPEN**（E4 本地 run1 flake；triage）。
> - **B6-R15 抽样（通过）**：R15=`83e45f74`（GAP-03 聚合/字段/Vec 重赋值）；**门尝试1 06:32–06:41 536.7s exit1**（`dyn_storage::vec_dyn_trait_element_method_calls_run`；Vec 重赋值首定义误杀，已修）→ **尝试2 741.2s / 1789/0/6/146 + QEMU 8/8**；**CI 仅 `ci`（4 job 全绿）、release 未触发**（`release.yml` 停 56b9f52b；dev-latest 无新增）；台账/gap/17/21/HANDOFF 口径一致（**GAP-03 仍 OPEN；P0 不 waiver**；H3 已验收但不是性能基准）；R16 WIP（`l-borrow` 热区；未提交改动 + gap-03-move-rehome 文档；台账称 borrow_soundness 58/测试 1790 但**门/CI 未回填，P17 不计为证据**）；唯一 core writer 口径成立。
> - **计数（v17，40 发现）**：`CLOSED_BY_REVIEW` **22**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 9**（**P0 3**：IR-01/02/03；**P2 6**：IR-28/29/35/38/39/**40**；P1 0）。
> - **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126）；无发布；P0 不 waiver；L2**。29FI 23/6/0/0（非 29/29）；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 不变。

## 1. 触发/方法/边界

- **触发**：Lead 07:2x（D142 并行推进）；task-25。
- **方法**：只读交叉核对 19（D139–D142）、AGENTS、HANDOFF、manifest、verify 29FI/readiness/H3、summary JSON/MD、F-04 记录、B6 R15/R16 台账与 gap 文档、GitHub Releases API；`git show`/`git status`/`git log`；未跑全量门/构建/VM/安装器；未改被审/status/HANDOFF/19；未抢/未释锁。
- **边界**：verify task-24（6 PARTIAL/F-03/F-02/C03）与 docs task-26 在途；P17 读取时无新证据落库（`docs/l9.5` 新文档仅主线 R15/R16 与摘要），故 6 PARTIAL/F-03/F-02 按现有证据判。

## 2. H3 收口后状态一致性矩阵（P17 独立核）

| 事实 | 19 | AGENTS | HANDOFF | manifest | verify/摘要 | 判定 |
|---|---|---|---|---|---|---|
| H3 SOAK PASSED/5639/5639/0/H3_EXIT=0 | D139/D140 ✓ | D139/D140 ✓ | 晨间块 ✓ | `h3` ✓ | `verify-h3`/summary ✓ | 一致 |
| **E02 EXECUTED** | D140/D141 ✓ | D140 ✓ | L7/L39 ✓ | `fi29.e02` ✓ | 29FI 24 版 ✓ | 一致 |
| **IR-24 CLOSED** | D140 ✓ | D140 ✓ | L7 ✓ | `ir24` ✓ | P15/P16/verify ✓ | 一致 |
| **29FI 23/6/0/0** | D140 ✓ | D140 ✓ | L39 ✓ | `fi29` ✓ | 29FI 24 版 ✓ | 核心一致；**manifest `stage` 仍 22/7** ✗ |
| **39 发现 v16 / OPEN 8** | D141 ✓（v16） | D140 v15；D141 未写 v16 | L7 **v15** | `open_ir` v16 ✓ | independent v16 ✓ | 计数一致；**版本标注 v15/v16 漂移** ✗ |
| **readiness 4/24/0/4/1/0** | D140 ✓ | D140 ✓ | L7 ✓ | `readiness_c3` ✓ | readiness 24 版 ✓ | 一致 |
| H3 限制（单次8h/C+2/并发/200-deep/启动失败/非 clean VM/H3 不关 IR-29） | D140/D141 ✓ | D140 ✓ | 晨间块 ✓ | `h3`/`ir24.limitations` ✓ | verify/P15/P16 ✓ | 一致 |
| P16 混合编码更正 | D139/D140/D141 ✓ | D139/D141 ✓ | 晨间块 ✓ | 摘要注 ✓ | summary JSON/MD ✓（`encoding: mixed`；`log_encoding_correction`） | 一致 |
| **当前主线 B6-R15/R16** | D142 ✓ | **L5/L25/L78 仍 B5-R24/B5-R25+ HOLD** ✗ | 并行块 B6-R16 ✓；旧 B5 段并存 | **`stage` 仍 B5-R28/40；`mainline_round`/`b6_batch` 旧** ✗ | R15 backfill/台账 ✓ | **不一致（IR-40）** |
| **C+3 冻结/发布冻结** | D119/D120/D121–D126 ✓ | 索引 ✓；**L78 “C+3 待 Lead/用户定”；L88 HOLD** ✗ | ✓ | c3/release_policy ✓ | ✓ | **AGENTS 正文滞后（IR-40）** |
| **F-03/F-02/F-04** | D140 ✓ | 索引/摘要 H3 open 残留 | L38 ✓；**L76 仍 H3/29 FI OPEN** ✗ | — | F-04 记录 **L27/L44 仍 H3 未启动/29FI 16/11/2/0/E01/E02 待 H3** ✗ | **F-04 记录滞后（IR-40）** |
| IR-39（dev-latest R27 公开，待用户） | D128 ✓ | D128/D126 ✓ | 头/发布日期 ✓ | `ir39` ✓ | P17 API ✓（仍存在；未删） | 一致（未写已删） |
| IR-35/38/28 | D127/D120/P13/P14 ✓ | 索引 ✓ | L7 列 OPEN ✓ | `ir35`/`ir38` ✓；**无 `ir28` 字段（`open_ir` 含 IR-28）** | P13/P14/P15 | 基本一致（IR-28 无独立字段，minor） |
| B6-R15 证据口径（P0 未关；H3 非性能基准；仅 ci/release 未触发；dev-latest 未新增） | D140/D142 ✓ | D140 ✓ | R15 台账 ✓ | `b6_batch`旧（R15 回填应更新） | R15 backfill 8e06949b ✓；API dev-latest R27 未变 ✓ | 一致（manifest 旧） |

**结论**：核心结论（H3/E02/IR-24/29FI/readiness/FI/发布冻结/IR-39 现状）在 19、verify、摘要、HANDOFF 晨间块一致；**不一致集中在“状态面清理”**：manifest `stage`/`verify_commit`/B6 字段、AGENTS 正文、HANDOFF 旧行/版本、F-04 记录 L27/L44 → **IR-40 [P2] OPEN**（非产品、非阻断；Lead/docs 回填后 P18 复核）。

## 3. 新发现 IR-40 [P2] OPEN：H3 收口后权威状态面/记录滞后（非产品/非阻断）

- **事实（P17 实测）**：
  1. `manifest`（HEAD `6ab92b9d`，updated 07:25）：`stage="B5-R28/40（完成；GAP-03 &mut 参数基础贷款；E01/E02 见 29FI 22/7/0/0；H3 已跑待收口；B5-R29+ 待续）"`；`verify_commit="1b3074a7"`；`mainline_round`/`mainline_40_rounds`/`b6_batch` 未到 B6-R15/R16；`b6_batch` 仍 R1；与同文件 `fi29=23/6`、`h3=completed_passed_verified`、`ir24=CLOSED`、`open_ir=v16` 矛盾；`independent_commit` 是否 712f0d79 待核（P16/P17 后应更新）。
  2. `AGENTS`：L5 横幅仍 `H3 8h 今晚 22:00`、`F-03/F-02/FI/H3/29 FI/P0 OPEN`；L25 `当前阶段（17:35 开工）…B5-R24 已收口（1771；B5-R25+ 待恢复）…`；L78 `主线…B5-R24 已收口，B5-R25+ HOLD 待恢复`、`修复 AI…C+3 待 Lead/用户定`；L88 `环境/CI（2026-12-23 更新；HOLD）…C+2 非 release-ready`；与 D119/D140–D142（H3 完成、C+3 冻结、B6-R16、并行线）矛盾；**规则入口正文**仍误导。
  3. `HANDOFF`：06:3x/07:2x 晨间/并行块与核心一致；但 L7 仍“39 发现 **v15**”（P16=v16）；L76 `F-03/F-02/FI/H3/29 FI/P0 OPEN`；旧 B5 R27/R28 段与当前 B6 并存，易被当现状。
  4. `F-04` 记录（`f04-closure-with-limitations-2026-12-23.md`，mtime 12/23 20:26，committed `0a1f5733`）：L27 `F-03 保持 OPEN：待…H3-overnight（IR-24；今晚 22:00 已重排，未启动）、29 FI（16/11/2/0…E01/E02 P0 仍 NEEDS_MAINLINE/H3；FI-FIND-01 P0/FI-FIND-02 P1…）、P0（IR-01/02/03/31）+…P10 定稿…`；L44 仍“P11 待”——与 D140（H3 done/IR-24 closed/29FI 23/6/E01/E02 EXECUTED/23-6）及 open IR（8=…无 IR-31/32/33）矛盾；F-04 状态=CLOSED_WITH_LIMITATIONS 本身不变。
- **影响**：不改变 H3/E02/IR-24/29FI/readiness/FI 闭合/C+3 冻结/发布冻结；但 AGENTS 是规则唯一入口、manifest 是当前值权威（AGENTS §0）——H3 收口后若不清理，下游/用户会读到“H3 未启动/29FI 16/11/2/0/C+3 待定/H3 OPEN”，造成误判；属**文档/状态一致性 P2**，非产品缺陷。
- **处置/闭环（Lead/docs；P18 复核）**：
  - manifest：`stage`→B6-R15/R16（如“B6-R15/40 完成；R16 在途；29FI 23/6/0/0；H3 已完成并验收”）；`verify_commit`→最新 verify（`1d880b94` 或后续）；`mainline_round`/`mainline_40_rounds`/`b6_batch` 至 B6-R15/R16；`independent_commit`→`712f0d79`（P16）或最新；保留 `open_ir v16`/`fi29 23/6`/`h3`/`ir24`/`ir39`/`ir35`/`ir38`/`release_policy`；可补 `ir28`/`ir39` 的 open 清单一致性；`p17` 可选。
  - AGENTS：更新 L5 横幅（H3 已完成/29FI 23/6/C+3 冻结候选/B6-R16）、L25 当前阶段、L78 主线/修复 AI（C+3 已冻结，不再“待定”）、L88 环境/CI（去 HOLD 旧义；保留 ENV_BLOCKED/F-04 限制）；保持 D140–D142 索引。
  - HANDOFF：版本 v15→v16/v17；L76 `F-03/F-02/FI/H3/29 FI/P0 OPEN` 更新为 H3 done/29FI 23/6/F-03/F-02/P0 open；压缩旧 B5 段或标“历史”；保持晨间/并行块。
  - F-04 记录：更新 L27（H3 已完成/IR-24 CLOSED；29FI 23/6；E01/E02 EXECUTED；现行 IR：IR-24/31/32/33/34/36/37 CLOSED；OPEN IR-01/02/03/28/29/35/38/39/40）；L44 P11→已收（P15/P16）；**F-04 状态/限制/非全过不变**（用户已签核；不改结论）。
- **非阻断**：不影响 H3 验收/FI 闭合/C+3 冻结/发布冻结/29FI/readiness；P18 复核后可关闭。**不新增其他 IR**。

## 4. 6 PARTIAL、F-03/F-02/F-04（P17 独立核）

- **29FI 23 EXECUTED / 6 PARTIAL / 0 / 0**（verify 24 版；非 29/29）：**仍 PARTIAL**：
  - B01 干净 Windows VM 交互双击/UAC（silent 非管理员已 PASS；交互/UAC 需窗口/用户）——Lead/用户；
  - B02/B03 Inno 升级/降级（同版本 C+2↔C+3 已 PASS；0.1.0↔0.1.1 版本夹具未构建/未跑）——Lead/用户/构建；
  - B04 安装/升级中断（Linux 早期+后期限定已做；Windows 中断/快照恢复未跑）——Lead/用户/VM 窗口；
  - D01 回滚失败（Linux 旧 tar 截断/备份冲突/自动回滚已做；Windows 回滚失败注入未做）——Lead/用户/注入夹具；
  - E03 缺件（full 缺 LLVM/portable slim 已验；DLL/CRT/入口损坏未注入）——Lead/用户/注入夹具。
  - **P17 读数**：上述 6 项无新证据（task-24 在途；`docs/l9.5` 无新 verify 文件）；**不得写通过/关闭**；可执行性：B01/UAC、B04 中断、D01、E03 注入、B02/B03 版本夹具均需 **Windows VM/用户窗口或夹具构建**（Lead/用户）；Linux 侧已有覆盖不能替代 Windows 侧。
- **F-03 保持 OPEN**（IR-08 仍 FIXED_AWAITING_REVIEW；不因 H3 完成而关闭）：F-02 余项（硬断电/磁盘满/离线/clean Windows 升级回滚/arm64/Inno 完整等）；6 PARTIAL；P0（GAP-03/07/25）；IR-22/29/35/38/39/40；Lead/用户签核；F-04 限制；**F-03 条件列表需按 H3 done/29FI 23/6 更新**（IR-40）。
- **F-02 余项 OPEN**：C+3 clean VM 19/19、Windows clean Win11 FI（限定）、Linux 后期中断/早期断电有限覆盖已做；仍缺真机/物理断电、arm64 clean VM、Inno 内部、clean Windows 升级回滚完整、B04/D01 Windows 注入等；**不写 F-02 关闭**。
- **F-04 = CLOSED_WITH_LIMITATIONS 不变**（用户 16:1x 签核；P9 确认；非全过）：记录 L27/L44 更新属文书记录同步（IR-40），不改 F-04 状态/限制/签核。
- **IR-29 OPEN**：H3 不关；F-02 Inno smoke/D16 口径仍开放（P15/P16 已确认）。

## 5. IR-39/35/38/28（P17 独立核）

- **IR-39 OPEN**：GitHub API（P17 07:3x 只读）仍见 `dev-latest` prerelease（id 479127198；R27/B5 9 资产；updated 2026-12-23T12:20:59Z=20:20:59+08；tag `dev-latest`→`ad1369bb`；**非 C+3**）；`release.yml` 停用（`56b9f52b`）；R15 仅 ci、release 未触发；dev-latest 无新增；**用户尚未删除/决定**（D128/D137；未删前按历史存在、不新增、不宣传；不写已删）；C+3 永不上传；**保持 OPEN**，待用户删除（Release+tag）或保留历史并更正措辞；P18 复核。
- **IR-35 OPEN**：Windows FI 已做（C+3 Windows 新 hash full/portable/Inno + C+2↔C+3 + B05/D03/B08/B09/D04）；仍缺 C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM、clean-SDK env、0.1.0↔0.1.1、B04、D01、E03 注入、B01 UAC、全新快照/离线；F-04/F-03 不因此关闭。
- **IR-38 OPEN**：D03 损坏已装 manifest → version/doctor 0/0 不告警（Linux/C+3 跨平台复现）；Linux 卸载/重装 fail-closed 安全；Windows Inno 安全；待 owner 决定修复（doctor 告警/诊断码+可行动恢复；D16 语义）或文档化限制+回归测试；非 P0/P1；不阻断冻结/FI。
- **IR-28 OPEN**：E4 本地 run1 `no_alloc_rejects_indirect_calls` flake（run2 干净；E4 CI 绿；E2 attempt1 同）；triage；无新复发证据。
- **C+3 内部冻结候选/未发布**：`candidate-c3-9b504a93` 归档未变（P11/P12 10/10；P16 后未动）；发布冻结 D121–D126；正式发布待 1.0 全清单+全部门+全测试/验收+用户明确同意。

## 6. B6-R15 抽样与并行面（P17 只读）

- **R15（`83e45f74`；GAP-03 聚合/字段/Vec 重赋值）**：
  - 门：**尝试1 06:32:24–06:41:21（536.7s）exit1**——`dyn_storage::vec_dyn_trait_element_method_calls_run`（Vec 重赋值首定义误杀；已修）；**尝试2 741.2s / 1789/0/6/146 + QEMU 8/8**（backfill `8e06949b`）——**门通过（1789）**；
  - CI：**仅 `ci`（4 job 全绿）；release 未触发**（`release.yml` 已停 56b9f52b；D121–D138 冻结）；dev-latest 仍 R27、无新增（P17 API updated 未变）；**无新 dev-latest/Release**；
  - 口径：GAP-03 仍 OPEN、GL-11c 仍 OPEN、**P0 未关/不 waiver**；H3 已在 D140 验收但**非性能基准**（台账仅引用为稳定性证据）；R15 文档/17/21/三环/台账一致；R15 台账含 R16 段（见下）；backfill 8e06949b 仅改 7 文件（HANDOFF/gap/rounds/manifest/三环/17/21）——**未动 C+2/C+3**。
  - 观察：R15 台账把 R16 段预先写入（未提交状态行）；R16 WIP 已出现 `crates/l-borrow/src/check.rs`、`borrow_soundness`、KNOWPITFALLS、evidence-counts、rounds、三环、17、21 改动 + 未跟踪 `gap-03-move-rehome-loans-2026-12-24.md`；**未提交、无门/CI 回填**——R16 不计为证据；台账内“测试 1790/borrow_soundness 58”为 WIP 声明，待门/CI 确认；唯一 core writer 口径成立（lock 07:20:35；cargo/lanc 运行中）。
- **并行面（D142）**：verify task-24（6 PARTIAL/F-03/F-02/C03）在途（P17 读取时无新文件）；docs task-26（GL-05/06/07/文档）在途；repair 待命；**未开第二条 core writer**（仅 l-borrow R16）；Gate-E/S/编辑器/Pure/UI/驱动/Man-App 未开（门序）；C+3 冻结/未发布；release 未触发；P0 不 waiver；L2。
- **未发现**：本 P17 未发现产品/证据新缺陷（H3/R15 数据/口径成立）；唯一新发现为 **IR-40 状态面一致性（P2）**。

## 7. 计数与总判定（P17 / v17）

- **40 发现**：`CLOSED_BY_REVIEW` **22**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 9**（**P0 3**：IR-01/02/03；**P2 6**：IR-28/29/35/38/39/**40**；P1 0）。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126；仅停 GitHub Release；其他 GitHub 正常）；无发布；P0 不 waiver；L2**。29FI 23/6/0/0（非 29/29）；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 不变；H3 验收/E02/IR-24 不变；IR-39 dev-latest R27 仍公开待用户。

## 8. 需 Lead/verify/用户项

- **Lead/docs（IR-40；P18 前瞻）**：同步 manifest `stage`/`verify_commit`/`mainline_*`/`b6_batch`（B6-R15/R16；29FI 23/6；H3 验收；verify 最新）；AGENTS 正文 L5/L25/L78/L88（H3 完成、C+3 冻结、B6-R16）；HANDOFF v16/v17 + L76 + 旧段标历史；F-04 L27/L44（H3/29FI/E01/E02/IR 状态；F-04 结论/限制不变）；P17 后 `open_ir`→v17（40/22/1/4/4/9；open P2 +IR-40）。
- **verify（task-24）**：6 PARTIAL 中可脚本化/需窗口项（B01 交互 UAC、B02/B03 版本夹具、B04 Windows 中断、D01 回滚失败、E03 注入）；C03 抓包；F-03/F-02 余项；F-03 条件更新；readiness 注 IR-40 不影响；不写 29/29/不关 F-03/F-02（除证据+Lead/independent）。
- **用户**：IR-39 dev-latest 删除/保留决定（+tag）；Windows 窗口（B01/B04/D01/E03/B02/B03）；C+3 后续/正式发布（D121–D125 条件；当前不发布）；F-03/F-02 余项签核（物理/arm64/真实断电）按需。
- **主线**：B6-R16（l-borrow）唯一 core writer；R15 已回填；R16 门/CI 回填后 P18 抽样；GAP-03 仍 OPEN；P0 不 waiver；release 保持不触发。

## 9. 证据索引

- **H3/状态**：19 D139–D142；`verify-h3-overnight-c2-2026-12-24.*`；`verify-29fi-execution-plan-2026-12-24.*`（23/6）；`verify-release-readiness-2026-12-24-c3.*`（4/24）；`h3-soak-night-c2-2026-12-23-summary.{json,md}`（混合编码/`log_encoding_correction`）；P15/P16；manifest `open_ir`/`fi29`/`h3`/`ir24`/`ir39`/`ir35`/`ir38`；AGENTS D140–D142 + L5/L25/L78/L88；HANDOFF L3–L9/L39/L76；F-04 L27/L44。
- **B6/R15**：`8e06949b`（backfill）；`83e45f74`（R15）；`gap-03-reassign-stale-element-loans-2026-12-24.md`；`mainline-40-rounds-2026-12-23-b6.md`（R15/R16 段）；`gap-03-move-rehome-loans-2026-12-24.md`（R16 WIP 未跟踪）；`git status` R16 WIP 清单；R15 台账/backfill 口径（仅 ci；release 未触发；dev-latest R27 未新增；P0 未关；H3 非性能基准）。
- **IR**：IR-39（API `releases`：dev-latest id 479127198/R27/updated 20:20:59+08；`release.yml` 56b9f52b）；IR-35/38/28（19/P13/P14/P16/verify）。
- **P17 独立核**：19/verify/summary 一致项；manifest `stage`/`verify_commit`/`mainline`/`b6_batch` 滞后；AGENTS 正文滞后；HANDOFF v15/L76；F-04 L27/L44；R15 台账/backfill；API dev-latest；R16 WIP；D142 并行面。

## 10. 签署与限制

- 本意见为独立评审 L2 只读复核（P17；task-25）：确认 H3 收口核心结论一致（E02/IR-24/29FI 23/6/39 发现 v16/open 8/readiness 4/24/0/4/1/0/H3 限制/P16 混合编码）；**新增 IR-40 [P2] OPEN**（状态面/记录滞后：manifest stage/verify_commit/B6 字段、AGENTS 正文、HANDOFF v15/旧行、F-04 L27/L44）；6 PARTIAL/F-03/F-02/F-04 不变（不可关）；IR-39 dev-latest R27 仍公开待用户；IR-35/38/28 OPEN；B6-R15 抽样通过（仅 ci、release 未触发、dev-latest 未新增、P0 未关、H3 非性能基准）；R16 WIP 不计为证据；C+3 内部冻结/发布冻结；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未跑全量门/构建/VM/安装器；未抢/未释锁。
