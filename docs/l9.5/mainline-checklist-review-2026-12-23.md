# 主线 AI 清单核对报告（HOLD 只读；2026-12-23 17:1x；核对 HEAD `251128b9`）

> 角色：主线 AI（B5-R24 已收口、B5-R25+ 待恢复；HOLD 期间只读核对）。触发：用户 2026-12-23 16:50“先整理所有计划清单与给 AI 的文档，让各 AI 先核对清单；清单还没改完，先不要开始干活（HOLD）”；总入口 `规划清单/Man计划总览-2026-12-23.md`（draft）。
> 方法：**只读**文件 + `git`/GitHub API（CI/release，只读）+ `evidence-counts.ps1 -CheckOnly`（只读校验）+ `schedule_list` + 目录/进程查看；**未改清单/AGENTS/HANDOFF/manifest、未提交、未抢锁、未跑测试/门/VM/H3/修复**。本报告是新增的未跟踪草稿（`docs/l9.5/mainline-*` 主线可写范围），交 Lead 决定是否采纳；Lead 在核对期间持续提交（`6e1c21bf`/`0325c360`/`251128b9` 等），若与最新 HEAD 不符以最新为准。

## 1. 结论（主线口径）

- **主线声明与实测一致**：B5-R24 = `c5f02341`（GL-04a/GAP-03；测试 **1771**；门 `14:10:07–14:29:30`/1163.8s/1771/0/6/146/QEMU 8/8）；**B5-R25–R40 待恢复**；B5 不入候选；HOLD（16:50）；Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2 —— 总览/HANDOFF/manifest/三环/并行/待修 与实测一致。
- **发现**：① 主线自身**CI/release 回填债**（R21–R24 均已 success，但 R22/R23/R24 证据、台账行、21 §393–§396、17/三环 R24 注、manifest 仍写“待回填”/未记 R24）；② 主线 docs 仍写 **14:05 暂停**（现为 16:50 HOLD；历史可留，宜加 HOLD 注）；③ `manifest.mainline_40_rounds` 仍是 **B4 批**（与 `b5_batch`/`mainline_round` 冲突）；`manifest.ci` 只写 C+1/C+2；④ B5 台账头（`roundsStarted=7/max=47`、口径 D93–D103）过期；⑤ B5-R25–R40 占位未列 **E01/E02 P0**；⑥ 跨角色清单仍有 independent C-04/C-05/C-06 部分未清（19 旧正文、设计文档 README 校准日/范围引 D93–D103、三环 L24 旧“非当前/可选”句）；BOMB-01 L6 标点 typo 已由 Lead `251128b9` 修掉。
- 未发现 mainline 数据/证据造假或与“通过/发布”相关越界表述；主线在 HOLD 期间未提交（`git diff c5f02341..HEAD -- crates Cargo scripts/check.ps1 ci.yml` 为空）。

## 2. 已核对一致（证据）

1. **R24 收口/证据**：`c5f02341`；`evidence-counts.ps1 -CheckOnly` → `bins=129 / 实际 tests=1775 / ignored=6 / cargo-passed=1769 / 门预期=1771 / 31 处声明`，`EVIDENCE COUNTS OK`；`git diff c5f02341..HEAD -- crates Cargo.toml Cargo.lock scripts/check.ps1 scripts/check.cmd .github/workflows` = 空（R24 后仅 docs/verify/independent 提交）；B2-R30 `checks` 401/1 ignored；diagnostic 102。
2. **CI/release（GitHub 只读）**：R21 `dc73f6c2`、R22 `cb484e32`、R23 `16ee179d`、R24 `c5f02341` 均 **ci success + release success**；R24 release created `2026-12-23T06:30:46Z`（14:30:46+08）→ **dev-latest=R24**；C+2：CI `51249876607` success、release `51250121568` success（`candidate-c2`/`be292d7`）；C+2 仍非 release-ready（install.sh FI-FIND-01 P0/FI-FIND-02 P1）。
3. **候选/归档**：`Man大文件\candidate-C-b1d569b8`、`candidate-c1-6881e9a3`（+`-audit`）、`candidate-c2-be292d70`（+`-audit`、`-work`）存在；C/C+1/C+2 未移动（B5 不入）。
4. **HOLD/H3**：`schedule_list` = 0（无 H3 排期）；无 qemu/cargo/rustc/check 进程；H3 未启动/原 22:00 已取消；`ai-write.lock` 空；工作树仅 independent/verify WIP + 本报告（untracked）。
5. **29 FI / E01/E02**：`15/11/2/1`（A 7/7、Linux 子集、B07 Rocky10 dnf PASS、非 29/29）；E01/E02 = NEEDS_MAINLINE **P0**（E01：候选 commit conformance/差分/探针 `-O`/Man↔C；E02：候选 commit 安全负例/回归/H1/H2 + H3 8h；P0 不 waiver）——总览 L15/L52、HANDOFF L13、三环 L335、待修 L21、暴力测试 L388 一致。
6. **F-04/F-03/F-02/P10/IR**：F-04 `CLOSED_WITH_LIMITATIONS`（用户签核 + P9 `8c4550f3`；非全过）；F-03/F-02 OPEN；P10 草稿未定稿/untracked（33 发现；CLOSED_BY_REVIEW 15 含 IR-30；CLOSED_WITH_LIMITATIONS 1；FIXED 4；PARTIAL 4；OPEN 9；IR-31 P0/IR-32 P1/IR-33 P2）；IR-30→CLOSED_BY_REVIEW（P10 草案待落库）；readiness 4/22/0/4/1/0 未反映 2 gaps —— 总览/HANDOFF/manifest/待修/三环 一致。
7. **AGENTS/总览/HANDOFF**：HOLD、D108–D112、C+2 非 release-ready、E01/E02、H3 取消、B5-R24→R25+ 一致；独立报告 C-01/C-02/C-08/C-10 已在 Lead `207276b1`/`229f73e1` 后修复（HANDOFF 已重写为 HOLD 版）。

## 3. 发现/建议（file:line；HEAD `251128b9`；由 Lead 定是否采纳/何时改）

| # | 级别 | 位置 | 现状 | 问题/建议 |
|---|---|---|---|---|
| M-01 | 中 | `docs/l9.5/gap-03-ref-copy-borrow-propagation-2026-12-23.md:30`；`docs/l9.5/gl-04a-alloc-effect-completeness-2026-12-23.md:26`；`docs/l9.5/gl-11c-string-reverse-2026-12-23.md:19`；`docs/l9.5/mainline-40-rounds-2026-12-22-b5.md:34-38,189`；`设计文档/21-实测记录（第5轮）.md:5464,5471,5477,5483`；`设计文档/17-路线图、里程碑与验收.md:366`；`规划清单/Man三环Gate清单.md:78,184`；`status/manifest.json`（`b5_batch`/`auto_round_status`/`ci`） | R23/R24（及 R22/R21 各自行）仍写“CI/release 待回填”；R24 证据写“R24 推送后待回填”；17/三环 R24 注只到“R21+R22+R23 success”；manifest 未记 R24 CI/release | **回填**（HOLD 解除后主线 docs/evidence 一提交）：R21/R22/R23/R24 均 ci+release success；**dev-latest=R24**；R23 证据 L30、R24 证据 L26、R22 证据 L19；台账 R21–R24 行/小节；21 §393–§396；17/三环 R24 注追加 R24 ci+release success；manifest b5_batch/auto_round_status/ci。更早 R3–R20 行的“待回填”属历史，建议统一标“历史未逐轮回填/见 CI”或由 Lead 决定是否清。 |
| M-02 | 低/中 | R24 证据 `L3,L27`；B5 台账 `L37,L38,L185,L189`；21 `L5481,L5484,L5486`；17 `L366`；三环 `L78,L184` | 仍写“⏸ 用户 14:05 本轮结束后暂停”（R24 当时属实） | 历史保留；建议加一句“其后 16:50 用户 HOLD：清单整理/只读核对；B5-R25+ 待恢复；不开始干活”以对齐 AGENTS/HANDOFF（HANDOFF 已是 HOLD 版）；B5 台账 `L38` 占位改 HOLD 口径。 |
| M-03 | 中 | `status/manifest.json`：`mainline_40_rounds`、`ci`、`b5_batch`、`auto_round_status` | `mainline_40_rounds` 仍是 **B4**（“B4-R3 进行中”），与 `mainline_round`/`b5_batch`（B5-R24/HOLD）冲突；`ci` 只写 C+1/C+2（不含 R21–R24 CI）；`b5_batch`/`auto_round_status` 只到 R23 CI/release | 改 `mainline_40_rounds` 指向 B5（或标“历史 B4”）；`ci` 补“R21–R24 ci+release success（dev-latest=R24）”；b5/auto 补 R24 ci+release success（`mainline_round`/`stage`/`pause`/`checklist_hold`/`install`/`scope_policy`/`release_status` 已对齐 ✓）。 |
| M-04 | 低 | `docs/l9.5/mainline-40-rounds-2026-12-22-b5.md:6-8` | 头注：“goal roundsStarted=7、max=47 → 余 40 轮”；口径“D93–D103”；优先级未含 E01/E02 | 更新为当前：goal `roundsStarted=11/max=27`（余 16 轮）、口径 D103+D108–D112+HOLD、加 E01/E02；或标“历史头注（开工时以 HANDOFF/manifest 为准）”。**注意**：B5-R25–R40 = 16 轮，与 goal 余量 16 恰好相等；若 E01/E02/H3/修复轮占轮，需 Lead 调整 max/排期。 |
| M-05 | 中（主线计划） | `docs/l9.5/mainline-40-rounds-2026-12-22-b5.md:38`（R25–R40 占位）；`规划清单/Man计划总览-2026-12-23.md:52`；`docs/l9.5/verify-29fi-execution-plan-2026-12-23.md:45,46,55,87` | R25–R40 占位未列 **E01/E02 P0**；总览 §4 #2 已写“E01/E02 P0 需要主线/H3” | 恢复后主线 R25+ 首批纳入 E01/E02：候选 commit（C+2 E2 / C+3 取决于 C+3 决策）重生成 conformance/差分/探针 + 安全负例/回归/H1/H2；H3 8h 重排（C+2 worktree 或新候选）与 Lead/verify 协调；不 waiver、不写 29/29 通过。B5-R25+ 其余候选见 §4。 |
| M-06 | 中（跨角色，仍开） | `设计文档/19-风险登记册与决策记录.md:846-849`；`设计文档/README.md:7,9`；`规划清单/Man三环Gate清单.md:24`；`规划清单/Man语言-待修清单.md:36`（如仍写） | 19 旧正文仍“IR-29/IR-30 新增/29 FI(0/29)/H3 22:00 已排/F-04 复核待完成”（L850 已加“后续更新 16:50 HOLD/17:0x”，但旧行未标历史）；README L7“校准日 2026-12-22（范围/决策未改）”且 L9“以 D93–D103 为准”并仍列“服务器完整栈 GAP-27…纳入 1.0”（未标 D108 删除）；三环 L24 末句“宏/L10、应用/UI、服务器、本地 AI、GPU/加速器、认证 = 非当前/可选或非目标”（与 D103/D108/D109 冲突，虽 L4/L6/L328 已校准） | independent C-04/C-05/C-06 部分仍成立：① 19 L846-849 标“历史/已被 L850 覆盖”或改写；② README L7 改“校准日 2026-12-23（清单整理；D108–D112）”，L9 改“D93–D103 + D108–D112”，D103 括号内“服务器完整栈 GAP-27”标“（D108 删除）”；③ 三环 L24 末句改写（仅服务器删除；L10/GPU-NPU/UI 属 1.0 后置；Xtensa 不入 must；宏/L10 属 1.0 但非语言核心）；④ 待修:36 “已由 P9/P10 口径覆盖”→“P9/P10 初步口径”（P10 未定稿）。BOMB-01 L6 标点 typo 已修 ✓。 |
| M-07 | 低 | `设计文档/17-路线图、里程碑与验收.md:366`；`规划清单/Man三环Gate清单.md:78,184` | 单行累积 R1–R24 全部历史（含旧 tests 1749/1755 等） | 可读性/易与当前 1771 混淆；建议后续把逐轮细节移 `docs/l9.5` 台账，清单/路线图只留当前状态与剩余缺口（Lead 总览 §6 已列“正文待精修”）。非阻塞。 |
| M-08 | 信息 | — | 本轮只读；未跑门/测试/VM/H3、未提交/抢锁；`evidence -CheckOnly` 通过；schedule_list=0；无 qemu/cargo/check 进程 | 无。 |

## 4. 恢复后主线首批建议（仅计划，不开始；待 Lead/用户宣布开工）

1. **回填 + HOLD 注**（docs-only）：M-01/M-02/M-03/M-04（R21–R24 CI + R24 CI/release success / dev-latest=R24；HOLD 注；manifest/台账头；是否跑门由 Lead 定，历史 R20 收口为 docs-only 也跑过门）。
2. **E01/E02 P0（不 waiver）**：与 Lead/verify 对齐候选（C+2 E2 或 C+3）→ 候选 commit 重生成 conformance/差分/探针 + 安全负例/回归/H1/H2；H3 8h 重排（C+2 worktree 或新候选）；29 FI 由 15/11/2/1 推进；不写 29/29/F-04 全过/C+2 release-ready。
3. **B5-R25+ P0 候选**（来自 R23/R24 边界与已实测缺口）：① 重借用链根贷款——`let a: &mut Vec<i64> = &mut v; let b: &Vec<i64> = &*a; vec_push(v, 2i64); use b` 旧行为 exit 0（R23 探测实测；`&*a` 未把原根 v 的借约绑到 b 生命周期），与 match 引用载荷 `&T`/`&mut T` 绑定一并考虑；② GAP-07：32 位堆/HashMap OOM/tombstone、页表/CR3/EFAULT/TOCTOU/DMA/`cap_revoke_all`；③ GAP-25/性能；④ GL-11c 余项（`string_split`/`Vec<bool>` sort/`alloc_usage` 纯回调白名单等）；⑤ FnOnce/Drop trait/字段级循环 flags/流敏感/线程锁/SMP/泛型 move。
4. 与 Lead 对齐 **goal 余 16 轮 vs B5 剩 16 轮（R25–R40）**：若 E01/E02/H3/修复轮占轮，Lead 需调整 max/排期；B5 未完成前不写 B5 收口/1.0 完成。

## 5. HOLD 合规与文件声明

- 只读：`git log/status/diff`、文件读、GitHub API runs（只读）、`evidence-counts.ps1 -CheckOnly`（只读校验，无写）、`schedule_list`、目录/进程查看。
- 未改：`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`status/manifest.json`、`设计文档/**`、`docs/l9.5/mainline-40-rounds-*`、`KNOWN_PITFALLS.md`；未提交/未 push/未抢锁；未跑 cargo/测试/gate/VM/H3/修复。
- 新增未跟踪草稿：本文件（`docs/l9.5/mainline-checklist-review-2026-12-23.md`）；`git status` 其余仅 independent/verify WIP 与 `dist/linux/__pycache__`（未动）。
- **不写通过/发布**：Gate-L NOT PASSED；1.0 未完成；无发布；C+2 非 release-ready；P0 不 waiver；L2。报告为草稿，交 Lead 决定；清单完成/开工以 Lead/用户通知为准。

## 6. 复核更新（第二轮只读核对；HEAD `fb458703`，Lead 后续提交至 `971b3a27` 仍在整理）

> 背景：Lead `fb458703`（清单七批）等继续修改；本轮仍 HOLD（无“开始”通知：`HANDOFF.md` L3/L51、`总览` L3 仍 HOLD；`总览` §6 剩余待办 = BOMB/全栈/Man-App 正文深改、docs 手册索引、P10 定稿、最终冻结/开工）。仅只读；未改清单/共享文档；未提交/抢锁/跑测试/门/VM/H3；本报告为更新的未跟踪草稿。

### 6.1 已由 Lead 修掉/确认（相对 §3）
- `规划清单/BOMB-01全栈首发清单.md:6` 标点 typo（“；：”）→ 已修（`251128b9`）；`设计文档/README.md:7` 校准日 `2026-12-22`→`2026-12-23`（`fb458703`）。
- `规划清单/Man语言-待修清单.md:36` “已由 P9/P10 口径覆盖”→“P9/P10 **初步**口径” ✓（`fb458703`）。
- `status/manifest.json` 的 `release_status`/`public_status`/`scope_policy`/`install`/`f04`/`p10`/`open_ir`/`fi29`/`fi_findings` 等已对齐 ✓（`6e1c21bf` 等；`mainline_round`/`stage`/`pause`/`checklist_hold`/`worktree_clean` 亦对）。
- `HANDOFF.md` 已重写为 HOLD 版；`总览` §6 待办勾选（六批/核对通知），剩余项（BOMB/全栈/Man-App 正文深改、docs 手册索引、P10 定稿、最终冻结/开工）与 M-06/M-07 方向一致。

### 6.2 仍开（截至 `fb458703`；按 §3 编号）
- **M-01**（CI 回填债）：未变。R23 证据 L30、R24 证据 L26、R22 证据 L19 仍“待回填”；B5 台账 L34–L37/L189 仍 R21–R24 待回填；21 §393 L5464、§394 L5471、§395 L5477、§396 L5483 仍待回填；17 L366/三环 L78/L184 未记 R24 ci+release success；manifest `b5_batch`/`auto_round_status`/`ci` 未记 R24（CI 事实见 §2：R21–R24 均 success；R24 release `51250121568`?——不，R24 release 为 main `c5f02341` run，created 14:30:46；C+2 release 才是 `51250121568`）。
- **M-02**（14:05→16:50 HOLD 注）：未变（R24 证据 L3/L27；B5 台账 L37/L38/L185/L189；21 L5481/L5484/L5486；17 L366；三环 L78/L184）。
- **M-03**（manifest）：`mainline_40_rounds` 仍 B4（“B4-R3 进行中”）；`ci` 仍只写 C+1/C+2；`b5_batch`/`auto_round_status` 未记 R24 CI/release —— 均未变。
- **M-04**（B5 台账头）：**更正上一轮误判**：L6 仍 `roundsStarted=7`/`max=47`/“R1 已完成…接续 R2”，L7 仍“口径 D93–D103”，L8 优先级未含 E01/E02（上一轮 grep 因反引号漏判“已改”，实际未改）。现 goal `roundsStarted=11/27`（余 16 轮）与 B5 剩 R25–R40（16 轮）相等。
- **M-05**（E01/E02 入 R25–R40 占位）：未变（B5 台账 L38 仍只写“待续…R25 待恢复”；总览 L52 已写“E01/E02 P0 需要主线/H3”）。
- **M-06**（跨角色，部分仍开）：`19:846-849` 旧正文未标历史（`L850` 覆盖）；`设计文档/README.md:7` 日期已改但“范围/决策未改”仍在（与 D108–D112 矛盾）；`README.md:9` 仍“范围/决策以 19 章 D93–D103 为准”，且 D103 括号仍列“服务器完整栈 GAP-27…全部纳入 1.0”未标 D108 删除（L1/L68 已校准，但 L9 自相矛盾）；`三环:24` 末句“宏/L10、应用/UI、服务器、本地 AI、GPU/加速器、认证 = 非当前/可选或非目标”仍在（L4/L6/L328 已校准）；`待修:36` 已修 ✓；BOMB:6 已修 ✓。
- **M-07**（17/三环 超长历史行）：未变；Lead 待办“BOMB/全栈/Man-App 正文深改、docs 手册索引”涵盖部分；建议清单/路线图只留当前状态+缺口，逐轮记录留台账。

### 6.3 复核事实（只读）
- 无“开始/清单完成”通知；HOLD 保持；H3 未启动；`schedule_list`=0（前轮）；`ai-write.lock` 空；无真实 qemu/cargo/check 进程（匹配到的 2 个为自身 DSH/pwsh 命令行含关键字）。
- `git diff c5f02341..HEAD -- crates Cargo.toml Cargo.lock scripts/check.ps1 scripts/check.cmd .github/workflows` = 0（主线 R24 后无代码/测试/脚本/CI 提交）；工作树仅 independent/verify WIP + 本报告（untracked）。
- CI/release：17:0x 只读 GitHub 已核对 R21–R24 ci+release success、C+2 ci `51249876607`+release `51250121568` success；本轮（17:11）再次查询未返回数据（疑似限流），**不改结论**；恢复后按 §4 回填前复核一次。

### 6.4 结论/下一步（不变）
- HOLD 内主线无动作；不开始 B5-R25、不提交、不抢锁。
- HOLD 解除后主线首批：① M-01/M-02/M-03/M-04 回填与 HOLD 注（docs/evidence+manifest/台账；门是否跑由 Lead 定）；② **E01/E02 P0**（候选 commit conformance/差分/探针 + 安全负例/H1/H2；H3 排期；与 Lead/verify 对齐 C+3/候选）；③ B5-R25+ P0（重借用链根贷款、match 引用载荷、GAP-07/25、GL-11c 余项）。
- 报告为草稿（未跟踪）；Lead 决定采纳；**Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2**。

## 7. 复核更新（第三轮只读核对；HEAD `c5ad89f3`；`971b3a27`/`c5ad89f3`）

> 仍 HOLD（HANDOFF L3、总览 L3）；无“开始”通知；自 `c5ad89f3` 后无新提交；`ai-write.lock` 空；仅只读，未改清单/共享文档、未提交/抢锁/跑测试/门/VM/H3；本报告继续为未跟踪草稿。

- **新修 ✓**：`设计文档/README.md:9`（`971b3a27`）——1.0 范围正文已改 **D103/D108/D109/D112**（服务器线删除→服务器除外/无排除项；Xtensa Tier3 不入 must；D112 默认应用+白名单入 1.0；自研浏览器/原生 Firefox/DRM/专业剪辑/高级修图=后续新项），并“以 19 §4.31–§4.35 为准”→ **M-06 的 README L9 部分已清**；`BOMB-01` 追加 **BOMB-APP6..8** 新增 Must（`c5ad89f3`；BOMB/19 L877/三环 L339/总览 L43/AGENTS §1/§3 一致；既有 Must 不删；对主线无影响）。
- **仍开**：`设计文档/README.md:7` “范围/决策未改”仍在（日期已 12-23，与 L9/D108–D112 矛盾）；`三环:24` 末句“宏/L10、应用/UI、服务器、本地 AI、GPU/加速器、认证 = 非当前/可选或非目标”仍在；`19:846-849` 旧正文未标历史（L850 覆盖）；**M-01/M-02/M-03/M-04/M-05/M-07 未变**（CI 回填债、14:05 注、manifest `mainline_40_rounds`/`ci`/`b5`/`auto`、B5 台账头 `roundsStarted=7`/`max=47`+口径 D93–D103+优先级无 E01/E02、R25–R40 占位无 E01/E02、17/三环 长行历史）。
- **HOLD 事实**：HEAD `c5ad89f3`；`git diff c5f02341..HEAD -- crates Cargo.toml Cargo.lock scripts/check.ps1 scripts/check.cmd .github/workflows` = 0；工作树仅 independent/verify WIP + 本报告；H3 未启动/`schedule_list`=0；无 qemu/cargo/check 进程；无“开始”通知（总览 §6 剩余待办仍列 BOMB/全栈/Man-App 正文深改、docs 手册索引、P10 定稿、最终冻结/开工）。
- **结论**：mainline 无 HOLD 内动作；待 Lead/用户宣布清单完成/开工后按 §4：① 回填 M-01/M-02/M-03/M-04（+HOLD 注）；② E01/E02 P0（候选 commit conformance/差分/探针 + 安全负例/H1/H2 + H3 排期；与 Lead/verify 对齐 C+3/候选）；③ B5-R25+ P0（重借用链根贷款、match 引用载荷、GAP-07/25、GL-11c 余项）。**Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2**。

## 8. 复核更新（第四轮只读核对；HEAD `533cf269`；`0fffe256`/`533cf269` D113）

> 仍 HOLD（HANDOFF L3、总览 L3；无“开始”通知）；本轮 Lead 新增 D113（Pure 桌面外壳/垃圾桶/任务栏/菜单/Alt+Tab/彼岸花/Lottie 开机动画，BOMB-UI6/7 新 Must）。只读；未改清单/共享文档、未提交/抢锁/跑测试/门/VM/H3；本报告仍为未跟踪草稿。

- **D113 核对（一致 ✓，对主线范围无影响）**：`Pure系统开发/设计文档/25-桌面外壳、垃圾桶、任务栏、Alt+Tab与开机动画.md` 存在（103 行；含 8s/30s/60%/Alt+Tab/彼岸花/Lottie/垃圾桶/BOMB-UI6/7）；`19 §4.36` 存在（D113×5、BOMB-UI6×3、BOMB-UI7×1）；BOMB-01 L82/L83 = BOMB-UI6/7 新 Must；AGENTS/总览/三环/HANDOFF 均同步（AGENTS "19 §4.36；Pure 25"；HANDOFF "Pure 25"）；用户 17:3x 确认项（第一遍上限 8s/硬上限 30s、菜单≤60% 屏高、Alt+Tab 每窗口一图标、BOMB-UI6/7 新 Must）在 Pure 25/19/AGENTS/HANDOFF/总览一致。**主线范围不变**（D113 属 Pure/UI 轨道、post-Gate-L；B5-R24→R25+ 仍待恢复；BOMB-01 既有 Must 不删）。
- **小项（可选）**：`status/manifest.json` 未见 D113/BOMB-UI6/7 字样（`scope_policy` 也未提 D113；若 Lead 认为需反映到 manifest 当前口径可补；不阻塞）。
- **仍开（截至 `533cf269`，同 §6.2/§7）**：M-01（R22/R23/R24 待回填；R21 行/§393 亦列）；M-02（14:05→16:50 HOLD 注）；M-03（`mainline_40_rounds` 仍 B4；`ci`/`b5`/`auto` 未含 R21–R24/R24）；M-04（B5 台账头 `roundsStarted=7`/`max=47`、口径 D93–D103、优先级无 E01/E02）；M-05（R25–R40 占位无 E01/E02）；M-06 余项（`19:846-849` 旧正文、`README:7` “范围/决策未改”、`三环:24` 末句旧“非当前/可选”；README L9 已修 ✓）；M-07（17/三环 长行历史）。
- **HOLD 事实**：HEAD `533cf269`；`git diff c5f02341..HEAD -- crates Cargo.toml Cargo.lock scripts/check.ps1 scripts/check.cmd .github/workflows` = 0；工作树仅 independent/verify WIP + 本报告；`ai-write.lock` 空；H3 未启动；无“开始”通知；goal 已被重新激活（active，Round 15/27）。
- **结论**：mainline 无 HOLD 内动作；待 Lead/用户宣布清单完成/开工；届时按 §4：回填（M-01..M-04 + HOLD 注）→ E01/E02 P0（+H3 排期）→ B5-R25+ P0。**Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2**。
