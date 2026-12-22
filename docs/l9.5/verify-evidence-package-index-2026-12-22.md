# 验证证据/事实索引（供独立评审与 Lead 核对；2026-12-22 三期草稿）

> 角色：并行 AI-2 `verify-release`（task-7）。**只提供事实/路径/原始数据索引，不做评审结论、不代替 `independent-review`**；独立评审的结论/级别/发现处置由其报告与 Lead 决定。
> 快照：2026-12-22 三期（HEAD 以 `git rev-parse HEAD` 为准；本轮分析时 HEAD `e45db80a`，随后 Lead 提交 `06970eb3`；B4-R3 门中只读，未跑 cargo/QEMU/VM/构建）。**14:00 暂停**：本文件为在途可提交边界。
> 用法：评审员按"证据 → 生成 commit/日期 → 复现命令 → 已知漂移/未验"核对；任何"通过/未过"请以原始文件与独立复跑为准，本索引不作结论。

## 1. 证据文件与事实（快照值；以文件/JSON 实际读取为准）

| 事实域 | 文件 | 生成时 commit/日期（来自文件） | 内容/口径 | 复现/核对 |
|---|---|---|---|---|
| 当前状态 | `status/manifest.json`、`HANDOFF.md`、`规划清单/Man三环Gate清单.md` | 以 HEAD/主线每轮更新为准 | Gate-L `NOT_PASSED`；无发布；P0 GAP-03/07/25；tests/round | 只读；`verify-release-readiness` 读 HEAD 版 manifest |
| 权威 GAP 表 | `设计文档/22-规范缺口与冻结条件.md` | 2026-12-22 主线/Lead 更新 | GAP-01..32 状态；P0=GAP-03/07/25（`PARTIAL`）；GAP-31 `OPEN` | 只读解析（`verify-release-readiness` 的 `gap_summary`） |
| 编译器正确性 | `docs/l9.5/conformance-report.json` | `commit=4dd21e9` / 2026-12-20T21:57 | 15 tests、正 108/负 118、目标机 15（QEMU 仿真）、H2 差分 5 档、退出码 12/stdout 8/生成式 6/随机 4、探针 8/归档 10、文法 65 规则/77 样本、groups 226/226 | `scripts/conformance-report.ps1`（需 LLVM/QEMU；候选重生成未做） |
| 真实负载性能 | `docs/l9.5/real-bench-report.json`、`real-bench-report-release.json` | `git_head=30c05ef6` / 2026-12-21 | 6 负载、reps 5、真中位（debug 0.974 / release 1.007）、RSS 字段、checksum 一致 | `scripts/real-bench.ps1`（debug/release；需 clang；候选重生成未做） |
| H3 压测 soak | `h3-soak-report.json`、`h3-soak-report-scale2.json` | 2026-12-21T07:22/07:23（无 git_head） | scale1×5（32.14s）、scale2×3（33.29s）；`hours_requested=0` | `scripts/stress-h3-soak.ps1`；过夜 `-Hours 8` 未跑 |
| H2 夜间 | `h2-nightly-2026-12-20.json` | 2026-12-20 | 单批 30 例（H1 2000、smoke 80k、642.3s） | `scripts/fuzz-long.ps1`；多批/连续夜间未跑 |
| Linux ELF 可复现 | `linux-elf-repro.json` | `commit=cde047e` / 2026-12-15 | 两次 clean build 同哈希（cde047e 树）；smoke；**仅交叉构建** | `scripts/linux-elf-repro.ps1 -RunSmoke`（需 musl/QEMU） |
| Linux 宿主可移植性 | `linux-host-audit.json` | `git_head=30c05ef6` / 2026-12-21 | `cargo test --workspace` 仅 Windows；WSL/Docker 不可用；风险登记 | `scripts/linux-host-audit.ps1`（只读） |
| Linux 测试可移植性 spike | `docs/l9.5/linux-test-portability-scan-2026-12-22.json` + `linux-test-portability-spike-2026-12-22.md` | 快照 `e45db80a`（计数取 evidence-counts `e143a7c4` 快照） | 76/45 文件分类、工具/行号/适配 A-01..A-14、Linux full v1 建议；**静态未执行** | `scripts/linux-verify-portability-scan.ps1`（只读） |
| 测试计数快照 | `docs/l9.5/evidence-counts.json` | `commit=e143a7c4` / 13:21:53（快照 totals 1753/ignored 6） | 逐 bin tests/ignored | `scripts/evidence-counts.ps1 -Update`（需 cargo）；`-CheckOnly` |
| 安装/发布历史证据 | `docs/l7/acceptance-18.8.md`、`docs/l9.5/ci-runs-2026-12-16.md`、`docs/l6/repair-28x-*`、`repair-408-*` | 至 2026-12-20（acceptance）；ci-runs 至 2026-12-19/20 | runner full deb/rpm/Inno/tar、D61/Inno smoke、历史 CI | 只读；未重跑；clean VM/Fedora/回滚/离线未验 |
| 独立评审 | `docs/l9.5/independent-review-plan-2026-12-22.md`、`independent-review-report-2026-12-22.md`、`independent-review-findings-2026-12-22.json`（`independent-review` 产出；本线未审/未改） | 2026-12-22 三期（WIP/提交以 git/Lead 为准） | 独立评审自述级别（L2 受限/只读等）与发现；**结论归评审员/Lead** | 阅读其文件；本线不代写结论 |
| 本线审计 | `verify-release-readiness-2026-12-22.json`、`verify-evidence-regen-plan-2026-12-22.json`、`verify-fault-injection-cases-2026-12-22.json`、`verify-install-artifacts-*.json` | 快照 2026-12-22（见各自 `generated_at`/`git.head`） | 31 项审计/证据新鲜度/29 故障用例/产物审计 | `scripts/verify-release-readiness.ps1`、`verify-evidence-regen-plan.ps1`、`verify-fault-injection-cases.ps1`、`install-verify-artifacts.ps1`（均只读；不跑 cargo/QEMU/VM） |

## 2. 已知漂移/未验（事实，不是评审结论）

- **证据过期**：conformance（`4dd21e9`）、real-bench/linux-audit（`30c05ef6`）、elf-repro（`cde047e`）、h3/h2（2026-12-21/20）均早于当前树（2026-12-22）；候选 commit 重生成未做（`verify-evidence-regen-plan-2026-12-22.json`：14 项，stale 12 + missing 2；drift 9；首期审计 drift 11 条，口径不同）。
- **清单/证据不一致**：首期审计（快照 `30b947d8`）见 manifest grammar `64/26` vs 报告 `65/77`、groups `211` vs `226`；**主线 B4-R3 已刷新 M-02**（`e7249d7e`：grammar 69/17/11、groups 226、conformance 108+118=226、报告 commit 标 stale）；**conformance 报告仍为 `4dd21e9`（stale；M-01 待候选重生成）**；`manifest.commit` 随轮变化；`linux_elf_repro` 指旧 commit。→ `REL-06`/`M-01`/`M-02`。
- **发布元数据**：`dist/sbom.ps1`/`make-rpm.py`/`dist/stage` 旧 MIT（仓库 `LICENSE=LicenseRef-MITNC-1.0`）；`dist/out` 与本地 `SHA256SUMS` 不一致/旧（`REL-01/REL-02`；F-01/F-03）。**修复 AI 已放行（F-01 优先）；本线未复核修复结果**（门中只读；恢复后按窗口复跑 `install-verify-artifacts`/`verify-release-readiness`）。
- **未执行环境**（不写通过）：clean Windows VM、Fedora/RHEL、干净 Linux VM、离线、升级/降级/回滚（Inno/回滚无 smoke）、Windows arm64、x86_64 真机+UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、多机/RSS、Linux 宿主全量（GHA Linux full 未跑；spike 仅静态）、真实驱动/Pure dogfood（D72 后置）。
- **独立评审**：R1–R20 单评审员只读（非审计级）；当前树评审由 `independent-review` 进行（自述级别/发现见其报告）；**不把 L2 受限/只读视作 L3/审计级完成**（由 Lead/用户定）。
- **CI/release live 状态**：本机无 `gh`/token，未核验候选 run；历史记录见 `ci-runs-2026-12-16.md`/`acceptance-18.8`。

## 3. 不可当作证据的内容

- 手写文档/台账里的数字（仅作索引；以 `status/manifest.json`、证据 JSON、门日志为准）；本索引/审计 JSON 的静态分类（未执行）；`docs/l9.5` 的旧报告（过期 commit）；runner smoke 当作 clean VM；QEMU 当作真机；`rpm --root --nodeps` 当作 Fedora dnf；Alpine QEMU 当作干净 Linux；dev-latest 当作正式发布；GitHub-hosted 上的 Linux/QEMU 当作 clean VM/真机。
- 本线 `EVIDENCE_PRESENT`/`PARTIAL` 等状态是**证据审计状态**，不是门状态；Gate-L 以 `status/manifest.json`+三环为准（当前 `NOT_PASSED`）。

## 4. 快速复核命令（只读；不跑 cargo/QEMU/VM；门/锁中可运行）

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-release-readiness.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-evidence-regen-plan.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-fault-injection-cases.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-verify-portability-scan.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1   # 本地 dist/out（预期 findings）
```
> 需要 cargo/构建/QEMU/VM 的复现（conformance/real-bench/soak/elf-repro/安装）必须由 Lead 安排窗口；本线未运行；见 `evidence-regeneration-plan-2026-12-22.md` 与 `release-independent-review-plan-2026-12-22.md` §5。

## 5. 边界

- 本索引只列事实/路径/已知缺口；**不做 supported/unsupported 判定、不评级、不替代独立评审**；评审发现与处置以 `independent-review` 报告 + 被评方响应 + Lead/用户决定为准。
- 未声称 Gate-L 通过/1.0 完成/发布；未把未执行环境写通过；**14:00 暂停**：F-01/F-05/F-06 复核、Linux full 首跑、候选证据重生成等留待恢复后按 Lead 窗口执行。
- 相关：`verify-evidence-package-index` 配套 `release-independent-review-plan-2026-12-22.md`、`release-checklist-2026-12-22.md`、`evidence-regeneration-plan-2026-12-22.md`、`parallel-verify-requests-p3-2026-12-22.md`。

## 5.1 18:1x 快照与 VM 决策事实（2026-12-22；只读审计 + Lead 批准的最小 QEMU 探针；**VM≠真机**；非评审结论）

- **VM 决策（用户问/Lead 定）**：VM 可用于 clean OS/安装/升级/回滚/离线/Linux full，**必须标 VM/虚拟，不冒充实机/物理 UEFI/板卡/NPU**；GHA clean runners = **GitHub-hosted VM（Azure）**；本地 QEMU Linux VM + GHA VM 可作为 IR-06/F-04 的 clean VM/VM-offline **部分**证据；Fedora/RHEL 需真镜像；`-nic none` 仅 VM 层隔离、非物理 air-gap；**真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED**；最终关闭由 independent/Lead 定（本线不代判）。
- **环境审计**（`verify-vm-env-audit-2026-12-22.json`；HEAD `2b11e209`；只读）：Win11 Pro 10.0.26300/32GB(10.5GB free)/16 逻辑核/1.2TB free；**非管理员**；`HypervisorPlatform`/`Hyper-V-All`/`VirtualMachinePlatform`/`WSL` 功能 **Disabled**（需 admin+重启；用户 18:17 暂停去重启启用）；QEMU 9.2.94（`tcg`+`whpx` 编入；WHPX 需功能启用；TCG 实测可用）；既有本地 `alpine-virt.iso`(65MB)+`alpine-boot`(vmlinuz/initramfs/modloop)+musl lanc(12-15)；**无 Windows ISO/许可、无 cloud image（未下载）**；无 gh/token；`release.yml` jobs=`linux-full`/`windows-full`（GHA VM：Inno/zero-residue/deb/rpm--root/tar）；`ci.yml` jobs=`test`/`linux-full`（`linux-full` 观察期）。
- **本地 QEMU Alpine 最小探针**（`verify-vm-minimal-probe-2026-12-22.md/.json/.log`；Lead 批准窗口；无下载/无 cargo；`-nic none`；`-accel tcg`；只清自有 PID；锁已释放）：最终跑 18:17:14 起 **58.9s**、PID 29136、`ok=True`；**Alpine 3.22.8**/kernel 6.12.115-0-virt x86_64/PID1 init/root/PATH 干净；访客仅 `wget`，**无 rustc/cargo/clang/gcc/g++/make/git/python3/curl/ld.lld/llvm-as**；`/sys/class/net` 仅 `lo`（log L59）；原始日志 64 行入库（权威）；JSON `net_interfaces/root_entries` 解析受 ANSI/echo 影响（日志为准）。**口径：QEMU VM（Alpine/musl/TCG/`-nic none`）≠ clean Windows/Fedora/RHEL、≠ 干净 Linux full 安装、≠ Linux full cargo、≠ 离线安装验收、≠ 真机/物理 UEFI/板卡/NPU**；不关闭 IR/F、不写通过。
- **F/IR/Linux 现状（18:1x；事实）**：F-01 `0ad68c9d`、F-07 `3a46d68e`、F-05/F-06 `20b3299e`、DAP `d34a9985`、**F-02 第一片 `c79e4db3`**（D61 安装器 fail-closed/manifest 驱动/升级-降级-回滚/故障注入 smoke；本机夹具 PASS；余项 Inno/离线/Linux/中断/权限/clean VM）；**F-03/F-04 待**；`dist/out` 仍 8 findings、stage 3；本线 p4 审计（HEAD `c79e4db3`）：readiness `EVIDENCE_PRESENT=1/PARTIAL=17/MISSING=2/ENV_BLOCKED=6/BLOCKED=1/DEFECT=4`（REL-02/REL-06/GL10-S4/GL11D-06）；EV 14 项 stale 12/missing 2/drift 8；Linux 首跑 `51025163299` preflight 失败（缺 qemu-system-riscv64/32）→`d78d3c94` 修→**新 run 待回填**；IR-05 OPEN、IR-06 OPEN/ENV_BLOCKED、IR-07 FIXED_AWAITING_REVIEW（F-03）、IR-08 OPEN、IR-13/14 CLOSED_BY_REVIEW、P0 IR-01/02/03 OPEN（引自评审/矩阵；非本线判定）。
- **四期交付**：`verify-vm-env-plan-2026-12-22.md`（矩阵/落地/资源/决策/CI 建议）、`verify-vm-env-audit-*`、`verify-vm-minimal-probe-*`、`scripts/verify-vm-env-audit.ps1`、`scripts/verify-vm-minimal-probe.ps1`、`parallel-verify-requests-p4-2026-12-22.md`；**18:17 用户暂停**（重启启用 Hyper-V/WSL）——在途可提交边界；重启后先重审计环境。
- **未验不变**：clean full/升级/回滚/离线安装、Fedora/RHEL、Windows 本地 VM（ISO/许可）、glibc VM（镜像）、交互 UAC、物理 UEFI/真机/板卡/NPU/物理 air-gap、Linux 新 run；Gate-L `NOT_PASSED`；P0 GAP-25/07/03 `PARTIAL`；GAP-31 OPEN；无发布。

## 5.2 18:5x 重启后/P5 快照事实（2026-12-22；只读审计 + Lead 批准 WHPX 探针；**VM≠真机**；非评审结论）

- **环境（重启后；`verify-vm-env-audit-2026-12-22-postrestart.json`；HEAD `3879f705`）**：Hyper-V/WHPX/VirtualMachinePlatform/WSL 功能均 **Enabled**；HypervisorPresent=True；`vmms=Running`、`vmcompute=Running`；**WSL 仍未装**（`wsl --version/--status/-l` 报需 install；更新进程 `wsl.exe` 运行中，未碰/未取消；发行版未装）；QEMU 9.2.94（tcg+whpx）；非管理员；无 gh/token；无 cargo/check/QEMU 残留。
- **WHPX 探针（Lead 批准窗口 18:53；`verify-vm-whpx-probe-2026-12-22.{md,json,transcript.txt}`）**：QEMU 输出 `Windows Hypervisor Platform accelerator is operational`；**`-kernel/console=ttyS0` 串口正常**（旧 `linux-smoke.ps1` L13「WHPX 无串口」不再作为当前事实）；Alpine 3.22.8/kernel 6.12.115-0-virt x86_64；访客仅 `wget`，无 rustc/cargo/clang/gcc/g++/make/git/python3/curl/ld.lld/llvm-as；`/sys/class/net`=`lo`（transcript L61-62）；**37.9s**（TCG 同脚本 18:17 为 58.9s；单次样本非性能证据）；无下载/无 cargo/无构建/只清自有 PID；非致命 stderr `whpx: injection failed, MSI (0,0) ... lost (c0350005)`；**未触发 TCG 回退**（WHPX 成功）。**口径：WHPX/TCG 探针 ≠ WSL/clean full/安装验收/真机**；不关闭 IR/F。
- **Linux 第4跑（`51033858287`/`6aa0b1c`；主线回填，本机无 gh/token 未核日志）**：Preflight 通过；`cargo test --workspace --no-fail-fast` **仍 exit 101**；TAIL 注解未出现在 check-run（仅 Node warning + exit 101）；观察期 `continue-on-error`；**未定位/未写通过**；诊断建议见 `verify-linux-full-run4-2026-12-22.md`；skip-audit 待日志（**未做**）。
- **F-03/F-04**：**F-03 未做**（`dist/out` 仍旧；P5 审计：`dist/out` 8 findings、stage 3；`REL-02/REL-06` 仍 DEFECT；F-01 待 F-03+Strict/IR-07 FIXED_AWAITING_REVIEW）；**F-04 未回填**；F-02 第二片 `0c7224aa`（Inno 升级/回滚 smoke ALL PASS；余项：断电/权限/离线/Linux/卸载器损坏/clean VM）；F-05 release.yml 挂接未做；F-06/F-07 已落。
- **P5 只读审计（HEAD `3879f705`；`verify-*-2026-12-22-p5.json`）**：readiness `EVIDENCE_PRESENT=1/PARTIAL=17/MISSING=2/ENV_BLOCKED=6/BLOCKED=1/DEFECT=4`（GL10-S4/GL11D-06/REL-02/REL-06）；EV 14 项 stale 12/ok 0/missing 2/drift 8（manifest.commit `027fb10f`；conformance `4dd21e9`；real-bench/linux-audit `30c05ef6`；elf `cde047e`）；`dist/out` 8 findings、stage 3；Linux run4 未绿；**未宣称通过**。
- **未验/待资源**：WSL（未装）；本地 glibc VM/Fedora/Rocky（cloud image 未下载，需同意）；Windows 本地 VM（ISO/许可）；Linux full 完整日志/skip 审计（无 gh/token）；F-03 后 clean VM/升级/回滚/离线；F-04 回填；真机/物理 UEFI/板卡/NPU/物理 air-gap 仍 ENV_BLOCKED。**GHA VM + 本地 QEMU VM 可作 IR-06/F-04 的 clean VM/VM-offline 部分证据；关闭归 independent/Lead。**

## 5.3 19:0x WSL 初始化后 / IR-16 对齐快照事实（2026-12-22；只读；不跑 cargo/构建；**WSL 非 clean OS；VM≠真机**；非评审结论）

- **WSL 状态**（`verify-wsl-env-2026-12-22.{md,json}`；只读复扫；`scripts/verify-wsl-env.ps1/.sh`）：WSL 3.0.5.0 / kernel 6.18.58.1-1；**Ubuntu 26.04.1 LTS**；`wsl -l -v`：`* Ubuntu Running 2`；用户 `gumeng`（uid 1000，sudo）/root；仓库挂载 `/mnt/c/.../Man语言开发` OK（只读 HEAD 快照 `431975d3`）；19:05 瞬时工具链：clang/ld.lld/llvm-* **21.1.8**、lld-link、gcc/g++/make、git/python3/curl 已有；rustc/cargo 后台安装中（未齐）；QEMU x86_64 10.2.1（探测间装上）；**LLVM 21.1.8 ≠ CI 23.1.7**；localhost 代理未镜像/NAT warning 未阻断外网；**未跑 cargo/构建/安装/下载**。
- **post-WSL WHPX 复测**（Lead 批准窗口 19:02；`verify-vm-whpx-probe-2026-12-22-postwsl.*`）：WSL2 Running 时 QEMU WHPX 仍可用（`Windows Hypervisor Platform accelerator is operational`；37.0s；PID 26592；Alpine 3.22.8；串口正常；无下载/无 cargo/只清自有 PID；锁已释放）；非致命 WHPX MSI warning 仍有；TCG 回退可用；**仅探针 ≠ WSL/clean full/真机**。
- **IR-16 对齐（readiness/plan/P5）**：`verify-release-readiness.ps1` 环境块/blockers 分层（GHA clean-runner VM + 本地 QEMU/Hyper-V/WSL 部分证据；WSL=轻量 VM 非 clean OS；真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED）；**GL11D-07/GL11D-08 → PARTIAL**；GL11D-01/02/03 + REL-05 仍 ENV_BLOCKED；`verify-release-readiness-2026-12-22-p6.json`：`EVIDENCE_PRESENT=1/PARTIAL=19/MISSING=2/ENV_BLOCKED=4/BLOCKED=1/DEFECT=4`（DEFECT：GL10-S4/GL11D-06/REL-02/REL-06）；`verify-vm-env-audit-2026-12-22-wsl.json`：WSL installed=true、Ubuntu Running 2、功能 Enabled、vmms Running；`verify-vm-env-plan` §9、P5 追踪 §5 同步；未写通过。
- **exit 101 复现准备**：`scripts/verify-wsl-linux-diag.sh`（`--no-run` 编译定向 → `--full` 复现 → `--crate` 定位；target 在 WSL ext4 `$HOME/man-target-linux`；日志 `$HOME/man-wsl-logs/*.txt`；不跑 check.cmd/fmt/clippy/conformance/H1/H2/H3；不改源码/CI/核心）；**待工具链就绪 + Lead 窗口/与主线协调**；Ubuntu 26.04 + LLVM 21.1.8 与 CI 23.1.7 差异需标注；未执行 ⇒ 不写结果/通过。
- **IR-15/F-03**：IR-15 静态根因候选（GHA `shell: bash` 默认 `-e`；`set -uo pipefail` 下 cargo 101 立即终止 → `code=$?`/TAIL 不可达）；ci.yml 截至 19:0x 仍未见 `set +e`/summary/分 crate 改动（B4-R6 在途）；新 run 日志/skip 审计待；**F-03 未做**（dist/out 仍旧；p6 审计 8 findings、stage 3；F-01 待 F-03+Strict）；F-04/F-05 余项待。
- **未验不变**：clean full/升级/回滚/离线安装、Fedora/RHEL、Windows 本地 VM（ISO/许可）、glibc cloud VM、交互 UAC、物理 UEFI/真机/板卡/NPU/物理 air-gap、Linux full 通过、新 run；Gate-L `NOT_PASSED`；P0 GAP-25/07/03 `PARTIAL`；无发布；P0 不 waiver；IR 结论归 independent/Lead。

## 5.4 19:3x 快照事实：F-03 候选资产 + Linux 第 6 跑首因 + readiness/EV p7（只读；不跑 cargo/构建/安装器；非评审结论）

- **F-03 已提交 `cbd5d1b1`（修复 AI 469；候选 C=`0c7224aa`；`docs/l7/release-candidate-assets-2026-12-22.md`、`docs/l6/repair-469-*`）**。**本线只读复核（资产稳定后；`verify-f03-candidate-audit-2026-12-22.md`）**：`install-verify-artifacts -ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` → **exit 0 / OK（self-consistent；findings 0）**；`-PackageDir dist\stage -ExpectCommit 0c7224aa -Strict` → **exit 0 / OK**；`dist\provenance.ps1 -ArtifactsDir dist\out -Commit 0c7224aa -Strict` → **exit 0（assets=4、sums_ok=True、unlisted=0；is_release=false/is_signed=false）**；JSON `verify-f03-{artifacts,stage,provenance}-2026-12-22.json`。本地 `dist/out` Windows 候选：full 143.03MB、portable 1.69MB、Inno 85.56MB、SHA256SUMS（旧 12-12/12-13 已替换）。
- **F-03 余项/未关**：① **Linux 3 资产（tar/deb/rpm）未本地化/未本地全量 Strict**（dev-latest/CI run 502@C；digest 已核；未下载）；② **dev-latest portable 仍 12-12 旧** + `release-provenance.json` 未挂接上传（F-05 余项；需 CI 改动）；③ F-04 clean VM/安装/升级/回滚/离线**未执行**（无 Windows 交互 VM/ISO、无 glibc cloud image、WSL Rust 未成、GHA 日志无 token）；④ F-02 余项（断电/权限/离线/Linux/卸载器损坏/clean VM）；离线 smoke 仍缺（REL-04 MISSING）。
- **F-01/F-04/F-05 状态**：F-01 许可/SBOM 修复（`0ad68c9d`）+ F-03 候选本地 Windows Strict 已具备；**F-01 仍待 F-03 全量/余项 + independent/Lead 复评**（本线不自行关闭）；F-04 未执行（候选 Windows 资产已可作输入；未跑不写通过）；F-05 生成器/审计步骤/候选 provenance 已落，**release.yml 挂接上传未做**；F-06/F-07 已落。
- **Linux full 第 6 跑首因（`8a7c77e5` 主线回填；本机无 gh/token 未核 job 日志）**：run `51041842451`（head `35110f54`，含 set +e/--no-run/注解）：Preflight 通过；**`--no-run` 通过（Linux 编译/链接 OK）**；`cargo test` 仍 exit 101；**注解生效**：`find_tool_tests` 2 项（`main.rs:2415/2445` 硬编码 `C:\` 在 Unix `parent()` 语义）+ 失败二进制含 `manc/audit`、`lanc/const_eval_float_cast`、`lanc/checks`。`8a7c77e5` 已修 find_tool_tests 平台无关 + CI 注解升级（summary+FAILNAMES+panicked 对）；**其余失败待第 7 跑定位**；观察期未绿；**skip/覆盖审计仍未做**；IR-15 仍 OPEN。
- **readiness p7（HEAD `cbd5d1b1`）**：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（较 p6 DEFECT 4→2：GL10-S4→PARTIAL、REL-02→PARTIAL；余 DEFECT=GL11D-06、REL-06；REL-01 EVIDENCE_PRESENT；ENV_BLOCKED=GL11D-01/02/03、REL-05；MISSING=REL-04/REL-07；BLOCKED=GL11D-04）；EV p7：**stale 11 / ok 1（EV-ARTIFACTS）/ missing 2（EV-H3-OVERNIGHT、EV-SBOM-LICENSE）/ drift 8**；M-01 未做。
- **WSL**：Rust 两路并发 + static 慢；Lead 取消 root 路后无 rustup 进程/toolchain（partials ~54MB）；**决定暂不重装/换镜像**；`--no-run` 待 Lead 通知；最快日志来源=主线新 CI run。
- **未验不变**：clean VM 安装/升级/回滚/离线、Fedora/RHEL、Windows 本地 VM、glibc cloud VM、交互 UAC、物理 UEFI/真机/板卡/NPU/物理 air-gap、Linux full 通过、第 7 跑；Gate-L `NOT_PASSED`；P0 GAP-25/07/03 `PARTIAL`；无发布；P0 不 waiver；IR 结论归 independent/Lead。

## 5.5 19:4x 快照事实：F-03 Linux 资产下载尝试（BLOCKED/超时）+ dev-latest 非候选集（只读；非评审结论）

- **尝试（Lead 批准；仅 Linux tar/deb/rpm；C=0c7224aa/run 502；不下载 cloud image/Windows ISO）**：GitHub API 匿名可达（HTTP 200；dev-latest release 479127198；assets=8）；`SHA256SUMS-linux`（291B，sha256 `40c0a7c2…`）与 `SHA256SUMS`（514B，`14654667…`）已下载并核对 API digest；**API digest ↔ SHA256SUMS-linux 逐行一致**（rpm `e00d2d6a…` 129,346,875B；tar `1e25dd6d…` 174,044,716B；deb `c3d0e2b1…` 172,845,318B；即候选文档期望）。大资产：无 `--ssl-no-revoke` 时 HEAD 20s 超时（schannel `CRYPT_E_REVOCATION_OFFLINE`）；加后 2MB range HTTP 206、60.6s（**34,591 B/s ≈ 2.08MB/min**）；总 **476,236,909B（454.2MB）** → 约 3.6–3.8h → **BLOCKED/超时（按 Lead 不阻塞）**；未下载大资产；`-4`/`--http1.1` 探测 rpm 返回 404（异常）。证据：`verify-f03-linux-assets-attempt-2026-12-22.{md,json}`、`verify-f03-devlatest-SHA256SUMS{,-linux}-2026-12-22.txt`。
- **F-03 余项保持**：Linux 3 资产未本地化/未本地全量 Strict；本地 6 资产+两 sums Strict/provenance 未做；**F-03 未全关**；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；F-04 未执行；F-05 release.yml 挂接未做。
- **dev-latest 非候选一致集（事实）**：dev-latest `SHA256SUMS`：full `d72e2895…`（153,457,626B）、Inno `be3812f4…`（89,791,039B）、**portable `baee3aba…`（834,480B；旧 12-12）**；无 `release-provenance.json`。本地 F-03 重建：full `c0c73c49…`（149,973,531B）、portable `a377b477…`（1,772,132B）、Inno `788f5538…`（89,712,234B）→ **同 C 两个 Windows 构建集不同**；候选集口径（本地重建 vs CI-run-502；F-04 用哪套/是否重发 dev-latest）需 Lead/independent 明确；dev-latest 上传/portable/provenance = F-05/CI（主线/Lead）。
- **未验不变**：Linux 资产本地 Strict/provenance；F-04 clean VM/安装/升级/回滚/离线；Fedora/RHEL；Windows 本地 VM；WSL Rust 未成；第 7 跑日志/skip 审计未做；IR-15 仍 OPEN；Gate-L `NOT_PASSED`；P0 `PARTIAL`；无发布；IR 结论归 independent/Lead。

## 5.6 19:45–19:5x 快照事实：D107 候选口径 + a7ae78bf 修剩余 3 项 + Lead 代理下载 + readiness p8（只读；非评审结论）

- **D107（Lead 决策）**：候选 C 必须是**一致的 CI/dev-latest 发布集**（同 C Windows full/portable/Inno + Linux tar/deb/rpm + SHA256SUMS + release-provenance.json）；**本地 Windows 重建仅 pre-audit、不得与 CI Linux 混用**；dev-latest 当前不合格（portable 旧 12-12 + `release-provenance.json` 缺）→ 需 **F-05/CI 重发 portable+provenance**（主线/Lead）；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；**F-03 未全关**；**F-04 用一致集待做**。
- **Linux 3 资产**：Lead 用系统代理 `127.0.0.1:60721` 后台下载到 `C:\Users\20823\Desktop\Man大文件\f03-linux-0c7224aa`（~1h；仅预审；本线不干预）；完成后本线做 pre-audit（SHA256 vs SHA256SUMS-linux/API、魔数、tar manifest commit 若可读、干净预审目录 `-Strict`+provenance）；最终以重发一致集为准；本线直连已 BLOCKED（`verify-f03-linux-assets-attempt-*`）。
- **Linux full 第 7 跑**：`a7ae78bf` 修剩余 3 项（main.rs 宿主 ELF 链接 `-lm`/`frem→fmod`；manc audit 不可写输出路径按平台；checks target 删 host 用例按平台取 host triple；CI FAILNAMES 精确匹配）；第 6 跑 5 项失败均已有修复；**第 7 跑待回填/未绿**；skip/覆盖审计**未做**；IR-15 仍 OPEN。
- **F-02 余项进展**：`e6456fa6`（manifest 损坏 fail-closed + 部分旧安装卸载）、`7b038ba0`（D61 升级事务化：备份→失败回滚）已提交；硬断电/强杀无 journal、磁盘不足回滚路径、Inno 卸载器损坏/离线/Linux/clean VM 仍待。
- **readiness p8（HEAD `a7ae78bf`；`verify-release-readiness-2026-12-22-p8.json`）**：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（同 p7；REL-02=PARTIAL 含 D107 口径 + Linux 预审 + dev-latest 不合格；REL-01=EVIDENCE_PRESENT 但 F-01 保持 FIXED_AWAITING_REVIEW/OPEN；GL10-S4=PARTIAL 含 D107；DEFECT=GL11D-06/REL-06）；EV p7 仍 stale 11/ok 1（EV-ARTIFACTS）/missing 2/drift 8；WSL Rust 暂不重装（未跑 `--no-run`）；无发布；未写通过。
- **未验不变**：Linux 资产本地 Strict（仅预审待完成）、dev-latest 一致集、F-04 clean VM/安装/升级/回滚/离线、Fedora/RHEL、Windows 本地 VM、交互 UAC、物理 UEFI/真机/板卡/NPU/物理 air-gap、Linux full 通过/第 7 跑；Gate-L `NOT_PASSED`；P0 `PARTIAL`；IR 结论归 independent/Lead。

## 5.7 19:5x 快照事实：F-03 Linux 3 资产预审（快照=`8a7c77e5`，非 `0c7224aa`）+ dev-latest 19:43/19:48 更新 + 候选未冻结（只读；非评审结论）

- **下载**（Lead 代理 `127.0.0.1:60721`；19:45–19:50；`Man大文件\f03-linux-0c7224aa`）：rpm 129,303,741B `bc9c9196…`；tar 174,033,158B `44352886…`；deb 172,845,304B `45fa32cf…`；`SHA256SUMS-linux.new` 291B sha256 `d2e636c6…`。
- **关键：下载快照为 `8a7c77e5`，不是 C=`0c7224aa`**：dev-latest 在 **19:43/19:48** 被 release run `51047261667`（head `8a7c77e5`；success；11:35:22Z–11:48:15Z）更新；tar/deb 内 manifest commit=`8a7c77e5…`、llvm 23.1.7；旧预期 `e00d2d6a…`/`1e25dd6d…`/`c3d0e2b1…` 与旧 sums `40c0a7c2…` 作废。
- **本线只读预审**（`verify-f03-linux-preaudit-2026-12-22.{md,json}` + `-provenance...json`；干净预审目录 `Man大文件\f03-linux-preaudit-verify`：3 资产硬链接+当前 `SHA256SUMS-linux`）：`install-verify-artifacts -ExpectCommit 8a7c77e5 -Strict` → **exit 0 / OK（findings 0）**；provenance → **exit 0（assets=4、sums_ok=True、unlisted=0、commit=8a7c77e5）**；tar/deb manifest commit=`8a7c77e5`；rpm 仅魔数/sums/API（无 rpm 工具）；Linux 内部 SBOM/许可未本地审计；**pre-audit only**（非候选一致集/非 clean-VM/安装/升级/回滚/离线证据）。
- **dev-latest 当前不合格（D107 不变）**：Linux+Windows full/Inno=8a7c77e5 run（19:43/19:48 更新）；**portable 旧 12-12 `baee3aba…`（834,480B）**；**无 `release-provenance.json`**；`SHA256SUMS`（sha256 `416ca50c…`）混合；`a7ae78bf` release run `51049235290` in_progress（11:56Z 更新）→ dev-latest 可能再变；**候选 C 未冻结**（`0c7224aa` 已覆盖；`8a7c77e5` 当前快照；`a7ae78bf` 在途）；最终一致集确定后需**重新预审**；F-05/CI 一致重发（主线/Lead）。
- **状态**：**F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN**；**F-03 未全关**；**F-04 待**（一致集后 clean VM）；D107 不变；无 cloud image/Windows ISO 下载；未改 CI/核心；不写通过；候选 C 未冻结。
- **证据新增**：`verify-f03-devlatest-2026-12-22-1948-SHA256SUMS{,-linux}.txt`；`verify-f03-devlatest-release-api-snapshot-2026-12-22.json`、`-release-runs-snapshot-...json`、`-ci-runs-snapshot-...json`；`verify-release-readiness-2026-12-22-p9.json`；`verify-f03-candidate-audit` §3.2；attempt §2.1；P5 §9；run4 §6（a7ae78bf 修剩余 3 项；第 7/8 跑待）。
- **未验不变**：候选一致集/重新预审；clean VM/安装/升级/回滚/离线（F-04）；Fedora/RHEL；Windows 本地 VM；WSL Rust 未成；第 7/8 跑日志与 skip 审计；IR-15 仍 OPEN；Gate-L `NOT_PASSED`；P0 `PARTIAL`；IR 结论归 independent/Lead。

## 5.8 20:1x 快照事实：Linux full 第 7 跑首绿 + 第 8 跑绿 + Skip/count 审计（本线；观察期未退/IR-15 OPEN）+ IR-19/候选未冻结 + dev-latest 仍非一致集（只读；非评审结论）

- **第 7 跑（首绿）`51049235501`（`a7ae78bf`）**：linux-full 观察 job success（11:46:23Z–11:54:04Z）；ci 四 job + release `51049235290` success；B4-R6 收口 `f32dc2ca`（加 Skip/count audit notice）；观察期未退/B4-R7；不计 GAP-25/L-01/1.0。
- **第 8 跑 `51052629058`（`f32dc2ca`）**：linux-full job success（12:03:49Z–12:10:39Z；步骤 1–12 全 success：Preflight/--no-run/cargo test/Ignored gate tests/Skip**/count audit/Upload）；ci 四 job success（windows test 注解 `doctor: 0 errors, 0 warnings`）；run completed/success 12:14:04Z；**AUDIT notice `passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`**；无 `SKIP:` 注解；无 lld-link/OVMF 缺失告警（UEFI 实跑）→ **连续 2 绿**。
- **本线 Skip/count 审计**（`verify-linux-full-run8-skip-audit-2026-12-22.{md,json}` + run7/8 API 快照）：Windows oracle 1749/0/6/146 = 工作区 1747/6/144 + 2 ignored 复跑行（check.ps1 L67/L71）；Linux 工作区 1636/0/6/144；**1747−1636=111=107 DAP（`tests/dap.rs` `#![cfg(windows)]`）+4 `checks.rs` `#[cfg(windows)]` 测试**；ignored 6=6、failed 0=0、rows 144=144；ignored gate tests 单独 PASS；skip_lines=0 与早退/捕获一致；**无未解释差额 → PASS**（基于 notice/注解/步骤/源码；**非日志逐行**；artifact zip 401、job logs 403 需 token）。
- **观察期退出清单**：①连续 2 绿 ✓；②skip/count 审计 ✓（本线）；③日志/artifact 归档 ✗（本线未取得；需 Lead/主线 token）；④Lead/independent 核对 + 移除 continue-on-error 待 → **观察期未退；IR-15 仍 OPEN；不计 GAP-25/L-01/1.0**；不写“Linux 全量通过”。
- **候选/资产（IR-19/D107；不重下）**：**候选 C 须 >a7ae78bf 且含 f32dc2ca；候选 C 未冻结**；`8a7c77e5` 预审快照过时（pre-audit only）；dev-latest：`a7ae78bf` release 后更新（20:06：Linux `596f18d0…`/`16d0475a…`/`80432b9d…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 旧 `baee3aba…`、无 provenance），20:14:48Z 又在变动（assets=5；release `51053611357`@`35f94e98` in_progress、`51054349749`@`7f994150` pending）→ 仍非一致集；**F-05/CI 挂 portable+provenance=头号卡点（主线/Lead）**；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；**F-04 待一致集**。
- **参考**：`35f94e98`（F-03 Linux 预审/install.sh 修复+WSL 实装）、`7f994150`（F-02 Linux install.sh 升级事务化）修复 AI 已落；independent task-17 完成（IR-13/14/17 关闭；IR-18/19 OPEN；19 发现）；readiness p10；未改 CI/核心；无发布；未写通过。

## 5.9 20:1x 快照事实：主线 B4-R7 `404c0fe9` 观察期退出（linux-full 转 blocking）+ 本线 skip/count 审计一致 + 候选/资产未冻结（只读；非评审结论）

- **主线 `404c0fe9`（B4-R7/40）**：基于第 8 跑 `51052629058`（`f32dc2ca`）第 2 绿 + Skip/count audit（`passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`；差额 113=DAP 107+6 Windows 条件；无异常）→ **移除 `continue-on-error`、linux-full 转 blocking、更名 `linux-full (ubuntu; full workspace v1)`**；计 **GAP-25 Linux 宿主全量子项**（不关 GAP-25 整体）；**IR-05 主线 RESOLVED 待评审**；B4-R8 看 blocking 第 3 绿（run `51055034344` head `404c0fe9` in_progress）。
- **本线 Skip/count 审计**（`verify-linux-full-run8-skip-audit-2026-12-22.{md,json}`）：与主线结论一致；细化：Windows gate 1749/0/6/146 = 工作区 1747/6/144 + 2 ignored 复跑行（check.ps1 L67/L71）；Linux 工作区 1636/0/6/144；**1747−1636=111=107 DAP（`tests/dap.rs` `#![cfg(windows)]`）+4 `checks.rs` cfg(windows) 测试**；余 2=ignored 复跑行（Linux 单独步骤 PASS）；ignored 6=6、failed 0=0、rows 144=144；`skip_lines=0`；无 `SKIP:` 注解；无 lld-link/OVMF 缺失告警（UEFI 实跑）。
- **观察期退出清单**：①连续 2 绿 ✓；②skip/count 审计 ✓（本线+主线）；③日志/artifact 归档 **本线未取得**（`linux-full-logs` 29,827B zip 401、job logs 403；需 Lead/主线 token）；④Lead/independent 评审 + IR-05/IR-15 关闭 + L-01/M-03 计入 → **待 Lead/independent**；**不写“Linux 全量通过”/不计 1.0**。
- **候选/资产（IR-19/D107；不重下）**：候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`，**未冻结**；`8a7c77e5` 预审快照过时；dev-latest：`a7ae78bf` release 后更新（20:06：Linux `596f18d0…`/`16d0475a…`/`80432b9d…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 旧 `baee3aba…`、无 provenance），**20:14:48Z 在变动**（assets=5；release `51053611357`@`35f94e98` in_progress、`51054349749`@`7f994150` pending）→ 仍非一致集；**F-05/CI 挂 portable+provenance=头号卡点（主线/Lead）**；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；**F-04 待一致集**。
- **参考**：`35f94e98`（F-03 Linux 预审/install.sh 修复+WSL 实装）、`7f994150`（F-02 Linux install.sh 升级事务化）；independent task-17 完成（IR-13/14/17 关闭；IR-18/19 OPEN；19 发现）；readiness p11；未改 CI/核心；无 cloud image/Windows ISO 下载；WSL Rust 暂不重装。

## 5.10 20:2x 快照事实：本地 dist/out 被 F-02 Inno smoke 夹具污染 → 本地 F-03 pre-audit 失效；stage 已恢复 Strict OK；readiness p11/p12 DEFECT 4（只读；非评审结论）

- **污染事实**（`verify-f03-local-preaudit-contamination-2026-12-22.md`）：`dist/out` 与 `Man大文件\构建产物\...\dist-out` 20:17–20:19 被 F-02 Inno smoke 夹具替换：`ManLang-Setup-0.1.0-x64.exe` 2.01MB（2,104,308B）、`ManLang-Setup-0.1.1-x64.exe` 2.01MB（2,104,309B）；**真候选 Inno（85.56MB，`788f5538…`，19:32:34）本地缺失**（全盘未找到 >50MB 备份）；`SHA256SUMS` 仍旧 → 不一致；full/portable 仍一致（commit 0c7224aa）。
- **readiness p11（20:17–20:18）**：**EVIDENCE_PRESENT 1 / PARTIAL 19 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 4**（DEFECT=GL10-S4、GL11D-06、REL-02、REL-06）——REL-02/GL10-S4 DEFECT 系污染（非误报；p10 20:15 仍 PARTIAL 21/DEFECT 2）；恢复后重跑；p11 保留为事件证据。
- **stage 已恢复**（修复 AI 475 `81cdbc9a`）：449 文件/448 清单、commit 0c7224aa；本线 `-PackageDir dist\stage -ExpectCommit 0c7224aa -Strict` → **exit 0/OK**（`verify-f03-stage-recheck-2026-12-22.json`）。
- **建议**：从 stage 重建 Inno + 核对 hash/重算 SHA256SUMS + Strict/provenance/安装 smoke；清夹具/副本；smoke 不写真实 dist/out 守卫；恢复后本线复审。
- **恢复/复审（20:46–20:50）**：修复 AI 从 stage 重建真 Inno → 85.56MB/`788f5538…`（**与污染前同 hash → 可复现**；20:46:12）；夹具清除；`SHA256SUMS` 20:46:16 重算；`Man大文件 dist-out` 副本恢复；本线 `-ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` → **exit 0/OK**；provenance → **exit 0（assets=4、sums_ok=True、unlisted=0）**；stage 复审 OK。**readiness p13/p14**：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（DEFECT=GL11D-06、REL-06；REL-02/GL10-S4=PARTIAL）；p11/p12 保留为污染事件证据；**本地 pre-audit 恢复但仍 pre-audit only；F-01 仍 OPEN（待 F-03 余项+independent+F-04+IR-20）；IR-20 事件记录保留**；候选 C/IR-19、F-05、不重下、F-04 待不变。
- **状态不变**：候选 C 须 >a7ae78bf 含 f32dc2ca（IR-19；未冻结）；8a7c77e5 预审快照过时（pre-audit only）；dev-latest 仍非一致集（20:14Z 在变动；不重下）；F-05/CI 挂 portable+provenance=头号卡点；F-01 保持 OPEN（本地 pre-audit 当前失效）；F-03 未全关；F-04 待；**IR-05/IR-15 = independent task-18 `FIXED_AWAITING_REVIEW`**（接受 API/notice/skip/源码审计；artifact 401 限制）；**IR-20 本地 pre-audit 标废**；**GAP-25 不整体关闭**；blocking 第 3 绿 `51055034344`（404c0fe9）已全绿（主线 `34ce4f98`）；B4-R8 M-01 证据刷新 `9f5383d7`（当前树 34ce4f98；evidence-counts 1753/6/1747/1749）。

## 5.11 21:25 快照事实：F-05/dev-latest 审计 **BLOCKED**（run 511 cancelled；dev-latest 在变动/非一致；等下一 run 绿）（只读；未下载；非评审结论）

- **依据 Lead 规则**（511 绿+dev-latest 稳定→F-05 审计；失败/非一致→立即 blocked、不重下/不猜；512 等）：`verify-f05-devlatest-audit-blocked-2026-12-22.{md,json}`；API 快照 `verify-f05-release-runs-snapshot-2026-12-22-2125.json`、`verify-f05-devlatest-api-snapshot-2026-12-22-2125.json`；审计工具 `scripts/verify-f05-devlatest-audit.ps1`（未执行）。
- **release**：**511 `51067275135`（a2443e97）→ cancelled**（13:24:25Z）；**510 `51067213893`（934c502a）in_progress**（正写 dev-latest：Linux 3 资产 13:24Z：rpm `f6748987…`/129,310,466B、tar `0846ba43…`/174,042,431B、deb `2f08d0eb…`/172,845,370B、sums-linux `2bcef941…`；Windows full/Inno 仍旧 12:42Z `efd802de…`/`835beff2…`；portable 旧 12-12 `baee3aba…`；无 provenance；`SHA256SUMS` 仍旧 12:42 与 sums-linux 不同步）；**新 run `51068716346`（b1d569b8；含 a2443e97 F-05 hook）pending**。
- **结论**：dev-latest **8 资产、跨 run 混合/在变动 → 非一致集**；**F-05/IR-21 未验证；候选 C 未冻结；F-01 OPEN**；**未下载任何资产**；未改 CI/核心/dist；不写通过。
- **下一步**：等 510/下一 run 绿 + dev-latest 稳定 9 资产（full/portable 新/Inno/Linux3/两 sums/provenance 同 commit）→ 运行 `verify-f05-devlatest-audit.ps1 -Download`（代理 127.0.0.1:60721；下载到 `Man大文件`，不入库）→ 9 资产一致 + portable/provenance 核对 + `install-verify-artifacts -Strict` findings=0 → 证据入库；F-05/IR-21 关闭归 independent/Lead；F-04 待环境。
- **参考**：a2443e97（release.yml F-05 hook：portable+re-stage+provenance；`docs/l7/release-ci-hook-request-2026-12-22.md`）；934c502a（修复 AI 476：F-05 请求+Inno 恢复+守卫）；b1d569b8（修复 AI 477：F-02 卸载空目录/硬杀探针）；3b779ee8/d58a8356（Lead 状态）；IR-20 CLOSED、IR-05/15 FIXED_AWAITING_REVIEW、IR-21 OPEN；GAP-25 不整体关闭。

## 5.12 22:2x 快照事实：F-05 独立审计 **OK**（run 51068716346 / b1d569b8；dev-latest 9 资产一致；strict findings=0；provenance 字段符合）（只读+代理下载到 Man大文件；非评审结论）

- **run `51068716346`（head `b1d569b8`）completed/success**（13:24:24Z–13:39:59Z）：linux-full + windows-full jobs success；windows 步骤 5–12 全 success（Build full → Build portable → Re-stage full → Inno Setup → FULL Inno acceptance → clean-PATH sanity → Upload → Audit+provenance）；check-runs 6 项全 success；**dev-latest 9 资产**同 run/commit（updated 13:39:53Z）。
- **本线独立审计**（`verify-f05-devlatest-audit-b1d569b8-2026-12-22.{md,json}`；下载 9 文件到 `Man大文件\f05-devlatest-b1d569b8`；审计目录 `Man大文件\f05-devlatest-audit-b1d569b8`；未改 dist/CI/核心；未入库大文件）：
  - 下载 SHA256=API digest=sums/provenance：rpm `e4415cf1…` 129,310,021B；tar `802addbf…` 174,031,668B；deb `9eeb81ae…` 172,845,354B；full `71f1f384…` 153,457,027B；**portable 新 `cb3280e8…` 1,839,485B（旧 `baee3aba…` 834,480 已替换）**；Inno `94a8c480…` 89,787,847B；`SHA256SUMS` `15f87f0d…` 5 行含 portable 不含 provenance；`SHA256SUMS-linux` `15cb9514…` 3 行；provenance `3ed9c0e0…` 6,205B（=仓库存档）。
  - portable manifest=`b1d569b8…`/LICENSE=MITNC-1.0+NO CLAUDE/SBOM=LicenseRef-MITNC-1.0；tar/deb manifest=`b1d569b8…`/llvm 23.1.7；full strict 通过。
  - provenance：commit=`b1d569b8…`；run_id=`51068716346`；`is_signed=false`、`is_release=false`、`sums_ok=true`、`unlisted_in_sums=0`、assets=8；`audit.findings=0`/verdict OK/expect=`b1d569b8`；regen 佐证 exit 0。
  - **strict audit**（8 资产+两 sums）：**exit 0 / OK / findings=0**（`verify-f05-devlatest-strict-b1d569b8-2026-12-22.json`）。
- **结论**：**F-05 端到端验证在 verify 侧独立复核通过（证据就绪）**；**F-05/IR-21 关闭归 independent/Lead**；**候选 C 目标 b1d569b8 未冻结**；**F-01 OPEN**；**F-03 未全关**；**F-04 未执行**；IR-05/IR-15=FIXED_AWAITING_REVIEW（待 C 绑定+独立签核）；IR-20 CLOSED；GAP-25 不整体关闭；不写通过。
- **限制**：self-consistency only（非 clean-VM/安装/发布/1.0）；Inno 内部/rpm 载荷未本地读（CI acceptance+断言+provenance digest）；未下载 cloud image/Windows ISO；provenance 非签名/非发布；dev-latest 滚动预发布。
- **readiness p16**：REL-02=EVIDENCE_PRESENT（F-05 复核 OK；候选 C 未冻结/F-05/IR-21/F-04/F-01 OPEN 列 gaps）；REL-01=EVIDENCE_PRESENT；GL10-S4=PARTIAL；GL11D-07=PARTIAL；DEFECT=GL11D-06/REL-06；EV p8：items=14 stale 9/ok 3/missing 2/drift 6（M-01 9f5383d7 后改善；候选对齐待 C）。
- **证据**：`verify-f05-devlatest-audit-b1d569b8-2026-12-22.{md,json}`、`verify-f05-devlatest-strict-b1d569b8-2026-12-22.json`、`verify-f05-devlatest-provenance-regen-b1d569b8-2026-12-22.json`、`verify-f05-devlatest-b1d569b8-SHA256SUMS{,-linux}.txt`、API 快照（run/jobs/dev-latest-2222/check-runs）；blocked 文件保留为 21:25 历史（已解除）。

## 5.13 22:3x 快照事实：候选 C 冻结 b1d569b8 → F-03 在 C 全量审计完成 + F-04 GHA clean-runner 部分 + EV 对齐 C + readiness p17（只读；非评审结论）

- **候选 C 冻结**（Lead 22:2x；`f2cc0638`；HANDOFF §候选 C 冻结）：**C=`b1d569b8`**（>a7ae78bf；含 f32dc2ca+404c0fe9+34ce4f98+9f5383d7+0e955da6+3b28db3e+a2443e97+b1d569b8）；固定不移动；post-C B5-R1 `8e24c6b7`（QEMU Stage2 blocking）不混入 C；independent task-19 复评启动。
- **F-03 在 C 全量审计**（`verify-f03-candidate-c-full-audit-2026-12-22.{md,json}`）：dev-latest 22:30 复核仍为 C 9 项（updated 13:39:53Z；未被 post-C release 覆盖）；9 资产 SHA256=API=sums/provenance；strict audit（8 资产+两 sums）**findings=0 @C**；provenance commit=C/run=51068716346/sums_ok/audit findings=0/is_signed=false/is_release=false；regen OK；Windows full/portable、tar/deb manifest=C；**Linux LICENSE=MITNC-1.0+NO CLAUDE（tar/deb 5,245B；deb 两路径）**；**Linux tar/deb 无 SBOM**；rpm/Inno 内部未本地读（CI step 9/10/12 acceptance+断言+provenance digest）；**F-03/F-01 保持 OPEN**（F-05/IR-21 归 independent/Lead）。
- **F-04 部分（C；GHA clean-runner 脚本化；virtual/online）**：run 51068716346 windows-full step 9 FULL Inno acceptance（bundled LLVM/CRT+clean-PATH doctor/hello+zero-residue uninstall）/step 10 clean-PATH；linux-full step 8 full package doctor/LLVM、step 10 deb install+clean-env+uninstall、step 12 rpm payload+--root install/erase；**仍缺**：interactive UAC、持久干净 Windows VM（ISO/许可）、glibc clean VM（cloud image 批准）、C 上升级/降级/回滚（F-02 仅本机夹具）、离线/air-gap、Fedora/RHEL、Windows arm64、target §18.4b、物理；**F-04 未关**。
- **EV 对齐 C**（`verify-candidate-c-ev-alignment-2026-12-22.md`；EV p9）：candidate=C；items=14 **stale 9 / ok 3（EV-H3-SOAK-1/2、EV-ARTIFACTS）/ missing 2（EV-H3-OVERNIGHT、EV-SBOM-LICENSE）/ drift 6**；**树等价事实**：`git diff 34ce4f98..b1d569b8 -- crates Cargo.toml Cargo.lock targets` 为空 → M-01 证据（34ce4f98）适用于 C 代码树；commit 绑定漂移（conformance/realbench×2/manifest=34ce4f98；linux-host-audit=30c05ef6；linux-elf-repro=f4b61818）；**EV 重生成/树等价 attestation 由 Lead/independent/主线 M-01 owner 定**；本线只计划/核对。
- **readiness p17**（对齐 C）：候选优先读 HANDOFF §候选 C 冻结；本地 0c7224aa pre-audit 单列；`REL-01=EVIDENCE_PRESENT`、`REL-02=EVIDENCE_PRESENT`（F-05 复核 OK+C 冻结+F-03 在 C 审计+F-04 部分；F-01/F-03 OPEN/F-04 待/F-05/IR-21 列 gaps）、`GL10-S4=PARTIAL`、`GL11D-07=PARTIAL`、`GL11D-08=PARTIAL`、`REL-04=MISSING`、`DEFECT=GL11D-06、REL-06`；不关 Gate-L/1.0；不写通过。
- **dev-latest 移动**：22:30 仍 C 集；后续若覆盖 → C 固定 b1d569b8，按摘要/sums 核对，不追移动集；post-C 不混入 C 证据。
- **未做**：EV 重生成（主线/修复 owner）；F-04 剩余；日志归档（401/403）；cloud image/Windows ISO；不改 CI/核心/dist；不重下资产（沿用 22:2x C 9 项，Man大文件不入库）。

## 5.14 23:xx 快照事实：C=b1d569b8 冻结后 F-03 在 C 全量审计 + EV 在 C 重生成（p11 6/7/1）+ 云镜像已下载（只读+代理下载；非评审结论）

- **Lead/用户授权（22:5x）**：云镜像/F-04 clean Linux VM 批准；Windows 交互 clean VM 无 ISO/许可 → 不伪造/不盗版、留明早/用户；修复 AI 暂停（真实缺陷只读取证报 Lead，不自行改 dist/代码/CI；C 固定、post-C 修复由 Lead 定 C+1）；EV 在 C 重生成；F-03 在 C；B5 不入 C。
- **C 冻结**（Lead 22:2x；`f2cc0638`；HANDOFF §候选 C 冻结）：C=`b1d569b8`；**B5-R1 `8e24c6b7`（QEMU Stage2）与 B5-R2 `8367cf96`（GAP-03 P0；crates 改动；测试 1749→1750；门 1750/0/6/146/821.8s）均 post-C、不入 C**；HEAD post-C 与 C crates 差异非空（l-hir/l-mir/method_receiver）；C 仍 1749/6/146。
- **F-03 在 C 全量审计**（`verify-f03-candidate-c-full-audit-2026-12-22.{md,json}`）：9 项一致 @C；strict findings=0；provenance 字段符合；Windows 4+Linux 3+两 sums+provenance；Linux LICENSE=MITNC（tar/deb 5,245B）；**Linux tar/deb 无 SBOM**；rpm/Inno 内部未本地读（CI step 9/10/12+provenance digest）；F-01/F-03 OPEN + 关闭建议（Linux 无 SBOM 余项/ F-04/IR-22）。
- **EV 在 C 重生成（p11；candidate=C；HEAD beeeb604）**：**items=14 stale 7 / ok 6 / missing 1 / drift 5**；ok 6=H3-SOAK-1/2、LINUX-AUDIT（C worktree 重跑 `linux-host-audit.json` git_head=`b1d569b8`；rs=180/test_files=121/cfg_windows=86/test_attrs=1864/#ignore=11）、ARTIFACTS（C 9 项）、SBOM-LICENSE（C; Windows MITNC；Linux LICENSE MITNC/无 SBOM）、VERIFY-AUDIT（readiness canonical 对齐 C）；stale 7=CONFORMANCE、REALBENCH×2、H2-NIGHTLY、ELF-REPRO、COUNTS、MANIFEST；**tree_equiv 6**（crates/Cargo/Cargo.lock/targets 对 C 零差异；commit 绑定 drift 5）；missing 1=H3-OVERNIGHT（8h 过夜）；H2 旧批需新批；→ 主线 owner 在 C 重生成或 Lead/independent 树等价 attestation；本线未改主线证据/manifest；readiness GL11D-06/REL-06 仍 DEFECT。
- **readiness canonical**（`verify-release-readiness-2026-12-22.json` + p18）：`candidate.frozen_short=b1d569b8`、`local_preaudit_short=0c7224aa`；EVIDENCE 2（REL-01/REL-02）/PARTIAL 20/MISSING 2/ENV 4/BLOCKED 1/DEFECT 2（GL11D-06/REL-06）；GL10-S4/GL11D-07/GL11D-08=PARTIAL。
- **F-04**：Ubuntu 24.04 noble-server-cloudimg-amd64.img 已下载（`Man大文件\f04-cloud`；607,831,552B；sha256 `8b30889c…` = TUNA SHA256SUMS；qcow2 3.5GiB/580MiB；`verify-f04-cloud-image-2026-12-22.txt`）；clean Linux VM（QEMU；离线 `-nic none`；VM 标 VM）进行中；Windows 交互 clean VM 留明早/用户 ISO；GHA clean-runner C 部分证据（windows step 9/10；linux step 8/10/12）。
- **未做/待**：clean Linux VM 实跑；Windows ISO/交互 VM；真机/物理 ENV_BLOCKED；主线 EV 重生成/树等价；H2/H3 夜间；F-02 rpm 只读（WSL rpm 尝试或 blocked）；F-01/F-03/F-04 关闭 independent/Lead；IR-22/23 评审；不写通过。

## 6. 17:22 恢复后快照事实（2026-12-22 晚；只读；不跑 cargo/QEMU/VM）

> 审计文件：`verify-release-readiness-2026-12-22-evening.json`、`verify-evidence-regen-plan-2026-12-22-evening.json`、`verify-install-artifacts-2026-12-22-evening.json`、`verify-install-artifacts-stage-2026-12-22-evening.json`（HEAD `d965d547`；`generated_at` 见各 JSON；只读）。

- **F 状态（修复 AI 17:20 恢复，F-01 优先；截至 17:22 未见 F 提交）**：`dist` 最近提交仍为修复 AI 290/287（`a3ed0f08`/`49049ceb`）；`install-verify-artifacts`：`dist/out` **8 findings**、`dist/stage` **3 findings**；`license_sbom.mismatch=true`；`artifacts.sums_consistent=false`/`stale=true`；`REL-01/REL-02` 仍 `DEFECT`。→ **F-01/F-03/F-05/F-06 未落地**；F 修复提交后需按窗口复跑上述审计并更新本索引。
- **M-02 已落（`e7249d7e`）**：manifest grammar **69 规则/95 样本**、groups **226**、tests **1749**、conformance 108+118=226、报告 commit 标 stale；`REL-06` 仍 DEFECT 因报告旧/commit 漂移。
- **M-01 未做**：readiness drift **10 条**（grammar 69/95 vs 报告 65/77；conformance `4dd21e9`；real-bench/linux-audit `30c05ef6`；elf `cde047e`；h3 2026-12-21；h2 2026-12-20；manifest commit `66f84b78` vs HEAD）；EV 计划 14 项 **stale 12 + missing 2**（`EV-H3-OVERNIGHT`/`EV-SBOM-LICENSE`）、drift **8**（groups 已对齐）。
- **R-06 已落**（`66f84b78`：check.ps1 新 blocking Step + ci.yml Windows step；CI 实跑待回填）；**Linux full job 未落/未跑**（本线草案：`ci-linux-full-job-draft-2026-12-22.yml` + `linux-test-portability-handoff-2026-12-22.md`；未在 Linux 实跑）。
- **独立评审**：`bf31096b` 已提交（`independent-review` 报告/发现；结论/级别/处置归评审员/Lead；本线未改其文件、不代判）。
- **未验不变**：Linux 宿主全量、clean VM/Fedora/离线/升级回滚、真机/SBC/SMP/多机、arm64、target 包 §18.4b、真实驱动/Pure dogfood；Gate-L `NOT_PASSED`；P0 GAP-25/07/03 `PARTIAL`；GAP-31 `OPEN`；无发布。
- **本轮新增事实**（供评审参考）：Linux 可移植性静态分类（76/45 文件）、A-02..A-06 补丁建议、GHA 草案、preflight/skip-audit 脚本（均草案/未执行）；`scripts/linux-verify-portability-scan.ps1` 只读复现。
- **B4-R4 `afd2f32f` + 首跑修复 `d78d3c94`（Linux job 未绿，不作为 Linux 证据）**：`ci.yml` 新增 `linux-full` job（`continue-on-error: true` 观察期）+ `checks.rs`/`cli.rs` A-02/A-03/A-04/A-06；Windows 门 1749/0/6/146 行/912.6s + evidence OK（见提交信息）；**Linux 首跑未进测试阶段**：preflight 缺 `qemu-system-riscv64/riscv32`（Ubuntu 24.04 需 `qemu-system-riscv`；已修 apt 追加）；**新 run 待回填；无测试阶段日志**；观察期口径见 handoff §1.5。不计入 L-01/GAP-25/1.0。
- **F-01 已提交（`0ad68c9d`，修复 AI 463）+ 证据 `docs/l6/repair-463-f01-release-license-mitnc-2026-12-22.md` / `repair-index-463-502.md` / acceptance §0.4**。**本线 17:57 只读复核（HEAD `cd285e26`；`verify-*-postf01.json`）**：
  - `license_sbom.mismatch=False`；`REL-01` = **EVIDENCE_PRESENT**（原 DEFECT；DEFECT 5→4，EVIDENCE_PRESENT 0→1）；`REL-02` 仍 DEFECT；`artifacts.sums_consistent=false`/`stale=true`。
  - `dist/stage`：license/SBOM 的 MIT findings **清零**；残余 3 findings = `file-hash-mismatch`（LICENSE、sbom.spdx.json）+ `commit-mismatch`（`9ccf705`）→ **F-03 重建/重生成 manifest 范围**。
  - `dist/out`：仍 **8 findings**（旧 zip LICENSE/SBOM=MIT、SHA256SUMS 不符、manifest commit 旧 47dc7a0/9ccf705、Inno exe 未列 sums）→ **F-03 重建前不是有效候选资产集**；`EV-SBOM-LICENSE` 仍 MISSING（待 F-03 后重生成）。
  - 事实口径：F-01 修复已在**源码 + 本地 stage** 落地并有提交/证据；`dist/out` 旧资产与 EV-SBOM-LICENSE 待 **F-03**。**F-01 关闭由 Lead/修复确认；F-03 保持开放直到重建+证据**；F-02/F-04/F-05/F-06/F-07 仍待。
- **独立评审 L2 / task-9（引自评审文件与 HANDOFF，非本线结论）**：`independent-review` 报告（`bf31096b`）结论 `Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE`，13 项发现（P0×3/P1×6/P2×4）、0 项关闭；task-9 响应矩阵/复评进行中；IR-14 HANDOFF 去重已由 Lead 完成（`a98a3839`）。评审结论/处置归评审员/Lead；本线仅提供事实索引。
- **HANDOFF 17:31 状态**：F-01 仍开放（未见修复提交）；B4-R4 WIP = A-02..A-06 + Linux full job（观察期）；修复/主线门中只读、门后开工。**F 修复提交后本线须重新审计（当前 evening 审计为 WIP 之前快照）。**
