# Gate-L 其他关键块 task-115：GL-09/GL-10/GL-11d 证据/缺口矩阵 + GL-01/CI/Linux + 安装/干净 VM + B10 CI 跟踪（verify-release；D355）— 2026-12-27 17:3x–17:5x

> 角色：verify-release（task-115）。**本文件是证据/缺口矩阵与计划，不是门通过/验收/签核**；**Gate-L NOT_PASSED；Gate-E/Gate-S 阻塞；1.0 未完成；不发布；P0 不 waiver；L2；不预判 v57；IR-83 保持 OPEN；B10 非 B9、不混入 B9 clean**。可执行项已先做（见 §1）；不可做项如实 ENV_BLOCKED / NEEDS_USER / BLOCKED；未伪造、未代签、未关 IR。
> 机器可读：`docs/l9.5/verify-gate-l-other-key-blocks-t115-2026-12-27.json`（36 项矩阵 + 证据/缺口/下一步）。

## 1. 本轮可执行项（已做）

- **公开仓库/公开 CI**：Man-code 公开（未认证 API `private=false`，D353 长期公开）；CI 独立核：R31 `52069690900`、R32 `52073235904` att3、R36 `52080147547` att2、R40 `52083678580` att2 全 **success 4/4**（windows/ubuntu/arm/linux-full）；**linux-full 绿**（9m/7.5m/8.2m）→ GAP-25 Linux full 的 CI 证据；R32/R36/R40 门 PASS。
- **环境刷新**（`scripts/verify-vm-env-audit.ps1` → `docs/l9.5/verify-vm-env-audit-2026-12-27.json`；head `0a927f98`；admin=False）：
  - 宿主机 ASUS 台式机，Ryzen 7 5700X 8C/16T，32GB，Windows 11；**单机**。
  - **Hyper-V / HypervisorPlatform / VirtualMachinePlatform / WSL 已启用**；`Get-VM` 可用；`C:\ManVM` 存在；**WSL2 Ubuntu 运行中**（kernel 6.18.58.1-microsoft-standard-WSL2；gcc/g++/make/python3/clang 可用）；Docker 缺失。
  - QEMU 已装（x86_64/aarch64/riscv64/arm 等；TCG+WHPX）；**OVMF/edk2-*.fd 存在**；Alpine 资产（`%TEMP%\alpine-virt.iso` 65MB + boot）存在；musl 可用。
  - **VM 镜像已存在**（`Man大文件`）：Ubuntu noble cloud img、Debian 12 qcow2、Fedora 43 qcow2、Rocky 9/10 qcow2、win11-bios/hyperv vhdx、unattend.iso（12-22 审计时无；现已具备）。
  - **无开发板/串口适配器**（仅 COM1）、无 `arm-none-eabi-gcc`、无物理 x86_64/UEFI 机；远端服务器需扫码（非交互不可用）。
  - **WSL 本地 Linux 构建 = ENV_BLOCKED**：rustup `1.100.1-x86_64-unknown-linux-gnu` toolchain 不完整（无 `bin/`；cargo/rustc 报 "not applicable"）；Linux full 由 GHA `linux-full` 覆盖。
  - **QEMU 最小 VM 探针本轮跳过**：脚本要求 `ai-write.lock` 由 `parallel AI-2` 持有（锁存在但不可读/非本线）；既有 `verify-vm-minimal-probe-2026-12-22` 证据保留；未启动 VM、未伪造。
- **UEFI 检查**：`boot-m3.ps1` 走 QEMU BIOS `-kernel`（kernel64.man→ELF）；**无 UEFI 可启动产物/EFI stub**；OVMF 存在但 UEFI QEMU 冒烟当前不可直接执行（需 UEFI 引导工作 + 用户 scope 决定）；物理 x86_64/UEFI 真机 ENV_BLOCKED。
- **B10 CI 跟踪**：B10-R1 `d1ba3023` 已提交（A40 族修复；`check_closure_consumption` CFG 前向 may-count；borrow 169/测试 1901；矩阵 110 行；报告 `b10-r1-path-sensitive-closure-consumption-2026-12-27.md`；回填哈希修正 `72248415`）；**B10-R1 自身 CI run `52088269927` 快照时 in_progress**；CI 队列拥塞（`d1ba3023`..`cc18b1be` 多 run in_progress/queued）；**B10-R1 CI 未绿、无 B10 clean 声明**；B10 非 B9。
- **既有证据盘点**：安装/干净 VM（C3 clean VM 19/19；C4 clean VM 43 PASS/0 FAIL/1 NOTE〔旧候选〕；D180 portable fixture 157/0 + install-smoke 25/0 + snapshot 19/0 + 手工 5/5；D180 clean-env **ENV_BLOCKED** 12-25；GAP-35 OPEN）；H3 soak/overnight（12-23/24）；conformance/Man↔C/exit-code/O1/O3/-Os/QEMU 五档；real_bench；独立评审（P16–P36；矩阵 2A–2G；clean review `fded4637`）。

## 2. 证据/缺口矩阵（摘要；36 项全文见 JSON）

状态词：`EVIDENCED` 有可复核证据（≠门通过）；`PARTIAL` 部分；`GAP` 缺；`ENV_BLOCKED` 需环境/硬件未跑；`BLOCKED` 门序阻塞；`NEEDS_USER` 需用户决定/窗口/资源；`PENDING` 快照时进行中。

### GL-09 地基硬化（12 项 → PARTIAL/GAP）
- **语义/借用/并发**（GL09-01/02/03）：B9 R1–R40 修复 FN-1/FN-2 族、FN-OPEN 0、clean 36/40（P36a/P36c clean；P36b 不 clean）；ISR/原子/Send-Sync/CriticalSection/Shared（R142–156）；borrow_soundness 168（B9）/169（B10-R1）；**但 P0 GAP-03/07/25 仍 OPEN、GAP-31 OPEN；GL-04c 部分、23 章未完成；SMP 真机/QEMU SMP 证据缺**。
- **能力/地址空间（GL09-04）**：`GAP`——GL-04d（Cap 撤销/UserPtr/独立页表/CR3/syscall copy/ABI）未做；GAP-07 P0。
- **生命周期/分配（GL09-05）**：`PARTIAL`——B2-R4 混合路径 drop 标志；GL-08 仅 G8-0/G8-3；GL-04a 剩余/allocator/Region/OOM 证据缺。
- **ABI/FFI、工程模型、调试/可观测**（GL09-06/07/08）：`PARTIAL`——GAP-10/22/11/24；DAP 多帧/CFI/完整变量/跨平台待 GL-11e；CI conformance 工件已有。
- **编译器正确性（GL09-09）**：`PARTIAL`——conformance、Man↔C/exit-code diff 12、O1/O3 10 路、-Os 6 路、QEMU 五档、H2 8；**GAP-25 P0 仍 OPEN**；可复现构建/多目标矩阵缺。
- **规范/手册/契约（GL09-10）**：`PARTIAL`——docs task-116 GL-05/06/07 证据/缺口清单已交；GL-05/06/07 未完成。
- **P0/独立验证**（GL09-11/12）：`GAP`/`PARTIAL`——P0 三族 OPEN 不 waiver；独立评审为 AI L2/L3，**外部人类审计缺**。

### GL-10 稳定性（7 项 → PARTIAL/GAP）
- 语义/版本稳定（GAP-09 edition/弃用/迁移）：`GAP`；ABI/布局稳定（GAP-10/20）：`PARTIAL`（C+4 冻结、PlatformSpec GL-08 部分）；编译器行为稳定：`PARTIAL`（O 级/差分/五档/H2；GAP-25 OPEN）；发布/更新稳定：`PARTIAL`（SBOM/许可 MITNC、D53 工具链、无自动更新/遥测；**clean VM/Fedora/RHEL/arm64/离线/回滚缺**，D180 clean-env ENV_BLOCKED）；损失 P0：`PARTIAL`（rollback clean-env 未跑；P0 IR-83 OPEN 不 waiver）；证据/签核：`PARTIAL`（升级/回滚仅 fixture；无签核）；长稳 H3：`PARTIAL`（overnight 12-24；无多机/多日/当前树重跑）。

### GL-11d 真机/性能/独立验证（GAP-31；`PARTIAL`/`ENV_BLOCKED`/`BLOCKED`）
- **x86_64 真机+UEFI**：`ENV_BLOCKED`（无物理机；QEMU BIOS 启动；无 UEFI 引导产物；OVMF 存在但 UEFI 冒烟需新引导工作+用户 scope）。
- **Cortex-M/SBC**：`ENV_BLOCKED`（无板卡/串口/工具链；需硬件）。
- **SMP/中断/DMA/IOMMU**：`PARTIAL`（语言级 ISR/原子/Send-Sync/CriticalSection/Shared；GAP-03；GL-04c 部分）；真机/QEMU SMP/DMA/IOMMU 证据缺。
- **真实驱动/内核/Pure dogfood**：`BLOCKED`（Gate-E→Gate-S 门序；不得提前/伪造）。
- **真实负载性能**：`PARTIAL`（real_bench C 基线/校验和/sort_heap 通过；仅单机；GL-01 性能门/多机 RSS/真机 perf 未做 → ENV_BLOCKED）。
- **独立验证**：`PARTIAL`（independent-review AI L2/L3 + verify；外部人类审计缺）。
- **GL-11e**：`PARTIAL`（DAP/CI/conformance/evidence-counts 有；多帧/CFI/完整变量、full 安装器干净 VM、当前树 clean VM 缺）。

### GL-01 / CI / Linux / 安装（7 项）
- **CI 实跑**：`EVIDENCED`（R31/R32/R36/R40 4/4；公开仓；linux-full 绿）。
- **Linux full**：`EVIDENCED`（GHA linux-full 绿=runner/VM 证据；WSL 本地构建 ENV_BLOCKED；非物理机/clean VM）。
- **安装**：`PARTIAL`（D180 fixture 157/0、25/0、19/0、手工 5/5；Inno/portable 升级 smoke；C3/C4 clean VM 旧候选；GAP-35 OPEN）；**clean Windows VM / 当前构建 clean Linux VM / Fedora/RHEL / arm64 / 离线 / 回滚 = NEEDS_USER/ENV_BLOCKED**（VM 资产现已具备：win11 vhdx、Ubuntu/Debian/Fedora/Rocky qcow2、Hyper-V、QEMU；需窗口/UAC/交互）。
- **性能门**：`PARTIAL`（real_bench；多机/RSS ENV_BLOCKED；完整 GL-01 性能门未过）。

## 3. 最硬缺口（按优先级）

1. **P0 GAP-03/07/25 仍 OPEN（不 waiver）+ GAP-31 OPEN**；GL-04d/GL-04a 剩余/GL-08 G8-1+、GL-11a–k 未完成 → 主线 B10 与后续轮次的主体。
2. **真机**：x86_64 物理+UEFI、Cortex-M/SBC、SMP/中断/DMA/IOMMU 真机、真实驱动/内核/Pure dogfood → ENV_BLOCKED/BLOCKED（QEMU ≠ 真机；driver/Pure 依赖 Gate-E→Gate-S）。
3. **UEFI QEMU 冒烟**：OVMF/edk2 已装，但 Man 走 BIOS `-kernel` ELF；缺 EFI stub/loader → 需工作项+用户 scope；当前不可直接执行。
4. **干净 VM/安装尾项**：VM 资产/Hyper-V/QEMU 现已具备；D180 clean-env 12-25 仍 ENV_BLOCKED；当前构建 clean Windows/Linux VM、Fedora/RHEL、arm64、离线/回滚需 **用户窗口**（预估 QEMU TCG Linux 8–15min/次；Win VM 更重/交互）。
5. **WSL 本地 Linux 构建**：toolchain 不完整（无 bin）；Linux full 已有 GHA 证据；如需本地 WSL 证据需修 toolchain（NEEDS_USER/可选）。
6. **GL-01 性能门**：real_bench 单机证据；完整 real-load 协议 + 多机/RSS（ENV_BLOCKED）；外部/独立人类审计缺。
7. **B10 CI**：队列中；B10-R1 CI 未绿；B10 非 B9；IR-83 保持 OPEN（Lead 留 Gate-L/GAP-03 阶段）。

## 4. 建议下一步（verify-release）

1. **跟踪 B10-R1 CI**（`52088269927`）与 B10 后续轮 CI/门/回填；不混入 B9；B10 轮次按 Lead 计划。
2. **准备 clean-VM 窗口**：Linux（Ubuntu/Debian qcow2，QEMU TCG）与 Windows（win11 vhdx/Hyper-V，需用户窗口/UAC）；先做当前树 Linux clean VM 安装/卸载/零残留/SBOM/离线，再做 Windows；D180/GAP-35、Fedora/RHEL、回滚。
3. **UEFI scope 决策**：提供物理 UEFI 机，或批准 EFI stub/QEMU-OVMF 冒烟工作项；在此之前 UEFI 记 ENV_BLOCKED/待工作。
4. **性能协议**：单机 real_bench + C 基线可作组件证据；GL-01 性能门需完整 real-load 协议与多机/RSS（ENV_BLOCKED）；不拿微基准/单机冒充。
5. **矩阵转交**：independent-review task-114 的 readiness matrix 与本矩阵交叉核对；P0/GL-04/GL-11 为主线优先；GL-09/10 证据随主线增量更新；**Gate-L 未过前不宣称通过**。
6. **不代签/不关 IR/不伪造**：IR-83 保持 OPEN；P0 不 waiver；不发布。

## 5. 证据

- 本文件；`docs/l9.5/verify-gate-l-other-key-blocks-t115-2026-12-27.json`（36 项）；`docs/l9.5/verify-vm-env-audit-2026-12-27.json`（本轮环境刷新）；既有：`gl-09-10-11d-verify-plan-2026-12-22.md`（前版矩阵）及各证据文件（CI/安装/clean VM/soak/conformance/real_bench/独立评审）。
- 原始：`Man大文件\b9-ci-restored-clean-review-2026-12-27\`（B9 clean 证据）；VM 镜像在 `Man大文件`（未启动/未改）。
