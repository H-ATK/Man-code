# F-04 Fedora clean VM（Fedora 43 Cloud；QEMU TCG；离线 `-nic none`；**C 资产、非 C+1、不混入 C+1**）安装/卸载验证 + F-02 rpm 原生安装（verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 11:23 恢复指令：Fedora/Rocky clean VM（F-04 Fedora/RHEL 缺口 + F-02 rpm 原生安装；镜像/phase1 overlay 保留；QEMU TCG 无管理员；**用 C 资产；非 C+1、不混入 C+1**；此前无 Fedora 证据，如实）。结果：**28 PASS / 0 FAIL**（VM；离线；C 资产）。证据：本文件 + `verify-f04-fedora-clean-vm-2026-12-23.json` + `verify-f04-fedora-clean-vm-offline-serial-2026-12-23.txt`（原始串口输出）+ `verify-f04-fedora-image-2026-12-23.txt`（镜像 sha 核对）。**F-04 保持 OPEN**（Fedora 已验；RHEL/Rocky、Windows、arm64、物理等未完成；不写通过）。

## 1. 镜像 / VM（虚拟；非物理；非 air-gap）

- **镜像**：Fedora **43** Cloud Base Generic **43-1.6**（`Fedora-Cloud-Base-Generic-43-1.6.x86_64.qcow2`；**583,335,936 B**；sha256 **`846574c8a97cd2d8dc1f231062d73107cc85cbbbda56335e264a46e3a6c8ab2f`** = Fedora 官方 CHECKSUM 行；TUNA 镜像；`verify-f04-fedora-image-2026-12-23.txt`）。**注**：guest 启动提示该镜像已过 EOL 日期（2026-12-02）——OS 镜像注意事项；不影响本轮安装/卸载/原生 rpm 验证，但**非最新 Fedora**，如实记录；RHEL/Rocky 未做。
- **VM**：QEMU on Windows 11 宿主；**TCG `-cpu max -smp 2 -m 4G`**（WHPX 早前失败；无管理员/无 UAC/无提权）；fresh qcow2 overlay 12G（backing=云镜像；单次 VM）；cloud-init NoCloud（SMBIOS serial）。
  - phase1 在线（user-net）：cloud-init 注入脚本；从宿主 HTTP 取 C 资产；结束 poweroff（`FEDORA_PHASE1_STAGE_DONE`）。
  - phase2 **离线 `-nic none`**：`NET ifaces: lo` only；assets 本地 `/opt/man-test`；root 串口 shell 手工执行 `bash /opt/man-test/run-test.sh`；结束 `poweroff -f`。
- **OS/环境**：`Fedora Linux 43 (Cloud Edition)`，kernel `6.17.1-300.fc43.x86_64`；`NET ifaces: lo`；`ISOLATION: -nic none`。
- **资产（C only；C 归档 `Man大文件\candidate-C-b1d569b8`）**：C rpm `man-lang-0.1.0-1.x86_64.rpm` 129,310,021B `e4415cf1…`；C tar `man-lang-0.1.0-linux-x86_64-full.tar.gz` 174,031,668B `802addbf…`；`install.sh` 同 C（C 冻结）；**无 C+1 资产**；非候选夹具无。

## 2. 结果：**pass=28 / fail=0**（`verify-f04-fedora-clean-vm-offline-serial-2026-12-23.txt`）

**A. Fedora 原生 rpm 安装（C rpm；Fedora 原生 rpm 环境，非 `--root`/非 WSL）**：
- `rpm -qpl` exit0（**28 路径**）；含 `/usr/bin/lanc`、payload manifest；**无 `sbom.spdx.json`（C 冻结限制；预期）**；`rpm -qp --qf '%{LICENSE}'`=**LicenseRef-MITNC-1.0**；
- **`rpm -ivh` exit0（native dep check；非 `--nodeps`）**；`rpm -q man-lang`；`rpm -V man-lang` payload verify；`/usr/bin/lanc --version`=**commit C（b1d569b8…）+ LLVM 23.1.7**；`doctor` **0 errors, 0 warnings**；
- `rpm -e man-lang` exit0；`/usr/bin/lanc`、`/usr/lib/man-lang` 清除；**用户文件保留**。

**B. tar 安装/卸载（C tar + C `install.sh`）**：
- `install.sh --prefix /opt/man-c` exit0；`--version`=commit C+LLVM 23.1.7；`doctor` 0/0；`lanc new hello` exit0；
- `--uninstall` exit0；`bin/lanc`、`lib/man` 清除；**用户文件保留**。
- **注**：`lanc run hello` 未断言（QEMU TCG 下 bundled `ld.lld` segfault；环境限制；C 版 hello 运行证据见 CI/release Linux/Windows 验收与 C clean VM 归因）；Fedora 上 `lanc new hello` 通过（仅脚手架生成）。

## 3. F-02 / F-04 口径

- **F-02**：**Fedora 原生 rpm 安装/查询/校验/卸载/零残留通过**（真实 rpm 环境；补强 C clean VM 的 `rpm --root` 与 WSL rpm 6.0.1）；**F-02 余项仍 OPEN**（断电/磁盘满/32 位等；C+1 rpm 由 WSL 23 PASS 与 C+1 clean VM 另验）。
- **F-04**：**fedora clean VM（C）**: PASS（28/0；VM；离线 `-nic none`）；**Fedora/RHEL 缺口**：Fedora 已覆盖（C），**RHEL/Rocky 未做**；**Windows**：Lead/用户 Win11 实测发现 `dist/package.ps1` 误排 `Uuid.Lib` → C+1 full/Inno 缺 `uuid.lib`（真实打包缺陷；**F-04 Windows 未通过**；详见 `verify-f04-windows-uuid-lib-rootcause-review-2026-12-23.md`；修复/C+2 由 Lead/修复 AI）；**C+1 clean VM** 另见 `verify-f04-candidate-c1-clean-vm-2026-12-23.*`（Ubuntu；C+1 资产；C 与 C+1 分开）；arm64/物理/真机/物理 air-gap 仍 ENV_BLOCKED/未做；**F-04 保持 OPEN，不写通过**。
- **状态（Lead 11:3x 签核）**：**F-01 CLOSED_BY_REVIEW**（限制：C 历史无 SBOM、Inno 内部未读、self-consistency；F-04 非 F-01 必要）；**IR-22 FIXED_AWAITING_REVIEW**；**IR-25** 更正在 `verify-f03-candidate-c1-full-audit` md（6,205→6,213/`50182398…`）；**F-03/F-04/F-02/H3/29 FI/P0 OPEN**；C+1 冻结 E=`6881e9a3`（源 F；base C；载体 `candidate-c1-6881e9a3`；C 归档保留；dev-latest 非 C+1 载体）；F-04 Windows 缺陷影响 C+1（不能当 release-ready；C+1 E 不静默改；C+2 由 Lead 定）。

## 4. 边界

VM（QEMU TCG）/离线（`-nic none`）证据；**非物理机/非 air-gap**；Fedora 镜像已过 EOL（环境注）；仅 C 资产（非 C+1、不混入 C+1）；`lanc run hello` TCG 环境未断言；RHEL/Rocky/Windows/arm64/物理未做；F-04/F-03/F-02/H3/29 FI/P0 保持 OPEN；不写通过；C 与 C+1 分开；B5 不入 C+1；C 归档/C+1 归档不动。
