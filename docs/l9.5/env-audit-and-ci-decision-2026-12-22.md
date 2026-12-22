# 环境盘点与 Linux/CI 路线决定（2026-12-22 Lead）

> 用户 2026-12-22：“2. 你看着来；4. 你看看我电脑上有啥能用的；5. 批准（CI 增项）”。本文记录本机可用/不可用环境、选定路线与边界；不把未跑环境写成通过。

## 1. 本机可用（只读盘点）

- **主机**：ASUS 台式机；AMD Ryzen 7 5700X（8C/16T）；32 GB RAM；NVIDIA RTX 3060；Windows 11 专业版 build 26300；C: 约 1.2 TB 空闲。
- **已装可用工具**：`clang`（`C:\Users\20823\llvm\bin`）、`rustc`/`cargo`、`git`、`python`、`ssh`、`powershell`。
- **QEMU 已安装**：`C:\Program Files\qemu\qemu-system-*.exe`（x86_64/aarch64/riscv64/arm 等），`bios*.bin`/`edk2-*.fd` 也在 `C:\Program Files\qemu\share`；仓库 `scripts/boot-m3.ps1` 已会查 `C:\Program Files\qemu\qemu-system-x86_64.exe`。**本机可继续做 QEMU 目标机/UEFI 冒烟**（不是真机）。
- **没有**：WSL 发行版未安装（`wsl --install` 未执行；WSL/虚拟化功能查询需提权，当前会话不能查）、Docker 缺失、VirtualBox/VMware 缺失、`Get-VM`/Hyper-V 工具缺失、`gh` 缺失、无本地 Linux ISO/qcow2/vhdx 镜像。
- **没有外接开发板/串口适配器**：只有 COM1（主板串口）；USB 设备为 HID/集线器/摄像头/键鼠等，未见 ESP32/STM32/USB-UART/ST-Link/CP210x/CH340/Raspberry 等；**Cortex-M/SBC/ESP 等真机测试本机不可做**。
- **远端服务器**：WireGuard `maomao-pc` 在线（本机 10.88.0.3），`10.88.0.1:22` 可达；SSH 登录弹出腾讯云微信扫码认证，**非交互自动化不可用**；本轮未继续、未改动该服务器。

## 2. 结论（哪些能用）

| 用途 | 本机是否可用 | 处理 |
|---|---|---|
| Windows 宿主构建/测试/QEMU 目标机 | ✅ 可用 | 继续用；QEMU 在 `C:\Program Files\qemu` |
| Linux 宿主全量（GAP-25 P0） | ❌ 本机无 WSL/Docker/Linux VM；远端需扫码 | **走 GitHub Actions Linux full + 主线测试可移植性 spike**（用户已批准 CI） |
| 干净 Windows VM / Fedora/RHEL / 离线 / arm64 / 回滚升级 | ⚠️ 本机无干净 VM/额外系统；可评估 GitHub Actions Windows runner/后续 CI | 先做 CI/脚本准备；真机/干净环境未跑前标 ENV_BLOCKED，不写通过 |
| 真机 x86_64/UEFI、Cortex-M、SBC、多机 | ⚠️ 本机仅 QEMU 模拟；无外接板卡 | QEMU UEFI 冒烟可做；真机项仍 ENV_BLOCKED，需用户提供设备/远程机 |
| 独立评审 | 已派独立评审 AI（L2/L3） | `independent-review`；不替代外部人类审计，边界写清 |
| 多机性能/RSS | ❌ 单机 | ENV_BLOCKED；不写多机通过 |

## 3. 选定路线（L-01 / CI 批准）

1. **GAP-25 Linux 全量**：不采用本机装 WSL/重启用 Hyper-V 的方案（当前会话需提权/重启，且主线门正在跑）；改为：
   - 主线做 **测试可移植性 spike/适配**（verify-release 盘点：.exe/PE、clang、QEMU、cmd/ps 等假设需按 Linux 分支处理）；
   - 新增 **GitHub Actions Linux full job**（Ubuntu）跑 `cargo test --workspace` 与必要 smoke；证据/日志归档；**Linux full 通过才算满足 L-01，不能只看 Windows**；
   - 本机 QEMU 继续覆盖目标机；不把 QEMU 结果当真机。
2. **CI 增项（用户已批准）**：分阶段落地，不一次全塞：
   - **第一批（最小、P0 相关）**：`contract-all.ps1 -CheckOnly`、`manual-verify.ps1`、`manual-tutorial-check.ps1` 接入 `scripts/check.ps1`/CI（R-06；owner 主线；需验证时长/失败策略）；
   - **第二批**：Linux full job；nightly 稳定性；证据进 CI；
   - **第三批**：干净 Windows runner/安装升级回滚/离线/Windows arm64/Fedora 等，按 CI-R 清单与成本排队；真机项待环境。
3. **修复 AI**：用户 2026-12-22“开工”放行；**F-01 优先**（SBOM/许可元数据 MIT→MITNC；不碰核心）；F-02/F-03 发布 smoke/资产重建随后；F-04/F-05.. 需环境或等 verify-release 二期提交；门中只读、门后开工。
4. **独立评审**：已派 `independent-review`（L2/L3，只读）；不与被审线协作改结论；输出独立报告。
5. **环境阻塞项**（不写入已通过）：干净 Windows VM、Fedora/RHEL、干净 Linux VM、离线、Windows arm64、x86_64 真机/UEFI、Cortex-M/SBC、多机/RSS、真实驱动/Pure dogfood（D72 Gate-E→Gate-S 前置，Gate-L 内不提前）。后续如用户提供设备/远程 Linux/VM，按 playbook 实跑回填。

## 4. 边界

- 本文件是**Lead 环境盘点与路线决定**，不是验收证据；环境未跑的项在 `acceptance-18.8`/verify 矩阵里保持 ENV_BLOCKED。
- Linux full 即使在 GitHub Actions 通过，也只是 **Linux 宿主 CI 证据**，不等于真机/干净 VM/Fedora/arm64 全部通过。
- 主线 B4-R2 门优先；新路线不抢当前门，不修改用户/主线 WIP。

## 5. VM 虚拟机口径（2026-12-22 用户“环境问题 vm 虚拟机行不行”）

- **可行**：clean Windows 安装/卸载/升级/回滚/离线（**脚本化**；交互式 UAC/GUI 另标）、clean Linux/Fedora/RHEL 宿主、Linux full、离线/回滚/升级；**必须标 VM/虚拟环境**。VM 结果不冒充真机/物理 UEFI/Cortex-M/SBC/真实驱动/NPU/多机/RSS/认证。
- **环境来源**：GHA `windows-latest`/`ubuntu-latest` clean runners（自动、无 gh/token 时回填受限）；本机 QEMU + Linux cloud image（需下载镜像/网络，无 KVM 时序风险）；本机 Hyper-V/WSL 需管理员+重启（当前未启用）；Windows clean VM 需 Windows ISO/许可或 Hyper-V/WSL；远端 10.88.0.1 需腾讯云微信扫码。
- **仍不可替代**：x86_64 物理真机+物理 UEFI、Cortex-M/SBC、SMP/DMA/IOMMU 真机、真实驱动/内核/Pure dogfood、NPU 真机、多机/RSS、认证；这些保持 ENV_BLOCKED/硬件后续（GAP-31/GAP-32b）。
- **执行**：verify-release task-12 出 VM/clean-env 矩阵与可行落地；先 GHA clean runners + F-03 后脚本化安装/升级/回滚；本地 QEMU Linux 镜像/Windows ISO 需用户同意/提供；不改 CI/核心；不把 VM 写成真机。

## 6. 重启后实况（2026-12-22 18:5x）

- **已启用**：Hyper-V/HypervisorPlatform/VirtualMachinePlatform/WSL 功能 **Enabled**；HypervisorPresent=True；vmms/vmcompute Running；WSL 3.0.5 已装；**Ubuntu 2 已安装并 Running**（首次启动/用户名初始化待用户确认；WSL 检测到 localhost 代理未镜像，NAT 下网络可能受影响，必要时 `.wslconfig` mirrored/代理配置）。
- **探针**：QEMU TCG Alpine PASS 58.9s（18:17）；WHPX Alpine PASS 37.9s（18:53；串口正常，非致命 MSI 注入 warning；TCG 为回退）；仅探针，不等于 clean full/真机。
- **VM 证据口径（IR-16）**：GHA clean runner + 本地 QEMU/Hyper-V Linux VM 可作 **clean VM/VM-offline 部分证据**（标虚拟；待实跑）；**WSL 是轻量 VM，不是 clean OS**；Fedora/RHEL VM 需真镜像；Windows VM 需 ISO/许可；**真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED**。
- **待资源**：Linux cloud image（Debian/Ubuntu ~0.3–0.7GB；Fedora/Rocky）用户批准；Windows ISO/许可；gh/token（E-11）；F-03 后 clean VM 安装/升级/回滚/离线。
