# 本地 QEMU/Alpine 最小 VM 探针证据（2026-12-22；task-12；**VM 探针，≠ clean full / 真机**）

> 角色：并行 AI-2 `verify-release`（task-12；Lead 2026-12-22 18:14 批准窗口；18:17 用户暂停前完成）。
> 执行：`scripts/verify-vm-minimal-probe.ps1`（只读；**不下载**；**`-nic none`**；**`-accel tcg`**；无 cargo/构建/全量门；不碰 CI/核心；只清本脚本启动的 QEMU PID；持 `ai-write.lock` 运行后释放）。
> 机器可读：`docs/l9.5/verify-vm-minimal-probe-2026-12-22.json`；原始串口 transcript：`docs/l9.5/verify-vm-minimal-probe-2026-12-22.transcript.txt`（64 行，**权威**）；环境审计：`docs/l9.5/verify-vm-env-audit-2026-12-22.json`。
> **口径**：本证据只证明「本机 QEMU x86_64 + 既有本地 Alpine 资产 + TCG + `-nic none` 可启动一个干净 Alpine 访客，且访客内无宿主工具链」。**不是** clean Windows/Fedora/RHEL、**不是** 干净 Linux full 安装、**不是** Linux full cargo 测试、**不是** 离线安装验收（仅 VM `-nic none` 隔离）、**不是** 真机/物理 UEFI/板卡/NPU；不宣称任何门/发布通过。

## 1. 结果（最终一次成功跑；18:17:14 起，58.9s；PID 29136）

| 事实 | 值（来自 JSON/log） |
|---|---|
| 结果 | `ok=True`；`downloads=none`；`cargo_or_build_run=false`；`ci_or_core_touched=false` |
| 窗口/锁 | 18:17:14 起；持 `ai-write.lock`（内容 `parallel AI-2 verify-release VM minimal probe #2 …`）；结束已释放；无 cargo/check/其他 QEMU |
| QEMU | `C:\Program Files\qemu\qemu-system-x86_64.exe` 9.2.94（v10.0.0-rc4-12079-g40c5e0066d）；`-accel tcg`；`-m 1024 -smp 1`；`-nic none`；`-kernel/-initrd` 来自本地 `%TEMP%\alpine-boot\boot`；`-cdrom %TEMP%\alpine-virt.iso`；`-serial tcp:127.0.0.1:4639`；`-display none -monitor none -no-reboot` |
| 本地资产（未下载） | `alpine-virt.iso` 65.0MB（68,157,440B）；`alpine-boot\boot\{vmlinuz-virt 11.3MB, initramfs-virt 8.9MB, modloop-virt 20.2MB}`；sha256 记录在 JSON `environment.assets` |
| 访客 OS | **Alpine Linux v3.22**（`VERSION_ID=3.22.8`；`PRETTY_NAME="Alpine Linux v3.22"`） |
| 内核 | `Linux localhost 6.12.115-0-virt #1-Alpine SMP PREEMPT_DYNAMIC 2026-11-01 10:34:06 x86_64 Linux` |
| PID1 / 用户 | PID1=`init`；`uid=0(root)`（Alpine live 串口登录；只读探测，不改系统） |
| PATH | `/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin` |
| 宿主工具链存在性（访客内） | **缺失**：`rustc, cargo, clang, gcc, g++, make, git, python3, curl, ld.lld, llvm-as`；**仅存在**：`wget`（BusyBox）→ 干净访客无 Rust/LLVM/Git 工具链 |
| 网络接口 | `/sys/class/net` 仅 `lo`（原始日志 L59 `lo NET_OK`）→ 与 `-nic none` 一致（无 eth0） |
| 内核 cmdline | `console=ttyS0` |
| 根目录 | 原始日志 L48-49：`bin etc lib mnt proc run srv tmp var dev home media opt root sbin sys usr`（Alpine live 标准布局） |
| 清理 | `poweroff` + 仅对自有 PID `Stop-Process`；`still_other_qemu_after=[]`；未杀任何其他进程；锁已释放 |

> 说明：① 首次试跑（18:14:48 起，105.4s，PID 32000）因探针里 `ls /sys/class/net | tr` 输出与标记同行导致 45s 等待；已修正命令后重跑（58.9s，PID 29136）为最终证据，两次均 `ok=True`、均无下载/无 cargo、均只清自有 PID。② 当前 JSON 的 `parsed.net_interfaces`/`root_entries` 解析受 ANSI 转义/echo 影响（`net=[]`、root 含 ANSI 片段）；**原始日志为权威**（L48-49、L59）；脚本解析后续可再修，不影响本证据事实（日志原文已入库 `docs/l9.5/verify-vm-minimal-probe-2026-12-22.transcript.txt`）。

## 2. 原始日志摘录（`verify-vm-minimal-probe-2026-12-22.transcript.txt`）

```
### cat /etc/os-release; echo OS_OK
NAME="Alpine Linux"  ID=alpine  VERSION_ID=3.22.8  PRETTY_NAME="Alpine Linux v3.22"
### uname -a; echo UNAME_OK
Linux localhost 6.12.115-0-virt #1-Alpine SMP PREEMPT_DYNAMIC 2026-11-01 10:34:06 x86_64 Linux
### cat /proc/1/comm; id; echo PROC_OK
init
uid=0(root) gid=0(root) groups=0(root),...
### echo PATH=$PATH; echo PATH_OK
PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
### for t in rustc cargo clang gcc g++ make git python3 curl wget ld.lld llvm-as; ...
TOOL_MISSING:rustc ... TOOL_MISSING:cargo ... TOOL_MISSING:clang ... TOOL_MISSING:gcc ... TOOL_MISSING:g++ ... TOOL_MISSING:make ... TOOL_MISSING:git ... TOOL_MISSING:python3 ... TOOL_MISSING:curl ... TOOL_PRESENT:wget ... TOOL_MISSING:ld.lld ... TOOL_MISSING:llvm-as
### ls /sys/class/net; echo NET_OK
lo NET_OK
### echo PROBE_DONE
PROBE_DONE
```

## 3. 该证据能/不能支持什么

- **能**：本机 QEMU Linux VM 路线可用（无 KVM/WHPX 环境下 `-accel tcg` 可启动；Alpine 既有本地资产可用；无下载）；干净 Alpine 访客中无宿主工具链（可用于"无宿主工具链的干净访客"基线）；`-nic none` 可在 VM 层隔离外网。
- **不能（必须另验）**：glibc full tar/deb/rpm 的 clean 安装/doctor/hello/卸载（Alpine 为 musl，不能跑 glibc full；需 GHA ubuntu-latest clean runner 或本地 QEMU glibc cloud image——需镜像同意）；升级/降级/回滚/离线安装（F-02/F-03 后另做）；Fedora/RHEL；clean Windows VM（GHA windows-latest VM 或本地 Windows VM 需 ISO/许可）；交互 UAC；真机/物理 UEFI/板卡/NPU/物理 air-gap；Linux full `cargo test --workspace`（GHA 观察期，首跑 preflight 失败已修，新 run 待回填）；性能/RSS。
- **与 IR/F 关系**：仅可作为 VM 路线可行性/环境能力的**事实**（IR-06/F-04 的 VM 部分），不自行关闭任何 IR/F；IR-06 仍 OPEN/ENV_BLOCKED（真机/物理部分不变）；是否把 VM 证据计入由 independent/Lead 定。

## 4. 复现（下次窗口；需另批；当前 18:17 暂停）

```powershell
# 窗口条件：无 cargo/check/其他 QEMU；持 ai-write.lock（内容含 parallel AI-2）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-vm-minimal-probe.ps1
```
- 不下载、不跑 cargo；`-nic none`；`-accel tcg`；只清自有 PID；约 1 分钟（TCG 启动受宿主负载影响）。
- 用户 18:17 重启启用 Hyper-V/WSL 后：需重新跑 `verify-vm-env-audit.ps1`（WHPX 是否可用待测；WHPX 在 `-kernel/console=ttyS0` 下曾无串口输出，见 `scripts/linux-smoke.ps1` L13；TCG 仍可作为回退）。
