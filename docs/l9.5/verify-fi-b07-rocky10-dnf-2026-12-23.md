# FI-B07（Fedora/RHEL 真实 dnf/SELinux）— Rocky 10.3 clean VM 离线本地 rpm：**PASS**（C+2 E2=`be292d70`；verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。29 例 FI 可执行项之一（B1 批次；Lead 指示 F-02 rpm 原生补强/RHEL/Rocky）。证据：`verify-fi-b07-rocky10-dnf-2026-12-23.json` + `verify-fi-b07-rocky10-dnf-raw-2026-12-23.txt`；镜像证据 `verify-f04-rocky-images-2026-12-23.txt`。**C+2 冻结 E2；非 release-ready/未发布；F-03/F-04/F-02/H3/29 FI/P0 保持 OPEN；不写 29 例整体通过。**

## 1. 环境/资产

- **镜像**：Rocky 10.3 GenericCloud `Rocky-10-GenericCloud-Base-10.3-20261112.0.x86_64.qcow2`（568,000,512 B；sha256 `68eae06d…`=官方 latest CHECKSUM；同 `verify-f04-rocky-images`）。
- **VM**：QEMU TCG `-cpu max -smp 2 -m 4G`；fresh overlay；phase1 在线仅下载 C+2 rpm 后 poweroff；phase2 **离线 `-nic none`**；串口 root shell 执行 `run-dnf.sh`（UTF-8 base64 注入；VM 内）。
- **OS**：Rocky Linux 10.3 (Red Quartz)；**SELinux=Enforcing**；**dnf 4.20.0**。
- **资产**：C+2 rpm `Man大文件\candidate-c2-be292d70\man-lang-0.1.0-1.x86_64.rpm`（129,311,749 B；`d57859f5…`）；离线本地 rpm（`--disablerepo='*' --nogpgcheck`）。

## 2. 结果（`verify-fi-b07-rocky10-dnf-raw-2026-12-23.txt`）

| 步骤 | 结果 |
|---|---|
| `dnf install -y --disablerepo='*' --nogpgcheck /opt/man-test/c2-rpm.rpm` | **rc=0 `Complete!`**；`man-lang-0.1.0-1.x86_64` 安装成功（真实 dnf 依赖解析 + SELinux Enforcing + 离线本地 rpm） |
| 安装后 | `rpm -q man-lang` rc=0；`/usr/bin/lanc --version`=**commit E2+LLVM 23.1.7**；`doctor` **0 errors, 0 warnings**；SBOM 两路径 `/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json` 均存在；用户文件 `user-keep-dnf` 保留 |
| `dnf remove -y man-lang` | **rc=0 `Complete!`**；`/usr/bin/lanc`、`/usr/lib/man-lang` 不存在（**RESIDUE=no**）；**用户文件保留** |
| SELinux | `getenforce=Enforcing`；`dmesg` AVC 计数 **0** |

- **判定**：**FI-B07 PASS**（RHEL 10 等效 Rocky 10；真实 `dnf install/remove`；离线；零残留；用户文件保留；无 AVC）。
- 与既有关系：Rocky 10 原生 `rpm -ivh`（33 PASS/0 FAIL/1 NOTE；`verify-f04-rocky-rhel-clean-vm`）为 **rpm 原生**；本项为 **真实 dnf**（补 B07 缺口）；Rocky 9 不支持（glibc 2.34）边界不变。
- 首轮 `vmserial-run -Cmd` 长命令因 PowerShell 参数绑定失败（未执行）→ 改 base64 注入 `run-dnf.sh` 后成功；raw 为实际运行输出。

## 3. 边界（不写通过）

- VM（QEMU TCG；非物理/非 air-gap）；**RHEL 10 等效=Rocky 10**（非 RHEL 官方镜像）；RHEL/Rocky 9 不支持（glibc 2.34；用户接受并文档化）。
- dnf 为**离线本地 rpm**（`--disablerepo='*'`；无 repo/网络升级解析）；**dnf 升级/降级夹具**（B02/B03 版本号 0.1.0↔0.1.1）未做（Windows 版本夹具仍待 Lead/用户；Linux 版本夹具未做）。
- SELinux 默认策略下 AVC=0；未做自定义策略/强制拦截测试。
- **29 例整体**：A 组 7/7 + Linux 子集（见 `verify-fi-linux-vm-2026-12-23.*`）+ B07 + Lead Windows 证据；**未执行/部分项逐项列明、不默认 waiver、P0 不 waiver**；E01/E02 主线/H3；Windows 注入 Lead/用户；C03 抓包窗口；物理/arm64 用户签。F-03 OPEN；F-04 带限制关闭待 independent/Lead；C+2 非 release-ready/未发布。
