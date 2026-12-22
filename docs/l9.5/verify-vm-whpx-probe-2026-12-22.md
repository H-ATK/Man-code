# 重启后环境复核 + QEMU WHPX 探针证据（2026-12-22 18:5x；task-14 P5；**VM 探针 ≠ WSL/clean full/真机**）

> 角色：并行 AI-2 `verify-release`（task-14 P5）。Lead 2026-12-22 18:51 批准 WHPX 探针窗口（2–3 分钟；仅既有本地 Alpine 资产；不下载；`-nic none`；`-accel whpx`；不跑 cargo/check/构建/全量门；WSL 更新 PID 不碰；只清自有 QEMU PID；锁已释放）。
> 证据：`docs/l9.5/verify-vm-whpx-probe-2026-12-22.json` + `.transcript.txt`（原始终端 67 行，**权威**）；环境审计 `verify-vm-env-audit-2026-12-22-postrestart.json`；脚本 `scripts/verify-vm-minimal-probe.ps1`（新增 `-Accel tcg|whpx`）、`scripts/verify-vm-env-audit.ps1`（动态 WSL/Hyper-V 服务）。
> **口径**：本证据只证明「重启后 Hyper-V/WHPX 已启用、QEMU WHPX 加速器可运行、`-kernel/console=ttyS0` 串口有输出、Alpine 干净访客可读」。**≠ WSL**、**≠ clean full OS/glibc full 安装**、**≠ Linux full cargo 测试**、**≠ 离线安装验收**、**≠ 真机/物理 UEFI/板卡/NPU**；不宣称任何门/发布/IR 关闭。

## 1. 重启后环境审计（18:53；HEAD `3879f705`；只读）

| 项 | 值 |
|---|---|
| 功能 | `HypervisorPlatform` / `Microsoft-Hyper-V-All` / `VirtualMachinePlatform` / `Microsoft-Windows-Subsystem-Linux` 均 **Enabled（InstallState=1）** |
| Hypervisor | `HypervisorPresent=True`；服务 `vmms=Running (Automatic)`、`vmcompute=Running (Manual)` |
| WSL | **仍未安装/未完成**：`wsl --version`/`--status`/`-l -q` 均报需 `wsl.exe --install`（exit -1）；`LxssManager=absent`；更新进程 `wsl.exe` 运行中（18:53:10 起；**未碰/未取消**）；发行版未装 |
| QEMU | 9.2.94（v10.0.0-rc4-12079-g40c5e0066d）；`-accel help`：`tcg, whpx`；**WHPX 实测可用（见 §2）**；TCG 仍可用（回退） |
| 其余 | 非管理员；Win11 Pro/32GB/16 核；无 gh/token；锁空闲；无 cargo/check/QEMU（除用户的 wsl.exe 更新进程） |

> 与旧记录差异：`scripts/linux-smoke.ps1` L13 旧注「WHPX boots but gives no serial output with -kernel/console=ttyS0」——**本次实测 WHPX + `-kernel/-initrd` + `console=ttyS0` 串口正常**（登录/命令/输出均成功）；旧注不再作为当前事实（可能与此前未启用 HypervisorPlatform/版本有关）。WHPX stderr 有非致命警告 `whpx: injection failed, MSI (0,0) delivery ... lost (c0350005)`（Alpine 启动仍 OK，需在更长/更重负载测试中留意）。

## 2. WHPX 探针结果（18:53:14 前后起；37.9s；PID 14112；无下载/无 cargo/无构建）

- 启动：`qemu-system-x86_64.exe -accel whpx -m 1024 -smp 1 -kernel %TEMP%\alpine-boot\boot\vmlinuz-virt -initrd ...\initramfs-virt -append console=ttyS0 -cdrom %TEMP%\alpine-virt.iso -display none -nic none -serial tcp:127.0.0.1:4639,server=on,wait=off -monitor none -no-reboot`；持 `ai-write.lock`；只清自有 PID；`still_other_qemu_after=[]`。
- QEMU 输出：`WHPX: setting APIC emulation mode in the hypervisor` / **`Windows Hypervisor Platform accelerator is operational`**（stdout/stderr；另见上 MSI 警告）。
- 访客（原始 transcript 权威）：**Alpine Linux v3.22**（3.22.8）；`Linux localhost 6.12.115-0-virt #1-Alpine SMP PREEMPT_DYNAMIC 2026-11-01 10:34:06 x86_64 Linux`；PID1=`init`；root；PATH `/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`。
- 工具存在性：**仅 `wget`**；**缺失** `rustc, cargo, clang, gcc, g++, make, git, python3, curl, ld.lld, llvm-as`。
- 网络：`/sys/class/net` → `lo`（transcript L61，L62 `NET_OK`；`-nic none` 无 eth）；cmdline `console=ttyS0`；`PROBE_DONE`；根目录标准 Alpine 布局。
- 对比：同脚本 TCG 探针（18:17，重启前）**58.9s** / WHPX **37.9s**（同一宿主/资产；单次样本，仅作启动耗时参考，不是性能证据）；TCG 已验证可用、可作回退（本次 WHPX 成功，**未触发 TCG 回退**）。
- JSON 解析限制：`parsed.net_interfaces=[]`（ANSI/echo 解析问题）；**transcript 为权威**（L61 `lo`、L62 `NET_OK`）；`root_entries` 同样以 transcript 为准。

## 3. 能/不能支持什么（VM 口径）

- **能**：Hyper-V/WHPX 已启用且 QEMU WHPX 可运行；`-kernel/console=ttyS0` 串口可用；WHPX 比 TCG 启动快（本例 37.9s vs 58.9s）；Alpine 干净访客无宿主工具链；Hyper-V/WSL 启用后 QEMU（WHPX）可共存（WHPX 走 Windows Hypervisor Platform）。
- **不能**：**WSL 仍不可用**（未安装/更新未完成；发行版未装）→ 本地 WSL 跑 Linux full/完整日志**暂不可行**；Alpine 为 musl live，**不能**跑 glibc full tar/deb/rpm；**不是** clean full OS / 安装 / 升级 / 回滚 / 离线验收；**不是**真机/物理 UEFI/板卡/NPU/物理 air-gap；不关闭 IR-05/06/07/08、F-03/F-04，不写通过。
- **对本地 glibc VM 路线的影响**：WHPX 已验证可用 → 若用户/Lead 批准下载 Linux cloud image（Debian/Ubuntu/Fedora/Rocky ~0.3–0.7GB），本地 QEMU glibc clean VM 的启动/运行会更实用（WHPX；串口可用）；仍**未下载/未执行**；离线仍仅 VM `-nic none` 层（非物理 air-gap）。
- **对 Linux full 第4跑（exit 101）**：WHPX + cloud image 可作为"本地 Linux 完整日志"的复现路径（需镜像同意）；WSL 未就绪；当前不写通过。

## 4. 复现 / 边界

```powershell
# 需 Lead 窗口 + 持 ai-write.lock + 无 cargo/check/其他 QEMU；不下载；只清自有 PID
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-vm-minimal-probe.ps1 -Accel whpx -SerialPort 4639
```
- 本次运行：18:53 窗口内完成（37.9s）；`ai-write.lock` 已释放；无 QEMU 残留；未触碰 `wsl.exe` 更新进程；未改 CI/核心；未跑 cargo/check/构建/全量门。
- **VM≠真机**；WHPX/TCG 探针 ≠ WSL/clean full/安装验收；`-nic none` 仅 VM 层隔离；不写"Linux full 通过/Gate-L 通过/1.0/发布"。
