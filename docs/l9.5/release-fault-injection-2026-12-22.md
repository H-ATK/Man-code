# 故障注入 / 升级-回滚-离线 smoke 草案（GL-10 S-4/S-5 + §18.8；2026-12-22）

> 角色：并行 AI-2 `verify-release`（task-3 二期）。**草案；全部用例未执行。**
> 目的：把"升级/降级/回滚/断电/离线/包损坏/权限/安装失败"等**发布稳定性 / P0 损失**场景做成可评审、可自动化、可执行的用例目录与预期；**不新增 Gate**，映射 GL-10 S-4/S-5、GL-09、§18.8、D81/D61。
> **本文件不运行任何破坏性命令**；破坏性用例只能在隔离 VM/快照（E-13）由修复/发布线按 Lead 批准窗口（L-10）执行；**未执行 = 未验，不写通过**。
> 机器可读目录/覆盖度：`scripts/verify-fault-injection-cases.ps1` → `docs/l9.5/verify-fault-injection-cases-2026-12-22.json`（29 例：18 破坏性 + 11 只读；`execution_status=NOT_EXECUTED`×29；覆盖桶见 §5）。
> 关联：`docs/l9.5/release-checklist-2026-12-22.md`（§4.2 P0 损失、§5 R-07/R-11/R-16）；`docs/l9.5/verify-clean-vm-playbook-2026-12-22.md`（手工步骤/证据模板）；`docs/l9.5/parallel-verify-requests-p2-2026-12-22.md`（F-02/F-05/F-06、L-10、E-13）。

## 0. 结论摘要（当前）

- **现状**：现有 smoke 只覆盖正常装/卸（Inno `inno-smoke -Full`、D61 `install-smoke`/`install-snapshot`、Alpine `linux-install-smoke`）与 D61 `-Force`/`--force` 升级清理；**Inno 升级/降级/回滚、断电/中断、离线、磁盘不足/权限失败、卸载器损坏、install-manifest 损坏、回滚失败、数据保持**等均无用例/脚本；CI/release 无 upgrade/rollback/offline/Fedora/clean VM 步骤（首期 `REL-04` MISSING、`REL-07` MISSING）。
- **本次草案**：29 例（A 制品完整性 7、B 安装/卸载/升级/降级/回滚 10、C 离线/网络/自更新 4、D 回滚/恢复/数据 4、E 运行时 P0 损失 4）；只读 A 组可由 `install-verify-artifacts.ps1` 先覆盖（需候选资产），其余多需补脚本（F-02）+ 隔离环境（E-13）。
- **P0 损失映射**：数据损坏 / 静默错值 / 无法启动 / 无法回滚 **均无完整安装级故障注入证据**；发布前必须执行或如实标未完成（未完成 → 发布门未过）。**P0 损失不得 waiver**。
- **首期已暴露的真实缺陷（检测能力自检）**：SBOM/许可 MIT vs MITNC（F-01，`FI-A05`）、旧资产 commit 不符（`FI-A04`）、本地 `dist/out` 与 sums 不一致（`FI-A03`）——`install-verify-artifacts.ps1` 已能检出（自检证据见 `verify-install-artifacts-*.json`），但**修复/流程接入未做**。

## 1. 范围与判定

- **用例组**：A 制品完整性/供应链；B 安装/卸载/升级/降级/回滚；C 离线/网络/自更新；D 回滚/恢复/数据；E 运行时 P0 损失/语义。
- **预期口径**：每条写"注入 → 期望行为（fail-closed/可恢复/明确错误/数据保留）→ 证据采集"；具体"期望"为**建议**，需 Lead/修复/发布线评审定稿（尤其"回滚"定义与"P0 损失"判定）。
- **P0 损失定义（D81/GL-10）**：数据损坏、静默错值、无法启动、无法回滚 = P0 → **阻断发布、不得 waiver**。发现即记录为 P0；不得用"重装/清数据可恢复"合理化静默错值/数据损坏。
- **未执行规则**：环境不满足/未跑 → `NOT_EXECUTED`/`BLOCKED`，不写 PASS；runner smoke 不替代 clean VM；`rpm --root --nodeps --noscripts` 不替代 Fedora `dnf`；Alpine QEMU 安装往返不替代干净 Linux VM。

## 2. 用例目录（摘要；完整字段见 JSON）

> 每条 JSON 有 `id/group/title/injection/expected/evidence_to_capture/destructive/coverage/mapped_requirements/environment/owner/execution_status/current_note`。下表只列关键项；**所有 `execution_status=NOT_EXECUTED`**。

### A. 制品完整性/供应链（只读；不破坏）

| ID | 场景 | 注入 | 期望（建议） | 当前覆盖 |
|---|---|---|---|---|
| FI-A01 | 制品被改 1 字节 | 改 zip/deb/rpm 副本 | `SHA256SUMS` 校验失败；安装/解包前拒绝 | `READONLY_AUDIT_AVAILABLE`（install-verify-artifacts；未执行） |
| FI-A02 | 制品截断/损坏 | 半包/破坏压缩结构 | 解包/安装失败+明确错误；不半装 | 同上 |
| FI-A03 | SHA256SUMS 错误/不符 | 改 sums 或换旧 sums | 校验失败；`-Strict` 非 0；拒绝进入安装 | 同上（首期已实测本地 dist/out 与 sums 不一致 → 检测有效） |
| FI-A04 | 旧 commit 资产冒充候选 | 旧 zip/安装器；manifest.commit 不符 | `commit-mismatch`；不得作 clean-VM/发布证据 | 同上（首期实测 `47dc7a0`/`9ccf705` 被检出） |
| FI-A05 | SBOM/许可与 LICENSE 不一致 | 检查 sbom/rpm/包内 LICENSE | 审计报 `sbom-license-mismatch`/`license-mismatch`；发布前必须修（F-01） | **当前已知 DEFECT**（MIT vs MITNC）；检测有效（自检） |
| FI-A06 | 禁用内容入包 | 审计包条目/目录 | `.git`/编辑器/UI/Pure = 0 | 首期旧 full/portable = 0；候选需重审 |
| FI-A07 | 用未审计/旧资产做 clean-VM 验收 | 跳过审计直接装旧 `dist/out` | 流程拒绝：先 `install-verify-artifacts -Strict` OK 再进 VM | `MANUAL_PLAYBOOK_ONLY`（playbook §0；未执行） |

### B. 安装/卸载/升级/降级/回滚（破坏性；仅隔离 VM/快照）

| ID | 场景 | 期望（建议） | 当前覆盖 |
|---|---|---|---|
| FI-B01 | 干净 Windows VM 双击/静默 Inno（免管理员/免 UAC） | 无 UAC；`%LOCALAPPDATA%\Programs\Man`；full 载荷；`--version` 含 commit+LLVM；doctor 0/0；hello | `MANUAL_PLAYBOOK_ONLY`（inno.iss per-user 能力在；inno-smoke 非 clean VM） |
| FI-B02 | Inno 升级（旧→新） | 版本/commit 更新；旧载荷清理；doctor/hello；卸载零残留 | `PARTIAL_D61_SMOKE_ONLY`（仅 D61 `-Force`；**Inno 无 upgrade**） |
| FI-B03 | Inno 降级/回滚（新→旧） | 回到旧 commit；doctor/hello；数据保留；可再升回 | `NONE`（无 rollback/downgrade） |
| FI-B04 | 安装/升级中断（强杀/断电/快照恢复） | 重装/卸载可恢复；不出现无法启动/混合版本/数据损坏；明确失败 | `NONE` |
| FI-B05 | 卸载零残留/PATH 恢复/可重装 | 目录/开始菜单/卸载项/PATH 恢复；`lanc` 不可用；重装绿 | `PARTIAL_SCRIPT`（inno-smoke/D61；clean VM 未验） |
| FI-B06 | Linux deb/rpm/tar 安装/卸载/升级/回滚 | clean env doctor/hello；卸载零残留；升级/降级/回滚正常 | `PARTIAL_SCRIPT`（runner/Alpine；clean VM/Fedora/回滚未验） |
| FI-B07 | Fedora/RHEL 真实 dnf/SELinux | 真实依赖解析/SELinux 安装成功；doctor/hello；卸载零残留 | `NONE`（仅 Ubuntu `rpm --root`，不等价） |
| FI-B08 | 权限/只读目录/磁盘不足/安装失败 | 明确失败原因；不留半装/损坏；可重试/回滚；不静默失败 | `NONE` |
| FI-B09 | 卸载器缺失/损坏/重复卸载 | 有替代清理/说明；重复卸载 no-op；不误删 | `PARTIAL_SCRIPT`（D61 Linux 二次卸载 no-op；Inno/损坏未测） |
| FI-B10 | 升级/回滚/卸载不损坏用户工程与数据 | 用户工程/文件保留；仅删安装清单内文件；manifest 可审计 | `MANUAL_PLAYBOOK_ONLY`（D61 Alpine `private.txt` 保留；clean VM/升级回滚未验） |

### C. 离线 / 网络 / 自更新

| ID | 场景 | 期望（建议） | 当前覆盖 |
|---|---|---|---|
| FI-C01 | 离线安装/运行（断网） | 离线可用；无隐藏外连；`target add --file`；不强制联网 | `MANUAL_PLAYBOOK_ONLY`（未执行；CI/release 无 offline） |
| FI-C02 | 运行中断网/无网启动 | 不因无网失败；无自动更新/遥测等待 | `MANUAL_PLAYBOOK_ONLY`（未执行） |
| FI-C03 | 无强制自动更新/遥测（运行态） | 无强制更新/遥测/账号；更新显式（若有） | `NONE`（grep 未见 telemetry/auto-update 代码；非运行态证明） |
| FI-C04 | 缺私有 LLVM/CRT（slim/截断包） | 可行动错误（doctor D4/D5/D6 + `E-DOCTOR-*`）；不静默错值；`--check` 可用 | `PARTIAL`（历史 slim 证据；新候选/clean VM 未复验） |

### D. 回滚 / 恢复 / 数据

| ID | 场景 | 期望（建议） | 当前覆盖 |
|---|---|---|---|
| FI-D01 | 回滚失败（旧资产缺失/损坏/不兼容） | 明确失败；保持可启动；不静默混合版本；恢复路径 | `NONE` |
| FI-D02 | 回滚后用户数据/工程完整 | 逐字节保留；配置可迁移/恢复 | `NONE` |
| FI-D03 | install-manifest 损坏/不一致 | 卸载安全（不误删）；明确告警/恢复 | `NONE`（D61 正常校验有；损坏未测） |
| FI-D04 | PATH/环境变量/开始菜单残留（升级/回滚后） | 无重复 PATH；快捷方式/卸载项一致；恢复安装前状态 | `PARTIAL_SCRIPT`（正常路径有快照断言；升级/回滚后未测） |

### E. 运行时 P0 损失 / 语义

| ID | 场景 | 期望（建议） | 当前覆盖 |
|---|---|---|---|
| FI-E01 | 静默错值回归（-O 级 / Man↔C / 错编译） | 全 O 级一致；Man↔C 逐位一致；失败即阻断 | `PARTIAL_TEST_SUITE`（conformance 等生成于旧 commit；候选重生成未做） |
| FI-E02 | 数据损坏/内存安全回归 | 安全负例编译拒绝或有定义失败；无静默 UB/错值；H1/H2；回归全绿 | `PARTIAL_TEST_SUITE`（负例/回归/H1/H2 有；候选未重跑；无安装级注入） |
| FI-E03 | 无法启动（full 包缺 DLL/CRT/LLVM/入口损坏） | full 自包含可启动；缺件可行动错误；不静默错值/崩溃 | `PARTIAL`（release 干净 PATH sanity 历史；clean VM/缺件破坏未测） |
| FI-E04 | 回滚后无法启动（环境/数据不兼容） | 旧版可启动；数据可用或明确迁移/拒绝；不损坏 | `NONE` |

## 3. P0 损失映射（D81/GL-10 S-5）

| 损失 | 覆盖用例 | 现状 | 发布前要求 |
|---|---|---|---|
| 数据损坏 | FI-B10、FI-D02、FI-E02 | 无安装级数据损坏注入；D61 Alpine 有 `private.txt` 保留断言；clean VM/回滚未验 | 执行并通过（或暴露即阻断）；用户数据/工程保留可复核 |
| 静默错值 | FI-E01、FI-E02、FI-A04 | conformance/差分/探针存在但旧 commit；安装级无注入 | 候选 commit conformance/差分/探针全绿；无 P0 错值 |
| 无法启动 | FI-E03、FI-B01、FI-B04、FI-D01、FI-E04 | runner sanity 历史；clean VM/中断/缺件/回滚后启动未验 | clean VM 安装/升级/回滚后可启动；缺件可行动错误 |
| 无法回滚 | FI-B03、FI-D01、FI-E04 | **无 rollback/downgrade 脚本与演练** | 回滚路径定义 + 演练（成功/失败可识别、可启动、数据不损） |

> 结论：**P0 损失四类均未完成安装级验证**；发布前必须执行或如实标未完成（未完成 → 发布门未过）。P0 损失出现即阻断、不得 waiver。

## 4. 期望行为原则（供定稿）

1. **fail-closed**：制品校验失败/commit 不符/缺件/许可不符 → 拒绝或明确失败，不得静默继续。
2. **可恢复**：安装/升级/回滚中断后有可重复的恢复/重试/回滚路径；重装/卸载不因半装状态损坏。
3. **数据优先**：用户工程/文件默认保留；卸载只删 `install-manifest` 记录内文件（D61 口径）；升级/回滚不误删。
4. **明确错误**：权限/磁盘不足/卸载器损坏/manifest 损坏 → 明确原因与下一步；不静默失败/不静默错值。
5. **离线/无遥测**：离线可用；无强制自动更新/遥测/账号；更新显式（若有）。
6. **回滚定义（待 Lead/发布线定稿）**：建议"回滚 = 用上一候选 build 覆盖安装（Inno 旧安装器 / deb/rpm 旧包 / 旧 tar），验证回到旧 commit 且用户数据不损、可再升级"；"降级"与"回滚"在发布说明中区分清楚。

## 5. 当前自动化覆盖（只读扫描；来自 `verify-fault-injection-cases-2026-12-22.json`）

- 用例：29（18 破坏性 / 11 只读）；**executed=0**；覆盖桶：`READONLY_AUDIT_AVAILABLE=6`、`MANUAL_PLAYBOOK_ONLY=5`、`PARTIAL_D61_SMOKE_ONLY=1`、`NONE=9`、`PARTIAL_SCRIPT=4`、`PARTIAL=2`、`PARTIAL_TEST_SUITE=2`（快照 HEAD 见 JSON；后续稳定重跑可刷新）。
- 扫描事实（只读）：`inno-smoke.ps1` 无 upgrade/rollback/offline；`install-smoke.ps1`/`install-smoke.sh` 有 upgrade（`-Force`/`--force`）、无 rollback/offline；`inno.iss` `PrivilegesRequired=lowest`（per-user 能力在）；`release.yml`/`ci.yml` 无 upgrade/rollback/offline/Fedora/clean-VM/Windows arm64 步骤；conformance/miscompile 存在（E 组部分覆盖）。
- 只读脚本 `scripts/verify-fault-injection-cases.ps1`：只生成目录+覆盖度；不执行安装器/不篡改/不联网/不跑 cargo；`-Execute` 明确拒绝；`-NoWrite` 可只打印。

## 6. 执行计划与依赖（未执行）

| 步骤 | 动作 | Owner | 依赖/窗口 |
|---:|---|---|---|
| 1 | 评审本草案（用例/预期/P0 判定/回滚定义） | Lead + 修复/发布线 | 本文件 + JSON |
| 2 | 补脚本（F-02）：Inno 升级/降级/回滚；D61 升级/降级/回滚；离线；损坏/截断/权限/磁盘不足/中断/卸载器损坏/manifest 损坏/数据保持；复用 `install-verify-artifacts.ps1` | 修复/发布线（`dist/**`/scripts） | 用户放行修复；F-02 |
| 3 | 准备隔离环境（E-13）：VM 快照/恢复、断电/强杀、旧/新候选资产、离线网络；不污染主开发机/仓库 | Lead/用户 + 修复/发布线 | E-13；L-10 |
| 4 | 只读 A 组先执行（候选资产 + 篡改副本；无需 VM） | 本线/修复（候选资产就绪后） | F-03/F-05；候选 commit |
| 5 | 破坏性 B/C/D/E 组在隔离 VM/快照执行；记录环境/资产/命令/输出/结论；失败如实归档 | 修复/发布线（本线可复核） | L-10 窗口；E-01..E-03/E-06/E-13 |
| 6 | 回填 `release-checklist`（§4.2/R-07/R-11/R-16）与 `docs/l7/acceptance-18.8.md`；未跑不写通过；P0 暴露即阻断 | Lead + 修复/发布线 | 上列 |

**禁止**：在未隔离环境（主开发机/仓库目录）做破坏性注入；不实际执行本文件中的破坏性步骤（本线任务约束）；不跳过资产审计直接装旧产物；不把用例"设计完成"写成"通过"。

## 7. 诚实边界

- 本文件是**草案**；29 例全部**未执行**；覆盖度是静态扫描（不含执行验证）；`coverage` 的 `PARTIAL_*` 只表示已有部分脚本/测试，不等于故障注入通过。
- P0 损失四类当前均无完整安装级证据；发布前需 Lead/用户定稿 P0 判定与演练窗口（L-10）。
- 不新增 Gate；映射 GL-10 S-4/S-5、GL-09、§18.8、D61/D81；不宣称 Gate-L 通过/1.0 完成/发布。
- 相关：`release-checklist-2026-12-22.md`、`verify-clean-vm-playbook-2026-12-22.md`、`verify-fault-injection-cases-2026-12-22.json`、`parallel-verify-requests-p2-2026-12-22.md`。
