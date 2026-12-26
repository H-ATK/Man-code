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

## 5.15 03:xx 快照事实：EV p12（H2 新批；counts post-C 不入 C）+ 逐项 tree-equiv attestation + F-04 clean Linux VM（TCG 离线 41/12）+ repair 481/C+1 待定（只读+VM；非评审结论）

- **C 固定 b1d569b8**；B5-R1 `8e24c6b7`/B5-R2 `8367cf96`（1750）/B5-R3 `bed8fdb6`（1751；门 1751/0/6/146/753.2s）及后续 post-C 均不入 C（IR-23）；HEAD 夜更中（fbc73002→…）；`Man大文件\candidate-C-b1d569b8` 归档为 F-03/F-04 固定集；dev-latest 可能被 post-C release 覆盖，不以移动后当 C。
- **EV p12**（`verify-evidence-regen-plan-2026-12-22-p12.json`；candidate=C；HEAD fbc73002）：**items=14 ok 7 / stale 6 / missing 1 / drift 5**；ok 7=H3-SOAK-1/2、**H2-NIGHTLY**（新批 `h2-nightly-2026-12-22.json` 在 C 树内；30 cases seed 2026122201；2/2；650.0s；exit 0；EV 脚本改为取最新批）、LINUX-AUDIT、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT；stale 6=CONFORMANCE、REALBENCH×2、ELF-REPRO、COUNTS、MANIFEST；missing 1=H3-OVERNIGHT（OPEN/time）；tree_equiv 5；drift 5。
- **EV-COUNTS 更正**：C 口径=**1749 passed + 6 ignored**（旧快照 34ce4f98/f2cc0638：1753/6/1747/1749）；主线夜更把 counts 改为 **post-C**（worktree commit bed8fdb6：1756/6/1750/gate 1752；HEAD 1755/1749）→ **不得记入 C**（IR-23）；EV-COUNTS 当前 STALE/非 tree-equiv。
- **tree-equiv attestation**（`verify-candidate-c-tree-equiv-attestation-2026-12-22.{md,json}`）：34ce4f98/f4b61818 的 `..C` diff 均 51 文件；crates/Cargo.toml/Cargo.lock/dist-linux 0；scripts 仅 verify-readiness；dist/windows 3；.github 2；docs 38；status 1；crates 子树 `09c077b0…`/Cargo.toml `4f961616…`/Cargo.lock `18015eac…`/dist/linux `6ca8b51e…` 相同；根 tree 不同；targets/.cargo 未跟踪；逐项：CONFORMANCE/REALBENCH×2/ELF 适用 C 代码树；COUNTS 仅旧快照；MANIFEST 不覆盖（C 树内 commit=34ce4f98/tests=1749/updated 21:15:15；REL-06/GL11D-06 DEFECT）；H2 新批非 tree-equiv；H3-OVERNIGHT 无；EV-SBOM-LICENSE C=OK-with-limitation、C+1 待 repair 481/Lead；不泛化，待 independent。
- **F-04 clean Linux VM**（`verify-f04-clean-vm-2026-12-22.{md,json}` + `…-tcg-offline-serial-…txt`）：Ubuntu 24.04.5 cloudimg（607,831,552B；sha256 8b30889c…=TUNA）；fresh overlay 12G+growpart 11G；cloud-init phase1 仅取资产/装 rpm+cpio；**phase2 `-nic none` 离线（lo only）**；TCG `-cpu max`：**41 PASS / 12 FAIL**；PASS：C tar 安装 + commit C/LLVM 23.1.7 + doctor 0/0 + new hello；A→B(0.1.1 fixture)/B→A/失败自动回滚/卸载零残留；deb 安装/doctor/卸载；rpm --root initdb/安装/查询/卸载；FAIL：`lanc run hello`（**TCG ld.lld segfault rc=139**）、rpm 载荷抽取 11 项（Ubuntu `rpm2cpio` "files over 4GB not supported by cpio, use rpm2archive instead"；`rpm --root` 正常）；WHPX 下 `llvm-as` SIGILL（guest 缺 AVX/FMA）→ **均为 hypervisor/工具限制，非 C 缺陷**（C 的 GHA run 51068716346 linux-full 包内 doctor 0/0+hello、deb clean-env hello、rpm payload+--root 均过；WSL repair 475 hello 过）；**hello 在 clean VM = PARTIAL/环境阻塞**；**无管理员/UAC/提权**；Windows 交互/ISO 待明早；F-04 保持 OPEN；VM≠真机；不写通过。
- **F-02 rpm**：clean VM 本地验 `rpm --root` 安装/查询/卸载（gap 缩小）；payload 直接运行/doctor 为本地 gap（rpm2cpio 工具限制/时间），CI step 12 间接；整体不自行关。
- **repair 481（task-20）/C+1**：Linux tar/deb/rpm 加 SBOM/LICENSE（`dist/linux/make-sbom.py`、`sbom-smoke.sh`、`audit-packages.py`；`docs/l6/repair-481-*`）在 HEAD fbc73002 记录完成、待门后提交；**C+1 载体/范围 Lead 明早定**（纯 C+1 从 C 只加 Linux SBOM，避免 B5 入 C+1）；C 的 Linux tar/deb 仍无 SBOM（冻结、不回填）；C+1 后按 P5 §18 V-481-1/2/3 复审；F-01/F-03/IR-22 OPEN。
- **未做/待**：C+1 决定与复审；Windows ISO/交互 clean VM/UAC/升级回滚（ISO 下载中，明早/用户）；clean VM hello（需真实 CPU/Fedora/RHEL/物理或 GHA 证据）；rpm payload 直接运行；H3-overnight；主线 counts/manifest 对齐或 attestation；F-01/F-03/F-04 关闭归 independent/Lead；不写通过。

## 5.16 04:xx 快照事实：F-04 12 FAIL 逐项归因（0 产品缺陷）+ EV-COUNTS/MANIFEST Lead 决策 + C+1 复审就绪（install-verify `-AuditLinuxInternals`）+ post-C release 实验待跑（只读；非评审结论）

- **F-04 12 FAIL 逐项归因**（Lead 决策：产品/资产缺陷 **0**；环境 1 + 工具 11）：① `lanc run hello`=环境（TCG `ld.lld` segfault 139；WHPX `llvm-as` SIGILL 132；C 的 GHA doctor 0/0+hello、deb clean-env hello、WSL repair 475 hello 均过）；②–⑫ rpm 载荷抽取 11 项=工具（Ubuntu 24.04 `rpm2cpio` ">4GB cpio" exit1 → rpm.cpio 空连带）；`rpm --root` 7 项 PASS、`rpm -qpl` 正常、CI step 12 间接；**F-04 保持 OPEN**（Lead 接受本轮证据、不重跑；Windows 交互/UAC/ISO、Fedora/RHEL、arm64、物理、clean VM hello、rpm payload 直接运行留环境/明早；管理员项搁置）。
- **EV/Lead 决策**（23:5x）：**C 口径固定 = 1749 passed / 0 failed / 6 ignored / 146 rows**（34ce4f98/f2cc0638）；**EV-COUNTS=旧快照 attestation（不做 tree-equiv）**；post-C counts（bed8fdb6/HEAD；1756/1750 或 1755/1749）**不得入 C**（IR-23）；**EV-MANIFEST 不覆盖 → OPEN**（C 树 manifest.commit=34ce4f98/1749 与 C 不一致；REL-06/GL11D-06 仍 DEFECT）；**C+1 范围 = C + repair 481 + manifest/EV/counts 对齐**（C+1 counts 实测于 C+1；不抄 1749 或 B5 1751/1752；无 B5-R1–R4）；C+1 需重新 release/9 项/审计/归档。
- **C+1 复审就绪（V-481-1/2/3；P5 §19）**：`scripts/install-verify-artifacts.ps1` 新增 **`-AuditLinuxInternals`**（调用 `dist/linux/audit-packages.py` 只读审 tar/deb/rpm 内部 SBOM/LICENSE/manifest/sums/expect-commit；结果入 `linux_internals`；findings→`-Strict` exit2）；回归：C 归档无开关 `-Strict` OK；C 归档 + 开关 → 检出 C tar/deb 无 SBOM 10 findings + rpm limitation（预期，证明集成；C 仍按旧证据）；默认关闭不改旧行为。WSL 尝试装 rpm+cpio（供 rpm -qpl/%{LICENSE}/rpm2cpio 本地核对；若失败记 limitation）。
- **post-C release 实验**（Lead 指令）：**`51097922868`**（head 47ae162e = B5-R4 `5c7dcd92` + repair 481 `95052050/47ae162e`；**post-C，仅实验，不记入 C/C+1**）在 `5c7dcd92` release `51097719325` 之后排队；完成后只读审 Linux full/rpm 真实构建、tar/deb/rpm 内部 SBOM/LICENSE、`rpm -qpl`/`%{LICENSE}`、provenance、Strict；成功=repair 481 真实构建佐证；失败写清；**不得当 C+1**；产物归档 `Man大文件\postc-release-51097922868`（不入库）；dev-latest 若被覆盖/移动记录；C 固定/归档不动。
- **repair 481**：已 push main（`95052050` fix dist/linux：package_meta/make-sbom/audit-packages/sbom-smoke/package-full/make-deb/make-rpm/smokes；`47ae162e` docs/证据；C+1 可 cherry-pick 已实测）；C 的 Linux tar/deb 仍无 SBOM（冻结、不回填）；F-01/F-03/IR-22 保持 OPEN；EV-SBOM-LICENSE C=OK-with-limitation。
- **其他**：B5-R4 `5c7dcd92`（1752/0/6/146/830.2s+QEMU 8/8；post-C 不入 C）；HEAD 夜更中（30cfc46c…）；Windows LTSC ISO 慢（~250MB/4.9GB；明早/更晚）；管理员/UAC 搁置；不写通过；C+1 明早定；C 固定/归档。

## 5.17 04:xx 快照事实：WSL rpm 载荷补测（C rpm：28 路径/`%{LICENSE}`=MITNC/payload C+LLVM 23.1.7/doctor 0/0/无 SBOM/`--root` 零残留）+ F-02 rpm gap 缩小 + 19 期已提交（`1a2b3b77`；post-C release 实验待 51097922868）

- **已提交 19 期 `1a2b3b77`**（7 文件；origin 同）：F-04 12 FAIL 逐项归因（0 产品缺陷）、Lead 决策（EV-COUNTS 旧快照 attestation/非 tree-equiv；EV-MANIFEST 不覆盖→OPEN；C+1 范围；post-C 实验不入 C/C+1）、`install-verify-artifacts -AuditLinuxInternals`（V-481-2；回归 C 归档无开关 OK / 有开关检出 C tar/deb 无 SBOM 10 findings+rpm limitation）、P5 §19 runbook、事实索引 §5.16。
- **WSL rpm 载荷补测（F-02/F-01；非 clean OS；Lead 授权装 rpm）**：WSL Ubuntu 26.04.1 + rpm 6.0.1；C rpm（`e4415cf1…`；归档）：`rpm -qpl` **28 路径**（含 `/usr/lib/man-lang/{LICENSE,manifest.json,bin/lanc,lib/man/llvm/…}`，**无 sbom.spdx.json**）；`%{LICENSE}`=**LicenseRef-MITNC-1.0**；`rpm -qpi` Size 565,869,936/Unsigned；`rpm --root -i` rc=0 → payload `--version`=**commit C + LLVM 23.1.7**、`doctor` **0 errors, 0 warnings**、LICENSE MITNC、manifest `commit=C/llvm=23.1.7/version=0.1.0/kind=portable-tar-full/files=14/has_sbom=false`、`--root -q` man-lang-0.1.0-1.x86_64、`-e` rc=0 **零残留**；证据 `verify-f02-rpm-payload-wsl-2026-12-22.{md,json}` + raw。
  - **F-02 rpm**：本地 `rpm --root`/payload 直接运行/doctor/LICENSE/manifest/`%{LICENSE}`/`rpm -qpl` 均已验（WSL 非 clean）；clean VM 内 payload 直接运行仍受 Ubuntu 24.04 `rpm2cpio` ">4GB cpio" 工具限制（`verify-f04-clean-vm` §4/§7）；**F-02 整体不自行关**。
  - **F-01/IR-22**：C rpm **无 SBOM** 已本地确认（C 冻结限制不变）；Inno 内部仍未读；C 仍 OK-with-limitation/OPEN；C+1（repair 481）应含 rpm SBOM（两路径）→ 用 WSL `rpm --root`+`rpm -qpl`/`%{LICENSE}` + `audit-packages.py`（tar/deb）+ `install-verify-artifacts -AuditLinuxInternals` 复审（P5 §19）。
- **post-C release 实验**：`51097719325`（5c7dcd92，B5-R4）in_progress；`51097922868`（47ae162e = B5-R4+repair 481）pending；完成后（dev-latest 更新至 post-C）只读审 Linux full/rpm 真实构建、tar/deb/rpm 内部 SBOM/LICENSE、`rpm -qpl`/`%{LICENSE}`、provenance、Strict；**只作 post-C 实验，不入 C/C+1**；C+1 明早定；C 固定/归档不动。
- **WSL rpm 复审脚本（verify 新增）**：`scripts/verify-linux-rpm-wsl.sh`（WSL 内只读；qpl/%{LICENSE}/--root/payload version+doctor/LICENSE/manifest/SBOM 两路径+逐文件 sha256+erase 零残留）；C rpm 自测 `--allow-no-sbom` → **23 PASS/0 FAIL**（SKIP SBOM；C 无 SBOM 确认；raw `verify-f02-rpm-wsl-script-selftest-2026-12-22.txt`）；post-C/C+1 不加 allow（缺 SBOM 即 FAIL）；P5 §19.1 记录；用于 51097922868 实验审阅与 C+1 复审。
- **其他**：ISO 慢（~250MB/4.9GB；明早/更晚）；管理员/UAC 搁置；不写通过；B5-R4 `5c7dcd92`/post-C 不入 C；C+1 待 Lead。

## 5.18 05:xx 快照事实：post-C release `51097922868`（47ae162e）只读实验——repair 481 Linux 真实构建成功（tar/deb/rpm SBOM/LICENSE 内部一致 + WSL rpm 23 PASS + Strict OK）；**post-C 不入 C/C+1**

- **身份**：release run **51097922868**（head **47ae162e** = B5-R4 `5c7dcd92` + repair 481 `95052050` + docs；completed/success 16:01:39Z；**post-C 实验**）；**不是 C（b1d569b8）/不是 C+1**（C+1=C+repair481+manifest/EV/counts；无 B5；明早定）；B5-R5 `5528a7b7`（1753/0/6/146/765.7s+QEMU 8/8）release `51102549043` 顺序排队（不取消 47ae162e）；C 归档不动。
- **证据**：`docs/l9.5/verify-postc-release-51097922868-2026-12-22.{md,json}` + `…-strict.json` + `…-audit-packages.json` + `…-rpm-wsl-raw.txt`；归档 `Man大文件\postc-release-51097922868{,-linux}`（不入库；Linux 3 项+sums+47ae162e provenance；24 路 range 下载，sha 全对；`download.log`）。归档已归一（Lead）：canonical `release-provenance.json`/`SHA256SUMS`/`SHA256SUMS-linux`=**47ae162e** 版本；旧 5c7 副本另存 `release-provenance-5c7dcd92.json`；`ARCHIVE-README.md` 标明 non-C/non-C+1、Windows/Inno 未下载；Lead 旧 poller 已停；本线 `-47ae162e` 副本保留。
- **资产（47ae162e；与 C 均不同）**：tar 174,040,342/`9b38a18a…`；deb 172,850,518/`a6c0e922…`；rpm 129,364,732/`e4229516…`；Windows full/portable/Inno 仅 sums 行（未下载；Lead 同意 Linux3+sums+prov 即用）；provenance：commit=47ae162e/run=51097922868/sums_ok=true/unlisted=[]/audit findings=0/is_signed=false/is_release=false/assets=8/sha256sums 2 份 ok。
- **审计**：`install-verify-artifacts -Strict -AuditLinuxInternals -ExpectCommit 47ae162e`（Linux 子集）→ **OK/findings 0/exit 0**；`audit-packages.py` → **OK/findings 0**：tar/deb 均含 `sbom.spdx.json`（9,762B/`c5c98501…`；SPDX-2.3/CC0-1.0/LicenseRef-MITNC；creators `make-sbom.py`；n_files=14/n_relationships=15）、manifest commit=47ae162e/llvm 23.1.7/files=15、n_declared=15/n_payload=15/n_sbom_files=14、LICENSE `9d9ca130…` 5,165B；rpm limitation（Windows）→ WSL 补；**WSL `scripts/verify-linux-rpm-wsl.sh`（不加 allow）→ 23 PASS/0 FAIL**：`rpm -qpl` **30 路径**（28+2 SBOM 路径）、`%{LICENSE}`=MITNC、manifest commit=47ae162e/files=15、SBOM 两路径一致且 14 文件 sha256/bytes 全对、payload `--version`=47ae162e+LLVM 23.1.7、doctor **0/0**、`--root -q/-e` 零残留；对照 C rpm（`--allow-no-sbom`）：28 路径/无 SBOM。
- **结论**：**repair 481 真实构建（Linux）成功/一致；未发现缺陷**；post-C 实验 only，**不记入 C/C+1**；C 的 tar/deb/rpm 仍无 SBOM（冻结不回填）；C+1 出后按 P5 §19.2（全 9 项 Strict + audit-packages + WSL rpm + manifest/EV/counts 对齐 + clean VM/归档）复审；F-01/F-03/F-04/IR-22/F-02 保持 OPEN；不写通过。
- **未做/限制**：Windows/Inno 未下载（全 9 项 Strict/Inno 内部未跑）；rpm 由 WSL 非 clean OS；post-C clean VM/物理安装未做；GitHub 原始 job logs 匿名 403（job 结论/provenance/本地资产/内部审计为直接证据）；C+1 待明早；管理员项搁置；ISO 慢（明早）。

## 5.19 09:xx 快照事实：C+1 收尾——release `51212950776`（E=6881e9a3；源 F=1f0e715c）成功 + 全 9 项审计 OK（Strict 0/audit-packages 0/WSL rpm 23 PASS/Windows zip SBOM；Inno 未读）+ EV p13（ok9/stale4/missing1/drift4）+ readiness(c1)（EVIDENCE 4/PARTIAL 21/MISSING 1/ENV 4/BLOCKED 1/DEFECT 0）+ 归档；**完成后暂停（用户 09:00；中午恢复）**

- **身份/绑定**：C+1 = C`b1d569b8` + F`1f0e715c`（repair 481 仅 `dist/linux` 10）+ E`6881e9a3`（manifest/EV/counts/docs 3）；**候选/发布标识=E、源/打包=F**；repo manifest/counts commit=F（源约定；tests 1749/1753/6/1747/1749/2 实测于 C+1）；release 资产在 E 构建（包内 manifest/lanc/SBOM/provenance commit=**E**）；C 固定/归档不动；**B5-R1–R20 不入 C+1**；C 与 C+1 分开、不回填 C；post-C 实验 `51097922868` 仅引用。
- **C+1 release**：**`51212950776`**（workflow_dispatch；candidate-c1；head E；completed/success 01:17:24Z；jobs linux-full(ubuntu)+windows-full(windows) success；FIFO 在 B5-R21 dispatch release 51212903296 后、不取消）；**C+1 CI**：`51203987608`（candidate-c1 push；四 job 全 success；**linux-full audit notice passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0**；windows `doctor: 0 errors, 0 warnings`）。
- **归档**：`Man大文件\candidate-c1-6881e9a3`（9 项 + ARCHIVE-SHA256/README + 日志；32 路 range 下载 9 项 ~687.9MB；sha=provenance/sums 全对；不入库）+ `candidate-c1-6881e9a3-audit`（9 项干净审计目录）。
- **审计**（`verify-f03-candidate-c1-full-audit-2026-12-23.{md,json}`；`verify-sbom-license-audit-6881e9a3-2026-12-23.{md,json}`；`verify-f03-candidate-c1-{strict,audit-packages}-2026-12-23.json`；`…-rpm-wsl-raw…txt`）：9 项 hash=provenance=sums；**Strict `-Strict -AuditLinuxInternals -ExpectCommit 6881e9a3` → OK/findings 0/exit 0**（unlisted 仅 provenance；rpm limitation 由 WSL 补）；**audit-packages → OK/findings 0**（tar/deb：sbom 9,762B `ab5c8b99…`、SPDX-2.3/LicenseRef-MITNC/14 files/15 rels；manifest commit=E/files=15；LICENSE 5,165B `9d9ca130…`；rpm limitation）；**WSL rpm → 23 PASS/0 FAIL**（`rpm -qpl` 30 路径含两 SBOM 路径、`%{LICENSE}`=MITNC、payload E+LLVM 23.1.7、doctor 0/0、SBOM 两路径一致/14 文件 sha+bytes 全对、`--root -q/-e` 零残留）；Windows full/portable zip：manifest commit=E、SBOM SPDX-2.3/LicenseRef-MITNC（447/5 files）、LICENSE MITNC、无 android/JNI；**Inno 内部未读**（限制）；provenance commit=E/run=51212950776/generated 01:17:17Z/sums_ok/audit findings=0/is_signed=false/is_release=false；**REL-06/GL11D-06 源 F/标识 E 待 independent task-21**。
- **EV p13**（`verify-candidate-c1-evidence-regen-plan-2026-12-23-p13.json`；candidate=E/source=F；`scripts/verify-evidence-regen-plan.ps1` 加 C+1 参数/SBOM 对象解析/LinuxAuditJson）：**ok 9 / stale 4 / missing 1 / drift 4**；ok=H3-SOAK-1/2、H2-NIGHTLY（12-22 批；相对源 F/树；非 tree-equiv）、LINUX-AUDIT（C+1 重跑 git_head=E；另存 `verify-linux-host-audit-c1-6881e9a3-2026-12-23.json`；C canonical 保持 C）、COUNTS（源 F）、MANIFEST（源 F）、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT；stale=CONFORMANCE、REALBENCH×2、ELF（tree-equiv；待 independent/重生成）；missing=H3-OVERNIGHT（OPEN）；tree_equiv 6（含 COUNTS/MANIFEST）；drift 4。
- **readiness C+1**（`verify-release-readiness-2026-12-23-c1.{json,md}`；`scripts/verify-c1-readiness.ps1`；C p18 基线+C+1 delta；31 checks）：**EVIDENCE_PRESENT 4（REL-01/02/06/GL11D-07）/PARTIAL 21/MISSING 1（REL-07）/ENV_BLOCKED 4/BLOCKED 1/DEFECT 0**；delta：REL-06 DEFECT→EVIDENCE（源 F/标识 E）、GL11D-06 DEFECT→PARTIAL（tree-equiv）、GL11D-07→EVIDENCE（C+1 linux-full 绿）、REL-04 MISSING→PARTIAL（C clean VM+夹具；C+1 clean VM 未跑）、GL10-S4/GL11D-08 PARTIAL、REL-07 MISSING、ENV/BLOCKED 不变；**release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布**；C p18 原样保留。
- **F 状态/建议**：F-01 OPEN（C+1 真实包 SBOM/许可齐全 → 建议 independent task-21+Lead/用户签核可关；附注 C 冻结无 SBOM 限制保留、Inno 内部未读、self-consistency）；F-03 OPEN（需 F-04+independent/Lead+IR-22+EV tree-equiv）；F-04 OPEN（C clean VM 41P/12F + C+1 CI/release；Windows 交互/UAC、C+1 clean VM、Fedora/RHEL、arm64、物理待）；IR-22 OPEN；F-02 余项 OPEN；H3-overnight OPEN；H2 单批（C 时代批）。
- **暂停**：用户 09:00 指示——本轮（C+1 收尾）完成后暂停；independent task-21、Fedora/Rocky、Windows VM 等**中午恢复**；不启动新任务；poller 已停；无遗留 QEMU；C 归档不动；不写通过。

## 5.20 11:2x–11:4x 快照事实：F-01 签核 closed（元数据）；C+1 非 release-ready（IR-26/27；F-03/IR-08 重开）；F-04 Fedora clean VM（C；28/0）+ C+1 clean Linux VM（另见）；uuid.lib 根因/CI 未捕获复核；clean-SDK link smoke；readiness 后审（EVIDENCE 3/DEFECT 1/PARTIAL 21/MISSING 1/ENV 4/BLOCKED 1）；IR-25 更正

- **状态（Lead 11:3x–11:4x；independent P8 `6d4ad299`）**：**F-01 CLOSED_BY_REVIEW**（Lead 签核；限制：C 历史无 SBOM、Inno 内部未读、self-consistency；F-04 非 F-01 必要）；**IR-22 FIXED_AWAITING_REVIEW**；**IR-25** 更正（C+1 full-audit md provenance 6,205→**6,213B/`50182398…`**）；**IR-26 [P1]** C/C+1 full/Inno 缺 uuid.lib + 28 个 `d.lib` 结尾 release lib 被 `package.ps1 -notmatch 'd\.lib$'` 误排；**IR-27 [P2]** clean-PATH/CI 未检出；**IR-08/F-03 重开 OPEN**；**F-04 OPEN**（Windows 未通过）；**F-02 余项/H3/29 FI/P0 OPEN**；**C+1 非 release-ready**（E=6881e9a3 保留缺陷候选、不移动；C+1/C 归档保留）；**C+2 计划=C+1+`package.ps1` 修复（无 B5/crates/CI；Lead 定）**；B5 不入 C+1；不写通过。
- **F-04 Fedora clean VM（C 资产；非 C+1、不混入；QEMU TCG；离线 `-nic none`；VM）**：**28 PASS / 0 FAIL**（`verify-f04-fedora-clean-vm-2026-12-23.{md,json}` + raw + image sha）。镜像 Fedora 43 Cloud Base Generic 43-1.6（583,335,936B；sha256 `846574c8…`；TUNA；镜像 EOL 注）；kernel 6.17.1-300.fc43；`NET ifaces: lo`；**原生 rpm**：`rpm -ivh` exit0（native dep check）、`rpm -q`/`-V`、`--version`=C+LLVM 23.1.7、doctor 0/0、`rpm -e` 零残留、用户文件保留；`%{LICENSE}`=MITNC；C rpm 无 SBOM（C 限制）；tar install/doctor/`lanc new hello`/uninstall 零残留；`lanc run hello` 未断言（TCG ld.lld 环境）；F-02 rpm 原生补强；RHEL/Rocky 未做。
- **F-04 Windows clean VM（Lead/用户）**：clean Win11 LTSC Eval 26100（Hyper-V Gen1 `Man-F04-Win11-BIOS`；离线）；C+1 资产 hash 一致；--version=E+LLVM 23.1.7、doctor 0/0、new/--check、Inno 静默安装/卸载零残留/离线通过；portable doctor 3 errors（slim 预期）；**full/Inno `lanc build hello` 失败 `lld-link: could not open 'uuid.lib'`** → IR-26；F-04 Windows 未通过。
- **根因/CI 未捕获复核**（`verify-f04-windows-uuid-lib-rootcause-review-2026-12-23.md`；只读）：确认 `dist/package.ps1` L246 `-notmatch 'd\.lib$'`（大小写不敏感）套用于 SDK ucrt+um → 误排 **28** 个 `d.lib` 结尾合法库（`Uuid.Lib`/`dxguid.lib`/`mfuuid.lib`/`ADSIid.Lib`/`taskschd.lib`/`winscard.lib` 等；SDK 10.0.26100.0 um **454** → C+1/C full um=**426**、uuid=**0**；Inno 同 payload；C 同缺陷）；CI 未捕获：CI Smoke(Win)=workspace lanc+系统 clang（非 full zip）；release clean-PATH 在带 VS/SDK runner 上（未清 LIB/INCLUDE、未屏蔽 VS/SDK 自动发现）→ 系统 SDK 补齐；无包内必需库断言。
- **clean-SDK link smoke（verify 范围；`scripts/verify-clean-sdk-link-smoke.ps1`）**：`-InventoryOnly`（必需库+um≥454+manifest）/`-RunHello`（clean-SDK env+new/--check/build/run；真 clean 需无 VS/SDK VM/runner）。实测 C+1/C full zip inventory **FAIL**（um 426<454；uuid=0；missing `uuid.lib, dxguid.lib, mfuuid.lib, ADSIid.Lib, amstrmid.lib, dsound.lib, hid.lib, taskschd.lib`；`verify-f04-windows-uuid-lib-{c1,c}-inventory-2026-12-23.json`）；C+2 应 PASS。
- **readiness 后审**（`verify-release-readiness-2026-12-23-c1.{json,md}`；`post_review_update`）：**REL-02 EVIDENCE_PRESENT→DEFECT**；REL-01/REL-06/GL11D-07 EVIDENCE_PRESENT；GL11D-08/GL10-S4 PARTIAL；**summary：EVIDENCE 3（REL-01/06/GL11D-07）/DEFECT 1（REL-02）/PARTIAL 21/MISSING 1（REL-07）/ENV 4/BLOCKED 1**；release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布。
- **C+1 clean Linux VM（Ubuntu 24.04 cloud；C+1 资产；C 与 C+1 分开；QEMU TCG；离线 `-nic none`；VM）**：**59 PASS / 0 FAIL / 2 NOTE**（`verify-f04-candidate-c1-clean-vm-2026-12-23.{md,json}` + raw）：镜像 607,831,552B `8b30889c…`；A. C+1 tar 全新（install/version E+LLVM/doctor 0-0/manifest E/SBOM SPDX-2.3 MITNC/LICENSE MITNC/uninstall 零残留/用户文件/二次卸载幂等）；B. 真实升级/回滚 C→C+1→C（--force；C+1 后 SBOM 出现；回滚 C 后 C+1-only SBOM 移除；用户文件保留；零残留）；C. deb C+1 安装/SBOM 两路径一致 MITNC/卸载零残留 + C deb→C+1 deb 升级；D. rpm NOTE（apt 跳过→无 rpm；WSL 23 PASS+audit-packages+C clean VM 覆盖）；E. hello NOTE（脚本顺序 A 已卸载 → exit=127 路径不存在；非 TCG 断言；C+1 hello 见 release linux-full 验收 + CI）；Linux 不受 Windows 打包缺陷影响；C+1 非 release-ready（Windows IR-26/27）；F-04/F-03 OPEN；不写通过。
- **fix-482 预验证（`f56194ea` 提交；非候选；read-only）**：`dist/package.ps1` 修（debugOnly=ucrtd/libucrtd；um 454；required guard 6 项）+ 修复方 `dist/windows/clean-sdk-link-smoke.ps1`（F2P 旧 C+1 FAIL 14/24；修复 PASS 54）+ 重建 `Man大文件\f04-fix-482`（full 153,576,935B `c4582a3d…`；Inno 91,177,324B；stage 477 um 454/ucrt 6/uuid 1）；**verify 独立 inventory**（`verify-f04-windows-uuid-lib-fix482-inventory-2026-12-23.json`）：fix-482 重建 full → **PASS**（entries 477/libs 464/um 454/ucrt 6/msvc 3/clang 1/uuid 9/required 0 missing；manifest commit=E/llvm 23.1.7）；C+1/C 仍 FAIL（um 426）对照。注：重建 full manifest.commit 仍=E（lanc=E；非候选）→ C+2 须以 C+2 标识重打；clean Win11 实测仍必需；zip 分隔符归一见脚本；C+2 复审清单=`verify-c2-rereview-plan-2026-12-23.md`（含预验证）。
- **下一步**：修复/C+2（Lead 定）→ 重打 full/Inno → clean Win11 复测 → V-481 复审 + clean-SDK smoke（inventory+clean Win11 hello）+ clean Win11 全套证据；Rocky/RHEL 可选；ENV/arm64/物理；不写通过。

## 5.21 C+2 复审快照（E2=`be292d70`；源 F2b=`dee27428`；release `51250121568`；2026-12-23 13:0x–13:3x）

- **身份/范围**：C+2 = C+1 E(`6881e9a3`) + F2(`849fe8df` repair 482) + F2b(`dee27428` repair 483 `-RequireAll28`+docs) + E2(`be292d70` gate/counts/manifest)；源/打包=F2b、候选/发布标识=E2；E1..E2=6 文件（package.ps1、clean-sdk-link-smoke.ps1、docs/l7、gate doc、counts、manifest）；**无 B5/crates/Cargo/CI；dist/linux 同 C+1**；C/C+1 归档不动；B5 不入 C+2；post-C 实验仅引用；**C+2 候选、未冻结收口；不写 release-ready/F-04 通过**。
- **release/归档**：`51250121568`（workflow_dispatch；candidate-c2；head E2；completed/success；dev-latest updated 04:59:20Z；provenance commit=E2/run/sums_ok/audit0/is_signed=false/is_release=false）；`Man大文件\candidate-c2-be292d70`（9 项+ARCHIVE-SHA256/README+日志；C2_DOWNLOAD_DONE；sha=provenance=sums 全对）+ `candidate-c2-be292d70-audit`；C/C+1 归档保留。
- **计数/CI**：门 attempt2 12:28:45–12:45:04（~979s）PASS **1749/0/6**（tests 1753/ignored 6/cargo-passed 1747/reruns 2；QEMU boot smoke PASS；未单列 8/8）；attempt1 12:19:41–12:27:28 失败 `no_alloc_rejects_indirect_calls`（单测单跑过；疑似 flake；如实记录）；manifest@E2 commit=F2b/tests=1749/candidate C+2；counts@E2 F2b/1753/6/1747/1749/2；CI F2 `51244156779` success、F2b `51247221910` success（四 job；linux audit 1636/0/6/144/0；windows 0/0）；E2 `51249876607` 快照 in_progress（API rate limit 13:46 后回填）。
- **审计**（`verify-f03-candidate-c2-full-audit-2026-12-23.{md,json}`、`verify-sbom-license-audit-be292d70-2026-12-23.{md,json}`、strict、audit-packages、rpm-wsl-raw）：9 项 hash=provenance=sums；**Strict OK/findings 0**；**audit-packages OK/findings 0**（tar/deb sbom 14 files sha `e10b3883…` SPDX-2.3/MITNC；manifest commit=E2/files=15；LICENSE 5,165B；rpm limitation）；**WSL rpm 23 PASS/0 FAIL**（qpl 30 路径含两 SBOM；`%{LICENSE}`=MITNC；payload E2+LLVM 23.1.7；doctor 0/0；SBOM 两路径/14 文件哈希；`--root` 零残留）；Windows full **entries 477/libs 464/um 454/ucrt 6/msvc 3/clang 1/uuid 9**（manifest E2/SBOM 475 files）；portable 7/5；Inno 内部未直接读（限制；clean Win11 + repair smoke 安装树覆盖）。
- **IR-26/27 修复验证**：verify clean-SDK inventory `-RequireAll28` 对 C+2 full **PASS**（um 454/libs 464/uuid 9/28/28/required 0）；env 代理 `-RunHello` PASS；**repair smoke C+2 full+Inno 56 PASS/0**（Inno 安装树 28/28、um 454、E2+LLVM、doctor 0/0、new/build/hello run、卸载零残留、PATH 恢复）；F2P：C+1 full inventory FAIL（um 426/required 8/28 missing）+ RunHello FAIL（uuid）；fix-482 重建 full PASS；repair F2P 旧 C+1 14/24 FAIL → 修复 PASS 56。
- **clean Win11 C+2（Lead；离线；VM Man-F04-Win11-BIOS；Win11 LTSC Eval 26100）**：**PASS**——full/Inno `--version`=E2+LLVM 23.1.7、doctor 0/0、new/--check/build exit0、hello.exe 运行 exit0；Inno 安装/卸载 exit0 零残留；portable slim 预期；证据 `f04-windows-clean-vm-c2-2026-12-23.md`（main `3b0b94e2`）+ raw（verify 解析 RESULT 复核一致）。
- **EV/readiness**：EV p14 **ok 9/stale 4/missing 1/drift 4**（ok=H3-SOAK×2、H2、LINUX-AUDIT（C+2 git_head=E2）、COUNTS/MANIFEST（源 F2b）、ARTIFACTS、SBOM、VERIFY；stale=CONFORMANCE/REALBENCH×2/ELF tree-equiv；missing=H3-OVERNIGHT；tree_equiv 6）；readiness c2：**EVIDENCE 4（REL-01/02/06/GL11D-07）/PARTIAL 21/MISSING 1（REL-07）/ENV 4/BLOCKED 1/DEFECT 0**；release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布；C+2 候选未冻结收口。
- **F/IR 意见（P8/Lead 定）**：IR-26 支持关闭建议（根因修复+28/28 full/Inno+clean Win11 full/Inno hello PASS+repair/verify F2P；限制 Inno 内部未直接读、clean Win11 VM）；IR-27 根因/CI 未捕获确认；C+2 含 clean-sdk smoke+guard，**CI workflow 未改**→CI 接入为残余建议；**F-01 CLOSED_BY_REVIEW**（元数据；不重开）；IR-22 FIXED_AWAITING；**F-03/F-04 OPEN**（C+2 clean Win11 基础项 PASS；余项：Windows 升级/回滚/持久/Inno 内部、C+2 clean Linux VM、RHEL/Rocky、arm64、物理/真机、物理 air-gap；EV tree-equiv/H3/29 FI；F-02 余项/H3/P0）；**由 independent P8 + Lead 定**；不写 C+2 release-ready/F-04 通过；C+1 为缺陷候选保留；C/C+1 归档不动；B5 不入 C+2；API rate limit 13:46 后回填 release jobs/E2 CI。
- **C+1 clean VM**：59 PASS/0 FAIL/2 NOTE（C+1 资产；Ubuntu；离线；真实 C→C+1→C；已提交 `408cea7f`）；**Fedora clean VM** 28/0（C 资产；`491b951a`）；C clean VM 41/12（C）。
- **C+2 clean Linux VM（Ubuntu；C+2 资产；C+1 基线；离线；TCG）**：**59 PASS/0 FAIL/2 NOTE**（`verify-f04-candidate-c2-clean-vm-2026-12-23.{md,json}`+raw2；run1 脚本 bug 48/11 已留 raw，非产品；run2 clean-equivalent）：A C+2 tar 全新（E2+LLVM/doctor 0-0/SBOM/零残留/用户文件/幂等）；B **C+1→C+2→回滚 C+1**（真实资产；SBOM/用户文件/零残留）；C deb C+2 全新+ C+1→C+2 deb 升级（两 SBOM 路径一致 MITNC/零残留）；D rpm NOTE（Ubuntu VM 无 rpm；WSL+Rocky 覆盖）；E hello NOTE（release/clean Win11/CI 覆盖）。
- **F-04 Windows 余项（Lead；`f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md`，`807e1c08`）**：持久重启 PASS；真实包升级/回滚 PASS（fix-482 E ↔ C+2 E2；同版本 0.1.0 非版本号升级；外部用户数据保留；doctor/build/hello；卸载零残留；离线）；D16 观察（安装根用户文件 → E-DOCTOR-MANIFEST；外部用户数据 doctor 0/0；非产品构建缺陷；交 P8/Lead）。
- **API 回填（13:47）**：release `51250121568` completed/success（linux-full+windows-full success）；E2 CI `51249876607` completed/success（四 job；linux audit 1636/0/6/144/0；windows 0/0）；check-runs/annotations 入证。
- **RHEL/Rocky clean VM（完成；`verify-f04-rocky-rhel-clean-vm-2026-12-23.{md,json}`+raws/images）**：**Rocky 10.3（RHEL 10 等效；glibc 2.39+）→ 33 PASS/0 FAIL/1 NOTE**（原生 rpm：30 路径/MITNC/rpm -ivh/rpm -V/E2+LLVM/doctor 0-0/manifest E2/SBOM 两路径一致/零残留/用户文件；tar install/doctor/new hello/uninstall 零残留；离线；C+2 资产）；**RHEL/Rocky 10+ 支持**。**Rocky 9.9（RHEL 9；glibc 2.34）→ 不支持（真实兼容性边界）**：lanc 需 GLIBC_2.39；bundled llvm-as/clang 需 GLIBC_2.38/2.36；doctor 1 errors；rpm 可安装（首测 overlay rpmdb 污染清理后成功；非包缺陷）；静态 ELF 双证 → C/C+1/C+2 Linux full 要求 glibc ≥2.39/≥2.38；**用户已接受边界：RHEL/Rocky 10+ 支持、9 不支持并文档化**；F-04/F-03/F-02 OPEN；F-04 关闭口径=用户选“带限制关闭”（余项 arm64/物理/Inno 内部/硬断电；待 Lead/用户/P8）；**用户 14:05 暂停：本轮收尾后暂停**。
- **RHEL/Rocky 镜像**：Rocky 9.9 `4f88f420…`（649,199,616B）/Rocky 10.3 `68eae06d…`（568,000,512B）均官方 latest CHECKSUM 匹配。
- **恢复轮（16:15 pause lifted；29 FI + F-04 关闭证据复核）**：**29 FI**（`verify-29fi-execution-plan-2026-12-23.{md,json}`）：EXECUTED_VERIFY **15** / PARTIAL **11** / NEEDS_MAINLINE **2**（E01/E02 P0）/ NEEDS_DRILL **1**（C03）；**A 组 7/7 PASS**（`verify-fi-a-group-2026-12-23.{md,json}`）；**Linux clean VM 子集**（`verify-fi-linux-vm-2026-12-23.{md,json}`+raw+fix+hp-boot1；第一轮 49/4 均脚本 bug→fix 修正；B04 硬断电早期恢复 clean；D03/C04/D04/B09/B10/D02/E04 等）；**FI-B07 PASS**（`verify-fi-b07-rocky10-dnf-2026-12-23.{md,json}`+raw：Rocky 10.3 Enforcing + dnf 离线本地 rpm install/remove；零残留/AVC=0）；**2 真实 gaps 交 Lead/P8**：FI-FIND-01（install.sh 无 payload 完整性校验；0 字节 lanc 照装；version 无输出 rc0/doctor rc0；有效包恢复）、FI-FIND-02（fresh 磁盘满半装无 manifest；--uninstall/--force 拒绝；手工 rm 路径明确）→ F-02 余项；**F-04 带限制关闭证据复核** `verify-f04-closure-evidence-review-2026-12-23.md`（不代签；待 independent/Lead；不写 F-04 全过；F-03 OPEN）；readiness c2 **REL-07 PARTIAL** → **EVIDENCE 4/PARTIAL 22/MISSING 0/ENV 4/BLOCKED 1/DEFECT 0**；release_gate_ready=false；C+2 冻结 E2 非 release-ready/未发布；H3 8h Lead 22:00；不写 29/29 通过；P0 不 waiver。
- **Lead 处置对齐（`c2ba40e0`；independent P9 `8c4550f3`）**：FI-FIND-01 **阻断/P1-or-P0-candidate 待 independent（P10）定级**（不写“非 P0”轻放）；FI-FIND-02 **F-02**；待修已登记（repair owner）；**F-04 = CLOSED_WITH_LIMITATIONS**（用户签核 + P9 `8c4550f3`；非全过；限制 7 项；§1.4 已更新）；**F-03 OPEN**；IR-29/IR-30（P2）；C+2 非 release-ready/未发布；verify 待命（repair 到位复测 FI-FIND-01/02；Linux 后期中断可选；C03 窗口；Windows FI 批次 Lead/用户；E01/E02 主线/H3）；不改 C+2/归档；不默认 waiver；P0 不 waiver。
- **P8/Lead 收口（`dcc6f47f` / `8a3d4a39`；verify `33c65cbb` 已验收）**：P8：**IR-26/IR-27/IR-25 → CLOSED_BY_REVIEW**；**IR-28 [P2] OPEN**（gate attempt1 `no_alloc_rejects_indirect_calls` flake；单跑过；根因未定位；CI/门观察）；**IR-08 FIXED_AWAITING_REVIEW（F-03 仍 OPEN）**；IR-06 OPEN（F-04 余项）；F-01 保持 CLOSED；**F-04/F-03/F-02/H3/29 FI/P0 OPEN**；F-04 不建议此时关闭。Lead `8a3d4a39`：**冻结 C+2 E2=`be292d70`**（源 F2b=`dee27428`；base C+1 E=`6881e9a3`；载体 `candidate-c2-be292d70`；C/C+1 保留）；**C+2 非 release-ready/未发布**；**F-04 严格口径，不书面豁免**；IR-27 CI 接入 clean-sdk smoke 为后续建议；**C+2 clean Linux VM 余项**（若排期另测）；verify readiness/audit 已加 `p8_update`/`lead_decision`；E2 CI/release jobs 13:46 后回填；不写 C+2 release-ready/F-04 通过。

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


### 5.21z C03 运行态抓包（2026-12-23 17:35 恢复后）

- `verify-c03-runtime-capture-2026-12-23.{md,json}` + `verify-c03-runtime-capture-raw-2026-12-23.txt` + `verify-c03-static-audit-2026-12-23.json`：clean Ubuntu VM + user-net + filter-dump pcap + ss 采样；PASS 限定（OS 后台 snapd/DNS/NTP 归因；不宣称绝对零外连）；pcap 副本 `Man大文件/f04-vm/c03/c03b.pcap`（不入库）；29 FI 16/11/2/0；C+2 未改、非 release-ready；P0 不 waiver；L2。


### 5.21aa FI-FIND-01/02 修复复测 & readiness P10 更新（2026-12-23）

- `verify-fi-fix-retest-2026-12-23.{md,json}` + raw + run.sh：clean VM（离线）19/19 PASS；repair-485 install.sh 快照 38645def…（待交付 hash 确认）；真 ENOSPC 无半装/半装可清理；损坏 payload 拒绝/有效回滚回归。
- readiness c2：33 checks（+REL-08/REL-09 DEFECT 2）；P10 定稿（FI-FIND-01 P0/IR-31；FI-FIND-02 P1/IR-32；IR-30 closed；IR-33 收窄）；C+2 发布阻断；C+3 待定；C03 已执行（29 FI 16/11/2/0）；不写 release-ready/29/29/F-04 全过；P0 不 waiver；L2。


### 5.21ab C+3 E3 / candidate-c3（2026-12-23）

- `candidate-c3`：base E2 `be292d70` + repair-485 `28cecbb6`；源 `3258dd67` + **E3 `f989ef49`**（`docs/l9.5/candidate-c3-gate-2026-12-23.md`）；无 B5/crates/CI；install.sh=`38645def…`（第 10 资产）；已 push；verify WSL smokes 57/70 ALL PASS；待 release/10 项/Strict/audit/clean VM/P11。
- 交付确认：`28cecbb6` install.sh sha256 = 复测快照 `38645def…` → FI-FIND 19/19 对应交付版本；C+3 推进（D114）；C+2 保留缺陷候选；不写 release-ready/发布；P0 不 waiver；L2。


### 5.21ac E01/E02（B5-R25）与 C+3 工具就绪（2026-12-23）

- E01 EXECUTED / E02 PARTIAL（H3 22:00 待）；29FI 17/12/0/0；证据 `e01-e02-candidate-c2-evidence-2026-12-23.*`（`b7ed0596`）；B5 不入候选；不写 29/29。
- C+3：E3 `f989ef49`；`verify-c3-10th-asset-tool-dryrun-2026-12-23.json`（Strict 10 项干跑 OK）；`scripts/verify-c3-10-consistency.py`；`verify-c3-runbook-2026-12-23.md`；待 release 资产；push run main@28cecbb6 非 C+3。


### 5.21ad Linux 安装后期硬中断（F-02 余项）+ C+3 阻塞（2026-12-23）

- `verify-f02-late-stage-interruption-2026-12-23.{md,json,raw,run.py}`：17.5s/569MB 硬杀→重启无可见半装；plain/clean-partial/安装/卸载 rc0、零残留、用户文件保留；限定（未复现半装；非 C+3 资产）。
- C+3：E3 `f989ef49`+工具就绪；**阻塞=GitHub token**（workflow_dispatch candidate-c3 + 第 10 项上传）；repair-487/488 已备；备选本地重打须 Lead/用户授权并显式声明；不写 release-ready/发布。


### 5.21ae E4 gate（C+3 release head 9b504a93；2026-12-23）

- `candidate-c3-e4-gate-2026-12-23.{md,json}`：E4=9b504a93（E3+仅 checks.rs test-only 夹具 93 行；无 B5/CI/其他 crates）；install.sh=38645def；**E4 CI 51314533415 success**；本地 install 5/0、checks full 384/0/1（run1 IR-28 flake）；checks bin 385/1；workspace base E2 1753/6/1747/1749（不写 1771）；D117 E4 身份覆盖/IR-34；D116 本地重打或 token GHA；E3 作废；P11 待。


### 5.21af C+3/E4 交付面审计 + clean VM + readiness c3（2026-12-23）

- 归档 `candidate-c3-9b504a93`（D116 本地重打；10 项；install.sh 38645def；tar dc6e629c/commit=E4）；审计：`verify-c3-10-consistency` PASS 14/0、`verify-c3-strict` OK/0、`verify-c3-audit-packages` OK/0、`verify-c3-rpm-wsl-raw` 23/0/0、`verify-c3-clean-sdk-inventory`/`runhello` PASS；clean VM `verify-c3-clean-vm-*` 19/19（D4 闭环）；`verify-c3-full-audit-*`；readiness c3：33 checks/EVIDENCE 4/PARTIAL 24/DEFECT 0（REL-08/09 PARTIAL；C+2 保留 DEFECT 2）；C+3 非 release-ready；P11 待。

### 5.21ag IR-36 复核 / IR-37 更正 / P11（2026-12-23）

- `verify-ir36-c2-archive-recheck-2026-12-23.{md,json}` + `verify-ir36-a01a02-rerun-2026-12-23.txt` + `verify-ir36-{c2,a01,a02}-strict-2026-12-23.json`：C+2 归档/audit/fixtures `SHA256SUMS` 还原 514B/88ff（20:07）、硬链断；ARCHIVE 9/9 bad=0；Strict OK/0；sums 5/5+3/3；a01/a02 副本复跑检测成立；**更正“C+2 归档未动”**（18:23–20:07 不实；C+2 保留 DEFECT 2 + IR-36 注；C+3 不受影响）。
- **IR-37**：clean-vm JSON/readiness c3/c2 `c3_progress`/runbook/E4 gate/full-audit/29FI/P5 已更正为 E4 `9b504a93`（E3 作废）；clean-vm JSON 保留 `metadata_correction_IR37` 原值；readiness c3 计数 4/24/0/4/1/0 不变。
- **P11** `b831db43`：C+3 复核通过；IR-31/32/33/34 CLOSED_BY_REVIEW；IR-35 OPEN；IR-36 还原+复核；IR-37 更正；C+3 未冻结/未 release-ready/未发布；P12 待。

### 5.21ah Windows clean Win11 C+3/FI 复核 + 29FI 22/7/0/0 + D119 冻结候选（2026-12-23）

- `verify-winfi-c3-review-2026-12-23.{md,json}`：只读复核 Lead winfi raw（C+3 full/portable/Inno；C+2↔C+3 升级/回滚；B05/B08/B09/D03/D04 PASS 限定；B01/B02/B03/E03 PARTIAL；D01/B04 未跑）；29FI 归并 **22 EXECUTED / 7 PARTIAL / 0 / 0**（不写 29/29）；readiness c3 4/24/0/4/1/0 不变；IR-35 仍 OPEN；D119 C+3 冻结候选（非 release-ready/未发布；发布由用户；当前不建议发布）；P12 IR-36/37 CLOSED_BY_REVIEW；C+2 保留 DEFECT 2 + IR-36 注。

### 5.21ai P13 + IR-38（D03 未告警；2026-12-23）

- `independent-review-p13-c3-freeze-winfi-2026-12-23.md`（`f8811bdb`）：冻结核实成立；Windows FI 审阅通过（限定）；**IR-38 [P2] OPEN**（D03 损坏 manifest 后 version/doctor 未告警；非 P0/P1）；IR-35 OPEN。verify：`verify-winfi-c3-review` 补 IR-38/P13；29FI 22/7/0/0；readiness c3 4/24/0/4/1/0 不变；Linux/C+3 clean VM D03 复现待。

### 5.21aj D121 用户发布冻结（2026-12-23）

- D121：设计彻底完成前不发布/不上传 C+3/不对外宣告；C+3 仅内部冻结候选；收口继续；解除需完成+用户同意；P0 不 waiver；L2。已入 readiness c3/c2、winfi review、29FI、P5。

### 5.21ak D124（只停 GitHub Release；2026-12-23）

- D124：只停 GitHub Release；其他 GitHub 正常；内部包仅本地；C+3 内部冻结；dev-latest=R27 历史不新增/不删不私有化；正式发布待全清单+全测试+用户同意；已入 readiness c3/c2、winfi review、29FI、P5。

### 5.21al IR-38 Linux/C+3 复现 + D125/D126（2026-12-23）

- `verify-ir38-linux-d03-repro-2026-12-23.{md,json,raw,run.sh}`：version/doctor 不告警（跨平台）；Linux 安装器 fail-closed rc1（安全但恢复需手工）；Windows Inno 卸载安全；IR-38 仍 OPEN（P2；不阻断）；29FI 22/7/0/0；D125/D126 发布冻结/release.yml 已停（`56b9f52b`）；已入 readiness/29FI/winfi/P5。

### 5.21am H3 8h overnight 复核（2026-12-24；task-22）

- `verify-h3-overnight-c2-2026-12-24.{md,json}`：JSON SHA `8d71f211…`（19,905,568B；本地归档不入库）/log.txt SHA `30aa0fcb…`/SHA256SUMS 5/5；5639/5639/0；28803.08s；5 指标预算内；200-deep exit=1 允许负例；H3 SOAK PASSED/H3_EXIT=0；C+2 `be292d70` worktree clean；22:00/22:01 失败→22:02:06 重启；B6 29 提交并发→非静默基准；**E02 建议 EXECUTED_VERIFY；IR-24 建议 CLOSED_BY_REVIEW（带限制；待 P15/Lead）**；`verify-29fi-execution-plan-2026-12-24.*` **23/6/0/0**；`verify-release-readiness-2026-12-24-c3.*` 计数 **4/24/0/4/1/0 不变**；H3 不关 IR-29；P0 不 waiver；L2。

### 5.21an task-24：C03 C+3 抓包 / E03-Linux / Windows round2 窗口就绪（2026-12-24）

- `verify-c03-c3-capture-2026-12-24.*`（pcap 142 包；IPv4=0/EGRESS 0；IPv6 漏；OS 后台归因）；`verify-e03-linux-entry-llvm-2026-12-24.*`（入口/LLVM/lld；E03 仍 PARTIAL）；`verify-winfi-round2-runbook-2026-12-24.md` + `scripts/verify-winfi-round2.ps1` + fixtures `Man大文件\winfi-round2-2026-12-24\`（0.1.1 `9856abc1…` verify-only）；`verify-f02-f03-remaining-2026-12-24.md`；待 Lead/用户 Win11 窗口（B01/B02/B03/B04/D01/E03-Windows）。

### 5.21ao Windows round2 run1 raw 复核（2026-12-24 07:5x）

- `verify-winfi-round2-raw-review-2026-12-24.{md,json}` + `verify-winfi-round2-run1-raw.json`/`-log.txt`：run1（EXIT=0；6/6 SHA；admin=true）有效=B02/B03/B04/D01 核心+E03 入口/DLL/缺 clang·LLVM doctor；脚本缺陷=uninstaller 未等待（假残留/unins=false 连锁）+WorkingDirectory（E03 构建注入未验）；v2 脚本已修正待重跑；B01 手工待；**不按通过归并**（29FI 23/6；readiness 4/24）；不写 29/29；L2。

### 5.21ap C03 C+3 v2 全协议抓包（2026-12-24 08:0x）

- `verify-c03-c3-capture-v2-2026-12-24.*`：IPv4+IPv6 LOG+DROP+正控；OS 尝试 235 归因；无产品尝试；v1 更正；不写绝对零外连。另：`verify-winfi-round2-raw-review-2026-12-24.*`（run1 raw 复核；v2 脚本待重跑）。

### 5.21aq Windows round2 B01+v2 复核归并（2026-12-24 08:4x）

- `verify-winfi-round2-v2-review-2026-12-24.{md,json}`：B01 手工（admin=false/未弹 UAC）→EXECUTED；B02/B03/D01→EXECUTED；**B04 未通过/缺陷候选（卸载 exit1/90s/全残留；非脚本/环境；repro 待）**；E03 仍 PARTIAL；29FI **27/2/0/0**（不写 29/29）；F-02/F-03 OPEN。
- raw：`verify-winfi-round2-b01-raw.json`（72fc5541…）、`verify-winfi-round2-v2-raw.json`（c9f51686…）；归档 `Man大文件/winfi-round2-2026-12-24/`；`scripts/verify-winfi-b04-repro.ps1` 待跑。

### 5.21ar B04 归因更正（P19c/D150）+ repro v2（2026-12-24 09:0x）

- `verify-winfi-round2-v2-review-2026-12-24.*`（更正版）：陈旧 unins000/双卸载器（unins001+注册表）；脚本硬编码陈旧路径；真实路径未测；FI-FIND-05 P2 候选/IR-41 [P2] 候选；B04 保持 PARTIAL；29FI 27/2；readiness 4/24；F-02/F-03 OPEN。
- `scripts/verify-winfi-b04-repro.ps1`（v2：unins* 枚举/注册表/开始菜单/陈旧对照）待 Lead/用户跑→P19d；旧 repro=陈旧对照。

### 5.21as B04 repro v2 挂起复盘 + v3（2026-12-24 09:2x）

- v2 挂起（>13min；高置信 `.lnk` 交互卸载器 + end-only）；v3 不执行 `.lnk`/UI、硬超时、progress/partial、自动清理、预算 280s；待 Lead/用户重启 VM 跑→P19d；B04 保持 PARTIAL+FI-FIND-05/IR-41 候选。

### 5.21at B04 v2 partial 回收 + v3.1（2026-12-24 09:3x）

- 实际卡点=hash 锁（unins001.dat；非 .lnk）；partial：A registry unins001 exit0 残留 unins000.exe/.dat（P1 证据候选）；fresh clean；B 未执行；v3.1 安全 hash/不抛/重装重试待跑→P19d；B04 保持 PARTIAL+候选。

### 5.21au B04 v3.1 挂起 + v4 分段（2026-12-24 12:2x）

- `verify-winfi-b04-repro-v31-progress.txt`/`-console.txt` + 归档 `b04-repro-v31-partial/`：fresh clean 后停；停点 Save-State 前后；根因未定案；v4 Mode A/B 分段短版待跑→P19d；B04 保持 PARTIAL+候选。

### 5.21av B04 v4 A/B 确证 P1 条件（2026-12-24 12:4x）

- `verify-winfi-b04-repro-v4-result-A/B.json`、`-progress-A/B.txt`；归档 `b04-repro-v4/final/`：A registry unins001 + B Start Menu target 均 exit0；reg/menu/PATH 清；残留 unins000.exe(4,452,610B)+unins000.dat(0B)+prefix → P1 条件确证；FI-FIND-05 P1/IR-41 P1 OPEN；P0 不成立；B04 保持 PARTIAL+候选；repair task-36；P19e。

### 5.21aw IR-42 [P0] / R-12 / R20 CI 暂缓 + R21 快照（2026-12-24 13:0x）

- `verify-r12-ir42-r20-2026-12-24.{md,json}`、`verify-r12-ir42-r21-wip-2026-12-24.{json,raw.txt}`、`scripts/verify-r12-ir42-repro.ps1`、`scripts/verify-r12-cases/`：R20 无 backfill/CI 暂缓（不计 clean）；R21 WIP 快照 11/11 符合正确语义（临时非验收）；待 R21 提交/回归/门/CI/independent；B04 task-36 WIP；C+3 不受影响；29FI 27/2；readiness 4/24；P0 不 waiver。

### 5.21ax R21 验收 + B04 repair-496/P20b（2026-12-24 13:4x）

- `verify-r21-ir42-2026-12-24.{md,json}`、`verify-r12-ir42-r21-2026-12-24.{json,raw.txt}`：R21 构建 11/11（正式验收）；R21 CI/回填待；R20 HOLD；归因待 P21；IR-42 OPEN；GAP-03/GL-11c。
- `verify-b04-repair-496-p20b-2026-12-24.{md,json}`、`scripts/verify-winfi-b04-p20b.ps1`、`Man大文件/winfi-round2-2026-12-24/b04-p20b/`：repair-496 证据审阅；P20b 干净 VM runbook；B04 PARTIAL/IR-41 P1 不关闭。

### 5.21ay P21 定论（IR-42 非 R20）+ R21 CI 状态（2026-12-24 13:2x）

- P21 `60cdf009`：非 R20（R5+R1 既有；R18 依赖；R18/R19/R20 受影响；P20 撤回）；R21 修复 verify 11/11 + P21 24/24；IR-42 仍 OPEN（R21 CI 51512273795 in_progress/回填、docs 更正、R18/R19 确认/代码链接受、P21b）；R20 HOLD；`verify-r21-ir42-2026-12-24.*` §5。

### 5.21az P20b PASS 4/4 + R21 CI success（2026-12-24 13:2x）

- `verify-b04-repair-496-p20b-2026-12-24.*` §4、`verify-winfi-b04-p20b-{summary,result-Fresh/A/B/L}.json`、`-progress-*.txt`、`-helper-run3.log.txt`；归档 `b04-p20b/vm-2026-12-24-run3/`：P20b PASS 4/4；B04 PARTIAL/IR-41 P1 不关闭。
- `verify-r21-ir42-2026-12-24.*` §6：R21 CI 51512273795 success + 回填 dd410ec0；归因非 R20/docs 更正；R20 HOLD；IR-42 仍 OPEN（R18/R19 或代码链接受 + P21b）。

### 5.21ba P21b 闭环（IR-42/IR-41 CLOSED；B04 fixed-build；29FI 28/1；v26；2026-12-24 13:4x）

- `verify-release-readiness-2026-12-24-c3.*` §11、`verify-29fi-execution-plan-2026-12-24.*`、`verify-b04-repair-496-p20b-2026-12-24.*` §5、`verify-r21-ir42-2026-12-24.*` §7：IR-42/IR-41 CLOSED_BY_REVIEW、FI-FIND-05 关闭、B04 fixed-build EXECUTED_VERIFY（限定非 C+3）、C+3 旧 B04 PARTIAL、C+4 待用户、29FI 28/1、v26、R22 门/CI 待回填、R20 HOLD。

### 5.21bb C+4 验证（P20b/图标/audit；2026-12-24 14:4x；暂停）

- `verify-c4-p20b-2026-12-24.{md,json}`、`verify-c4-audit-2026-12-24.{md,json}`、`verify-c4-29fi-readiness-2026-12-24.{md,json}`、`verify-c4-linux-phase1-stage.txt`；raw `Man大文件/b04-c4-p20b-results/`、`candidate-c4-7539ff37/`、`c4-linux-pending/`。P20b+图标 PASS 4/4；audit PASS 24/24；R22 CI success+回填 fee5bfc9（post-pin；仅 ci）；Linux clean VM pending；C+4 29FI 28/1；非 release-ready；暂停。

### 5.21bc C+4 final 证据（2026-12-24 18:1x；D176）

- `verify-c4-linux-2026-12-24.{md,json}`、`verify-c4-final-2026-12-24.{md,json}`、`verify-ir43-repro-2026-12-24.{md,json}`、`verify-c4-p20b-*`、`verify-c4-audit-*`；raw `Man大文件/c4-linux-results/`、`b04-c4-p20b-results/`、`candidate-c4-7539ff37/`；脚本 `scripts/verify-ir43-repro.ps1`、`scripts/verify-ir43-cases/`、`scripts/verify-c4-linux-*`。**C+4 证据齐（P20b+图标 4/4；audit 24/24；Linux 43/0/1；IR-43 复现 C1–C3 FN/L1 拒）但含 IR-43 [P0] → 不可验收/非 release-ready/不可关闭；final DEFERRED；不重打；P0 不 waiver；不发布；L2**。

### 5.21bd IR-45 R25 residual 证据（2026-12-24 19:4x；task-58）

- `verify-ir45-repro-2026-12-24.{md,json}`、`verify-ir45-r12-{r25,r24}.json`、`verify-ir45-rust-results.json`、`scripts/verify-ir45-repro.ps1`、`scripts/verify-ir45-cases/`（28）、`scripts/verify-ir45-rust-cases/`（25）；raw `Man大文件/ir45-verify-2026-12-24/`。R25 部分修复（9/9 拒；N5 residual 4/4 FN）；R24 基线 FN 7 类；R26 待提交/门/CI/回填后复核；IR-45 OPEN；C+4 不涉及；不代签/不关闭；L2。

### 5.21be IR-45 R26 final 证据（2026-12-24 20:1x；task-58 最终）

- `verify-ir45-repro-2026-12-24.{md,json}`（最终：R25 residual + R26 fixed）、`verify-ir45-r26-repro.json`、`verify-ir45-r12-{r25,r24,r26}.json`、`verify-ir45-rust-results.json`；raw `Man大文件/ir45-verify-2026-12-24/`（R25/R24/R26 重建 + cases/rust/logs + SHA）。R26 N5 4/4 拒；R25 9/9；R24 回归；R12 11/11；Rust E0506；R26 CI 51578632026 success + 回填 d8a5bb22；IR-45 仍 OPEN 待 P24；D178 C+4 冻结/deferred；不代签；L2。

### 5.21bf IR-46 R27 证据（2026-12-24 21:0x；task-64；P25 对齐）

- `verify-ir46-repro-2026-12-24.{md,json}`、`verify-ir46-r12-{r27,r26}.json`、`verify-ir46-r23-ir43-regression.json`、`verify-ir46-r24-r26-regression.json`、`verify-ir46-rust-results.json`；raw `Man大文件/ir46-verify-2026-12-24/`；`scripts/verify-ir46-*`。R26 基线 FN 5 类 → R27 5/5 拒；allow5；M1c/q-live 保守；R23–R26/R-12 回归；R27 69/69；R27 CI 51585696897 success + 回填 7b9f5275；P25 4147f146 → IR-46 CLOSED_BY_REVIEW/v34；C+4 冻结/deferred；不代签；L2。

### 5.21bg IR-47 R28 证据（2026-12-24 21:4x；task-69；P26 对齐）

- `verify-ir47-repro-2026-12-24.{md,json}`、`verify-ir47-r12-{r28,r27}.json`、`verify-ir47-r23-ir43-regression.json`、`verify-ir47-r24-r26-regression.json`、`verify-ir47-r27-regression.json`、`verify-ir47-rust-results.json`；raw `Man大文件/ir47-verify-2026-12-24/`；`scripts/verify-ir47-*`。R27 基线 FN 8+2 例/R1b FP → R28 8/8+2/2 拒、R1b 允；R1 旧 z Rust 带 q 拒（P26）；Q4b/Q5b 旧 z 三者拒；R-12/R23–R27 回归；R28 70/70；R28 CI 51592276033 success + 回填 2876e8a7；P26/D188 → IR-47 CLOSED_BY_REVIEW/v36；R28 clean；C+4 冻结；B7 R1 WIP 未触碰；不代签；L2。

**IR47 措辞对齐 P26（21:4x）**：R1b 旧 z（带 q）R27 拒＝Rust 带 q（非 FP）；R28 允＝语义安全/宽松方向；无 q 三者允；Q4b/Q5b 旧 z 三者拒；不新开 IR；数据不变。`verify-ir47-repro-2026-12-24.{md,json}` 已更新（commit 以本轮为准）。

### 5.21bh B7 R1–R18/IR-48..62 证据（2026-12-25 09:2x；task-72；P27/v38 对齐）

- `verify-b7-r1-r18-ir48-62-repro-2026-12-25.{md,json}`、`verify-b7-r12-rounds.json`、`verify-b7-{r23-ir43,r24-r26,r27,r28}-regression.json`、`verify-b7-rust-results.json`、`verify-b7-r1-r18-gate-ci-data.json`；raw `Man大文件/b7-r1-r18-verify-2026-12-25/`；`scripts/verify-b7-*`。54 探针×19 构建 195/195；R28 FN 34+FP 2→R18 全修；Rust 40（20 拒/20 允）；R-12 10 构建 11/11；R23–R28 回归；18 门/CI/回填/范围；P27 b4dd78e5/D190/v38：IR-48..62 CLOSED；R19 WIP/IR-63 未审；C+4 冻结；不代签；L2。

### 5.21bi B7 R19/IR-63 证据（2026-12-25 12:0x；task-75；P28/D198 对齐）

- `verify-b7-r19-ir63-repro-2026-12-25.{md,json}`、`verify-b7-r19-rust-results.json`、`verify-b7-r19-r12-{r18,r19}.json`、`verify-b7-r19-{r23-ir43,r24-r26,r27,r28,r18}-regression.json`；raw `Man大文件/b7-r19-verify-2026-12-25/`；`scripts/verify-b7-r19-*`。R19 部分修复（YA/YB/YC 3/3 拒；YD 残留 FN：R18/R19 允 vs Rust E0506；R1 K4/YC 拒）；YL/YM/YN 允；IR-63 OPEN；无 v40；R20 必做 YD；R-12 11/11；R23–R28 + B7 54 探针回归；R19 borrow 89/1821；CI 51700005618 + 回填 6ae72c4c；P28 92502d10/D198；C+4 冻结；不代签；L2。

### 5.21bj B7 R19-YD/R20/IR-63/64 证据（2026-12-25 12:3x；task-78；P29/D200 对齐；R21–R24 待加入）

- `verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、`verify-b7-r19-yd-r20-r24-matrix-raw.json`、`verify-b7-r20-ir64-rust-results.json`、`verify-b7-r20-r12.json`、`verify-b7-r20-{r23-ir43,r24-r26,r27,r28,r1-r19}-regression.json`；raw `Man大文件/b7-r19-yd-r20-r24-verify-2026-12-25/`；`scripts/verify-b7-r19-yd-r20-r24-*`、`scripts/verify-b7-r20-*`。R19 YD 残留（直 const0）R20 修（YD×3 拒）；IR-64 真新 FN 7 项修；G5 回归/G7 补测；R20 测试 10+5；borrow 90/1822；R-12 11/11；R23–R28；B7 54/54（P29 152/0 diff）；R20 门 991.7s/CI 51723172241/回填 cfa85843；IR-63/64 OPEN；R21–R24 待加入；C+4 冻结；不代签；L2。

### 5.21bk B7 R19-YD/R20–R22（IR-63/64/65/66）证据（2026-12-25 14:0x；task-78；D201/P29 对齐；R23–R24 待加入）

- `verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、`verify-b7-r19-yd-r20-r24-matrix-raw.json`（45 探针×R18–R22，225/225）、`verify-b7-r2{0,1,2}-*`、`verify-b7-r21-ir65-rust-results.json`、`verify-b7-r22-ir66-rust-results.json`；raw `Man大文件/b7-r19-yd-r20-r24-verify-2026-12-25/`；`scripts/verify-b7-*`。R19 YD 修（R20）；IR-64 真新 FN 7；IR-65 N3/M1/M4/M3（+N6/N7）修；IR-66 Q2g/Q2k 新、Q2b/Q2o 回归；borrow 90/91/92，总 1822/1823/1824；R21 CI 51727863991 success；R22 CI 51735550568 completed/failure (P-18 intermittent; rerun/backfill pending, D203)；IR-63/64/65/66 OPEN；v41 66/46/11；B7 22/40；R23–R24 待；C+4 冻结；不代签；L2。

> **D203 更正**：R22 CI 51735550568 = completed/failure（P-18 偶发；重跑/回填待）；R21 回填 78ec2668；R22 回填待；R23–R24 待；证据已更新。

> **D206**：R22 CI 最终=attempt1 `51735550568` P-18 failure → 重跑 `78ec2668` run `51736958315` success（4/4）；回填 `97328c74` docs-only；R22 未 clean/未独立复核；R23–R24 待加入；IR-63/64/65/66 OPEN/v41；不预判 v42；不关闭。

### 5.21bl B7 R23/IR-67 加入（2026-12-25 18:2x；task-78；D208；R24 待加入）

- `verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、matrix-raw（55×R18–R23=330/330）、`verify-b7-r23-*`；raw `Man大文件/b7-r19-yd-r20-r24-verify-2026-12-25/`；`scripts/verify-b7-r23-*`。IR-67 真新 FN 3（R1f/R2c/R2d）+R2b 回归；borrow 93/1825；门 969.2s；CI 51768314744 in_progress；IR-63/64/65/66/67 OPEN；v42 67/46/12；B7 23/40；R24 待；C+4 冻结；不代签；L2。

> **D211/D212**：R23 CI 51768314744 success（4/4）/回填 1866879a docs-only；P29 收口 R19–R23：IR-63/64/65/66/67 CLOSED_BY_REVIEW；v43 67/OPEN 7（P0 3；P2 4）；closed 52；P0 29/26；B7 23/40；R24–R28 P30（R24 仅 check.rs WIP）；verify 不代签/不关闭；不预判 v44；不发布/P0 不 waiver/L2。

### 5.21bm B7 R24–R29/IR-68..72 证据（2026-12-26 16:3x；task-83；P30 对齐；D215/D216 暂停前收尾）

- `verify-b7-r24-r29-ir68-72-repro-2026-12-26.{md,json}`、`verify-b7-r24-r29-matrix-raw.json`（66×R23–R29 + old55 + B7 54 = 1116/1116）、`verify-b7-r24-r29-rust-results.json`（31=20拒+11允）、`verify-b7-r24..29-r12.json`、`verify-b7-r29-{r23-ir43,r24-r26,r27,r28}-regression.json`；raw `Man大文件/b7-r24-r29-verify-2026-12-26/`；`scripts/verify-b7-r24-r29-*`。R24–R28 五候选新 FN 全修；R29 FP 修复有效；门/CI/回填/范围核；P30 复核通过；IR-68..72 候选待登记/不关闭；v43 不变/不预判 v44；B8 R21 WIP 未碰；不代签；L2。

### 5.21bn B8 R1–R21/IR-73..77 证据（2026-12-26 17:5x；task-86；P31 对齐；D219/D220）

- `verify-b8-r1-r21-ir73-77-repro-2026-12-26.{md,json}`、`verify-b8-r1-r21-matrix-raw.json`（171×22=3762/3762）、`verify-b8-r1-r21-rust-results.json`（54=29拒+25允）、`verify-b8-r1..21-r12.json`；raw `Man大文件/b8-r1-r21-verify-2026-12-26/`；`scripts/verify-b8-r1-r21-*`。R1–R5 IR-73..77 候选新 FN 修；R6–R21 边界修；门 21/21/CI 21/21（R8 重跑）；回填 docs-only；P31 复核通过；IR-73..77 待登记/不关闭；v44 不变/不预判 v45；B8 R22 未审未碰；不代签；L2。

### 5.21bo B8 R22 P32a 证据（2026-12-26 18:1x；task-91；P32a 对齐；R23–R31 待）

- `verify-b8-r22-r31-p32-2026-12-26.{md,json}`、`verify-b8-r22-matrix-raw.json`（201/201 + regressions）、`verify-b8-r22-rust-results.json`（12=4拒+8允）、`verify-b8-r22-r12.json`；raw `Man大文件/b8-r22-verify-2026-12-26/`；`scripts/verify-b8-r22-*`。R22 通过（FP 修；C1–C3→R23）；门尝试1 flake→尝试2 1086.1s/1853；CI 51927171521 success；回填 0cc293a6 docs-only；v45 不变/不预判 v46；R23 57fa1a0d 未审；R23–R31 待；不代签；L2。
