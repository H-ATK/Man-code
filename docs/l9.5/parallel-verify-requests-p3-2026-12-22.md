# 并行 AI-2 `verify-release` 三期追踪（task-7；Linux spike + F/M/L/E + CI 分阶段；2026-12-22）

> 角色：并行 AI-2 `verify-release`（task-7 三期）。**14:00 暂停**：本文件为在途可提交边界；Linux 实跑/适配实施/CI 落地/F 复核留待晚上恢复后推进。
> 三期主交付：`docs/l9.5/linux-test-portability-spike-2026-12-22.md` + `scripts/linux-verify-portability-scan.ps1` + `docs/l9.5/linux-test-portability-scan-2026-12-22.json`（Linux full 最小可执行定义 + 76/45 文件分类 + 行号/适配/风险）；配套 `verify-evidence-package-index-2026-12-22.md`（独立评审事实索引）。
> 前序：首期 `gl-09-10-11d-verify-plan-2026-12-22.md`（`be3de1cb`）；二期 `release-*`/`ci-gap`/`evidence-regeneration-plan`/`parallel-verify-requests-p2-2026-12-22.md`（`8951e5c3`）。本文件只做状态更新，不重复矩阵。
> 窗口：B4-R3 门中只读（锁 `13:48:57` 起；cargo 运行中；本线未跑 cargo/check/QEMU/VM/构建/CI；未改测试/核心/CI）；`14:00` 后停。

## 1. 三期完成/未完成（如实）

| 项 | 状态 | 说明 |
|---|---|---|
| Linux 测试可移植性 spike（M-08/L-01 支持） | ✅ 静态分析已交付 | 76 lanc 测试文件（924 tests）+ 45 其他 crate 测试文件（657 tests）+ 单元测试分类；工具/行号/适配 A-01..A-14；Linux full v1 最小定义；风险/相对工作量。**静态未执行** |
| 独立评审事实索引 | ✅ 已交付（草稿） | `verify-evidence-package-index-2026-12-22.md`：事实/路径/已知漂移/未验/复核命令；**不含评审结论**；独立评审结论归 `independent-review`/Lead |
| F/M/L/E 追踪 + CI 分阶段 | ✅ 本文件 §2/§3 | 状态更新；CI-R1..R11 对齐 Lead 三批（R-06 先做） |
| Linux 实跑/首轮失败清单 | ⏳ 未做（暂停+门中） | 需 GHA Linux job 或 Linux 宿主；需主线/Lead 窗口；**未写通过** |
| A-02..A-06 适配实施 | ⏳ 未做（主线测试范围） | 本线只给建议（不改测试）；首跑后由主线实施 |
| Linux full job / R-06 落地 | ⏳ 主线/Lead 在途 | 当前 WIP：`.github/workflows/ci.yml`、`scripts/check.ps1`、`status/manifest.json`（主线/Lead；本线未触碰）；`docs/l9.5/r06-ci-min-gate-and-manifest-refresh-2026-12-22.md`（主线/Lead） |
| F-01/F-05/F-06 复核 | ⏳ 未做（待修复产出+窗口） | 修复已放行（`431fcf93` 补齐 F-05..F-07 待修）；本线待恢复后按窗口只读复跑 `install-verify-artifacts`/`verify-release-readiness` |

## 2. F/M/L/E 状态更新（2026-12-22 三期；Lead 路由为准）

> 首期/二期编号保留；本线不写共享文档/待修/状态；以下为追踪事实。

- **F（修复/发布线；已放行，F-01 优先）**：F-01（SBOM/许可 MITNC）、F-02（升级/回滚/离线/故障注入 smoke）、F-03（候选资产重建）、F-04（干净环境回填）、F-05（release provenance）、F-06（候选资产审计步骤）、F-07（release notes 更新）均已入 `待修`（`431fcf93`）。**本线未复核修复结果**（门中只读；git `dist` 最近提交仍 290/修复 AI 旧提交）；恢复后：F-01 完成后跑 `install-verify-artifacts`/`verify-release-readiness` 核对 `license_sbom`；F-03/F-05/F-06 完成后审计候选资产集；F-07 核对发布说明诚实口径。
- **M（主线）**：**M-08 Linux spike/盘点已由本线交付**（静态；供主线首跑/适配）；**M-02 已由主线 B4-R3 刷新**（`e7249d7e`：grammar 69/17/11、groups 226、conformance 108+118=226、报告 commit 标 stale；M-01 待重生成）；M-07（证据脚本 `-ExpectCommit`/clean-tree 绑定）待主线；M-01（候选证据重生成）待候选冻结+窗口；M-03（Linux full：**GHA Linux full + spike/适配**）按本文件 §1 推进；M-04（ABI/C 互测）、M-05（H2/H3 夜间）、M-06（GL-11d 口径）待续；**B4-R3 已收口（`66f84b78` + `e7249d7e` + `45c11e59`），主线按 14:00 指令暂停、不自动开 B4-R4**。
- **L（Lead/用户）**：L-01 **已决策**（GHA Linux full + 主线 spike；本线已交 spike）；L-02 **进行中/已产出**（`independent-review` 报告；级别/处置由 Lead/用户定）；L-05 **已批准**（R-06 最小接入先做；Linux full/nightly/clean/rollback/arm64 分阶段）；L-03（GL-11d 真机/后置项口径）、L-04（发布检查表签核 owner）、L-06（环境提供）、L-07（证据重生成窗口/执行人）、L-08（`dist` 归属）、L-09（checklist 定稿）、L-10（破坏性故障注入窗口/P0/回滚定义）、L-11（arm64/target/§18.8 平台项范围）**待 Lead/用户**。**新增需决策（来自 spike）**：LLVM 版本选择（23.1.7 包 vs apt；建议 23.1.7 同版）；QEMU/OVMF 是否 v1 阻断；Linux full 是否含 fmt/clippy；`manc`/legacy 是否纳入；接受 DAP 107 为 Linux 预期排除；Linux `-g` 可复现扩展排期（记 L-12..L-17 候选，待 Lead 编号）。
- **E（环境/窗口）**：E-01..E-12 待提供/`ENV_BLOCKED`（真机/clean VM/Fedora/离线/arm64 等）；E-13（故障注入隔离环境）、E-14（证据重生成窗口）、E-15（独立评审资源；评审 AI 已派，环境待）待提供。**QEMU 本机可用（`C:\Program Files\qemu`）但本机无 Linux 宿主/WSL/Docker → Linux full 走 GHA**。

## 3. CI-R1..R11 分阶段（对齐 Lead 环境/CI 决定；`.github` 由主线/Lead 实施）

| 批次 | 内容 | 对应建议 | Owner | 前置/阻塞 |
|---|---|---|---|---|
| **第一批（最小、P0 相关；已落）** | `contract-all -CheckOnly`、`manual-verify`、`manual-tutorial-check`（`contract-ci.ps1`；BI 修后 `-StrictBi`）接入 `check.ps1`/CI；R-06 | R-06（AI-1 提案 `ci-integration-proposal-2026-12-22.md`；本线 CI-R6 相关） | 主线（`66f84b78`：check.ps1 新 blocking Step + ci.yml Windows step）+ AI-1（脚本）+ Lead | **已落 B4-R3（`66f84b78`）；全量门含新步骤 1749/0/6/146 行/996.5s + evidence OK；CI 实跑待回填**；Linux full 待 spike/适配 |
| **第二批（Linux full + nightly + 证据）** | ① Linux full job（`ubuntu-latest` + LLVM/QEMU + 工具 preflight + `cargo test --workspace --no-fail-fast` + ignored 复跑 + H1/H2 小档；A-02..A-06 适配后）；② nightly 证据 workflow（real-bench/H3/H2/elf-repro/linux-audit + 工件）；③ 候选证据重生成/证据进 CI；④ 轻量只读审计工件；⑤ provenance/commit 绑定 | CI-R3（Linux full）、CI-R1（nightly）、CI-R2（候选证据）、CI-R6（审计工件）、CI-R7（provenance）、CI-R8（`-ExpectCommit`） | 主线/Lead（workflow）；修复（F-05/F-06）；本线（spike/审计建议） | 本线 spike 已交；主线首跑/适配（A-02..A-06）；LLVM 版本选择；QEMU TCG 时长；`.github` 批准 |
| **第三批（干净环境/安装/平台）** | ① Inno/D61 升级/降级/回滚 + 离线 smoke（F-02 脚本后进 release）；② clean Windows runner/自托管或人工 playbook（F-04）；③ Windows arm64；④ target 包 §18.4b；⑤ Fedora/RHEL；⑥ release notes/口径（F-07） | CI-R4（升级回滚离线）、CI-R5（clean VM/Fedora）、CI-R9（arm64）、CI-R10（target 包）、CI-R11（发布说明/诚实检查）、CI-R5 相关 | 修复/发布线 + 主线 + Lead/用户 | 环境 `ENV_BLOCKED`（E-01..E-13）；L-10/L-11；F-02/F-04/F-07；自托管基础设施 |

> 本线不改 `.github/**`；R-06 当前由主线/Lead 落地（WIP）；本线在恢复后提供 spike 后首跑/审计/证据核验支持。

## 4. 依赖与恢复后顺序（晚上恢复）

1. **主线**：B4-R3 收口/暂停恢复 → R-06 落地；按 spike §3 实施 A-02..A-06（测试小改）；Linux full 首跑（GHA/独立环境）→ 回填失败/跳过；`-ExpectCommit`（M-07）。
2. **修复**：F-01（优先）→ 本线复核 `install-verify-artifacts`/`verify-release-readiness`；F-03/F-05/F-06 → 候选资产审计；F-02 → 故障注入执行（L-10/E-13）；F-07 发布说明。
3. **本线（恢复后）**：更新 `verify-release-readiness`/`verify-evidence-regen-plan`/`install-verify-artifacts`/`linux-verify-portability-scan` 快照；F 修复后复核；维护 `verify-evidence-package-index` 供 `independent-review`/Lead；按窗口复跑只读审计；`跳过`/预期 skip 审计；不抢门、不跑 cargo（除非 Lead 明确窗口/owner）。
4. **Lead/用户**：L-03/L-04/L-06..L-11 + spike 新增决策；独立评审级别/处置；CI 批次推进；暂停恢复安排。

## 5. 诚实边界

- 本文件是追踪/状态；**未宣称 Linux full 通过**（仅静态 spike）；未宣称 Gate-L 通过/1.0 完成/发布；未能跑/未提供环境保持未验/`ENV_BLOCKED`；GAP-03/07/25（P0）不得 waiver（当前仍 PARTIAL）。
- 本线仅新增/更新自有文件（`linux-test-portability-*`、`verify-*`、`parallel-verify-*`、`scripts/linux-verify-*`）；未改测试/核心/CI/共享/状态；`independent-review` 结论归其报告；`A-*`/CI 为建议，由主线/Lead 实施。
- **14:00 暂停**：本文件与 spike 为在途可提交边界；实跑/适配/CI 留待恢复后（见 §4）。

---

## 6. 恢复后更新（2026-12-22 17:2x；用户 17:20 恢复；task-7 继续）

- **本轮交付（Linux full v1 交接包）**：`linux-test-portability-patch-proposals-2026-12-22.md`（A-02..A-06 精确 before/after 补丁 + A-08/A-10/A-11/A-12 首跑验证项）、`ci-linux-full-job-draft-2026-12-22.yml`（GHA job 草案）、`scripts/linux-verify-preflight.sh`（工具 preflight + `--github-env` OVMF）、`scripts/linux-verify-skip-audit.sh`（跳过/覆盖审计）、`linux-test-portability-handoff-2026-12-22.md`（交接步骤/预期 skip/验收/决策）；**全部草案，未改测试/核心/CI，未在 Linux/GHA 实跑**。
- **F 追踪（17:22 只读复核；HEAD `d965d547`）**：F-01/F-03/F-05/F-06 **尚未落地**（`dist` 无修复提交，最近仍 290/287；`install-verify-artifacts` 对 `dist/out` 仍 8 findings、`dist/stage` 仍 3 findings；`license_sbom.mismatch=true`；`artifacts.sums_consistent=false/stale=true`）。F-01 优先（修复已恢复）；**修复提交后本线按窗口复跑** `install-verify-artifacts` + `verify-release-readiness` 核 `license_sbom`/`REL-01/02`，并更新事实索引。
- **F-01 已提交（17:5x）：`0ad68c9d`（修复 AI 463；SBOM/RPM/夹具/本地 stage 许可统一 MITNC-1.0）+ 证据 `docs/l6/repair-463-f01-release-license-mitnc-2026-12-22.md`、`repair-index-463-502.md`、acceptance §0.4**。**本线 17:57 复核（HEAD `cd285e26`；`*-postf01.json`）**：`license_sbom.mismatch=False`；`REL-01` 由 DEFECT → **EVIDENCE_PRESENT**（DEFECT 5→4；EVIDENCE_PRESENT 0→1）；`dist/stage` 的 license/SBOM MIT findings **清零**（残余 = manifest hash mismatch `LICENSE`/`sbom.spdx.json` + commit `9ccf705` → **F-03 重建**）；`dist/out` 旧 zip 仍 **8 findings**（旧 MIT/SBOM、sums、commit；归 F-03；`ManLang-Setup-0.1.0-x64.exe` 未列 sums）；`EV-SBOM-LICENSE` 仍 MISSING（待 F-03 重建后重生成）；`REL-02` 仍 DEFECT；F-02/F-04/F-05/F-06/F-07 仍待。**结论（事实）：F-01 修复已在源码+本地 stage 落地并有提交/证据；F-03 重建前 `dist/out` 仍不是有效候选资产集。F-01 关闭由 Lead/修复确认；F-03 保持开放直到重建+证据。**
- **M 追踪**：M-02 已落（`e7249d7e`：grammar 69/95、groups 226、tests 1749、conformance 108+118=226）；**M-01 仍未做** → readiness drift 10 条（grammar 69/95 vs 报告 65/77；conformance `4dd21e9`；real-bench/linux-audit `30c05ef6`；elf `cde047e`；h3/h2 日期；manifest commit `66f84b78` vs HEAD）；EV 计划 14 项 stale 12 + missing 2、drift 8（groups 已对齐）；M-08 本轮交补丁/GHA/preflight/skip-audit；M-07 待主线；M-03 待 GHA 首跑；M-04/M-05/M-06 待续。
- **CI**：R-06 已落 `66f84b78`（CI 实跑待回填；Windows job）；Linux full job 草案待 Lead/主线落（批次 2）；批次 3（clean/install/rollback/arm64/Fedora）仍待环境/决策。
- **独立评审**：`bf31096b` 已提交（评审报告/发现；结论/处置归评审员/Lead）；本线只提供事实索引（`verify-evidence-package-index-2026-12-22.md` 已加 17:22 快照），不代读/不代判。
- **L/E**：L-01（GHA Linux full + spike）、L-02（评审已派/已出报告）、L-05（CI 批准、R-06 已落）按 Lead；**新增待决**：LLVM 版本（23.1.7 tar vs apt）、`lld-link`/OVMF 是否 v1 阻断、GHA 触发/成本、`--nocapture`、H2/H3 是否 v1、legacy `manc`、DAP 107 预期排除、Linux fmt/clippy、Linux `-g` 可复现扩展（详见 handoff §4）；L-03/04/06..L-11 仍待；E-14（证据重生成窗口）为 M-01 前置；E-13/E-01.. 仍 `ENV_BLOCKED`。
- **未完成（恢复后继续）**：Linux/GHA 实跑（待主线落地 job；本机不可）；A-02..A-06 实施（主线测试范围）；F 修复提交后复核；M-01 证据重生成（待候选冻结/窗口）；独立评审后续事实补充；`conformance-report`/`real-bench` 等重生成。**未宣称 Linux full 通过 / Gate-L 通过 / 1.0 完成 / 发布。**
- **B4-R4 已提交 `afd2f32f` + 首跑修复 `d78d3c94`（Linux job 未绿/未进测试阶段，不计通过）**：A-02（`cli.rs`）、A-03/A-04/A-06（`checks.rs`）与 `.github/workflows/ci.yml` 新增 `linux-full` job（+131 行；方案 B、`continue-on-error: true` 观察期、内联 preflight、默认 capture + `grep -c 跳过`、ignored QEMU+H1、artifact）；Windows 门 1749/0/6/146 行/912.6s。**Linux 首跑（`d78d3c94` 回填）未进测试阶段**：preflight 缺 `qemu-system-riscv64/riscv32`（Ubuntu 24.04 需 `qemu-system-riscv` 包；已修 apt 追加）；**新 run 待回填**。本线交接包可作对照/首跑审计；3 点建议（skip 可见性：默认 capture 下 `grep 跳过`≈0 → `--nocapture` 或覆盖差额；记录 UEFI expected skip + env 回退；观察期绿后经 Lead/评审再移除 continue-on-error）已写入 handoff §1.5；工具包修正已同步（含 `qemu-system-riscv`）。**F 仍开放**（用户 17:48 确认修复 AI 正在修 F-01；本线 17:22 审计 `license_sbom.mismatch=true`；**待修复提交后按窗口复跑审计，F-01/F-03 保持开放直到提交+证据**）。
- **独立评审 L2 事实（引自 `independent-review-*`/HANDOFF；非本线结论）**：`bf31096b` 报告结论 `NOT PASSED / NOT READY TO RELEASE`；13 项发现（P0×3：GAP-03/07/25 未关、29/29 故障注入未执行；P1×6 含证据过期/Linux full/真机环境/F-01/F-03/L2 限制；P2×4）；0 项关闭；task-9 响应矩阵/复评进行中；IR-14 HANDOFF 去重已由 Lead 完成（`a98a3839`）。本线仅做事实索引。
