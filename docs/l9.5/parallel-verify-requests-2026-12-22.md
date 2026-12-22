# 并行 AI-2 `verify-release` 请求 / 环境阻塞清单（2026-12-22 首期）

> 角色：并行 AI-2 `verify-release`（task-2：GL-09/10/11d + CI/Linux/干净 VM/安装/发布证据线）。
> 本文件只列**需要他人改动/决策/环境**的事项；本线不自行修改 `crates/**`、`dist/**`、`.github/**`、`status/**`、`设计文档/**`、`规划清单/**`、`docs/l7/acceptance-18.8.md`、主线 `mainline-*`/`gap-*`、`KNOWN_PITFALLS.md`、已有脚本。
> 证据来源：`docs/l9.5/verify-release-readiness-2026-12-22.json`（31 项审计）、`docs/l9.5/verify-install-artifacts-2026-12-22.json`、`docs/l9.5/verify-install-artifacts-stage-2026-12-22.json`、`docs/l9.5/gl-09-10-11d-verify-plan-2026-12-22.md`。
> 审计快照：HEAD `30b947d8`，2026-12-22 13:04，**B4-R1 已收口（13:02:50；`0f19c1d7` + `10600767`）、B4-R2 开始前窗口只读**（`window.gate_running=false`；`lock_present=true` 为本线提交锁）；本线未跑 cargo/构建/QEMU/VM/安装器/真机；Lead 已确认提交窗口，本线只提交自有文件。
> 口径：**Gate-L 未过；无发布**；以下均为请求/缺口，不是已成事实或通过声明；由 Lead 统一裁决/转派/集成。

## 0. 一页摘要

| 编号 | 请求 | 对象 | 是否 Gate-L 阻塞 | 优先级 |
|---|---|---|---|---|
| F-01 | SBOM/许可元数据仍写 MIT（仓库 LICENSE=MITNC-1.0）；旧 stage/旧 zip 许可为 MIT | 修复 AI/发布线（`dist/**`） | 是（发布/COMMON-01 证据） | 高（可立即修） |
| F-02 | 升级/回滚/离线 smoke、Inno 升级 smoke、P0 故障注入缺失 | 修复 AI/发布线（`dist/**`）+ Lead 批准 CI | 是（GL-10 S-4/S-5、§18.8） | 高 |
| F-03 | 本地 `dist/out` 与本地 `SHA256SUMS` 不一致且过期；需候选 commit 资产集 | 修复 AI/发布线 + Lead 触发 | 是（干净 VM 前提） | 高 |
| F-04 | 干净 VM/Fedora 实跑后回填 `acceptance-18.8`（当前为 2026-12-20 记录） | 修复 AI/Lead | 是（§18.8 收口） | 中（环境就绪后） |
| M-01 | 候选 commit 重生成证据（conformance/real-bench/H3/H2/elf-repro/linux-audit） | 主线（+ Lead 触发） | 是（GL-09/10/11d 证据） | 高（候选发布前） |
| M-02 | `status/manifest.json` 过期字段（grammar 64/26、groups 211、报告 commit）与报告不一致 | 主线 | 是（元数据一致性） | 高（可随轮刷新） |
| M-03 | Linux 宿主原生全量（测试驱动移植或 Linux runner） | 主线 + Lead 决策 | 是（GAP-25 P0 / §18.8） | 高（需决策） |
| M-04 | ABI golden 快照/版本化结构体/Man↔C 互测（GAP-10） | 主线 | 是（GL-09 G9-e/GL-10 S-2） | 中 |
| M-05 | H2 连续夜间/H3 过夜 8h soak | 主线 + 环境/CI | 是（GAP-25/GL-11d 余项） | 中 |
| M-06 | GL-11d 真机/驱动/Pure 与 Gate-L 收口口径 | 主线 + Lead | 是（GL-11d 如实关闭） | 高（口径） |
| L-01 | 决策：OQ-U-01 与 Linux 全量测试如何满足（P0 不得 waiver） | Lead/用户 | 是 | 高 |
| L-02 | 决策/安排：独立评审（R21–B4/候选 commit、审计级、评审员） | Lead/用户 | 是（GAP-31/GL-09） | 高 |
| L-03 | 决策：GL-11d 真机/后置项在 Gate-L 收口的如实记录口径 | Lead/用户 | 是（防误写通过） | 高 |
| L-04 | 决策：发布检查表 / P0 损失签核 owner 与形式 | Lead/用户 | 是（GL-10 S-5） | 中 |
| L-05 | 决策：CI 增项（nightly/Linux 全量/干净环境/Fedora/回滚/arm64） | Lead/用户 | 是（CI 覆盖证据） | 中 |
| L-06 | 环境提供：E-01..E-10（见 §3） | Lead/用户 | 是（环境类全部未验） | 高（阻塞面最大） |

> 本线首期已交付：只读审计脚本 2 个 + JSON 3 份 + 矩阵/计划 + clean-VM playbook + 本请求清单；未改任何他人文件；是否已 commit/push 以 Lead 窗口与最终汇报为准。

## 1. 发布线 / 修复 AI 请求（`dist/**`，dist 不在本线写范围）

### F-01（高，可立即修）SBOM / 许可元数据与 D92 MITNC-1.0 不一致

- **证据**（`verify-release-readiness-2026-12-22.json` → `license_sbom`；`verify-install-artifacts*.json`）：
  - 仓库 `LICENSE`：`SPDX-License-Identifier: LicenseRef-MITNC-1.0`（MIT + NO CLAUDE）。
  - `dist/sbom.ps1`：`licenseConcluded = 'MIT'`、`licenseDeclared = 'MIT'`、注释「LICENSE is MIT」。
  - `dist/linux/make-rpm.py`：`License: MIT`。
  - `dist/stage/LICENSE`：旧 `MIT License`（1082 B）；`dist/stage/sbom.spdx.json` packages `licenseConcluded/licenseDeclared = MIT`。
  - `dist/out` 旧 full/portable zip：zip 内 `LICENSE` 为旧 MIT、`sbom.spdx.json` 声明 MIT。
  - `dist/windows/install-smoke.ps1:57` 夹具写 `Set-Content ... 'LICENSE' -Value 'MIT'`（测试夹具也需同步，否则新断言会误报旧值）。
- **需要动作**：更新 `dist/sbom.ps1`（SPDX 用 `LicenseRef-MITNC-1.0` 或按仓库口径；`licenseDeclared` 与 LICENSE 一致）、`dist/linux/make-rpm.py`（`License: MITNC-1.0` 或仓库口径）、`dist/stage` 与夹具；在打包/SBOM/release sanity 加**一致性断言**（SBOM/License 与仓库 `LICENSE` 必须一致）；在候选 commit 重生成产物/SBOM/`SHA256SUMS`；同步 `docs/l7/acceptance-18.8.md` #14/#13 措辞与 `COMMON-01` 证据。
- **影响**：新 full zip 会复制新 LICENSE 但 SBOM 仍声明 MIT；rpm 元数据仍是 MIT；旧阶段包整包旧 MIT；与 D92 及 COMMON-01（许可证/可信/可自持）不一致；干净 VM/发布物验证若检查 SBOM 会直接失败。
- **本线已提供检查**：`scripts/install-verify-artifacts.ps1` 会报 `sbom-license-mismatch` / `license-mismatch`；修复后可用它回归（`-Strict` 期望 exit 0）。

### F-02（高）升级/回滚/离线 smoke、Inno 升级、P0 故障注入缺失

- **证据**（审计 `install_coverage` / `REL-04` / `GL10-S5` / `GL11D-08`）：
  - 现有升级覆盖：仅 D61 `dist/windows/install-smoke.ps1` 与 `dist/linux/install-smoke.sh` 的 `-Force/--force` 清旧 manifest 文件；**Inno `inno-smoke.ps1` 无 upgrade/rollback`；`dist/linux/install-smoke.sh` 与 `dist/windows/install-smoke.ps1` 无 rollback/downgrade/offline 关键词；`.github/workflows/release.yml` 与 `ci.yml` 无 upgrade/rollback/offline 步骤。
  - 无故障注入：制品损坏/截断、SHA256SUMS 不匹配拒绝、安装中断、回滚失败、离线启动失败均无用例。
  - `docs/l7/stability-gate-plan.md` S-4/S-5 明确要求「升级/降级/回滚 smoke」「故障注入负例」，目前仅计划。
- **需要动作**（`dist/**` + Lead 批准 `.github`）：
  1. `inno-smoke.ps1` 增加升级用例（旧 full 安装器 → 新 full 安装器覆盖；验证版本/commit 更新、旧载荷清理、旧 manifest 之外文件清理、零残留卸载）；降级/回滚用例（新 → 旧安装器；或按"回滚=重装上一候选 build"定义）。
  2. `install-smoke.ps1`/`install-smoke.sh` 增 rollback/downgrade/offline 步骤与断言；`install-verify-artifacts.ps1` 已在 clean-VM 前做资产完整性（可复用）。
  3. P0 故障注入脚本（`dist`/`scripts`）：损坏 zip/deb/rpm → `SHA256SUMS` 校验拒绝；manifest commit 不符拒绝；安装中断后重装/卸载可恢复；离线安装/离线启动 smoke；记录"数据损坏/静默错值/无法启动/无法回滚"证据。
  4. 接入 release/CI（需 Lead 批准；`.github` 不在本线写范围）。
- **本线可配合**：用 `scripts/install-verify-artifacts.ps1` 校验新资产；playbook §6 已列故障注入场景与判定。

### F-03（高）本地 `dist/out` 与本地 `SHA256SUMS` 不一致且过期

- **证据**（`verify-install-artifacts-2026-12-22.json`，8 findings）：
  - `dist/out`：full zip 149,038,027 B（2026-12-12，manifest commit `47dc7a0`，449 条目/448 文件，`portable-zip-full`，LLVM 23.1.7）；portable 922,473 B（`9ccf705`）；deb 857,242 B（旧 slim）；Inno 2,772,637 B（旧 slim）；`SHA256SUMS` 324 B/3 行（2026-12-19 release 资产摘要）。
  - 本地 `SHA256SUMS` 声明的 full（`ac758e5f…`）与 portable（`baee3aba…`）与本地文件实际 hash 不符；Inno 未列入；deb 相符（`ce80dae4…`）。
  - zip 内禁用内容（`.git`/编辑器/UI/Pure）=0；manifest 每文件 sha256 机制存在。
- **需要动作**：候选 commit 用 `dist/package.ps1 -Full -LlvmBin <LLVM_BIN> -Commit <sha>` 重建 full 产物并生成匹配 `SHA256SUMS`；清理/归档旧 `dist/out`；clean-VM 验收统一用 **CI dev-latest 同候选 commit** 资产（记录 release run id + commit + 各 asset digest），不要用本地旧产物。
- **本线已提供检查**：playbook §0 要求先跑 `install-verify-artifacts.ps1 -ArtifactsDir <assets> -ExpectCommit <sha>` 且 verdict=OK 才进入 VM 验收。

### F-04（中，环境就绪后）`docs/l7/acceptance-18.8.md` 回填

- 当前 `acceptance-18.8.md` 记录到 2026-12-20（修复 AI 412–433 复核），§1 表中 #1/#2/#3/#4/#6/#11/#16 等仍 PARTIAL/SKIP，§3 开放项（干净 Windows VM、Fedora/RHEL 实机、干净 Linux VM、离线、Windows arm64、target 包 §18.4b）未变。
- 干净 VM/Fedora/离线/回滚实跑后应回填：环境快照、资产来源（commit/run/digest）、命令/exit code/输出、结论、证据路径；并把 286/287/290 的 full 形态与当前 LICENSE/SBOM 对齐（不要留与现状矛盾的旧描述）。
- **本线**：playbook 提供逐项步骤与记录字段；不写 `docs/l7/acceptance-18.8.md`（不在本线范围）。

## 2. 主线请求（`crates/**`、测试/脚本、`status/**`、主线文档）

### M-01（高）候选 commit 证据重生成清单

- **问题**（审计 `GL11D-06`/`REL-06`；drift 11 条）：`conformance-report`（commit `4dd21e9`，2026-12-20T21:57）、`real-bench-report`/`real-bench-report-release`（`git_head 30c05ef6`，2026-12-21T00:30）、`linux-host-audit`（`30c05ef6`，2026-12-21T01:16）、`linux-elf-repro`（`cde047e`，2026-12-15）、`h3-soak`（2026-12-21）、`h2-nightly`（2026-12-20）**均早于当前 HEAD `30b947d8`（2026-12-22；B4-R1 收口 `10600767`）**；B3-R1–R21 与 B4-R1 已大改 lowering/验证/lexer/性能，旧证据不能代表当前树。
- **需要动作**（候选发布前，门后窗口 + 锁；属 cargo/构建类，本线不自行跑）：
  1. 在候选 commit 重生成：`conformance-report.json`（完整 conformance + 六/十路差分 + 探针 + 文法）、`real-bench-report*.json`（debug+release，release 编译器）、`linux-elf-repro.json`（两次 clean build）、`linux-host-audit.json`、`h3-soak-report*.json`（短跑 + 过夜 `-Hours 8`）、`h2-nightly-*.json`（多批）、`evidence-counts.json`。
  2. 报告写入候选 commit 与生成时间；发布检查表加断言：`report.commit/git_head == 候选 commit`。
  3. 可选：在 CI Windows oracle job 增加 real-bench/H3 soak 工件（见 L-05）。
- **本线**：可先出"重生成清单/校验脚本"（只读断言报告 commit/字段齐全）；重跑本身需门后窗口，向 Lead 申请。

### M-02（高，可随轮刷新）`status/manifest.json` 过期字段

- **证据**（审计 `REL-06`；`status/manifest.json` HEAD 提交版 vs `conformance-report.json`）：
  - `grammar_contract.rules=64` / `samples_count=26` vs `conformance-report` `grammar_contract.rules=65` / `samples=77`（另有 `conformance-groups.json` 9 类 226 例）。
  - `conformance_groups.total=211` vs 报告 `conformance_groups.total=226`。
  - `linux_elf_repro` 指向旧 commit `cde047e` 的 hash/size。
  - `manifest.commit=0f19c1d7` 为最近代码提交（HEAD `30b947d8` 为 Lead 团队文档提交；状态/文档提交滞后属正常），但候选发布前需与候选 commit 对齐；`updated_at`/`mainline_round` 亦为主线轮次时间（当前 `B4-R2/40`、`tests=1747`，以 manifest 为准）。
- **需要动作**：主线在轮/候选收口刷新 manifest 的 grammar/groups/elf/report 字段（或统一由 evidence-counts/生成脚本派生）；避免"清单说 64/211、报告说 65/226"的发布证据矛盾。**本线不改 `status/**`**。

### M-03（高，需 Lead 决策）Linux 宿主原生全量

- **证据**（`linux-host-audit.json`、`REL-03`、`GL11D-07`）：`cargo test --workspace` 唯一位置在 `ci.yml:159`，`if: runner.os == 'Windows'`（OQ-U-01：Windows PE + QEMU x86_64 + DAP/lanc test 等假设）；Linux job 仅 fmt+build+CLI/build smoke；本机 WSL 不可用（`wsl -l -q` exit 1）、Docker 不可用；`cfg(windows)=85` vs `cfg(unix)=2`。
- **缺口性质**：GL-01 安装验收含「Linux 全量测试」，GAP-25 余项含「Linux 宿主原生全量」，GL-11e 含「CI/Linux 全量」；**GAP-25 为 P0 不得 waiver**。历史上 OQ-U-01 把移植测试驱动记为 1.x，但 D88/D103 已把 GAP-25/真机/Linux 全量纳入当前 1.0 → 需 Lead/用户明确口径与立项。
- **选项**（请求 Lead 决策，见 L-01）：① 移植测试驱动（host triple / PE–ELF 参数化、QEMU/PE 依赖抽象）后在 Linux runner 跑原生全量；② 提供 Linux 宿主（WSL2/物理机/VM）并处理驱动假设；③ 拆出 Linux 适用的子集并明确"非全量"不计入 P0 关闭——但注意 P0 不得 waiver 的规则。**本线不写 crates/测试**。

### M-04（中）ABI/布局稳定与 C 互测（GAP-10/GL-10 S-2）

- 现状：`crates/l-types/tests/layout.rs` 等 + conformance abi 组 4 例；无 ABI golden 快照/版本化结构体/Man↔C 双向互测（审计 `GL09-06`/`GL10-S2`、`abi_golden_snapshot_hits=0`）；GAP-10/20 `OPEN`。
- 需要：golden 布局快照（尺寸/对齐/偏移冻结；`repr(C)`/packed/align 负例）；版本化结构体规则；C 互测套件（编译 C + Man 双向调用/回调/对齐）；PlatformSpec 载体（与 GL-08 联动）。属 `crates/**`/设计 → 报主线/Lead 排期。

### M-05（中）H2 连续夜间 / H3 过夜 8h

- 现状：`h2-nightly-2026-12-20.json` 单批 30 例（新种子基 `2026122001`；H1 2000；smoke 80k；总 642.3s）；`h3-soak-report*.json` scale1×5（32.14s）+ scale2×3（33.29s），`hours_requested=0`；CI 无 `schedule`。
- 需要：过夜 `-Hours 8`（或至少数小时）H3 soak；H2 连续多晚（多批随机种子）；记录漂移/RSS/失败；若进 CI 需 nightly（L-05，`.github` 由主线/Lead 改）；本线可在门后窗口/夜间协助执行与归档（先报 Lead 窗口）。

### M-06（高，口径）GL-11d 真机/驱动/Pure 与 Gate-L 收口

- 现状：`GAP-31=OPEN`；真机（x86_64+UEFI、Cortex-M/SBC）、SMP/DMA/IOMMU、真实驱动/内核/Pure dogfood 均无证据；driver/Pure 按 D72 排在 Gate-E→Gate-S 后。
- 请求：Lead 在 Gate-L 收口/状态文档中**如实**写明：GL-11d 的硬件/后置环项未在 Gate-L 内完成，属后续环依赖；**不得**把 Gate-L 通过（如未来通过）等同于"真机/驱动全验"；同时给硬件（E-07/E-08/E-09）与排期口径（L-03）。

## 3. 环境阻塞清单（需 Lead/用户提供；本线未跑任何环境类验收）

> 只读探测（审计 `environment`）：`wsl_command=true` / `wsl_usable=false`（`wsl -l -q` exit 1，未安装/未启用发行版）；`docker_command=false`；`gh_cli=false`；`qemu_x86_64=true`；Alpine ISO/boot 存在；musl `lanc` 存在；Inno ISCC 存在；VBoxManage/vmrun/qemu-img 缺失；无真机/板卡；无干净 VM；无网络隔离。
> QEMU+Alpine 可跑既有 `linux-smoke.ps1`/`linux-install-smoke.ps1`（快速烟测），**但不等于**干净 VM/Linux 全量/真机；本轮未运行（窗口未跑 QEMU/构建），如需运行请给窗口。

| 编号 | 条件 | 需要什么（具体） | 用途 | 验收目标 |
|---|---|---|---|---|
| E-01 | 干净 Windows x64 VM | Win10 22H2/Win11 23H2+，普通非管理员用户；无 Rust/LLVM/VS/Git；快照可回滚；可下载 dev-latest 资产（或预置） | §18.8 #1/#2/#3/#16；GL-10 S-4；GL-11D-08 | 双击安装无 UAC；`%LOCALAPPDATA%\Programs\Man`；`--version` 含 commit+LLVM 23.1.7；`doctor` 0/0；`new/check/build/run`；LSP initialize；卸载零残留/PATH 恢复；升级/降级/回滚；离线 |
| E-02 | Fedora/RHEL VM | Fedora latest 或 RHEL 9/10 minimal；真实 dnf/rpm/SELinux | §18.8 #6；GL-11D-08 | `sha256sum -c`；`dnf install ./man-lang-*.rpm`（真实依赖解析/SELinux）；干净 env doctor 0/0/hello；`dnf remove` 零残留；升级/回滚 |
| E-03 | 干净 Linux VM | Debian 12 / Ubuntu 24.04 minimal；无 Rust/LLVM/GCC | §18.8 #5/#8；GL-11D-08 | full tar `install.sh --prefix` 非 root 装/卸；full deb `dpkg -i`/`-r`；干净 env doctor/hello；离线；升级/回滚 |
| E-04 | Linux 全量测试宿主 | Linux x64 + Rust 1.100.1 + LLVM 23.1.7 + clang/lld（+ QEMU）；或可用 WSL2 Ubuntu | GL-11D-07；GAP-25；§18.8「Linux 全量测试」 | 原生 `cargo test --workspace` 全绿（先解决测试驱动 Windows PE 假设，见 L-01） |
| E-05 | Windows arm64 宿主/runner | Windows 11 ARM64；Rust/LLVM arm64 或交叉 | §18.8 #4；CI 矩阵 | `doctor`/hello（host triple/CRT 需先处理，§18.4b） |
| E-06 | 离线/网络隔离环境 | VM 断网或防火墙隔离；资产预置 | §18.8 #11；GL-10 S-4 | 离线 `--version/doctor/new/check/build/run`；`target add --file`；无隐藏外连/遥测；离线安装 |
| E-07 | x86_64 真机 + UEFI 裸机 | 可串口/远程上电的 x86_64 UEFI 机；记录固件/硬件清单 | GL-11D-01；GAP-31 | 真机启动/UEFI 引导/长稳；串口日志；非 QEMU |
| E-08 | Cortex-M 开发板 + SBC（RISC-V/ARM） | 板卡、调试器/串口、BSP | GL-11D-02；GL-11D-04（后置） | 固件/BSP/驱动实机运行（post-Gate-E；D58 顺序） |
| E-09 | SMP/多核/DMA/IOMMU 环境 | SMP QEMU 或真机；IOMMU（仿真/硬件） | GL-11D-03；GL-11f | SMP 启动/锁/litmus/超时取消；DMA/IOMMU；需 OQ-U-08 裁决 |
| E-10 | 多机/多核性能环境 | ≥2 台宿主（Linux 优先）+ 多核；大负载数据 | GL-11D-05；GAP-13 | 多机/多核/Linux 宿主真实负载 + RSS + 统计显著性；大负载 |
| E-11 | CI/release live 访问 | `gh` CLI + token（或 GitHub API 凭据） | GL-11D-06；REL-03/REL-06 | 核验候选 commit 的 CI/release 实跑、dev-latest 资产 digest 与 sums、run id；本机无 gh/token |
| E-12 | target 包 §18.4b | 目标 CRT/target 包设计/代码 + 目标机 | §18.8 #15；GL-11D | 20–150MB target 包产出 + 目标机运行（当前未交付） |

> 取证规范：`docs/l9.5/verify-clean-vm-playbook-2026-12-22.md`。**未跑的环境不写通过**；runner smoke ≠ 干净 VM；QEMU ≠ 真机；`rpm --root --nodeps` ≠ Fedora dnf；Alpine 快速烟测 ≠ Linux 全量。

## 4. Lead/用户决策请求

- **L-01（高）OQ-U-01 / Linux 全量测试**：D88/D103 把 GAP-25/真机/Linux 全量纳入当前 1.0，而 OQ-U-01 历史决定测试驱动为 Windows oracle；GAP-25 为 P0 不得 waiver。请裁决：移植测试驱动并上 Linux runner / 提供 Linux 宿主 / 其它满足路径；并定 owner/排期。本线可提供事实与后续验证（不写 crates/测试）。
- **L-02（高）独立评审**：当前仅 R1–R20 单评审员只读审查（非审计级）；请定：候选 commit 独立评审的范围（代码 diff + 证据 + 关键边界）、审计级判据、评审员来源/独立性、是否外部评审、交付物与时间；`GAP-31`/GL-09 独立验证需此证据。本线可起草评审 checklist/复现步骤。
- **L-03（高）GL-11d 真机/post-Gate-E 口径**：真机、Cortex-M/SBC、SMP/DMA/IOMMU、真实驱动/Pure dogfood 无法在 Gate-L 内全部完成（D72）；请在 Gate-L 收口/状态/发布说明中明确：这些是后续环依赖（或给出真实硬件与排期），**不要**把"语言核心通过"写成"GL-11d 全验/真机完成"；`GATE-L` 结论与 `release_gate_ready` 保持 false。
- **L-04（中）发布检查表/P0 损失签核**：请定 owner 与形式（`release-*` 文件？Lead 文档？），并批准本线 Phase 2 起草"当前 1.0 范围发布前检查表 + P0 故障注入用例"；S-5/§18.8 收口需要。
- **L-05（中）CI 增项**：nightly（H2/H3/soak + 证据工件）、Linux 全量路线、干净环境/Fedora/回滚/arm64 是否/何时进 CI；`.github` 仅主线/Lead 可改；请定取舍与 owner。
- **L-06（高）环境提供**：E-01..E-10 由用户/Lead 提供或明确"本阶段不做、如实列后续"；不提供则 §18.8/GL-11d 相关项只能保持未验。
- **L-07（可选）证据重生成触发**：M-01 需在候选 commit + 门后窗口执行（cargo/构建）；请定触发时点/由谁执行（主线/修复 AI/本线在窗口内）；本线可先出清单/只读校验脚本。
- **L-08（可选）`dist/**` 归属**：F-01..F-04 由修复 AI 还是主线/发布线执行；本线不写 `dist/**`。

## 5. 本线明确不做 / 边界

- 不修改 `crates/**`、测试、`dist/**`、`.github/**`、`status/**`、`KNOWN_PITFALLS.md`、`AGENTS.md`/`HANDOFF.md`、`规划清单/**`、`设计文档/**`、`docs/l7/**`、主线 `mainline-*`/`gap-*`、`docs/l9.5/evidence-counts.json`、他人 WIP。
- 不跑 `cargo`/`check.cmd`/构建/全量门/QEMU/VM/安装器/真机（门中只读；后续定向命令先报 Lead 窗口并抢锁）。
- 不 commit/push 直至 Lead 确认窗口；只 `git add` 本线明确文件；不 force/reset/clean；不夹带他人 WIP；不杀他人进程。
- 不宣称 Gate-L 通过 / 1.0 完成 / 发布；未跑环境不写通过；数字来自文件/脚本，不手写当前测试/诊断数字。

## 6. 本线首期产物（供 Lead 集成/验收）

- `docs/l9.5/gl-09-10-11d-verify-plan-2026-12-22.md`（矩阵+计划+缺口+环境）
- `scripts/verify-release-readiness.ps1` + `docs/l9.5/verify-release-readiness-2026-12-22.json`（31 项只读审计）
- `scripts/install-verify-artifacts.ps1` + `docs/l9.5/verify-install-artifacts-2026-12-22.json`（`dist/out`）+ `docs/l9.5/verify-install-artifacts-stage-2026-12-22.json`（`dist/stage`）
- `docs/l9.5/verify-clean-vm-playbook-2026-12-22.md`（干净 VM/Fedora/离线/升级回滚验收清单）
- 本文件（请求/环境阻塞清单）

> 提交/推送：Lead 已确认窗口（B4-R1 门结束 13:02:50、锁空闲）；本线只 add/commit 上述自有文件（不含 `status/**`/共享文档/主线 WIP/AI-1 WIP）；hash 见最终汇报/提交记录。若后续需再刷新本文件/JSON，另起小提交并由 Lead 确认窗口。

---

## 7. 二期更新（2026-12-22；F/M/L/E 追踪）

> 首期已验收（`be3de1cb`；Lead 验收记录 `c8a26ab8`）。**F-01..F-04 → 修复（待用户放行）；M-01..M-06 → 主线后续轮/收口；L-01..L-06 → 待用户决策；E-01..E-12 → 待环境**（见 `HANDOFF.md`、`规划清单/Man语言-待修清单.md`）。本文件编号继续有效；二期**不重复首期矩阵**，只更新状态/新增请求。
> 二期交付物（发布前检查表、故障注入草案+用例 JSON、独立评审计划、CI 缺口建议、证据重生成计划+JSON）与**新增请求 F-05..F-07 / M-07..M-08 / L-09..L-11 / E-13..E-15** 的映射、依赖、关闭判据见 `docs/l9.5/parallel-verify-requests-p2-2026-12-22.md`。
