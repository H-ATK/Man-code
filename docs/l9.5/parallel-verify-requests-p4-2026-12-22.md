# 并行 AI-2 `verify-release` 四期追踪（task-12：VM/clean-env 方案；F/IR/E/L 更新；2026-12-22 18:17 暂停边界）

> 角色：并行 AI-2 `verify-release`（task-12）。**18:17 用户暂停**（重启启用 Hyper-V/WSL）：本文件为在途可提交边界；不自动重启/开新轮；重启后恢复。
> 四期交付：`verify-vm-env-plan-2026-12-22.md`（VM/clean-env 矩阵+落地+资源+决策）、`verify-vm-env-audit-2026-12-22.json` + `scripts/verify-vm-env-audit.ps1`（只读环境审计）、`verify-vm-minimal-probe-2026-12-22.md/.json/.log` + `scripts/verify-vm-minimal-probe.ps1`（Lead 批准窗口的本地 QEMU Alpine 最小探针；**VM 探针≠clean full/真机**）；`verify-clean-vm-playbook-2026-12-22.md` 加 VM 口径指针；P4 审计快照 `verify-*-2026-12-22-p4.json`（HEAD `c79e4db3`/`2b11e209` 前后；见各 JSON）。
> 前序：P3 `parallel-verify-requests-p3-2026-12-22.md`（task-7；`3d902d7c`）；首期/二期见 `be3de1cb`/`8951e5c3`。本线未改测试/核心/CI/.github/共享/状态/主线/修复/评审 WIP；不替 independent 下结论；不宣称 Gate-L/Linux full/1.0/发布/真机。

## 1. 四期完成/未完成

| 项 | 状态 | 说明 |
|---|---|---|
| VM/clean-env 矩阵 + 落地 | ✅ | `verify-vm-env-plan-2026-12-22.md`：VM 口径/GHA clean runners/本地 QEMU Linux/Windows/container/真机 ENV_BLOCKED；矩阵+资源+决策+CI 建议 |
| 环境只读审计 | ✅ | `verify-vm-env-audit`：Win11 Pro/32GB/16 核/1.2TB；非管理员；Hyper-V/WHPX/WSL/VirtualMachinePlatform **Disabled**；QEMU 9.2.94（tcg+whpx 编入）；既有 Alpine ISO/boot + musl lanc；无 Windows ISO/cloud image；无 gh/token；release jobs `linux-full`/`windows-full`；ci jobs `test`/`linux-full` |
| 本地 QEMU Alpine 最小探针 | ✅（Lead 批准窗口） | 最终跑 18:17:14 起 **58.9s**，PID 29136，`ok=True`；Alpine **3.22.8**、kernel 6.12.115-0-virt x86_64、PID1=init、root、PATH 干净；访客仅 `wget`，**无 rustc/cargo/clang/gcc/g++/make/git/python3/curl/ld.lld/llvm-as**；`-nic none` → `/sys/class/net` 仅 `lo`；**无下载/无 cargo/无构建**；只清自有 PID；锁已释放；证据 `verify-vm-minimal-probe-*` |
| GHA clean 步骤/CI 建议 | ✅ 建议（未改 CI） | 见 plan §5：复用 `release.yml` clean-runner VM（Inno/zero-residue/deb/tar/rpm--root）；建议增 F-02 升级/回滚步、F-05 provenance 挂接、候选 C 重跑；owner 主线/Lead |
| QEMU/VM 离线/安装/升级/回滚 | ⏳ 未做 | 需 F-03 重建 + F-02 余项 + 窗口/镜像同意；本地 Alpine 仅 musl/portable；glibc full/deb/rpm 需 GHA VM 或下载 cloud image（未下载）；破坏性用例仅隔离 VM+Lead 批准 |
| Fedora/RHEL、Windows 本地 VM | ⏳ 待资源 | 需 cloud image/container（下载同意；真 RHEL 订阅）或 Windows ISO/许可 + Hyper-V/WSL（用户 18:17 重启启用后重审计） |
| 重启后能力重审计 | ⏳ 未做 | Hyper-V/WSL/WHPX 启用后的 `verify-vm-env-audit` 重跑；WHPX 串口问题需注意（`linux-smoke.ps1` L13 记录 `-kernel/console=ttyS0` 下 WHPX 无串口输出 → TCG 回退） |

## 2. 探针结果/证据（18:17 暂停前；详见 `verify-vm-minimal-probe-2026-12-22.md`）

- 命令：`scripts\verify-vm-minimal-probe.ps1`（`-accel tcg -m 1024 -smp 1 -nic none -kernel/-initrd 本地 alpine-boot -cdrom 本地 alpine-virt.iso -serial tcp -display none -no-reboot`）；持 `ai-write.lock`（内容 `parallel AI-2 …`）；全程无 cargo/check/其他 QEMU。
- 事实：Alpine Linux v3.22（3.22.8）；Linux 6.12.115-0-virt x86_64；PID1 init；root；PATH `/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`；工具缺失列表见 §1；`/sys/class/net` 仅 `lo`；cmdline `console=ttyS0`；根目录标准 Alpine 布局。
- 原始日志：`verify-vm-minimal-probe-2026-12-22.transcript.txt`（64 行，权威；L59 `lo NET_OK`；`.log` 被 `.gitignore` 忽略故以 `.transcript.txt` 入库）；JSON `parsed.net_interfaces/root_entries` 受 ANSI/echo 影响（日志为准；脚本解析后续修）。
- 口径：**QEMU VM（Alpine live/musl/TCG/`-nic none`）**；**≠** clean Windows/Fedora/RHEL/干净 Linux full 安装/Linux full cargo 测试/离线安装验收/真机/物理 UEFI/板卡/NPU/物理 air-gap；不关闭 IR/F；不写通过。
- 首次试跑 105.4s（PID 32000；net 命令无换行导致 45s 等待；已修正后重跑 58.9s 为最终证据）；两次均只清自有 PID、无下载/无 cargo。

## 3. F/IR/E/L 状态（事实；IR 结论归 independent/Lead）

- **F**：F-01 `0ad68c9d`（待 F-03 重建+Strict；IR-07 FIXED_AWAITING_REVIEW）、F-07 `3a46d68e`、F-05/F-06 `20b3299e`（F-05 余项 `release.yml` provenance 挂接→Lead/主线/verify；F-06 审计 SOP 已落）、DAP flake `d34a9985`、**F-02 第一片 `c79e4db3`**（D61 安装器 fail-closed/manifest 驱动/升级-降级-回滚/故障注入 smoke；本机夹具 ALL PASS；旧安装器 FAILED；**余项**：Inno 升级/回滚、离线、Linux deb/rpm/tar 升级/回滚、断电/磁盘/权限、clean VM）；**F-03 候选资产重建、F-04 环境回填待做**。本线 p4 复核（HEAD `c79e4db3`）：`dist/out` 仍 **8 findings**（旧 MIT/SBOM/sums/commit/Inno 未列）；`dist/stage` 3（hash/commit）；readiness `EVIDENCE_PRESENT=1/DEFECT=4`（REL-02/REL-06/GL10-S4/GL11D-06）、MISSING REL-04/REL-07；EV 计划 stale 12/ok 0/missing 2/drift 8；**F-03 重建前 clean VM 安装/升级/回滚不可作候选证据**。
- **IR（引自评审/矩阵；非本线判定）**：P0 IR-01/02/03 全 OPEN；IR-05 OPEN（Linux 首跑 `51025163299` preflight 失败→`d78d3c94` 修 `qemu-system-riscv`→**新 run 待回填**）；IR-06 OPEN/ENV_BLOCKED（VM 路线可覆盖 clean-VM/离线**部分**；真机/物理仍 ENV_BLOCKED；是否计入由 independent/Lead 定）；IR-07 FIXED_AWAITING_REVIEW（F-03+Strict）；IR-08 OPEN（F-03/F-02/F-05/F-06 余项）；IR-13/14 CLOSED_BY_REVIEW；L2 保持、L3 用户定。
- **E（环境）**：E 类环境项按 VM 口径重分类（详见 plan §2/§4）：GHA clean runners（VM）承接 W1/W2/L1/L2/L5/L6；本地 QEMU Alpine（既有资产）承接最小探针/L7；**本地 glibc VM/Fedora-RHEL/Windows 本地 VM 需镜像/ISO/重启后资源**；E-13（故障注入隔离环境）VM 快照可承接（需批准/window）；E-14（证据重生成窗口）仍待；E-15 评审资源；**真机/物理 UEFI/板卡/NPU/物理 air-gap 仍 ENV_BLOCKED（不可用 VM 替代）**。
- **L**：L-01（GHA Linux full+spike）、L-02（评审）、L-05（CI 增项）按 Lead；**L-11（arm64/target/§18.8 平台项）**：GHA `ubuntu-24.04-arm` VM 可作 arm64 Linux VM 证据；Windows arm64/target 包仍按 L-11；L-03/04/06..L-10 仍待。**新增待决**：GHA VM/本地 QEMU VM 是否计入 F-04/IR-06 clean VM 部分；容器 Fedora/Rocky 是否算 Fedora/RHEL 系证据；RHEL 订阅/真机范围；VM `-nic none` 计入"离线"边界（非物理 air-gap）；镜像下载同意；Windows ISO/许可；F-05 CI 挂接 owner；CI clean-env 增步/成本。
- **18:17 暂停**：用户重启启用 Hyper-V/WSL；重启后本线先重跑 `verify-vm-env-audit`（WHPX/Hyper-V/WSL 状态）、再按 Lead 窗口推进 glibc VM/GHA/F-03 后 clean 验证；**不自动重启/开新轮**。

## 4. 需 Lead/用户项（恢复后）

1. 用户重启后：确认 Hyper-V/WSL/WHPX 状态与是否提供 Windows ISO/许可；是否批准下载 Linux cloud image（Debian/Ubuntu/Fedora/Rocky；大小见 plan §4）。
2. 修复/主线：F-03 重建+Strict；F-02 余项（Inno 升级/回滚/Linux/离线）；F-05 `release.yml` 挂接；Linux 新 run 回填/观察期；候选旧+新资产保留。
3. Lead/independent：IR-05/06/07/08 复评；VM 证据口径（哪些计入 F-04/IR-06）；GHA clean-env 步骤增项批准（主线/Lead 实施）；真机/物理项保持 ENV_BLOCKED。
4. 本线恢复后：重审计环境；按批准窗口做本地 QEMU glibc/Fedora VM 或既有 Alpine 烟测重跑；F-03 后只读审计+clean-runner 证据核对；维护事实索引/追踪；不抢门/不改 CI/核心。

## 5. 诚实边界

- 探针/环境审计/矩阵均为**本轮静态/只读 + Lead 批准的最小 QEMU 探针**；**未做** clean full 安装/升级/回滚/离线、Fedora/RHEL、Windows 本地 VM、glibc VM、GHA 新步骤、F-03 后 clean 验证；未下载任何镜像；未改 CI/核心/共享；未跑 cargo/check。
- **VM≠真机**；GHA runner=Azure VM；`-nic none`=VM 层隔离非物理 air-gap；Alpine=musl 非 glibc full；探针≠clean full/Linux full；不宣称 Gate-L/Linux full/1.0/发布/真机通过；P0 GAP-03/07/25 不 waiver；IR 结论归 independent/Lead。
- **18:17 暂停**：本文件与四期交付为在途可提交边界；重启后恢复（不自动重启/开新轮）。
