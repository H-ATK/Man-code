# D180 clean-env 尝试记录（task-63 / D206；2026-12-25）

> **结论：clean-env = ENV_BLOCKED；未能在干净 Windows VM/Windows Sandbox/干净 Linux VM/容器中执行 D180 更新演练；不伪造、不把 WSL fake-root/本机 fixture 冒充 clean VM；GAP-35 保持 OPEN。**
> 本文件记录尝试范围、阻塞原因、原始输出位置、可复现步骤与恢复后替代/操作清单。**未启动/停止任何 VM、未改 `C:\ManVM`/VM 磁盘/快照、未发起 UAC/提权、未安装/启用系统功能、未下载新镜像、未修改 WSL 发行版。**

## 1. 尝试与结果

| clean-env 选项 | 探测/尝试 | 结果 | 原始证据 |
|---|---|---|---|
| Windows Sandbox | `Test-Path C:\Windows\System32\WindowsSandbox.exe`；`Get-Command WindowsSandbox.exe`；`Get-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM` | 二进制不存在/命令不存在；可选功能查询 `The requested operation requires elevation`；启用需提权+重启 → **不可用**，未启用（不发 UAC） | `clean-env/windows-clean-env-probe.log.txt` |
| 干净 Windows VM（Hyper-V，现有） | `C:\ManVM` 存在：`win11-bios.vhdx` 27.75GB、`win11.iso`/`win11-real.iso` 4.76GB、`unattend`、`winfi-*` 工作目录、39 个 `f04-win-*/winfi-*/hyperv-*` 脚本；历史日志显示 VM `Man-F04-Win11-BIOS` 与 clean 快照尝试（`f04-win-clean-vm.log`：`clean-win11-pre-c2`；`winfi-b04-p20b-run.log`：PSDirect/Fresh/A/B/L 曾运行）。当前探查：`Get-VM`/`Get-VMSnapshot` → 权限拒绝；`New-PSSession -VMName Man-F04-Win11-BIOS` → 无权限/无法解析；`whoami /groups`：`BUILTIN\Administrators`、本地管理员组均 **"Group used for deny only"**（非提权令牌）；VM 解析 `DESKTOP-A0RK64T`=172.30.202.86（MAC `00-15-5D-01-03-01`，Default Switch）；TCP 5985/5986/22/445/135 **全闭**；`New-PSSession -ComputerName`（WinRM）与 SMB `\\172.30.202.86\C$` 均失败 | **存在但本会话不可访问/不可管理 → ENV_BLOCKED**；未启停 VM、未动快照/磁盘；当前快照状态未核实（历史日志仅证明曾建/尝试） | `clean-env/windows-clean-env-probe.log.txt`、`clean-env/psdirect-probe.log.txt` |
| 干净 Linux VM | 宿主 `VBoxManage.exe`/`vmrun.exe`/`qemu-system-x86_64.exe`/`qemu-img.exe` 均无；`C:\ManVM` 仅 Windows 镜像（`win11-ltsc.qcow2` 实测仅 256KiB 占位、虚拟 80GiB，非已装系统）；WSL2 仅 Ubuntu 26.04.1，**是真实 Linux 用户态但不是 clean VM/容器**；WSL 内 `qemu-system-x86_64` 10.2.1 + `/dev/kvm` 存在，但**没有可用 Linux VM 镜像**；本机无 Linux 容器运行时 | **无现有干净 Linux VM/镜像 → ENV_BLOCKED**；未下载/新建云镜像 VM（属新环境搭建；且主线上门期间不抢资源/不扩范围）；如用户批准，可用 WSL qemu+KVM 启动云镜像（见 §3 替代） | `clean-env/wsl-clean-env-probe.log.txt` |
| 容器（Docker/Podman/LXC 等） | 宿主 `docker.exe`/`podman.exe`/`nerdctl.exe`/`containerd`/`ctr`/`lxc-start`/`systemd-nspawn`/`debootstrap` 均无；WSL 内同样 absent；`unshare -Ur` 仅用于 rpm fake-root（**不是容器/VM**） | **无容器运行时** → ENV_BLOCKED | 同上两份 probe |
| 干净 WSL 发行版/其他替代 | 未新建/导入 WSL 发行版；WSL Ubuntu 已有历史测试状态（fake-root/fixtures），不能冒充 clean VM | 未执行；仅作“fixture/真实用户态”替代，**不计 clean VM 证据** | — |

**判定**：本机本轮**不具备可用 clean Windows VM/Windows Sandbox/干净 Linux VM/容器**；clean-env 演练 **ENV_BLOCKED**；D180 clean VM 证据 **未取得**；GAP-35 **保持 OPEN**。所有已通过测试均为本机 TEMP fixture + WSL 假根/WSL 用户态（+ `git archive 1f793719` 干净提交树），**不是 clean VM**。

## 2. 阻塞原因（精确）

1. **Windows VM 权限**：当前会话属于 Administrators 但为 UAC 过滤后的非提权令牌（`Group used for deny only`），Hyper-V `Get-VM`/`Get-VMSnapshot`/PowerShell Direct 均被授权策略拒绝；按 AGENTS「不发起 UAC」与本任务「不发 UAC」不尝试提权；VM 网络管理端口关闭（WinRM/SMB/SSH 全闭），无法绕过 Hyper-V 管理面。
2. **Windows Sandbox 未安装/未启用**：二进制不存在；查询/启用需提权；启用还需重启；未执行。
3. **无 Linux VM/容器运行时**：无 VirtualBox/VMware/容器运行时；无 Linux 云镜像；WSL 仅 Ubuntu 用户态；新建云镜像 VM 属新环境搭建，超出“现有可用 clean-env”范围且主线上门中，未做。
4. **无真实 D180 全量产物**：`dist/out` 仍是 2026-12-22 旧构建（D180 前）；`C+4` 冻结、`C+5=A`、无候选重打；即使 clean VM 可用，也需先构建含 D180 的真实 full 安装器/tar/deb/rpm（需 Lead/用户决定候选策略；本任务不改代码/不重打）。本轮 clean VM 仅能用 fixture（即便可跑也只覆盖 fixture 语义，不等于真实 full 包验收）。
5. **主线上门让行**：本次探测/重跑期间 R23 门在跑（lock owner `mainline B7-R23 … + gate 17:51:25`；cargo 活跃）；按规则未抢锁/未跑 cargo/check 门/未启停共享 VM。

## 3. 恢复后可执行（clean-env）清单

> 需用户/Lead 明确窗口与授权；建议在 mainline 门/锁之外，且先决定含 D180 的内部候选/真实 full 包（见 `gap-35-residual-matrix-2026-12-25.md` §3）。

### 3.1 Windows clean VM/Sandbox（优先现有 Hyper-V）
前置：提权会话（或用户/管理员执行）或用户自跑 VM；确认 `Man-F04-Win11-BIOS` 干净快照/可恢复到 clean 状态；含 D180 的真实 full `ManLang-Setup-<ver>-x64.exe` A/B（当前未构建，需按候选构建）。
1. 提权 PowerShell：`Import-Module Hyper-V; Get-VM 'Man-F04-Win11-BIOS' | Select Name,State; Get-VMSnapshot -VMName 'Man-F04-Win11-BIOS'`；必要时恢复到 clean 快照/重启并等 PSDirect 可用。
2. `New-PSSession -VMName 'Man-F04-Win11-BIOS' -Credential (desktop-a0rk64t\man)`；清点 `C:\Users\man\AppData\Local\Programs\Man`、`Desktop\ManTest`、HKCU Uninstall、PATH、开始菜单/桌面快捷方式确为干净基线。
3. 复制 A/B setup 到 VM；静默安装 A（`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=... /MERGETASKS=addtopath /LOG=...`）；创建 `my-notes.txt`+外部工程 `proj\p.man`；记录 A-only 文件、单 unins、卸载项/PATH/快捷方式。
4. 静默安装 B（同参数）；断言：helper 日志 `D180 uninstalling old version at`/`old uninstaller exit code: 0`/`old install cleared`/`RESULT: OK`；A-only 清除、B-only 安装、旧 manifest 替换；单 `unins000.exe/.dat`；卸载项/PATH/快捷方式仅新；用户文件/工程保留；无旧残留。
5. 失败注入：将旧 `unins000.exe` 截 0 字节/替换为非 Inno exe 后更新 → exit≠0、`D180 RESULT: ABORT (2)`、A 完整、B 未装、无覆盖；B04：安装中断（无 manifest）→ 再装恢复单 unins、用户文件保留；旧卸载残留（如只读文件/占用）→ 中止并提示；运行中 `lanc` 场景（见矩阵 process-stop 残项）。
6. 卸载 B → 产品/PATH/注册/快捷方式零残留（用户文件/外部工程保留）；恢复 clean 快照/清理。
7. 原始证据：setupA/B.log、`%TEMP%\man-lang-update.log`、PS transcript、文件/注册/PATH 前后快照、`Get-VM`/快照信息；放 `docs/l9.5/verify-install-update-d180-cleanvm-*`。
（Windows Sandbox 备选：提权启用 `Containers-DisposableClientVM` + 重启；`.wsb` 映射 A/B、用户文件、日志目录；注意 Sandbox 每次干净、注册/PATH 隔离，验收后需记录局限。）

### 3.2 Linux clean VM/真实发行版
前置：用户提供 clean Linux VM（Ubuntu 24.04/Debian 12/Fedora 41+ 等）或批准用 WSL qemu+KVM 启动云镜像（当前 WSL 有 qemu 10.2.1+/dev/kvm，但无现成 Linux 镜像；需下载云镜像+cloud-init seed，属新环境搭建）；含 D180 的真实 full tar/deb/rpm（当前未构建）。
1. 干净系统确认（无 Man 残留、无旧 PATH/配置）；准备真实 full tar/deb/rpm A/B（同候选；当前仅 fixture）。
2. tar：`sh install.sh --prefix ~/.local` 装 A → `--modify-path` 场景 → 默认/`--update`/`--force` 升 B → 断言旧卸载/清空消息、A-only 清除、B-only 安装、profile 标记恰一次、用户文件/配置保留；`chmod 500 lib/man` 注入旧卸载失败 → 中止+恢复 A、不装 B；`--uninstall` 零残留；`--uninstall --force`/半装。
3. deb（真实 apt/dpkg）：干净系统 `dpkg -i`/`apt install ./A.deb` → `apt install ./B.deb`（或 `dpkg -i B`）→ 断言 old-only 移除、无旧 manifest、单包、用户文件/配置保留、`/usr/bin/lanc` 新；降级 A；`apt remove/purge` 零残留；记录包管理器事务期间行为（是否短暂并存）与依赖解析。
4. rpm（真实 dnf/rpm）：`dnf install ./A.rpm` → `dnf upgrade ./B.rpm`（或 `rpm -U`）→ 同上断言；`dnf downgrade`/`rpm -U --oldpackage A`；`dnf remove` 零残留；记录依赖。
5. 运行中进程场景（lanc；未来 LSP）：更新前/中运行 lanc，记录行为与中止/提示；用户配置/缓存保留。
6. 原始证据：`/var/log/dpkg.log`、`rpm -qa/-ql`、安装/卸载日志、文件/PATH/profile 快照、`uname -a`/`/etc/os-release`；放 `docs/l9.5/verify-install-update-d180-cleanvm-*`。
7. 注意：WSL fake-root（本轮 deb/rpm）与 WSL Ubuntu 用户态**不计 clean VM**；clean VM 应独立 VM/真实发行版。

## 4. 未做/不可声称

- 未在 clean VM 运行任何 Inno/tar/deb/rpm；未取得 clean VM 原始证据；**GAP-35 不关闭**；不写“已支持/已验收/1.0 安装通过”。
- 未验证真实 full 包/候选（`dist/out` 旧构建；C+4 冻结/C+5=A）；未验证 Windows 提权/VM 内的旧卸载器与残留；未验证 Linux 真实发行版；未验证编辑器 Gate-E。
- 未修改 `C:\ManVM`、VM 磁盘/快照、`dist/out`、候选/归档；未恢复优化线；未发布/P0 不 waiver/L2。
