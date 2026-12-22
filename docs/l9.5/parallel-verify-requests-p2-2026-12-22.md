# 并行 AI-2 `verify-release` 二期请求 / 追踪（F/M/L/E；2026-12-22）

> 角色：并行 AI-2 `verify-release`（task-3 二期）。首期已验收（`be3de1cb`；Lead 验收记录 `c8a26ab8`）；**F-01..F-04 已由 Lead 路由到修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E-01..E-12 → 待环境**（见 `HANDOFF.md`、`规划清单/Man语言-待修清单.md`）。
> 本文件：**编号保持可追踪**（F/M/L/E 与首期 `parallel-verify-requests-2026-12-22.md` 对照：保留/升级/新增/关闭清晰）；新增二期请求；与二期交付物映射。**不含**首期矩阵（见 `gl-09-10-11d-verify-plan-2026-12-22.md`）。
> 窗口：B4-R1 收口（13:02:50）后、B4-R2/后续轮进行中（只读窗口；本线未跑 cargo/check/QEMU/VM/构建/安装器/真机；证据/计划/只读审计脚本在 `docs/`/`scripts/verify-*`）。提交窗口按 Lead 确认（见汇报）。
> 关键交付：`release-checklist-2026-12-22.md`、`release-fault-injection-2026-12-22.md`、`release-independent-review-plan-2026-12-22.md`、`ci-gap-recommendations-2026-12-22.md`、`evidence-regeneration-plan-2026-12-22.md`、`verify-fault-injection-cases-2026-12-22.json`、`verify-evidence-regen-plan-2026-12-22.json`。

## 0. 状态总览（首期 → 二期）

| 组 | 首期项 | Lead 路由/现状 | 二期动作/交付 | 状态 |
|---|---|---|---|---|
| F | F-01..F-04 | 已登记 `待修清单`（修复 AI；**待用户放行**；按 D103 支线排主线核心后） | 故障注入草案/用例（F-02 输入）、发布检查表 F 项、SBOM/许可检测自检（F-01） | 保留（待放行）；F-01 最紧急 |
| M | M-01..M-06 | 已路由主线（后续轮/收口） | 证据重生成计划（M-01）、manifest 漂移追踪（M-02）、Linux 可行性初步盘点（M-03 输入）、H2/H3 夜间计划（M-05）、GL-11d 口径写入 checklist（M-06） | 保留（待回执）；M-01 是候选证据前提 |
| L | L-01..L-08 | 待用户/Lead 决策（L-01..L-06 待用户；L-07/L-08 待 Lead） | 独立评审计划（L-02）、CI 建议（L-05）、发布检查表草案（L-04/L-09）、破坏性窗口（L-10）、平台项范围（L-11） | 待决策（L-09..L-11 新增） |
| E | E-01..E-12 | 待环境/用户 | 故障注入环境（E-13）、证据重生成窗口（E-14）、独立评审资源（E-15） | 新增；均待提供 |
| 新请求 | F-05..F-07、M-07..M-08、L-09..L-11、E-13..E-15 | — | 见 §2/§3/§4/§5 | 新增 |

**二期增量事实（不重复首期矩阵；证据见二期文件/JSON）**：
1. **17 §3.6.2 九条当前：第 4 条未满足（GAP P0 03/07/25 全未关）；第 1/3/5/6/7/8/9 条部分或环境阻塞；第 2 条为历史实测** → 1.0 门未过（`release-checklist` §2）。
2. **故障注入**：29 例（18 破坏性/11 只读）**全部未执行**；覆盖桶 `NONE=9`、`READONLY_AUDIT_AVAILABLE=6`、`MANUAL_PLAYBOOK_ONLY=5`、`PARTIAL_D61_SMOKE_ONLY=1`、`PARTIAL_SCRIPT=4`、`PARTIAL=2`、`PARTIAL_TEST_SUITE=2`；**P0 损失四类（数据损坏/静默错值/无法启动/无法回滚）均无完整安装级证据**（`verify-fault-injection-cases-2026-12-22.json`）。
3. **证据重生成**：14 项（当前快照：stale 12 + missing 2；`EV-H3-OVERNIGHT`/`EV-SBOM-LICENSE` missing）；报告 commit 全早于当前树；manifest grammar/groups 仍不一致；`EV-ARTIFACTS`/`EV-SBOM-LICENSE` 依赖 F-01/F-03/F-05（`verify-evidence-regen-plan-2026-12-22.json`；stale 数随 HEAD 变化，以重跑为准）。
4. **Linux 全量可行性**：不是"加一个 CI job"；76 个测试文件统一用 `CARGO_BIN_EXE_lanc`，但 `.exe`/PE 假设 300 处/21 文件、`clang` 114 处/7 文件、QEMU 61 处/12 文件、cmd/powershell 5 处/2 文件；`std::os::windows`=0；`host_triple()` 非 Win/macOS 返回 `x86_64-unknown-linux-gnu`；arm64 宿主仍固定 x86_64 → 需主线 spike/适配（粗计，含注释/字符串；`ci-gap-recommendations` §3）。
5. **独立评审**：仅 R1–R20 单评审员只读（非审计级）；候选树无评审；给出 L2/L3 审计级判据、范围、交付物、复现步骤、与 R1–R20 差距（`release-independent-review-plan`）。
6. **发布说明/诚实口径**：给出"允许写/禁止写"表；**Gate-L 通过 ≠ 真机/后置环完成**；发布由用户决定（`release-checklist` §6）。

### 0.1 Lead 决策更新（2026-12-22 二期进行中；详见 Lead 文件 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`，gate 后提交）

> 以下为 Lead 2026-12-22 消息口径；本线不写共享文档/状态，仅在本追踪文件登记；最终以 Lead 文件与 `HANDOFF`/`待修` 为准。

1. **修复 AI 已放行开工**（**F-01 优先**；门中只读、门后开工）→ F-01..F-04 由"待用户放行"转为 **已放行（门后开工）**；F-05..F-07 待 Lead 写入 `待修` 后转派。
2. **GAP-25 Linux 全量已决策**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 `10.88.0.1` 需腾讯云微信扫码、不能自动化；本机 QEMU 在 `C:\Program Files\qemu` 可用）→ **L-01 已决策**；M-03（Linux 全量）/M-08（spike/盘点）按此推进；CI-R3 走 GitHub Actions Linux full（非 Linux VM 路线）。
3. **独立评审 AI `independent-review` 已再派（L2/L3，只读）** → L-02 进行中；E-15 的"评审员"部分已满足，独立环境/证据包仍待（E-14/E-15 其余）。
4. **真机/干净 VM/Fedora/RHEL/离线/arm64 等仍 `ENV_BLOCKED`**（不写通过）；E-01..E-13 保持待环境/待窗口。
5. **CI 增项已批准**：**R-06 最小接入先做**；Linux full / nightly / clean / rollback / arm64 **分阶段**推进；`.github/**` 由主线/Lead 实施（本线不改）。→ L-05 已批准；CI-R1..R11 按"最小接入先做 + 分阶段"落地。
6. 本线 P2 文件按原计划：**B4-R2 门后锁空、只 add 本线 11 文件 commit/push main**；F-05..F-07 / M-07..M-08 / L-09..L-11 / E-13..E-15 待 Lead 统一写入 `HANDOFF`/`待修` 后转派。

## 1. F：修复 / 发布线（`dist/**`；首期 F-01..F-04 已路由 → **已放行（门后开工）**）

| ID | 请求（摘要） | 状态/路由 | 二期动作/交付 | 依赖/阻塞 | 关闭判据 |
|---|---|---|---|---|---|
| F-01 | SBOM/许可元数据 MIT→MITNC-1.0；`dist/sbom.ps1`/`make-rpm.py`/`stage`/夹具；重生成产物/SBOM | **已路由修复；待用户放行**；`待修清单` F-01；**高** | 检测自检：`FI-A05`/`REL-01`/`install-verify-artifacts` 可检出；发布检查表 R-05 | 用户放行修复；重打包/产物窗口（F-03） | SBOM/包内 LICENSE/rpm 字段=MITNC；`install-verify-artifacts` 无 `license-mismatch`；`REL-01` 不再 DEFECT |
| F-02 | 升级/降级/回滚/离线/Inno 升级/P0 故障注入 smoke | **已路由修复；待用户放行**；`待修清单` F-02 | 故障注入草案 + 29 例目录/覆盖度（`release-fault-injection` + JSON）；`FI-B02..B10/C01..C04/D01..D04/E04` 需脚本 | 用户放行修复；L-10 破坏性窗口；E-13 隔离环境；旧/新候选资产（F-03/F-05） | 脚本存在 + 隔离 VM 执行记录；P0 损失四类通过或如实阻断；`REL-04` 不再 MISSING |
| F-03 | 候选 commit 资产重建（full/portable/deb/rpm/Inno/tar + sums），清理旧 `dist/out` | **已路由修复；待用户放行**；`待修清单` F-03 | 资产审计工具/证据（首期 `install-verify-artifacts`）；`EV-ARTIFACTS` 计划；playbook §0 要求先审计 | 候选 commit（M-01/Lead）；F-01；构建/上传窗口 | 候选资产 `install-verify-artifacts -ExpectCommit C -Strict` verdict=OK；sums 逐行一致；commit==C |
| F-04 | 干净 Windows VM/Fedora/clean Linux/离线/升级回滚 实跑并回填 `acceptance-18.8` | **已路由修复；待用户放行**；`待修清单` F-04 | playbook（首期）细化升级/降级/回滚/离线/故障注入；`FI-B*`/`FI-C*` 用例；回填模板 | E-01/E-02/E-03/E-06/E-13；F-02；L-10 | 实跑证据回填 `acceptance-18.8`；未跑项如实标未验；§18.8 开放项关闭或明确记录 |
| **F-05（新）** | **发布 provenance 工件**：每次发布产 `release-provenance.json`（commit/run id/LLVM/各 asset digest/`SHA256SUMS` 校验/大小），随 dev-latest/证据归档；clean VM/证据重生成引用 | **新增**；建议高 | `release-checklist` R-06/R-08/R-16、`EV-ARTIFACTS`、`ci-gap` CI-R7 | 修复/发布线 + 主线/Lead（若放 release.yml 需 `.github` 批准） | provenance 工件存在且与资产 digest/commit 一致；clean VM 记录引用 |
| **F-06（新）** | **候选资产审计步骤**：发布前/发布后对同候选 commit 资产跑 `install-verify-artifacts.ps1 -ArtifactsDir <assets> -ExpectCommit C -Strict`，结果存档（runbook 或 release 步骤） | **新增**；中 | `install-verify-artifacts.ps1`（首期已交）；playbook §0；`release-checklist` R-06 | 修复/发布线 + Lead；F-03/F-05 | 审计 JSON 存档 + `verdict=OK`；不合格不得进入 clean VM/发布 |
| **F-07（新）** | **发布说明/公告更新**：`docs/l7/release-notes-1.0.md` 为 2026-12-12 历史草案；候选前更新：Gate-L 实际状态、MITNC-1.0、D48 不做签名、Linux/clean VM/真机/arm64 实况、已知边界、哈希、回滚步骤、COMMON-01；**不写已发布/可用/真机全验** | **新增**；高（发布前） | `release-checklist` R-10/§6；`COMMON-01` 诚实状态 | Lead（文档）+ 修复/发布线（F-05 数据）；L-09 | 发布说明与候选证据/状态一致；Lead/用户审阅；无夸大表述 |

## 2. M：主线请求（首期 M-01..M-06 已路由 → 后续轮/收口）

| ID | 请求（摘要） | 状态/路由 | 二期动作/交付 | 依赖/阻塞 | 关闭判据 |
|---|---|---|---|---|---|
| M-01 | 候选 commit 重生成证据（conformance/real-bench/H3/H2/elf-repro/linux-audit） | **已路由主线**；`HANDOFF`/首期 | `evidence-regeneration-plan` + `verify-evidence-regen-plan` JSON（14 项/顺序/断言/命令/owner）；`EV-*` | 候选冻结；E-14 窗口；门后/夜间；不并发主线门 | 报告 commit/git_head==C；`stale_count=0`；`drift=[]`（见 EV 断言） |
| M-02 | `status/manifest.json` 过期字段（grammar 64/26 vs 65/77；groups 211 vs 226；elf/report；tests） | **已路由主线**；`HANDOFF` | `REL-06`/`EV-MANIFEST`/`verify-evidence-regen-plan` 持续追踪；`release-checklist` R-04 | 候选证据（M-01） | manifest 与报告一致；`drift` 无 grammar/groups/elf 项 |
| M-03 | Linux 宿主原生全量（测试驱动移植或 Linux runner） | **已路由主线；L-01 已决策**：GitHub Actions Linux full + 主线测试可移植性 spike（见 §0.1） | `ci-gap` §3 初步盘点（文件/假设/粗计）；先 spike（核心测试子集）→ 适配 → ubuntu job `cargo test --workspace`；M-08 | 主线 spike/适配工作量；CI 实施（Lead/主线）；不再依赖本机 WSL/Docker/Linux VM | 原生 `cargo test --workspace` 在 Linux GHA 全绿；Linux 全量不再是"未执行" |
| M-04 | ABI golden 快照/版本化结构体/Man↔C 互测（GAP-10） | **已路由主线** | `release-checklist` §2 第 7/8 条、GL-10 S-2 证据 | 主线排期；crates/tests 改动 | golden 快照 + C 互测 + 版本化规则；GAP-10 关闭/明确进展 |
| M-05 | H2 连续夜间 / H3 过夜 8h | **已路由主线** | `evidence-regeneration-plan` EV-H3-OVERNIGHT/EV-H2-NIGHTLY；CI-R1 nightly 建议 | 夜间窗口（E-14）；CI 批准（L-05）或人工；不与主线门并发 | 过夜/多批报告归档；失败如实；或如实标未跑（不写通过） |
| M-06 | GL-11d 真机/驱动/Pure 与 Gate-L 收口口径 | **已路由主线**；需 **L-03 决策** | `release-checklist` §6 如实口径；`GL11D-01..04`；发布说明要求（F-07） | L-03；E-07..E-09；D72 顺序 | 状态/发布说明如实；Gate-L 未过；不写"真机全验" |
| **M-07（新）** | **证据脚本绑定候选 commit**：`conformance-report.ps1`/`real-bench.ps1`/`stress-h3-soak.ps1`/`linux-elf-repro.ps1`/`evidence-counts.ps1` 增加 `-ExpectCommit <sha>`/clean-tree 断言（不符即非 0/报告标 candidate）；CI 传 `$GITHUB_SHA` | **新增**；中–高 | `evidence-regeneration-plan` 断言；`ci-gap` CI-R8；`release-independent-review-plan` 复现核验 | 主线（脚本属主线范围）；`.github` 改动（若 CI 传参） | 报告含候选校验字段；不符时失败；候选重生成可自动核验 |
| **M-08（新）** | **Linux 测试驱动可行性 spike/估算**：基于 `ci-gap` §3 盘点，主线给出测试分类（可直接跑/需适配/Windows 专用）、适配工作项/工作量、核心子集优先级；供 L-01 决策 | **新增**；中 | `ci-gap` §3（本线粗计）；建议主线 spike（优先 `checks`/`conformance`/`cli` 子集） | L-01；主线时间 | spike 报告 + 估算；Lead/用户据此定 Linux 全量路线 |

## 3. L：Lead/用户决策（首期 L-01..L-08 待决策 → 二期新增 L-09..L-11）

| ID | 决策/请求 | 状态 | 二期提供 | 依赖/阻塞 | 需要谁 |
|---|---|---|---|---|---|
| L-01 | OQ-U-01 / Linux 全量测试如何满足（移植驱动 / Linux runner / 其它；GAP-25 P0 不得 waiver） | **已决策（Lead）**：GitHub Actions Linux full + 主线测试可移植性 spike（见 §0.1） | `ci-gap` §3 初步盘点；M-03/M-08 路径；`release-checklist` §2 第 6 条 | M-08 spike；主线适配；E-04 不再需要（走 GHA） | **Lead**（已定） |
| L-02 | 独立评审：级别（L2/L3）、评审员/独立性、范围、时点、审计级判据 | **进行中**：独立评审 AI `independent-review` 已派（L2/L3，只读；见 §0.1） | `release-independent-review-plan`（判据/范围/交付物/复现/差距/无评审处置） | E-14/E-15；候选证据 M-01 | **Lead/用户**（评审员已派） |
| L-03 | GL-11d 真机/后置项（x86_64+UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、driver/Pure）在 Gate-L 收口的如实口径与排期 | 待用户 | `release-checklist` §6（允许/禁止写法）；`GL11D-01..04` 状态；E-07..E-09 | E-07..E-09；D72；L-09 | **用户/Lead** |
| L-04 | 发布检查表/P0 损失签核 owner 与形式 | 待 Lead | `release-checklist` 草案（§0/§7 签核模板）；`release-fault-injection` P0 映射 | L-09；F-02/E-13 | **Lead**（+用户） |
| L-05 | CI 增项（nightly/Linux 全量/clean VM/Fedora/回滚/arm64/证据）批准与预算 | **已批准（Lead）**：R-06 最小接入先做；Linux full/nightly/clean/rollback/arm64 分阶段（见 §0.1） | `ci-gap-recommendations`（CI-R1..R11、成本/owner/阻塞/必需性/顺序） | `.github` 由主线/Lead 实施；Linux full 需主线 spike（L-01/M-08）；E-05 仍阻塞 | **Lead/主线**（实施） |
| L-06 | 环境提供 E-01..E-10 | 待用户（真机/clean VM/Fedora/离线/arm64 仍 `ENV_BLOCKED`；E-14/E-15 窗口/评审资源已部分推进） | 环境阻塞清单（首期）+ `playbook` + E-13/E-14/E-15 | 用户提供 | **用户/Lead** |
| L-07 | 证据重生成触发时点/执行人/窗口 | 待 Lead | `evidence-regeneration-plan`（顺序/窗口/owner）；E-14 | 候选冻结（M-01） | **Lead** |
| L-08 | `dist/**` 归属（F-01..F-07 由修复还是主线/发布线执行） | 待 Lead | F 组状态/交付 | 用户放行修复；Lead 分工 | **Lead** |
| **L-09（新）** | 定稿/签核 `release-checklist-2026-12-22.md`：是否作为发布门检查表（名称/位置/长期文件/与 17 §3.6.2 关系）、owner、签核方式（Lead+用户）；F-07 发布说明与 §6 口径 | 待 Lead/用户 | `release-checklist` 草案（已含 §0/§7 模板） | L-04；Lead 定稿 | **Lead/用户** |
| **L-10（新）** | 批准破坏性故障注入：隔离环境（E-13）、执行窗口、执行/复核 owner、P0 损失判定口径（数据损坏/静默错值/无法启动/无法回滚=阻断不 waiver）、回滚定义（与降级区分） | 待 Lead/用户 | `release-fault-injection` 草案（29 例/P0 映射/原则）；`verify-fault-injection-cases` JSON | E-13；F-02；E-01..E-03/E-06 | **Lead/用户** |
| **L-11（新）** | §18.8 平台项范围/处置：Windows arm64（§18.8 #4）、target 包 §18.4b（#15）、Fedora/RHEL 实机、干净 VM 等——是否 1.0 阻断/排期/明确"未验"记录；与 17 §3.6.2 Tier1 口径对齐（不得静默忽略/假写通过） | 待 Lead/用户 | `release-checklist` §2 第 3/6 条、§5 R-07/R-13；`ci-gap` CI-R5/R9/R10；E-02/E-05/E-12 | 用户/Lead 范围裁决；E 环境 | **Lead/用户** |

## 4. E：环境/窗口/资源（首期 E-01..E-12 待提供 → 新增 E-13..E-15）

| ID | 条件 | 用途 | 状态 |
|---|---|---|---|
| E-01..E-12 | 见首期 `parallel-verify-requests-2026-12-22.md` §3（干净 Windows VM、Fedora/RHEL、干净 Linux VM、Linux 全量宿主、Windows arm64、离线、x86_64 真机+UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、多机性能、gh/token、target 包 §18.4b） | §18.8/GL-10/GL-11d/证据核验 | 待提供/未配置 |
| **E-13（新）** | **故障注入/破坏性演练环境**：隔离 VM（Win10/11、Fedora/RHEL、clean Linux）+ 快照/恢复 + 断电/强杀能力 + 旧/新候选资产 + 离线网络；不污染主开发机/仓库 | 故障注入 B/C/D/E 组、回滚/升级/离线演练（L-10） | 待提供 |
| **E-14（新）** | **候选证据重生成窗口**：候选冻结后、门后 + 锁空闲 + 机器空闲（无主线门/无并发测试）+ 夜间窗口（H3 -Hours 8 / H2 多批）；Lead 统一排期 | EV 计划；M-01/M-05；CI-R1/R2 若未上 | 待排期 |
| **E-15（新）** | **独立评审资源**：独立评审员（L2/L3；非作者/非主线/非本线）+ 只读仓库/证据 + 可执行环境（Windows x64+LLVM+QEMU 或独立日志核验）；Lead 指派/归档 | 审计级独立评审（L-02） | 待提供 |

> 环境探测（2026-12-22 首期/二期只读；`environment`）：WSL 命令存在但不可用（`wsl -l -q` exit 1）；Docker 无；`gh` 无；QEMU+Alpine ISO+musl lanc 可用（**但未运行**，不等于干净 VM/Linux 全量/真机）；Inno ISCC 存在；无 VBoxManage/vmrun/qemu-img；无真机/板卡；无干净 VM 配置；无网络隔离；无 gh/token。**未跑环境不写通过。**

## 5. 二期交付物与请求映射

| 二期文件 | 覆盖/推进的请求 |
|---|---|
| `release-checklist-2026-12-22.md` | L-04/L-09、F-07、M-02/M-06、R-01..R-16（发布前/后检查）、§6 如实口径 |
| `release-fault-injection-2026-12-22.md` + `verify-fault-injection-cases-2026-12-22.json` | F-02、L-10、E-13、R-07/R-11/R-16、P0 损失映射 |
| `release-independent-review-plan-2026-12-22.md` | L-02、E-15、M-07、R-09、GAP-31/GL09-11 |
| `ci-gap-recommendations-2026-12-22.md` | L-05/L-11、M-03/M-07/M-08、F-05/F-06、E-04/E-05/E-11/E-13/E-14、CI-R1..R11 |
| `evidence-regeneration-plan-2026-12-22.md` + `verify-evidence-regen-plan-2026-12-22.json` | M-01/M-02/M-05/M-07、E-14、F-01/F-03/F-05、R-01..R-04/R-08 |
| `verify-release-readiness-2026-12-22.json`（首期，复跑基线） | REL-01/02/03/06、GL-09/10/11d 审计、F-01/F-03/M-02、E-11 |
| 首期文件（`gl-09-10-11d-verify-plan`、`verify-clean-vm-playbook`、`install-verify-artifacts` 等） | 矩阵/环境/工具；二期引用不重复 |

## 6. 关键依赖链（Lead 排期用）

```text
候选冻结 C（Lead/主线）
  ├─ 证据重生成（M-01；主线；E-14 窗口）→ manifest 刷新（M-02）→ 本线 verify 审计（drift=0）
  │     ├─ 独立评审（L-02；E-15）→ R-09
  │     └─ 发布检查表（L-04/L-09）
  ├─ F-01（修复，待放行）→ F-03/F-05/F-06（候选资产 + provenance + 审计）→ clean VM/Fedora（F-04；E-01..E-03/E-06/E-13）→ R-05/R-06/R-07
  ├─ F-02（脚本）+ L-10/E-13 → 故障注入执行 → P0 损失/R-11
  ├─ L-01 + M-03/M-08 → Linux 全量（CI-R3 或人工路线）→ GAP-25 关键余项
  ├─ L-03 + E-07..E-09 → GL-11d 真机/后置项（不能写已验）
  └─ L-05 → CI-R1/R2（nightly/候选证据）+ CI-R4（升级回滚离线）+ CI-R7（provenance）...
发布决定：Lead/用户；1.0 未完成/Gate-L 未过前不得发布
```

## 7. 下一步建议

1. **Lead**：定 L-07 证据重生成窗口 + 候选冻结策略；把 F-05/F-06/F-07、M-07/M-08、L-09/L-10/L-11、E-13/E-14/E-15 纳入路由；确认 F 组谁执行（L-08）；批准 CI-R1/R2 最小增项（L-05）。
2. **用户**：放行 F-01（SBOM/许可最紧急，可独立于主线）；L-01 Linux 全量路线；L-02 独立评审级别/评审员；L-03/L-11 真机/平台项口径与范围；L-06 环境。
3. **主线**：M-01/M-02（候选证据 + manifest）；M-07（脚本绑定 commit）；M-08（Linux spike）；M-05（夜间）；M-03（L-01 后）。
4. **修复/发布线**：F-01 → F-02/F-03/F-05/F-06 → F-04；F-07 与 Lead 合作。
5. **本线（下一步，待 Lead 派单）**：候选 commit 时复跑 `verify-release-readiness`/`verify-evidence-regen-plan`/`install-verify-artifacts`；维护故障注入/CI/评审/检查表草案；环境就绪后协助执行/复核与回填；不写未执行通过。

## 8. 诚实边界

- 本文件是**请求/追踪**；F/M/L/E 未关闭项仍按状态保留；未宣称任何修复已完成或环境已验。
- 首期编号保持可追踪；新增编号为二期（F-05..F-07、M-07..M-08、L-09..L-11、E-13..E-15）；Lead 已路由的项不重复请求，只更新状态/交付。
- 未跑 cargo/check/QEMU/VM/构建/安装器/真机；数字/计数来自证据/JSON（不手写当前测试/诊断数字）；P0 GAP-03/07/25 不得 waiver；Gate-L 未过、无发布、1.0 未完成。
- 关联首期 `docs/l9.5/parallel-verify-requests-2026-12-22.md`（末尾有二期指针）；共享文档/状态/台账由 Lead 统一更新。
