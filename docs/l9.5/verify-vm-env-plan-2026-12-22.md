# VM / clean-env 验证矩阵与可行落地（task-12；2026-12-22；**VM 可用，但标 VM≠真机**）

> 角色：并行 AI-2 `verify-release`（task-12）。用户 2026-12-22 问「环境问题 VM 虚拟机行不行」；Lead 决策：**VM 可用于 clean OS / 安装 / 升级 / 回滚 / 离线 / Linux full，但必须标 VM/虚拟，不冒充真机/物理 UEFI/板卡/NPU**。本文件给矩阵、可行落地、资源请求、待决项。
> 边界：**未跑 cargo/check/构建/全量门**；未改 CI/核心/共享；**未下载镜像**；QEMU 最小探针仅在 Lead 批准窗口用既有本地 Alpine 资产执行（见 `verify-vm-minimal-probe-2026-12-22.md`）；**未宣称 Gate-L/Linux full/1.0/发布/真机/IR 关闭**；不替 independent 下结论；**18:17 用户暂停**（重启启用 Hyper-V/WSL）——本文件为在途可提交边界。
> 配套：`verify-vm-env-audit-2026-12-22.json`（环境只读审计）、`verify-vm-minimal-probe-2026-12-22.md/.json/.log`、`verify-clean-vm-playbook-2026-12-22.md`（验收步骤模板）、`verify-evidence-package-index-2026-12-22.md`、`parallel-verify-requests-p4-2026-12-22.md`。

## 0. VM 口径（先定，写入所有证据标签）

| 环境 | 标签（必须写） | 可替代什么 | **不能**替代/证明什么 |
|---|---|---|---|
| GitHub-hosted runner（`windows-latest`/`ubuntu-latest`/`ubuntu-24.04-arm`） | **GitHub-hosted VM / clean runner（Azure VM，非物理；runner 预装工具；ephemeral；脚本化）** | 脚本化 clean-ish 安装/卸载/升级/回滚/离线（需 CI 步骤）；Linux full（GHA VM）；arm64 Linux（VM） | 物理机/真机；物理 UEFI/Secure Boot；交互 UAC/双击；Fedora/RHEL 真机；物理 air-gap；性能/RSS 真机口径 |
| 本地 QEMU Linux VM（Alpine，既有资产；TCG） | **QEMU VM（Alpine live，musl，TCG，`-nic none`）** | VM 可行性；无宿主工具链干净访客基线；Alpine/musl/portable 级 install.sh 烟测（既有脚本）；VM 层离线隔离 | glibc full tar/deb/rpm 安装；clean Linux full；Fedora/RHEL；真机；物理 UEFI/板卡；Linux full cargo 测试 |
| 本地 QEMU glibc Linux VM（Debian/Ubuntu/Fedora/Rocky cloud image） | **QEMU VM（glibc 发行版，cloud image，TCG/WHPX）** | clean Linux full/deb/rpm 安装/升级/回滚/离线（VM `-nic none` 隔离） | 真机；物理 air-gap；Fedora/RHEL 真机；交互/桌面安装器（无 GUI）；性能真机口径 |
| 本地 Windows VM（Hyper-V/QEMU + Windows ISO/许可） | **VM（Windows guest，虚拟固件）** | 交互 UAC/双击/升级/回滚人工观察（若用户提供 ISO/许可并启用虚拟化） | 真机/物理 UEFI/板卡；当前 ENV_BLOCKED（无 ISO/许可；Hyper-V/WSL Disabled；QEMU TCG 慢，WHPX 待启用） |
| GHA container（`fedora`/`rocky`/`alma`） | **容器（非 VM；共享内核；用户态 clean）** | Fedora/RHEL 系 rpm/dnf 安装/卸载/升级/回滚（用户态） | 完整 OS/内核/systemd 集成；真机；RHEL 订阅/认证（真 RHEL 需订阅）；物理 air-gap |
| 真机/物理 UEFI/板卡/NPU/物理 air-gap | **真机/物理** | — | **仍 ENV_BLOCKED（不可用 VM 替代）**；VM 证据不得写"真机" |

## 1. 环境事实快照（18:18 只读审计；`verify-vm-env-audit-2026-12-22.json`；HEAD `2b11e209`）

- **宿主**：Windows 11 专业版 10.0.26300 x64；32GB RAM（10.5GB free）；16 逻辑核；C 盘 1235.6GB free；**当前非管理员**。
- **虚拟化**：`HypervisorPlatform`/`Microsoft-Hyper-V-All`/`VirtualMachinePlatform`/`WSL` 功能均 **Disabled**（需 admin+重启；用户 18:17 暂停去重启启用 Hyper-V/WSL，**重启后需重新审计**）；Hyper-V 服务（vmms/vmcompute）absent；WSL 未安装发行版。QEMU 9.2.94 编入 `tcg` + `whpx`（**编入 ≠ 可用**；WHPX 需 HypervisorPlatform 启用；TCG 已实测可跑）。
- **既有本地 VM 资产（不下载）**：`%TEMP%\alpine-virt.iso`（65MB）+ `%TEMP%\alpine-boot\boot\{vmlinuz-virt,initramfs-virt,modloop-virt}`；musl 静态 lanc（`target\x86_64-unknown-linux-musl\release\lanc`，2026-12-15 构建）；既有脚本 `scripts/linux-smoke.ps1`、`linux-install-smoke.ps1`、`linux-package-smoke.ps1`（Alpine + musl/portable/install.sh 路线；脚本内含全局 qemu 清理与 host HTTP，需独占窗口；不能跑 glibc full）。
- **无** Windows ISO/许可；**无** Debian/Ubuntu/Fedora/Rocky cloud image（需下载+同意）；**无 gh/token** → 本机读不到 CI run 日志/工件，只能读文档/主线程回填。
- **GHA 现状（只读 `.github/workflows`）**：`release.yml`（push main 路径过滤 + dispatch；`linux-full` on ubuntu-latest：full tar sanity / deb install+clean-env doctor/hello+uninstall / rpm payload+`--root` install+erase；`windows-full` on windows-latest：`inno-smoke -Full`（bundled LLVM/CRT + clean-PATH doctor/hello + zero-residue uninstall）+ full zip clean-PATH sanity）；`ci.yml`（push/PR；matrix `windows-latest, ubuntu-latest, ubuntu-24.04-arm`；`linux-full` job 观察期）。**这些都是 GitHub-hosted VM（Azure）脚本化验证**——可标 clean-runner VM，不冒充实机；不覆盖交互 UAC/物理 UEFI/Fedora-RHEL/物理 air-gap。
- **修复/证据现状**：F-01 `0ad68c9d`、F-07 `3a46d68e`、F-05/F-06 `20b3299e`、DAP `d34a9985`、F-02 第一片 `c79e4db3`（D61 安装器 fail-closed/manifest 驱动/升级-降级-回滚/故障注入 smoke，本机夹具 PASS；余项：Inno 升级/回滚、离线、Linux deb/rpm/tar 升级/回滚、断电/磁盘/权限、clean VM）；**F-03 候选资产重建、F-04 环境回填待做**；Linux 首跑 `51025163299` preflight 失败（缺 `qemu-system-riscv64/32`）已修 `d78d3c94`，**新 run 待回填**；`dist/out` 仍旧（8 findings）、stage 3 findings；readiness `EVIDENCE_PRESENT=1/DEFECT=4`（REL-02/REL-06 等）；IR-05 OPEN、IR-06 OPEN/ENV_BLOCKED、IR-07 FIXED_AWAITING_REVIEW（F-03）、IR-08 OPEN；**P0 全 OPEN**（前述为事实，非本线判定；IR 归 independent/Lead）。

## 2. 验证项 × 环境矩阵（哪些能 VM/GHA 做、哪些不能）

### 2.1 可由 VM/GHA 承接（与 R-09/F-04/IR-06 对齐）

| 项 | 环境来源 | 现状/证据 | 落地方式（owner） | 条件/缺口 | 标签 |
|---|---|---|---|---|---|
| W1 Windows 干净脚本化安装（Inno） | **GHA `windows-latest` VM** | `release.yml` `inno-smoke -Full` 已自动化（历史/每次 release run）；脚本化、无交互 UAC | 复用 release job；候选 C 重跑并归档日志（主线/修复） | 无 gh/token 本机读不到 run 日志；runner 预装工具 | GitHub-hosted VM |
| W2 Windows 安装卸载零残留 / 干净 PATH doctor+hello | GHA `windows-latest` VM | `inno-smoke -Full` 断言 zero-residue；full zip clean-PATH sanity 已自动化 | 同上 | 同上；非交互 | GHA VM |
| W3 Windows 升级/降级/回滚（D61） | 本机（已测夹具）→ **GHA VM** | F-02 第一片 `c79e4db3`：`install-upgrade-smoke.ps1`（新装/升级/降级回滚/数据保持/6 故障注入/卸载恢复/幂等）本机夹具 ALL PASS；**未进 GHA/未在 clean VM** | 主线/修复：在 `windows-full` 增步跑 `install-upgrade-smoke.ps1` + 归档；候选 C 重跑（修复/主线，不改 CI 由主线/Lead） | 未提交 CI 步骤；夹具 vs 真实 full（F-03） | 本机≈+GHA VM（待加步） |
| W4 Windows Inno 升级/回滚 | GHA `windows-latest` VM | **未做**（F-02 余项；Inno 独立实现未改） | 修复：Inno 升级/回滚 smoke；主线接 CI；GHA VM 跑 | 脚本未做；非交互 UAC | GHA VM（待做） |
| W5 Windows 离线安装/升级/回滚 | GHA VM（网络限制困难）或本地 Windows VM | **未做**（F-02 余项） | 本地 Windows VM（需 ISO/许可）；或 GHA 用本地资产/断网模拟（需验证） | 本地 VM ENV_BLOCKED；GHA 断网未验证 | 待资源 |
| W6 Windows 交互 UAC/双击/人工观察 | **本地 Windows VM（需 ISO/许可）** | **未做**；GHA 脚本化不能覆盖 UAC 交互 | 用户提供 ISO/许可 + 启用 Hyper-V/WSL（或 QEMU WHPX/TCG）；人工按 playbook W1 执行 | 无 ISO/许可；Hyper-V/WSL Disabled；当前 ENV_BLOCKED | 本地 VM（待用户） |
| L1 干净 Linux full tar（glibc）安装/doctor/hello/卸载 | **GHA `ubuntu-latest` VM** | `release.yml` linux-full 已做 full tar sanity（clean env doctor/hello） | 复用；候选 C 重跑归档（主线/修复） | runner 预装工具；非物理 | GHA VM |
| L2 干净 Linux deb/rpm 安装/卸载（clean env） | **GHA `ubuntu-latest` VM** | `release.yml` 已做 deb install+clean-env doctor/hello+uninstall；rpm payload+`rpm --root` install/erase（**非 Fedora dnf**） | 复用；候选 C 重跑；rpm 真正 dnf 见 L4/Fedora | rpm --root ≠ dnf；日志本机不可读 | GHA VM（rpm 仅部分） |
| L3 干净 Linux 升级/降级/回滚/离线（tar/deb/rpm） | GHA `ubuntu-latest` VM（脚本化）或本地 QEMU glibc VM | **未做**（F-02 余项；旧/新候选资产需保留） | 修复/主线：升级/回滚脚本 + GHA 步骤；本地 QEMU glibc VM（镜像需同意）做 VM 离线（`-nic none`）；隔离/快照（qcow2 backing/新盘） | 旧+新候选资产；F-03；镜像/窗口；不执行破坏性用例除非隔离 VM + Lead 批准 | GHA VM / QEMU VM（待资源） |
| L4 Fedora/RHEL 系 rpm/dnf 安装/升级/卸载 | **GHA container（fedora/rocky/alma）** 或本地 QEMU cloud image | **未做**；rpm 仅 `rpm --root`（非 dnf）；无 Fedora/RHEL 环境 | 主线/Lead：GHA container job（或下载镜像经同意）；修复：dnf 安装/卸载/升级 smoke | 需镜像/网络（下载需同意）；**真 RHEL 需订阅**；容器≠完整 OS/是真 RHEL；口径待 Lead | 容器/VM（待资源） |
| L5 干净 Linux full 端到端（cargo build/测试） | **GHA `ubuntu-latest` VM**（`ci.yml` linux-full） | 观察期；首跑 preflight 失败已修；**新 run 待回填**；A-02/A-03/A-04/A-06 已落 | 主线：新 run 回填/修复；稳定后经 Lead/评审移除 continue-on-error | 未绿；无 gh/token 本地不可读 | GHA VM（观察期） |
| L6 arm64 Linux build/smoke | **GHA `ubuntu-24.04-arm` VM** | `ci.yml` matrix 已有 arm64 Linux（build+smoke）；release 产物 arm64 target 包 §18.4b 另项 | 复用；候选 C 重跑 | GHA arm64 VM 是 VM（非物理 ARM 板）；Windows arm64 另项 | GHA VM |
| L7 本地 QEMU Alpine 最小探针 / musl-portable 烟测 | **本地 QEMU Alpine VM**（既有资产/脚本） | 探针已做（`verify-vm-minimal-probe`：Alpine 3.22.8、TCG、`-nic none`、无宿主工具链）；既有 `linux-install-smoke`（D61 install.sh/portable tar）与 `linux-package-smoke` 历史 PASS（12-15/12-19 旧证据；非候选 C） | 窗口内可重跑既有脚本（需锁/无 cargo/QEMU；脚本全局清 qemu 需独占）；不下载 | 只能 musl/portable；不能 glibc full/deb/rpm；旧证据非候选 C | QEMU VM（Alpine/musl） |
| L8 本地 QEMU glibc Linux VM（Debian/Ubuntu/Fedora/Rocky） | **本地 QEMU + cloud image（需下载同意）** | **未做**；无本地 cloud image | 用户/Lead 批准下载镜像后：QEMU TCG/WHPX 启动、`-nic none`、快照；按 playbook 做 clean install/upgrade/rollback/offline；VM 层离线 | 下载大小 ~0.3–0.7GB/镜像；需镜像同意；TCG 慢；WHPX 待启用验证 | QEMU VM（待资源） |
| C1 候选资产审计/provenance（F-03/F-05/F-06） | 本机/GHA（非 VM 必需） | `install-verify-artifacts`/`dist/provenance.ps1`/`docs/l7/release-candidate-audit.md` 已就绪；F-03 未重建；F-05 余项 release.yml 挂接 | 修复：F-03 重建 `dist/out` + sums/Inno；verify：`-Strict` 审计；主线/Lead：release.yml 挂 provenance + upload | F-03/F-05 余项；候选 C | 非 VM（前置） |

### 2.2 **VM 不能替代**（保持 ENV_BLOCKED；不得写"真机/物理通过"）

- **真机 x86_64 + 物理 UEFI/Secure Boot/物理启动介质**（VM 的 OVMF/UEFI 只证明虚拟固件加载；`tier2_uefi_boots_in_ovmf` 是 QEMU 虚拟 UEFI，不是物理 UEFI）。
- **Cortex-M/SBC/开发板/真实嵌入式**；**SMP/DMA/IOMMU 真机**；**真实驱动/内核模块/反作弊**；**Pure dogfood 真机/桌面**；**真实 NPU 硬件**（D105：NPU 1.0 按模拟/契约基线；真实硬件另列 GAP-32b，不宣称）；**多机/真实网络/RSS 真机口径**；**认证（GAP-26）**；**物理断电/磁盘故障/硬件权限故障**；**物理 air-gap 网络隔离**（VM `-nic none` 只是 VM 层隔离）；**Windows arm64 真机**；**target 包 §18.4b 真机**。
- 这些在 `readiness` 仍为 `ENV_BLOCKED`/`BLOCKED`（GL11D-01/02/03/07/08、REL-05、GL11D-04）；VM 证据**不能**关闭它们；IR-06 仍 OPEN/ENV_BLOCKED（VM 可覆盖其 clean-VM/离线**部分**；关闭由 independent/Lead 定）。

## 3. 可行落地（分阶段；不越界、不下载未经同意镜像、不改 CI）

**P0（已完成，本轮）**：只读环境审计（`verify-vm-env-audit`）；本地 QEMU Alpine 最小探针（Lead 批准窗口；既有资产；TCG；`-nic none`；证据 `verify-vm-minimal-probe-*`）；VM 矩阵/口径/资源清单（本文件）；P4 追踪更新。
**P1（重启后、无需下载；需窗口/CI 审批）**：① 重启后重跑 `verify-vm-env-audit`（看 WHPX/Hyper-V/WSL 是否可用；WHPX 在 `-kernel/console=ttyS0` 下曾无串口输出 → TCG 回退）；② 若批准：本地 QEMU 重跑既有 Alpine 烟测（`linux-install-smoke`/`linux-package-smoke`；需独占窗口；不下载）；③ 主线/Lead 在 `release.yml` 增加 clean-runner 步骤：`windows-full` 跑 `install-upgrade-smoke.ps1`（F-02）、`linux-full` 跑 F-02 Linux 升级/回滚（当修复提供）；④ Lead/verify 落 F-05 `release.yml` provenance 挂接（不改 .github 由主线/Lead）。
**P2（F-03 重建 + F-02 余项后；候选 C）**：F-03 重建 `dist/out`+sums+Inno → `install-verify-artifacts -ExpectCommit C -Strict` → `dist/provenance.ps1` → **GHA clean runners** 跑 W1/W2/W3/L1/L2/L3 + 归档；**本地 QEMU Alpine** 只做 musl/portable 复核；如需本地 glibc clean VM（L8）→ 下载 cloud image 经用户同意 → `-nic none`/快照/离线/升级/回滚（Lead 批准破坏性窗口）。
**P3（Fedora/RHEL）**：GHA container（`fedora`/`rocky`/`alma`）或下载 cloud image（需同意/订阅）；dnf 安装/卸载/升级/回滚；标容器/VM；不写"真 RHEL 真机"。
**P4（Windows 本地 VM）**：用户提供 Windows ISO/许可 + 启用 Hyper-V/WSL（重启后）→ Hyper-V VM 或 QEMU（WHPX/TCG）；人工交互 UAC/双击/升级/回滚（playbook W1-W7）；否则用 GHA `windows-latest` VM 覆盖脚本化部分。
**P5（真机/物理）**：保持 ENV_BLOCKED；由用户提供硬件/环境后另按 playbook 执行（VM 不替代）。

## 4. 需用户提供/批准的资源（Lead 转达）

1. **重启启用 Hyper-V/WSL**（用户 18:17 已去重启）：重启后我方可重审计；注意 WSL2=轻量 VM（非 clean OS）；Hyper-V Windows VM 仍需 ISO/许可；WHPX 需 HypervisorPlatform 启用。
2. **镜像下载同意（本机无 cloud image）**：若要做本地 QEMU glibc clean VM（Debian/Ubuntu ~0.3–0.7GB；Fedora/Rocky ~0.5–0.7GB）——需用户/Lead 明确批准下载；否则用 GHA runners（无需本机下载）或 GHA container（Fedora/Rocky）。
3. **Windows VM**：提供 Windows ISO+许可（本地 Hyper-V/QEMU 交互 UAC/双击验证）；否则以 **GHA windows-latest VM**（脚本化）为 clean Windows 证据，交互 UAC 仍 ENV_BLOCKED。
4. **候选旧/新资产**：升级/降级/回滚需旧+新候选资产与哈希（F-03 重建 + 保留上一版）；破坏性用例需隔离 VM/快照 + Lead 批准窗口。
5. **CI 增项**：`release.yml` clean-env 步骤（F-02/F-05 挂接）需主线/Lead 决定/实施（本线不改 `.github`）；无 gh/token → 本机读不到 run 日志，需主线程/Lead 回填或提供 gh token。
6. **口径决定**：GHA clean-runner VM 证据是否计入 F-04/IR-06 的 clean VM 部分；容器（Fedora/Rocky）是否接受为 Fedora/RHEL 系证据；RHEL 真机/订阅是否作为范围；arm64 仅 Linux VM 是否够；VM 离线（`-nic none`）计入"离线"的边界（非物理 air-gap）。

## 5. GHA clean runners：可复用点与建议（供主线/Lead；不改 CI）

- **已有（release.yml，VM）**：`windows-full`（Inno smoke `-Full`/zero-residue/clean-PATH/zip sanity）；`linux-full`（tar sanity/deb clean-env/uninstall/rpm payload+`--root`）。这些是 **clean-runner VM（脚本化）** 证据；候选 C 重跑 + 日志归档即可复用；**不是**物理机/交互 UAC/Fedora dnf。
- **建议增步（由主线/Lead 决定；不新增 Gate）**：① `windows-full`：跑 `dist\windows\install-upgrade-smoke.ps1`（F-02 第一片已成）+ 待 Inno 升级/回滚 smoke；产出日志 artifact。② `linux-full`：tar/deb 旧→新→旧 升级/回滚/卸载（F-02 Linux 余项）；离线以本地资产/`unshare -n` 试验（标注 VM 层/VPN 层，非物理 air-gap；失败则留待本地 VM）。③ F-05：`release.yml` 生成 `release-provenance.json` 并上传（余项）。④ 候选 C 冻结后统一重跑并归档（对齐 `release-candidate-audit.md`）。
- **触发/成本**：`release.yml` 已按 `dist/**`/`crates/**` push + dispatch；新增步骤会加时长；建议仅在候选/发布窗口或 nightly 做重跑，不塞主线门（Lead 定）。

## 6. 与 F-03/F-04/R-09/L-11 对齐

- **F-03**：`dist/out` 仍旧（8 findings）；**VM clean 安装/升级/回滚必须在 F-03 重建 + `install-verify-artifacts -Strict` 通过后进行**（否则是旧资产/旧 commit，不能作候选证据）；F-01 默认等 F-03 重建+Strict 后关（HANDOFF/IR-07）。
- **F-04**：VM 路线可承接部分环境回填：GHA clean runners（W1/W2/L1/L2/L5/L6）+ 本地 QEMU Alpine（L7）+（待资源）glibc VM/Fedora/Windows 本地 VM；**回填前不写通过**；`docs/l7/acceptance-18.8.md` 按项回填（由 Lead/修复/主线程定归属；本线提证据/事实）。
- **R-09（性能/RSS）**：VM 不作真机性能证据；真实负载/RSS 仍真机口径（ENV_BLOCKED/真实环境另项）。
- **L-11（arm64/target/§18.8 平台项）**：GHA `ubuntu-24.04-arm` VM 可作 arm64 Linux 构建/smoke 的 VM 证据（VM，非物理板）；Windows arm64/target 包 §18.4b 仍按 L-11 范围（待 Lead 定；VM 不替代真机）。
- **F-02 余项**：Inno 升级/回滚、离线、Linux deb/rpm/tar 升级/回滚、断电/磁盘/权限、clean VM——F-02 第一片只覆盖 D61 Windows 安装器夹具；VM 路线承接 clean VM/Linux/离线部分需 F-02 脚本补齐；破坏性用例仅在隔离 VM + Lead 批准。

## 8. 重启后更新（2026-12-22 18:50–18:55；task-14 P5）

- **环境已变**（`verify-vm-env-audit-2026-12-22-postrestart.json`；HEAD `3879f705`）：`HypervisorPlatform`/`Microsoft-Hyper-V-All`/`VirtualMachinePlatform`/`WSL` 均 **Enabled**；`HypervisorPresent=True`；`vmms=Running`、`vmcompute=Running`；**WSL 仍未装**（`wsl --version/--status/-l` 报需 `wsl --install`；更新进程运行中，未碰/未取消；发行版未装）；非管理员；无 gh/token。
- **WHPX 实测**（Lead 批准窗口 18:53；`verify-vm-whpx-probe-2026-12-22.{md,json,transcript.txt}`）：QEMU 输出 `Windows Hypervisor Platform accelerator is operational`；**`-kernel/-initrd/console=ttyS0` 串口正常**（旧 `linux-smoke.ps1` L13「WHPX 无串口」不再作为当前事实）；Alpine 3.22.8 干净访客（仅 wget；无 rustc/cargo/clang/gcc/g++/make/git/python3/curl/ld.lld/llvm-as）；`-nic none` → `lo` only；**37.9s**（TCG 同脚本 18:17 为 58.9s；单次样本，非性能证据）；无下载/无 cargo/只清自有 PID；非致命 stderr `whpx: injection failed, MSI (0,0) ... lost (c0350005)` 需在更长/重负载留意；**未触发 TCG 回退**（WHPX 成功；TCG 仍可回退）。
- **路线影响**：① **WSL 未就绪** → 本地 WSL 跑 Linux full/完整日志暂不可行（待用户装好/给窗口）；② **本地 glibc VM**（Debian/Ubuntu/Fedora/Rocky）现在更实用（WHPX + 串口可用），但仍需 **cloud image 下载同意**（未下载）；③ Alpine live 仍只作 musl/portable 最小探针，不能跑 glibc full/deb/rpm 或 cargo test；④ Windows 本地 VM 仍需 ISO/许可（Hyper-V 已启用；QEMU WHPX 可跑但需 ISO）；⑤ GHA clean runners 路线不变（release.yml/ci.yml 已自动化部分）。
- **Linux 第4跑**（`51033858287`/`6aa0b1c`）：Preflight 通过；`cargo test --workspace` **仍 exit 101**；TAIL 注解未出现在 check-run；无 gh/token 本机读不到日志/artifact；**未定位/未写通过**；诊断建议见 `verify-linux-full-run4-2026-12-22.md`（本地 WSL/glibc VM 完整日志；CI step summary/不重定向/分 crate/注解可见性；拿到日志后 skip-audit）。
- **F-03/F-04**：**F-03 未做**（`dist/out` 仍旧：full 12-12/portable 12-13/deb 12-12/Inno 18:16 但 manifest 旧/sums 12-19；P5 审计 8 findings、stage 3）；**F-01 仍待 F-03+Strict**；F-04 未回填；F-02 第二片 `0c7224aa` 已落（Inno 升级/回滚 smoke ALL PASS；余项：断电/权限/离线/Linux/卸载器损坏/clean VM）；F-05 release.yml 挂接未做。**F-03 后 clean VM/升级/回滚/离线未执行**。
- **需用户/Lead**：WSL 更新继续/取消/换 MSI；cloud image 下载批准；Windows ISO/许可；F-03 重建窗口（修复优先）；CI 诊断/F-05 挂接（主线/Lead；本线不改 CI）；VM 证据计入 F-04/IR-06 关闭归 independent/Lead。
- **边界不变**：VM≠真机；WHPX/TCG 探针 ≠ WSL/clean full/安装验收；`-nic none` 仅 VM 层隔离（非物理 air-gap）；未下载镜像；未跑 cargo/check/构建/全量门；未改 CI/核心。

## 9. 19:0x 更新：WSL 初始化 + IR-16 对齐（task-14 续）

- **WSL 已可用**（Lead 确认 + 本线只读复扫 `verify-wsl-env-2026-12-22.{md,json}`；`scripts/verify-wsl-env.ps1/.sh`）：WSL 3.0.5.0 / kernel 6.18.58.1-1；**Ubuntu 26.04.1 LTS**；`wsl -l -v`：`* Ubuntu Running 2`；用户 `gumeng`（uid 1000，sudo）/root；仓库挂载 OK（`/mnt/c/.../Man语言开发`；只读 HEAD 快照 `431975d3`）；19:05 瞬时工具链：已装 clang/ld.lld/llvm-* 21.1.8、lld-link、gcc/g++/make、git/python3/curl（QEMU x86_64 10.2.1 在探测间装上）；rustc/cargo 等仍在后台安装（**未齐**）；**LLVM 为 Ubuntu 21.1.8，非 CI 23.1.7**；localhost 代理未镜像/NAT warning 未阻断外网。
- **WHPX post-WSL 复测**：WSL2 Running 时 WHPX 仍可用（37.0s，PID 26592；`verify-vm-whpx-probe-2026-12-22-postwsl.*`）→ WHPX 与 WSL2 共存；TCG 仍可回退；仅探针，非 clean full/真机。
- **IR-16 对齐（readiness/plan/P5）**：`scripts/verify-release-readiness.ps1` 环境块/blockers 分层（VM/GHA 部分证据、WSL 轻量 VM 非 clean OS、真机/物理 ENV_BLOCKED）；**GL11D-07/GL11D-08 ENV_BLOCKED→PARTIAL**；GL11D-01/02/03 + REL-05 仍 ENV_BLOCKED；`verify-release-readiness-2026-12-22-p6.json`：`EVIDENCE_PRESENT=1/PARTIAL=19/MISSING=2/ENV_BLOCKED=4/BLOCKED=1/DEFECT=4`（DEFECT 不变：GL10-S4/GL11D-06/REL-02/REL-06）；未写通过。
- **WSL 用于 exit 101 复现**：`scripts/verify-wsl-linux-diag.sh` 已备（`--no-run` 编译定向 → `--full` 复现 → `--crate` 定位；`CARGO_TARGET_DIR=$HOME/man-target-linux`；日志 `$HOME/man-wsl-logs/*.txt`；不跑 check.cmd/fmt/clippy/conformance/H1/H2/H3；不改源码/不碰 CI/核心）；**待工具链就绪 + Lead 窗口/与主线协调**；Ubuntu 26.04 + LLVM 21.1.8 与 CI 23.1.7 差异需标注；不写通过。
- **IR-15/F-03 状态**：ci.yml 截至 19:0x 仍未见 `set +e`/summary/分 crate 改动（B4-R6 主线在途）；新 run/日志待，skip 审计待；**F-03 未做**（dist/out 仍旧；p6 审计 8/3 findings）；F-01 待 F-03+Strict；F-04 待；F-05 release.yml 挂接待。
- **边界**：WSL≠clean OS/真机；Ubuntu 26.04+LLVM 21.1.8 ≠ CI 环境；探针/环境扫描 ≠ Linux full/安装验收；未跑 cargo/构建；不写通过；IR 结论归 independent/Lead。

## 7. 未做/未验/边界

- **未做**：任何镜像下载；Hyper-V/WSL 重启后能力重审计；本地 QEMU glibc VM；本地 Windows VM；GHA clean-env 新步骤（需主线/Lead）；F-03 重建后的 clean install/upgrade/rollback/offline；F-02 Inno/Linux/离线余项；Fedora/RHEL；真机/物理；Linux 新 run 日志/跳过审计。
- **已做**：只读环境审计（本轮）；本地 QEMU Alpine 最小探针（Lead 批准窗口；既有资产；TCG；`-nic none`；无宿主工具链；证据入库）；VM 矩阵/落地/资源/决策清单（本文件）；P4 追踪/事实索引更新。
- **边界**：VM≠真机；`-nic none` 仅 VM 层隔离；GHA runner=Azure VM；Alpine=musl 非 glibc full；探针≠clean full/安装/升级/回滚；不替代 independent 判定/IR 关闭；Gate-L 未过/无发布/1.0 未完成；P0 GAP-03/07/25 不得 waiver；**18:17 用户暂停**（重启启用 Hyper-V/WSL）——本文件为在途可提交边界，重启后恢复。
