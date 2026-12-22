# 并行 AI-2 `verify-release` 五期追踪（task-14 P5：重启后环境/WHPX + WSL/Linux 第4跑 + F-03/F-04 审计；2026-12-22 18:5x）

> 角色：并行 AI-2 `verify-release`（task-14 P5；18:50 用户恢复后）。**VM≠真机**；未下载镜像；未跑 cargo/check/构建/全量门；未改 CI/核心/共享/他线 WIP；未碰用户 `wsl.exe` 更新进程；只清自有 QEMU PID；锁已释放；不替 independent 下结论；不宣称 Gate-L/Linux full/1.0/发布/真机通过。
> P5 交付：`verify-vm-whpx-probe-2026-12-22.{md,json,transcript.txt}`（重启后环境+WHPX 实测）、`verify-vm-env-audit-2026-12-22-postrestart.json`（只读环境复核）、`verify-vm-env-plan-2026-12-22.md` §8（重启后更新）、`verify-linux-full-run4-2026-12-22.md`（第4跑事实+诊断建议）、P5 审计快照 `verify-*-2026-12-22-p5.json`、本文件；脚本 `verify-vm-env-audit.ps1`（动态 WSL/Hyper-V 服务）、`verify-vm-minimal-probe.ps1`（`-Accel tcg|whpx`）。
> 前序：P4 `parallel-verify-requests-p4-2026-12-22.md`（`6042dd14`/`5d3b88f3`）；P3 `parallel-verify-requests-p3-2026-12-22.md`（`3d902d7c`）。

## 1. 本轮完成

| 项 | 状态 | 事实/证据 |
|---|---|---|
| 重启后环境审计 | ✅ | `verify-vm-env-audit-2026-12-22-postrestart.json`（HEAD `3879f705`）：Hyper-V/WHPX/VirtualMachinePlatform/WSL 均 **Enabled**；HypervisorPresent=True；`vmms=Running`、`vmcompute=Running`；**WSL 仍未装**（`wsl --version/--status/-l` 报需 install；更新进程 `wsl.exe` 进行中，未碰）；QEMU 9.2.94（tcg+whpx）；非管理员；无 gh/token；无 cargo/check/QEMU 残留 |
| WHPX 实测 | ✅（Lead 批准窗口 18:53） | `verify-vm-whpx-probe-2026-12-22.*`：QEMU 输出 `Windows Hypervisor Platform accelerator is operational`；**串口正常**（`-kernel/-initrd/console=ttyS0` 登录+命令均成功；旧 `linux-smoke.ps1` L13「WHPX 无串口」不再成立）；**37.9s**（同脚本 TCG 18:17 为 58.9s；单次样本，非性能证据）；Alpine 3.22.8/kernel 6.12.115-0-virt x86_64；仅 `wget`，无 rustc/cargo/clang/gcc/g++/make/git/python3/curl/ld.lld/llvm-as；`/sys/class/net`=`lo`（transcript L61-62）；无下载/无 cargo/无构建；只清自有 PID；**WHPX 成功，未触发 TCG 回退**；非致命 stderr：`whpx: injection failed, MSI (0,0) ... lost (c0350005)`（需留意更长/重负载） |
| 本地 QEMU/WSL Linux 路线 | 部分 | WHPX 可用 → 本地 **glibc VM**（需 cloud image 同意）更实用；**WSL 未装**→本地 WSL 跑 Linux full/日志暂不可行；Alpine 为 musl，不能替代 glibc full/cargo test |
| Linux 第4跑（51033858287） | ✅ 事实+诊断建议 | `verify-linux-full-run4-2026-12-22.md`：Preflight 通过；`cargo test --workspace --no-fail-fast` **仍 exit 101**；TAIL 注解未出现在 check-run（仅 Node warning+exit 101）；无 gh/token → 日志/artifact 本机不可读；**未定位、未写通过**；建议：① 本地 WSL（待装）/QEMU glibc VM（需镜像）取完整日志；② CI 诊断：`GITHUB_STEP_SUMMARY`/不重定向/分 crate/确保注解在 `continue-on-error` 下可见；③ 拿到日志后跑 `linux-verify-skip-audit.sh`（当前**未做**） |
| F-03/F-04 审计 | ✅ 写清未做 | **F-03 未做**：`dist/out` 仍旧（full zip 12-12 142MB/portable 12-13/deb 12-12/Inno exe 12-22 18:16 但 manifest 旧/SHA256SUMS 12-19）；P5 审计：`dist/out` **8 findings**、stage **3 findings**（hash/commit `9ccf705`）；**F-01 仍待 F-03+Strict（IR-07 FIXED_AWAITING_REVIEW）**；**F-04 未回填**；F-02 第二片 `0c7224aa`（Inno 升级/降级/回滚 smoke ALL PASS；余项：断电/权限/离线/Linux/卸载器损坏/clean VM）；F-05 `release.yml` 挂接**仍未做**（release.yml 无 provenance 步）；**F-03 后 clean VM/升级/回滚/离线未执行**（无可作证据的候选资产） |
| P5 只读审计 | ✅ | HEAD `3879f705`：readiness `EVIDENCE_PRESENT=1/PARTIAL=17/MISSING=2/ENV_BLOCKED=6/BLOCKED=1/DEFECT=4`（GL10-S4/GL11D-06/REL-02/REL-06）；EV 14 项 stale 12/ok 0/missing 2/drift 8（manifest.commit `027fb10f`；conformance `4dd21e9`；real-bench/linux-audit `30c05ef6`；elf `cde047e`）；`dist/out` 8 findings、stage 3；Linux run4 未绿；**未宣称通过** |

## 2. F/IR/E/L 更新（事实；IR 结论归 independent/Lead）

- **F**：F-02 第二片 `0c7224aa`（Inno 升级/回滚）已落；F-02 余项（断电/权限/离线/Linux/卸载器损坏/clean VM）待；F-03 **未做**（修复 AI 18:50 恢复后 F-03 优先）；F-04 待；F-05 余项（release.yml provenance 挂接）待；F-01 等 F-03+Strict；F-06 审计 SOP 已落；F-07 已提交。
- **IR**（引自评审/HANDOFF）：P0 IR-01/02/03 全 OPEN；IR-04 PARTIAL（regen stale 12/missing 2/drift 8）；**IR-05 OPEN**（Linux 第4跑 exit 101；新 run/日志待；本地 WSL/glibc VM 复现建议）；**IR-06 OPEN/ENV_BLOCKED**（Hyper-V/WHPX 已 Enabled；WSL 未装；本地 glibc VM/镜像/Windows ISO/Fedora-RHEL 待资源；真机/物理仍 ENV_BLOCKED；VM 可作 clean VM/VM-offline 部分）；**IR-07 FIXED_AWAITING_REVIEW**（F-03+Strict）；**IR-08 OPEN**（F-03/F-02/F-05 余项）；IR-13/14 CLOSED_BY_REVIEW；L2 保持、L3 用户定。
- **E**：Hyper-V/WHPX/WSL 功能已 Enabled（VM 路线能力提升）；**WSL 未装/更新慢**（用户定继续/取消/换 MSI——不干预）；**本地 glibc VM 需 cloud image 同意**（未下载）；**本地 Windows VM 仍需 ISO/许可**；**真机/物理 UEFI/板卡/NPU/物理 air-gap 仍 ENV_BLOCKED**；E-13（故障注入隔离 VM）/E-14（证据重生成窗口）仍待；E-15 评审资源。
- **L**：L-01（GHA Linux full+spike）观察期未绿；L-02 评审（L2/L3）；L-05（CI 增项）；L-11（arm64/target/平台项）；**待决**：WSL 更新继续/取消/换 MSI（用户）；cloud image 下载批准（用户/Lead）；Windows ISO/许可；F-03 重建窗口（修复优先）；F-05 release.yml 挂接 owner（Lead/verify/主线）；CI 诊断改动（主线/Lead）；VM 证据计入 F-04/IR-06 口径（已原则确认部分；关闭归 independent/Lead）。

## 3. 需 Lead/用户项

1. **WSL**：用户决定更新继续/取消/换 MSI；装好后请给窗口（只读环境/工具版本 + 最小 lanc 需 Lead 批准；不跑全量门/不修核心）。
2. **cloud image**：是否批准下载 Debian/Ubuntu（~0.3–0.7GB）或 Fedora/Rocky（~0.5–0.7GB）做本地 QEMU glibc clean VM（WHPX 已验证可用；`-nic none` 隔离离线）；不下载未经同意镜像。
3. **Windows ISO/许可**：本地 Windows VM 交互 UAC/双击/升级/回滚；否则用 GHA `windows-latest` VM（脚本化）。
4. **CI**：Linux full 诊断（step summary/不重定向/分 crate/注解在 continue-on-error 下可见）与 F-05 provenance 挂接（主线/Lead；本线不改 CI）；候选 C 后 clean-runner 重跑；无 gh/token 日志需主线程/Lead 回填或 token。
5. **F-03**：修复重建 `dist/out`+sums+Inno → 本线 `install-verify-artifacts -ExpectCommit -Strict` + `provenance` 审计；之后按窗口做 clean VM/升级/回滚/离线（隔离 VM + 批准破坏性用例）。
6. **F-04 环境回填**：待 F-03 后按 `verify-clean-vm-playbook` 回填 `acceptance-18.8`（归属 Lead/修复/主线程定；本线提证据/事实；未跑不写通过）。

## 5. 19:0x–19:1x 更新（task-14 续；IR-16 对齐 / WSL 初始化 / post-WSL WHPX / readiness p6 / IR-15 / F-03 未做）

- **WSL 复扫（只读；`verify-wsl-env-2026-12-22.{md,json}` + `scripts/verify-wsl-env.ps1/.sh`）**：WSL 3.0.5.0 / kernel 6.18.58.1-1；**Ubuntu 26.04.1 LTS**；`Ubuntu Running 2`；`gumeng`/root；仓库挂载 OK（只读 HEAD `431975d3` 快照）；19:05 瞬时：clang/ld.lld/llvm-* 21.1.8、lld-link、gcc/g++/make、git/python3/curl 已有；rustc/cargo 等后台安装中（**未齐**）；**LLVM 21.1.8 ≠ CI 23.1.7**；localhost 代理 warning 未阻断。**未跑 cargo/构建/安装/下载**。
- **post-WSL WHPX 复测**：WSL2 Running 下 WHPX 可用（37.0s；`verify-vm-whpx-probe-2026-12-22-postwsl.*`）；与 WSL2 共存；TCG 回退仍可用；仅探针。
- **IR-16 对齐**：`verify-release-readiness.ps1` 环境分层 + `GL11D-07/08 → PARTIAL`（有 VM/GHA 部分证据未通过）；`GL11D-01/02/03 + REL-05` 仍 ENV_BLOCKED；`verify-release-readiness-2026-12-22-p6.json`：`EVIDENCE_PRESENT=1/PARTIAL=19/MISSING=2/ENV_BLOCKED=4/BLOCKED=1/DEFECT=4`（DEFECT：GL10-S4/GL11D-06/REL-02/REL-06）；`verify-vm-env-audit-2026-12-22-wsl.json`（WSL installed、Ubuntu Running、Enabled、vmms Running）；plan §9、事实索引 §5.3 同步。
- **exit 101 复现**：`scripts/verify-wsl-linux-diag.sh` 已备（`--no-run` 编译定向 → `--full` 复现 → `--crate` 定位；`CARGO_TARGET_DIR=$HOME/man-target-linux`；日志 `$HOME/man-wsl-logs/*.txt`；不跑 check.cmd/fmt/clippy/conformance/H1/H2/H3；不改源码/CI/核心）；**待工具链就绪 + Lead 窗口/与主线协调**；已向 Lead 询问由 verify 先跑 `--no-run` 还是主线已跑（避免重复）；Ubuntu 26.04+LLVM 21.1.8 ≠ CI 23.1.7 需标注；不写通过。
- **IR-15**：静态根因候选（GHA `shell: bash` 默认 `-e`；step 只 `set -uo pipefail` → cargo 101 立即终止 → `code=$?`/TAIL 不可达）；ci.yml 截至 19:0x 仍未见 `set +e`/summary/分 crate 改动（B4-R6 主线在途）；新 run/日志待，skip 审计待。
- **F-03/F-04**：**F-03 未做**（dist/out 仍旧：full 12-12/portable 12-13/deb 12-12/Inno 18:16 但 manifest 旧/sums 12-19；p6 审计 8 findings、stage 3；F-01 待 F-03+Strict）；F-04 未回填；F-05 release.yml 挂接未做；F-02 两片已落（本机夹具）；F-03 后 clean VM/升级/回滚/离线未执行。
- **需 Lead/用户**：WSL 工具链就绪结果（Lead 同步后复扫）；WSL 复现窗口/执行归属；cloud image 下载批准；Windows ISO/许可；F-03 重建窗口；CI 诊断/F-05 挂接（主线/Lead）；VM 证据计入 F-04/IR-06 关闭归 independent/Lead。

## 6. 19:3x 更新（F-03 已提交+本线只读复核；Linux 第 6 跑首因定位；readiness/EV p7；F-01/F-04/F-05）

- **F-03 已提交 `cbd5d1b1`（修复 AI 469；C=`0c7224aa`；`docs/l7/release-candidate-assets-2026-12-22.md`、`docs/l6/repair-469-*`）**；**本线只读复核（19:3x，资产稳定后）**：
  - `install-verify-artifacts -ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` → **exit 0 / verdict OK（self-consistent；findings 0）**；`-PackageDir dist\stage -ExpectCommit 0c7224aa -Strict` → **exit 0 / OK**；`dist\provenance.ps1 -ArtifactsDir dist\out -Commit 0c7224aa -Strict` → **exit 0（assets=4、sums_ok=True、unlisted=0）**；产物 `docs/l9.5/verify-f03-{artifacts,stage,provenance}-2026-12-22.json`、`verify-f03-candidate-audit-2026-12-22.md`。
  - 候选 C 本地 Windows 资产：full zip 143.03MB、portable 1.69MB、Inno 85.56MB、SHA256SUMS（旧 12-12/12-13 已替换）；**Linux 3 资产不在本地**（dev-latest/CI run 502@C；未下载/未本地全量 Strict）；**dev-latest portable 仍 12-12 旧 + provenance 未挂接上传**（F-03/F-05 余项；需 CI 改动）。
  - **F-01**：许可/SBOM 修复 + F-03 候选本地 Windows Strict 已具备；**F-01 仍待 F-03 全量/余项 + independent/Lead 复评（本线不自行关闭）**。**F-04**：clean VM 安装/升级/回滚/离线**未执行**（无 Windows 交互 VM/ISO、无 glibc cloud image、WSL Rust 未成、GHA 日志无 token）→ 候选资产已可作输入，未跑不写通过。**F-05**：生成器/审计步骤已落；`release.yml` 挂接上传未做。**F-02**：两片已落（本机夹具）；余项（断电/权限/离线/Linux/卸载器损坏/clean VM）未做。**F-06/F-07** 已落。
- **Linux full 首因（`8a7c77e5`；主线回填，本机无 gh/token 未核日志）**：第 6 跑 `51041842451`（head `35110f54`，含 set +e/--no-run/注解）：Preflight 通过；**`--no-run` 通过（Linux 编译/链接 OK）**；`cargo test` 仍 exit 101；**注解生效**：`find_tool_tests` 2 项（硬编码 `C:\` 在 Unix parent() 语义）+ 失败二进制含 `manc/audit`、`lanc/const_eval_float_cast`、`lanc/checks`。已修 find_tool_tests 平台无关 + 注解升级（summary+FAILNAMES+panicked 对）；**其余失败待第 7 跑定位**；`linux-full` 观察期未绿；**skip/覆盖审计仍未做**（无新 run 日志/artifact）；IR-15 仍 OPEN。
- **readiness p7（HEAD `cbd5d1b1`）**：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（较 p6：DEFECT 4→2；GL10-S4→PARTIAL、REL-02→PARTIAL；余 DEFECT=GL11D-06、REL-06；REL-01 EVIDENCE_PRESENT；ENV_BLOCKED=GL11D-01/02/03、REL-05）；readiness 已按候选 C 判定（`REL-02` PARTIAL，gaps：Linux 资产未本地化 + dev-latest portable 旧/provenance 未上传；不等于 clean-VM/安装通过）；EV p7：**stale 11 / ok 1（EV-ARTIFACTS）/ missing 2（EV-H3-OVERNIGHT、EV-SBOM-LICENSE）/ drift 8**。
- **WSL**：Rust 两路并发 + static 慢；Lead 取消 root 路后无 rustup 进程、无 toolchain；**决定暂不重装/换镜像**；`--no-run` 等 Lead 通知；最快日志来源=主线新 CI run。
- **需 Lead/用户**：新 run（第 7 跑）日志/TAIL/artifact → skip/覆盖审计；Linux 资产本地化/全量 Strict（下载需批准/或 WSL 重建）；F-03 余项/F-05 release.yml 挂接（CI，Lead/主线/verify 协作）；F-01/F-03 关闭由 Lead/independent；F-04 环境（Windows ISO/许可、glibc cloud image）；readiness/EV 重生成（M-01）。

## 7. 19:4x 更新（F-03 Linux 3 资产下载尝试：BLOCKED/超时；API/sums 摘要核对；dev-latest 非候选集；F-01/F-04/F-05 保持）

- **Lead 批准尝试下载 Linux 3 资产（仅 tar/deb/rpm；C=0c7224aa/run 502；不下载 cloud image/Windows ISO）** → **BLOCKED/超时（未下载）**：GitHub API 匿名可达（HTTP 200；dev-latest release 479127198；assets=8）；`SHA256SUMS-linux`（291B，sha256 `40c0a7c2…`）与 `SHA256SUMS`（514B，`14654667…`）已下载（1–2s）并核对 API digest；**API digest ↔ SHA256SUMS-linux 逐行一致**（rpm `e00d2d6a…` 129,346,875B；tar `1e25dd6d…` 174,044,716B；deb `c3d0e2b1…` 172,845,318B）。大资产：无 `--ssl-no-revoke` 时 HEAD 超时（schannel 吊销离线）；加后 2MB range 成功但 **34,591 B/s ≈ 2.08MB/min**（60.6s/2MB）；总 476,236,909B（454.2MB）→ 约 3.6–3.8h → **按 Lead 写 blocked、不阻塞**；`-4`/`--http1.1` 探测 rpm 返回 404（异常）。证据：`verify-f03-linux-assets-attempt-2026-12-22.{md,json}` + `verify-f03-devlatest-SHA256SUMS-linux-2026-12-22.txt` + `-SHA256SUMS-2026-12-22.txt`。
- **F-03 余项保持**：Linux 3 资产未本地化/未本地全量 Strict；本地 6 资产+两 sums 的 Strict/provenance 未做；**F-03 未全关**；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**（等 F-03 余项 + independent task-17 + F-04；不提前关）。
- **发现（供 Lead/independent）**：**dev-latest 仍非候选一致集**——dev-latest `SHA256SUMS` 列 full `d72e2895…`（153,457,626B）/Inno `be3812f4…`（89,791,039B）+ **portable `baee3aba…`（834,480B，旧 12-12）**；本地 F-03 重建 full `c0c73c49…`（149,973,531B）/portable `a377b477…`（1,772,132B）/Inno `788f5538…`（89,712,234B）→ **同 C 的两个 Windows 构建集不同**；dev-latest 缺 `release-provenance.json`；候选集口径需 Lead/independent 明确；dev-latest 上传/portable = F-05/CI（主线/Lead，不在本线范围）。
- **F-04/F-05/IR-15**：F-04 clean VM 仍未执行；F-05 release.yml 挂接未做；IR-15 等第 7 跑日志/TAIL/artifact；skip/覆盖审计未做；WSL Rust 暂不重装。
- **解除阻塞选项**：更快网络/镜像；CI artifact+token；后台 3.6–3.8h 断点续传；WSL 重建（需 toolchain）；或 Lead 明确以本地 Windows 集 + CI-run-502 Linux 资产为候选口径（未擅自执行）。

## 4. 未完成 / 停点 / 边界

- **未完成**：本地 WSL（未装）；本地 glibc VM/Fedora（镜像未下载）；Windows 本地 VM（ISO/许可）；Linux full 完整日志/skip 审计（无 gh/token，WSL 未就绪）；F-03 重建后 clean VM/升级/回滚/离线；F-04 回填；F-05 release.yml 挂接；F-02 余项；独立评审结论（不归本线）。
- **已做**：重启后环境审计；WHPX 实测（37.9s；串口正常；无回退）；P5 只读审计（F-03 未做写清）；Linux 第4跑事实+诊断建议；P5 追踪/事实索引更新。
- **边界**：VM≠真机；WHPX/TCG 探针 ≠ WSL/clean full/安装验收；Alpine=musl；`-nic none`=VM 层隔离（非物理 air-gap）；GHA runner=Azure VM；无 gh/token 不写 live CI；不宣称 Gate-L/Linux full/1.0/发布/真机通过；P0 GAP-03/07/25 不 waiver；IR 结论归 independent/Lead。
