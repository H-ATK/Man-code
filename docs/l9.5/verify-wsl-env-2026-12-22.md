# WSL Ubuntu 初始化后只读环境复扫（2026-12-22 19:05；task-14 P5/P6；**WSL=轻量 VM ≠ clean OS/真机**）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 18:50 恢复后确认：WSL 3.0.5 + Ubuntu（VERSION=2）已装并 Running；用户 `gumeng`（uid 1000，sudo 组）、root 可用；仓库挂载 `/mnt/c/Users/20823/Desktop/Man语言开发`；外网 `static.rust-lang.org` HTTP/2 200（localhost 代理 warning 未阻断）；base 无 cargo/clang/qemu；Lead 已在后台装 Linux 工具链（build-essential/clang/lld/llvm/qemu-system-x86/ovmf + Rust 1.100.1，与 CI 对齐）。
> 本文件：**只读复扫**结果（不跑 cargo/测试/构建/安装/下载；不改仓库；不碰后台安装进程）；证据：`scripts/verify-wsl-env.ps1` + `verify-wsl-env.sh` → `docs/l9.5/verify-wsl-env-2026-12-22.json`；Windows 侧环境审计 `verify-vm-env-audit-2026-12-22-wsl.json`；post-WSL WHPX 复测 `verify-vm-whpx-probe-2026-12-22-postwsl.*`；readiness `verify-release-readiness-2026-12-22-p6.json`（IR-16 对齐）。
> **口径**：WSL 是**轻量 VM（共享内核）**，**不是 clean OS**；不替代 GHA clean runner/本地 glibc VM/真机/物理 UEFI/板卡/NPU；未跑 cargo/构建/测试 ⇒ 不写通过；不替 independent 下结论。

## 1. 复扫结果（19:05；`verify-wsl-env-2026-12-22.json`）

| 项 | 值（只读探测） |
|---|---|
| WSL（Windows 侧） | WSL 3.0.5.0；kernel 6.18.58.1-1；WSLg 1.0.79；`wsl -l -v`：`* Ubuntu Running 2`；`wsl --status`：默认发行版 Ubuntu，版本 2 |
| 发行版 | **Ubuntu 26.04.1 LTS**（`/etc/os-release`）；`uname`：`Linux gumeng 6.18.58.1-microsoft-standard-WSL2 ... x86_64 GNU/Linux` |
| 用户/权限 | 探针以 `root`（UID 0）运行；Lead：用户 `gumeng`（uid 1000，sudo 组）、root 可用 |
| 仓库挂载 | **OK**：`/mnt/c/Users/20823/Desktop/Man语言开发`（脚本用显式 UTF-8 路径；`git -c safe.directory` 只读 HEAD=`431975d3`（19:05 快照）） |
| 工具链（19:05 **瞬时**；后台安装进行中，存在两次探测间竞态） | **已有**：clang 21.1.8、ld.lld 21.1.8（LLD 21.1.8）、llvm-as/llvm-dwarfdump/llvm-readobj/llvm-readelf/llvm-nm/llvm-objcopy/llvm-objdump 21.1.8、lld-link、gcc/g++/make、git、python3、curl；QEMU x86_64 10.2.1 在两次探测间装上；**当时未齐**：rustc、cargo（安装中）、qemu-system-aarch64/riscv64/riscv32（可能仍缺）；**LLVM 是 Ubuntu 21.1.8，不是 CI 的 23.1.7**（见 §4 影响） |
| 代理/网络 | WSL 报 localhost 代理未镜像/NAT 警告（Lead 已验证外网 `static.rust-lang.org` 200；warning 未阻断；cargo/apt 下载可能受代理配置影响） |
| 后台安装 | Lead 后台安装进程运行中（未碰/未取消）；本扫描只读 |

> 扫描方法：`wsl.exe -d Ubuntu -u root -e sh <脚本路径>` 在中文路径下 argv 编码失真 → 改为 **经 stdin 传脚本**（`Get-Content ... | wsl.exe -d Ubuntu -u root -e sh`），脚本内用显式 UTF-8 仓库路径；`git` 需 `-c safe.directory=<repo>`（drvfs 所有权告警，只读不改配置）。见 `scripts/verify-wsl-env.ps1`/`.sh`。

## 2. post-WSL WHPX 复测（19:02；Lead 批准窗口；37.0s；PID 26592）

- WSL2（Ubuntu Running、vmwp/vmmemWSL 活动）同时，QEMU WHPX 仍可用：`Windows Hypervisor Platform accelerator is operational`；Alpine 3.22.8 探针 `ok=True`；串口正常；`-nic none`；无下载/无 cargo/只清自有 PID；锁已释放；**证据** `verify-vm-whpx-probe-2026-12-22-postwsl.{json,transcript.txt}`。
- 口径：WHPX 探针 ≠ WSL/clean full/安装验收/真机；仍非致命 MSI warning 记录；TCG 仍为回退。

## 3. 与 IR-16 对齐（readiness/plan/P5）

- **IR-16 口径**：GHA clean runner + 本地 QEMU/Hyper-V Linux VM 可作 **clean VM/VM-offline 部分证据**（标虚拟、待实跑）；**WSL 是轻量 VM 非 clean OS**；Fedora/RHEL VM 需真镜像；Windows VM 需 ISO/许可；**真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED**。
- **`verify-release-readiness.ps1` 已按 IR-16 调整**：环境块新增 hypervisor_features/wsl_state/qemu_accel/vm_partial_evidence/real_hw_env_blocked；envBlockers 改为分层（WSL 轻量 VM 可用、GHA VM 部分证据、clean glibc VM/cloud image 待批准、Windows 本地 VM 需 ISO/许可、Fedora/RHEL 待镜像、离线/物理 air-gap 未验、真机/板卡/arm64 仍 ENV_BLOCKED）；**GL11D-07（Linux 宿主原生全量）与 GL11D-08（安装验收尾项）由 ENV_BLOCKED → PARTIAL**（有 VM/GHA 部分证据但未通过）；GL11D-01/02/03、REL-05 仍 ENV_BLOCKED；GL10-S4/REL-04 文案按 F-02 两片/VM 事实更新（状态仍 DEFECT/MISSING）。
- **readiness `-p6` 快照（HEAD `4ae932a4`；`verify-release-readiness-2026-12-22-p6.json`）**：31 项 = **EVIDENCE_PRESENT 1 / PARTIAL 19 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 4**（DEFECT：GL10-S4、GL11D-06、REL-02、REL-06；ENV_BLOCKED：GL11D-01/02/03、REL-05；BLOCKED：GL11D-04）；Gate-L `NOT_PASSED`；P0 GAP-25/07/03 `PARTIAL`；与 IR-16 分层一致；**未写通过**。
- 相关更新：`verify-vm-env-audit-2026-12-22-wsl.json`（WSL installed=true、`Ubuntu Running 2`、功能 Enabled、vmms Running）；`verify-vm-env-plan` §9；`parallel-verify-requests-p5` §5；`verify-evidence-package-index` §5.3。

## 4. WSL 用于 Linux full exit 101 复现（计划/边界；本文件不写结果）

- **现状**：Linux 第4跑 `51033858287`（`6aa0b1c`）Preflight 通过、`cargo test --workspace --no-fail-fast` 仍 exit 101；TAIL 注解未出现（IR-15 静态根因候选：GHA `shell: bash` 默认 `-e`，step 只 `set -uo pipefail` → cargo 101 立即终止，`code=$?`/TAIL 不可达；主线 B4-R6 修 CI：`set +e`/summary/分 crate；**ci.yml 截至 19:0x 仍未见改动**）。
- **WSL 复现方案（已备脚本 `scripts/verify-wsl-linux-diag.sh`；待工具链就绪 + Lead 窗口/与主线协调）**：
  1. `--no-run`：`cargo test --workspace --no-run`（只编译全部测试；捕获编译错；最小定向；不跑测试/全量门）；
  2. 若编译通过 → `--full`：`cargo test --workspace --no-fail-fast`（复现 exit 101；日志 `$HOME/man-wsl-logs/linux-full-<ts>-full.txt`；**这是 Linux full 复现，不是 `check.cmd` 全量门**；不跑 fmt/clippy/conformance/H1/H2/H3）；
  3. 或 `--crate <name>` 定位失败 crate。
  - `CARGO_TARGET_DIR=$HOME/man-target-linux`（WSL ext4；不写 Windows `target/`，避免 drvfs 慢/污染仓库）；**不改仓库源码**；日志留 WSL 家目录，随后只读复制回 `docs/l9.5/verify-wsl-linux-full-*.txt`（被 `.gitignore` 的 `.log` 不用；用 `.txt`）。
- **注意**：① 工具链：Ubuntu 装的是 **LLVM 21.1.8**（CI 用 LLVM 23.1.7）；`clang/ld.lld/llvm-*` 版本差异可能影响部分测试（如可复现/DWARF/UEFI 断言）；复现结果需标注"WSL Ubuntu 26.04 + LLVM 21.1.8"，不能冒充 CI 23.1.7 环境；② QEMU：至少需 `qemu-system-x86_64`（已有 10.2.1）+ `ovmf`；aarch64/riscv QEMU 若缺则相应测试自跳过（不影响 exit 101 首因定位的编译/常驻测试部分）；③ WSL2 共享内核、`/mnt/c` drvfs 慢（target 放 WSL ext4 缓解）；④ 不跑全量门、不抢门、不替主线修核心；结果/首因交主线/Lead。
- **待 Lead 确认**：工具链就绪后由 verify 先跑 `--no-run` 还是主线已执行（避免重复）；WSL 复现窗口；是否允许 `--full`（约数分钟）或只做 `--no-run` + 最小 crate 定向。

## 5. 未做/边界

- **未做**：cargo/测试/构建（WSL 与 Windows 均未跑）；工具链就绪后的二次复扫；exit 101 复现；skip/覆盖审计（需新 run 日志或 WSL 完整日志）；F-03 重建后 clean VM/升级/回滚/离线（F-03 未做）；F-04 回填；独立评审结论。
- **边界**：WSL 是轻量 VM 非 clean OS；Ubuntu 26.04 + LLVM 21.1.8 ≠ CI Ubuntu + LLVM 23.1.7；WHPX/TCG 探针 ≠ Linux full/安装验收/真机；不写通过；不宣称 Gate-L/Linux full/1.0/发布/真机通过；P0 不 waiver；IR 结论归 independent/Lead。
