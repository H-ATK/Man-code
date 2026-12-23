# F-04 候选 C+2（E2=`be292d70`；源 `dee27428`；base C+1 `6881e9a3`）clean Linux VM（Ubuntu 24.04 cloud；QEMU TCG；离线 `-nic none`）安装/升级/回滚/卸载验证（verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 排期：C+2 clean Linux VM（F-04 余项；C+2 资产/E2；tar/deb/SBOM/升级/回滚/离线/卸载零残留；与 C+1 clean VM 59/0 分开；不写 C+2 release-ready/F-04 通过）。结果：**59 PASS / 0 FAIL / 2 NOTE**（VM；离线；C+2 资产；TCG；run2 clean-equivalent）。证据：本文件 + `verify-f04-candidate-c2-clean-vm-2026-12-23.json` + `verify-f04-candidate-c2-clean-vm-offline-serial-2026-12-23.txt`（run2 原始串口）+ `verify-f04-candidate-c2-clean-vm-run1-scriptbug-2026-12-23.txt`（run1 脚本 bug raw，如实保留）。**F-04/F-03 保持 OPEN（严格口径；不书面豁免）；C+2 已由 Lead `8a3d4a39` 冻结（候选；非 release-ready/未发布）**。

## 1. 镜像 / VM / 资产

- **镜像**：Ubuntu 24.04.5 LTS cloud（`noble-server-cloudimg-amd64.img`；**607,831,552 B**；sha256 `8b30889c4dd7210ebb9a875fb57ea0a678064afcbeea2c73fc921352dacf8757`；TUNA；与 C/C+1 clean VM 同一官方镜像；`verify-f04-cloud-image-2026-12-22.txt`）。
- **VM**：QEMU on Windows 11 宿主；**TCG `-cpu max -smp 2 -m 4G`**（无管理员/UAC/提权）；overlay-c2 12G（backing=云镜像）；phase1 在线 staging（user-net；从宿主 HTTP 取 C+2/C+1 资产；**apt 跳过**→guest 无 rpm）；phase2 **离线 `-nic none`**（`NET ifaces: lo` only）；root 串口 shell 执行 `bash /opt/man-test/run-offline.sh`；结束 `poweroff -f`；**VM（非物理/非 air-gap）**；guest root only。
- **OS**：`Ubuntu 24.04.5 LTS` kernel `6.8.0-155-generic`；`NET ifaces: lo`；`ISOLATION: -nic none (only lo expected)`；`/dev/vda1 11G`。
- **资产**：C+2 归档 `Man大文件\candidate-c2-be292d70`（E2 构建）：tar 174,039,594B `b5d58f0d…`、deb 172,850,022B `a1bf8ec8…`、rpm 129,311,749B `d57859f5…`；升级/回滚基线 **C+1** 归档 `candidate-c1-6881e9a3`：tar 174,038,103B `05971f24…`、deb 172,850,064B `69a60e1f…`；`install.sh` C+2 F2b 树；无夹具。

## 2. 结果：**pass=59 / fail=0 / note=2**（run2；`verify-f04-candidate-c2-clean-vm-offline-serial-2026-12-23.txt`）

**run1 脚本 bug（如实保留）**：run1 **48 PASS / 11 FAIL**——verify 脚本 B 段 `tar -xzf c1-tar.tar.gz -C /opt/pkg-c1` 前未创建 `/opt/pkg-c1`（`Cannot open: No such file or directory`）→ B1/B2/B3/B11/B12/B13/B16/B17–B20 级联失败；A 段 C+2 tar **16/16**、C 段 deb **23/23**、B4–B10 升级到 C+2 均 PASS；**非产品缺陷**（`...-run1-scriptbug-...txt`）。run2 在同一 clean overlay 上清理 `/opt/man-c* /opt/pkg-c* /opt/hello /usr/share/man-lang` 并 `mkdir -p /opt/pkg-c1 /opt/pkg-c2` 后重跑完整脚本（clean-equivalent；同一 clean VM/资产）。

**A. C+2 tar 全新安装（/opt/man-c2；A1–A16 PASS）**：`install.sh` exit0；`--version`=**commit E2（be292d70…）+ LLVM 23.1.7**；doctor **0/0**；manifest commit=E2；`sbom.spdx.json`（SPDX-2.3/LicenseRef-MITNC）；LICENSE MITNC；`--uninstall` 零残留；用户文件保留；**二次卸载幂等**。
**B. 真实升级/回滚（C+1 → C+2 → 回滚 C+1；同前缀 /opt/man-c1；--force；真实资产；B1–B20 PASS）**：
- C+1 tar 基线：version commit **C+1**（6881e9a3）+ doctor 0/0；
- `--force` 升级 C+1→C+2：exit0；version commit **E2** + LLVM 23.1.7；doctor 0/0；manifest E2；SBOM 存在；用户文件保留；
- `--force` 回滚 C+2→C+1：exit0；version commit **C+1**；doctor 0/0；SBOM 保留（C+1 有 SBOM）；用户文件保留；
- uninstall：exit0；`bin/lanc`、`lib/man` 清除；用户文件保留。
**C. deb（Ubuntu 原生 dpkg；C1–C23 PASS）**：C+2 deb 全新（version E2+LLVM、doctor 0/0、SBOM 两路径 `/usr/lib/man-lang` + `/usr/share/man-lang` 一致、MITNC、卸载零残留、用户文件保留）；**C+1 deb → C+2 deb 升级**（version E2、doctor 0/0、manifest E2、SBOM、卸载零残留）。
**D. rpm（NOTE；Ubuntu VM 未验）**：apt 跳过→guest 无 rpm；C+2 rpm 由 WSL rpm 6.0.1（23 PASS/0 FAIL）+ audit-packages + **Rocky clean VM 原生 rpm**（另报）覆盖。
**E. hello（NOTE）**：脚本顺序 A 已卸载 `/opt/man-c2` → exit=127（路径不存在；非 TCG 断言）；C+2 hello 证据=release linux-full 干净 env 验收 + clean Win11 C+2 full/Inno build/run hello PASS（Lead）+ CI linux-full。

## 3. F-04 口径（**不写通过**）

- **C+2 clean Linux VM**：**PASS（59/0/2；VM；离线；C+2 资产；真实 C+1→C+2→回滚 C+1；tar/deb/SBOM/零残留/用户文件）**；**与 C+1 clean VM（59/0；C+1 资产）分开**；C+2 相对 C+1 变更仅 Windows 打包（package.ps1）+ clean-sdk smoke + docs（Linux 路径不变）。
- **F-04 保持 OPEN（Lead 8a3d4a39 严格口径，不书面豁免）**；C+2 clean Win11 基础项 + 持久重启 + 真实包升级/回滚 PASS（Lead；`f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md`，`807e1c08`）；Fedora 43 clean VM 28/0（C 资产）；**余项**：**RHEL/Rocky**（verify 进行中：Rocky 9 初测暴露 glibc/环境线索、Rocky 10 重测中，另报）、arm64、物理/真机、物理 air-gap、Inno 内部未直接读、硬断电/磁盘满（F-02）；D16 额外文件观察（Lead；安装根用户文件触发 E-DOCTOR-MANIFEST；外部用户数据 doctor 0/0；非产品构建缺陷；交 P8/Lead）。
- **F-03/F-02/H3/29 FI/P0 OPEN**；F-01 CLOSED_BY_REVIEW（元数据）；IR-26/27/25 CLOSED_BY_REVIEW（P8）；IR-28 OPEN（gate flake）；IR-08 FIXED_AWAITING_REVIEW；C/C+1/C+2 归档不动；B5 不入；不写 C+2 release-ready/F-04 通过。

## 4. 边界

VM（QEMU TCG）/离线（`-nic none`）证据；非物理/非 air-gap；run1 verify 脚本 bug（非产品；已留证）+ run2 clean-equivalent；rpm 未在 Ubuntu VM 验（WSL/Rocky 覆盖）；hello 未在 VM 有效断言（release/clean Win11/CI 覆盖）；C+2 已冻结、非 release-ready/未发布；F-04/F-03/F-02 保持 OPEN；C/C+1/C+2 归档不动；B5 不入；不写通过。
