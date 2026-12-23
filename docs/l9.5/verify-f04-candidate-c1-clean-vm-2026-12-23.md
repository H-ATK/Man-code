# F-04 候选 C+1（release 标识 `6881e9a3`；源 `1f0e715c`；base C `b1d569b8`）clean Linux VM（Ubuntu 24.04 cloud；QEMU TCG；离线 `-nic none`）安装/升级/回滚/卸载验证（verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 11:24 恢复指令：继续 C+1 clean VM/离线/安装/升级回滚（**用 `Man大文件\candidate-c1-6881e9a3` C+1 资产；C+1 与 C 分开**；Linux 不受 Windows 打包缺陷影响）；不写 C+1 release-ready/F-04 通过；C+1/E 不移动；C/C+1 归档保留。结果：**59 PASS / 0 FAIL / 2 NOTE**（VM；离线；C+1 资产；TCG）。证据：本文件 + `verify-f04-candidate-c1-clean-vm-2026-12-23.json` + `verify-f04-candidate-c1-clean-vm-offline-serial-2026-12-23.txt`（原始串口输出）。**F-04/F-03 保持 OPEN；C+1 为缺陷候选/非 release-ready（Windows 打包缺陷 IR-26/IR-27；Linux 路径不受影响）；F-01 CLOSED_BY_REVIEW（元数据）**。

## 1. 镜像 / VM（虚拟；非物理；非 air-gap）

- **镜像**：Ubuntu **24.04.5 LTS** cloud（`noble-server-cloudimg-amd64.img`；**607,831,552 B**；sha256 **`8b30889c4dd7210ebb9a875fb57ea0a678064afcbeea2c73fc921352dacf8757`**；TUNA；与 C clean VM 同一官方镜像；`verify-f04-cloud-image-2026-12-22.txt`）。
- **VM**：QEMU on Windows 11 宿主；**TCG `-cpu max -smp 2 -m 4G`**（无管理员/UAC/提权）；fresh qcow2 overlay 12G（overlay-c1；backing=云镜像；单次 VM）；cloud-init NoCloud（SMBIOS serial）。
  - phase1 在线（user-net）：cloud-init 注入脚本；从宿主 HTTP 取 C+1/C 资产；**apt 跳过**（guest 外网 apt 慢/被阻）→ guest 无 rpm；结束 poweroff（`C1VM_PHASE1_STAGE_DONE`；7 项 DL_OK）。
  - phase2 **离线 `-nic none`**：`NET ifaces: lo` only；assets 本地 `/opt/man-test`；root 串口 shell 执行 `bash /opt/man-test/run-offline.sh`；结束 `poweroff -f`。
- **OS/环境**：`Ubuntu 24.04.5 LTS`，kernel `6.8.0-155-generic`；`NET ifaces: lo`；`ISOLATION: -nic none (only lo expected)`。
- **资产**：C+1 归档 `Man大文件\candidate-c1-6881e9a3`（E 构建）：tar 174,038,103B `05971f24…`；deb 172,850,064B `69a60e1f…`；rpm 129,311,768B `c72a9f2d…`；**C 归档** `Man大文件\candidate-C-b1d569b8`（升级/回滚基线）：tar 174,031,668B `802addbf…`；deb 172,845,354B `9eeb81ae…`；`install.sh` 同 C+1 F 树；**无夹具**（C+1 真实资产升级/回滚；C clean VM 的 A↔B 失败注入夹具另见 C 证据）。

## 2. 结果：**pass=59 / fail=0 / note=2**（`verify-f04-candidate-c1-clean-vm-offline-serial-2026-12-23.txt`）

**A. C+1 tar 全新安装（/opt/man-c1；A1–A16 PASS）**：`install.sh` exit0；`--version`=**commit E（6881e9a3…）+ LLVM 23.1.7**；`doctor` **0 errors, 0 warnings**；安装 manifest commit=**E**；`lib/man/sbom.spdx.json` 存在（SPDX-2.3、LicenseRef-MITNC-1.0）；LICENSE MITNC（含 NO CLAUDE）；`--uninstall` exit0；`bin/lanc`、`lib/man` 清除；**用户文件保留**；**二次卸载幂等 exit0**。
**B. 真实升级 C → C+1 → 回滚 C（同前缀 /opt/man-c；B1–B20 PASS）**：
- C tar 安装：version commit **C**（b1d569b8）+ doctor 0/0；
- **`--force` 升级 C→C+1**：exit0；version commit **E** + LLVM 23.1.7；doctor 0/0；manifest commit **E**；**sbom.spdx.json 出现**；用户文件保留；
- **`--force` 回滚 C+1→C**：exit0；version commit **C**；doctor 0/0；**C+1-only `sbom.spdx.json` 被移除**（C 无 SBOM）；用户文件保留；
- uninstall：exit0；`bin/lanc`、`lib/man` 清除；用户文件保留。
**C. deb（Ubuntu 原生 dpkg；C1–C23 PASS）**：
- C+1 deb：`dpkg -i` exit0；`/usr/bin/lanc --version`=**commit E + LLVM 23.1.7**；doctor 0/0；**SBOM 两路径** `/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json` 存在且**一致**、LicenseRef-MITNC；`dpkg -r` exit0；`/usr/bin/lanc`、`/usr/lib/man-lang` 清除；用户文件保留；
- **C deb → C+1 deb 升级**：C deb version commit C → C+1 deb exit0 → version commit **E**；doctor 0/0；manifest commit **E**；SBOM 存在；`dpkg -r` 后 `/usr/bin/lanc`、`/usr/lib/man-lang` 清除。
**D. rpm（NOTE；未在 VM 验）**：apt 跳过 → guest 无 rpm；**C+1 rpm 由 WSL rpm 6.0.1（23 PASS / 0 FAIL；`rpm -qpl` 30 路径含两 SBOM、`%{LICENSE}`=MITNC、payload E+LLVM、doctor 0/0、SBOM 两路径/14 文件哈希、`--root -q/-e` 零残留）+ audit-packages（rpm limitation 注）覆盖**；C clean VM 已验 rpm `--root`（C）；C+1 clean VM 的 rpm `--root` 留作余项（非阻塞）。
**E. hello（NOTE；本轮 VM 未有效断言）**：脚本顺序 A 已卸载 `/opt/man-c1` → E 执行 `/opt/man-c1/bin/lanc new hello` **exit=127（路径不存在；非 TCG 断言）**；**C+1 hello build/run 证据 = C+1 release `linux-full` 干净 env 验收（deb 安装 + clean-env doctor/hello build/run + 卸载；run 51212950776 step success）+ CI `linux-full`（ignored gate tests QEMU serial/H1 120 success）**；QEMU TCG bundled `ld.lld` 环境限制仍如实注（非 C+1 缺陷）。

## 3. F-03 / F-04 口径（**不写通过**）

- **C+1 clean Linux VM**：**PASS（59/0/2；VM；离线 `-nic none`；C+1 资产）**——tar 安装/doctor/SBOM/卸载；**C→C+1→C 真实资产升级/回滚**（SBOM 出现/移除、零残留、用户文件保留）；deb 安装/升级/卸载/两路径 SBOM。**Linux 路径不受 Windows 打包缺陷影响**。
- **F-04 保持 OPEN**：① **Windows 未通过**（Lead clean Win11：C+1 full/Inno 缺 `uuid.lib`；**IR-26 P1**；**IR-27 P2** clean-PATH/CI 未检出；C+1 非 release-ready；C+2 计划=C+1+`package.ps1` 修复；修复 AI WIP；Lead 定）；② **Fedora clean VM（C）** 28/0 PASS（`verify-f04-fedora-clean-vm-2026-12-23.*`）；**RHEL/Rocky 未做**；③ **C+1 clean VM 的 rpm `--root`/hello** 见 NOTE（WSL/CI/release 覆盖）；④ arm64/物理机/真机/物理 air-gap 未做/ENV_BLOCKED；⑤ **F-03/IR-08 重开 OPEN**（需 C+2 修复重打 + clean Win11 复测 + independent/Lead）；⑥ F-02 余项/29 FI/P0 OPEN；F-01 CLOSED_BY_REVIEW（元数据；不受影响）；IR-22 FIXED_AWAITING_REVIEW；IR-25 已更正（6,205→6,213/`50182398…`）。
- **C+2/复审**：修复 `package.ps1`→重打 full/Inno→clean Win11 复测→9 项/Strict/审计/verify/independent；本线按 V-481 + `scripts/verify-clean-sdk-link-smoke.ps1`（inventory + clean Win11 hello）+ clean Win11 证据配合；**C+1 E 不静默改；C 归档/C+1 归档保留；B5 不入 C+1**。

## 4. 边界

VM（QEMU TCG）/离线（`-nic none`）证据；非物理/非 air-gap；guest root only；无管理员/UAC/提权；仅 C+1 真实资产（升级基线为 C 资产；C 与 C+1 分开、不回填 C）；rpm `--root`/hello 未在 VM 有效断言（NOTE；WSL/CI/release 覆盖）；C+1 非 release-ready（Windows 打包缺陷 IR-26/27；Linux 不受影响）；F-03/IR-08/F-04/F-02/H3/29 FI/P0 OPEN；不写 C+1 release-ready/F-04 通过；C/C+1 归档不移动；B5 不入 C+1。
