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

## 8. 19:45–19:5x 更新（D107 候选口径对齐；a7ae78bf 修剩余 3 项；F-02 470/471；Lead 代理下载中；readiness p8；第 7 跑待）

- **D107（Lead 决策；最高优先）**：候选 C 必须是**一致的 CI/dev-latest 发布集**（同 C Windows full/portable/Inno + Linux tar/deb/rpm + SHA256SUMS + release-provenance.json）；**本地 Windows 重建仅 pre-audit、不得与 CI Linux 混用**；dev-latest 当前不合格（portable 旧 12-12 + provenance 缺）→ 需 **F-05/CI 重发 portable+provenance**（主线/Lead，不在本线范围）；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；**F-03 未全关**；**F-04 用一致集待做**。readiness p8 已按 D107 改 REL-02/REL-01/GL10-S4 口径（见下）。
- **Linux 3 资产（Lead 代理后台下载）**：Lead 用系统代理 `127.0.0.1:60721` 启动 3 路 `curl` 到 `C:\Users\20823\Desktop\Man大文件\f03-linux-0c7224aa`（~1h；仅预审；本线不干预）。**完成后本线做 pre-audit**：SHA256 vs SHA256SUMS-linux/API digest（rpm `e00d2d6a…`/tar `1e25dd6d…`/deb `c3d0e2b1…`）、魔数（rpm/ar-deb/gzip）、tar manifest commit（若可读）、干净预审目录 `install-verify-artifacts -Strict -ExpectCommit 0c7224aa` + provenance；**最终以重发一致集为准**；本线直连尝试已 BLOCKED（`verify-f03-linux-assets-attempt-2026-12-22.*`）。
- **Linux full 第 7 跑**：`a7ae78bf` 修剩余 3 项（main.rs 宿主 ELF 链接 `-lm`/`frem→fmod`；manc audit 不可写输出路径按平台；checks target 删 host 用例按平台取 host triple；CI FAILNAMES 精确匹配）；第 6 跑 5 项失败均已有修复；**第 7 跑待回填/未绿**；skip/覆盖审计**未做**（无第 7 跑日志/artifact；无 gh/token）；**IR-15 仍 OPEN**。
- **F-02 余项（参考）**：`e6456fa6`（install-manifest 损坏 fail-closed + 部分旧安装卸载）、`7b038ba0`（D61 升级事务化：备份→失败回滚）已提交；余项（硬断电/强杀无 journal、磁盘不足回滚路径、Inno 卸载器损坏/离线/Linux/clean VM）仍待。
- **readiness p8（HEAD `a7ae78bf`）**：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（同 p7 计数；REL-02=PARTIAL，gaps 增加 D107 口径 + Linux 预审/最终以重发一致集为准 + dev-latest 不合格；REL-01= EVIDENCE_PRESENT 但 F-01 保持 FIXED_AWAITING_REVIEW/OPEN；GL10-S4=PARTIAL，gaps 加 D107；DEFECT=GL11D-06/REL-06）。
- **需 Lead/用户**：代理下载完成通知（或我按目录进度执行预审）；F-05/CI 重发一致集（portable+provenance；含 Linux 资产）；第 7 跑日志/TAIL/artifact；F-04 环境（Windows ISO/许可、glibc cloud image）；WSL Rust 暂不重装；readiness/EV 重生成（M-01）。

## 9. 19:5x 更新：F-03 Linux 预审完成（快照=`8a7c77e5`，非 `0c7224aa`）；dev-latest 19:43/19:48 更新；候选未冻结

- **Lead 代理下载完成**（19:45–19:50；`Man大文件\f03-linux-0c7224aa`）：rpm 129,303,741B `bc9c9196…`；tar 174,033,158B `44352886…`；deb 172,845,304B `45fa32cf…`；`SHA256SUMS-linux.new` 291B sha256 `d2e636c6…`。
- **关键发现**：下载的 Linux 3 资产 **不是 C=`0c7224aa`**，而是 **`8a7c77e5`**（tar/deb 内 manifest commit=`8a7c77e5…`；llvm 23.1.7；host linux-x86_64）；对应 release run `51047261667` head=`8a7c77e5`（success；11:35:22Z–11:48:15Z；Linux 11:43Z、Windows full/Inno 11:48Z 上传）。**旧预期 `e00d/1e25/c3d0` 与旧 sums（`40c0a7c2…`）作废**（19:43/19:48 dev-latest 被覆盖）；当前 sums `d2e636c6…`、`SHA256SUMS` `416ca50c…` 与下载文件/API 逐行一致。
- **本线只读预审（快照=`8a7c77e5`）**：`verify-f03-linux-preaudit-2026-12-22.md` + `.json` + `-provenance...json`；干净预审目录 `Man大文件\f03-linux-preaudit-verify`（3 资产硬链接+当前 sums-linux）→ `install-verify-artifacts -ExpectCommit 8a7c77e5 -Strict` **exit 0 / OK（findings 0）**；provenance **exit 0（assets=4、sums_ok、unlisted=0、commit=8a7c77e5）**；tar/deb manifest commit=`8a7c77e5`；rpm 仅魔数/sums/API（无 rpm 工具）；**pre-audit only**（非候选一致集/非 clean-VM/安装证据）。
- **dev-latest 仍非一致集（D107 不合格）**：Linux+full+Inno=8a7c77e5 run；**portable 旧 12-12 `baee3aba…`**；**无 `release-provenance.json`**；`SHA256SUMS` 混合；**`a7ae78bf` release run `51049235290` in_progress**（11:56Z 更新）→ dev-latest 可能再变；**候选 C 未冻结**（`0c7224aa` 已覆盖；`8a7c77e5` 当前快照；`a7ae78bf` 在途）；最终一致集确定后需**重新预审**；F-05/CI 重发 portable+provenance（主线/Lead）。
- **状态**：F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN；F-03 未全关；F-04 待（一致集重发后 clean VM）；C 未冻结；D107 不变；无 cloud image/Windows ISO 下载；未改 CI/核心；不写通过。
- **证据新增**：`verify-f03-linux-preaudit-*`；当前 sums（`verify-f03-devlatest-2026-12-22-1948-SHA256SUMS*-*.txt`）；API/runs 快照（`verify-f03-devlatest-release-api-snapshot-2026-12-22.json`、`-release-runs-snapshot-...json`、`-ci-runs-snapshot-...json`）；readiness p9。

## 10. 20:0x–20:1x 更新：第 7 跑首绿 + 第 8 跑绿 + 本线 Skip/count 审计（观察期未退/IR-15 OPEN）+ IR-19/候选未冻结 + dev-latest 仍非一致集

- **第 7 跑（首绿）`51049235501`（`a7ae78bf`）**：Preflight→`--no-run`→`cargo test --workspace`→Ignored gate tests→Upload 全成功；linux-full 观察 job success（11:46:23Z–11:54:04Z）；ci 四 job + release `51049235290` success；B4-R6 收口 `f32dc2ca`（加 Skip/count audit notice）；**观察期未退/B4-R7**；**不计 GAP-25/L-01/1.0**。
- **第 8 跑 `51052629058`（`f32dc2ca`）**：ci 四 job success（linux-full 12:03:49Z–12:10:39Z；步骤 1–12 全 success：Preflight/--no-run/cargo test/Ignored gate tests/Skip**/count audit/Upload；windows test 注解 doctor 0/0）；run completed/success 12:14:04Z；**AUDIT notice：`passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`**；无 `SKIP:` 注解；无 lld-link/OVMF 缺失告警（UEFI 实跑）→ **第 7+8 跑连续 2 绿**。
- **本线 Skip/count 审计（只读；`verify-linux-full-run8-skip-audit-2026-12-22.{md,json}` + run7/8 API 快照）**：Windows oracle 1749/0/6/146 = 工作区 1747/6/144 + 2 个 ignored 复跑行（check.ps1 L67/L71）；Linux 工作区 1636/0/6/144；**1747−1636=111=107 DAP（`tests/dap.rs` `#![cfg(windows)]`，行仍在 0 tests）+4 `checks.rs` `#[cfg(windows)]` 测试**；ignored 6=6、failed 0=0、rows 144=144；ignored gate tests 单独 PASS；`skip_lines=0` 与早退/捕获一致；**无未解释差额 → count/skip 对账 PASS**（基于 notice/注解/步骤/源码；**非日志逐行**）。
- **观察期退出清单**：①连续 2 绿 **✓**；②skip/count 审计 **✓（本线）**；③日志/artifact 归档 **✗ 本线未取得**（`linux-full-logs` 29,827B artifact zip **401**；job logs **403** "Must have admin rights"；需 Lead/主线 token）；④Lead/independent 核对+移除 `continue-on-error`+计 L-01/M-03/IR-05 **待 Lead/independent** → **观察期未退；IR-15 仍 OPEN；不写“Linux 全量通过”**。
- **候选/资产（IR-19/D107；不重下资产）**：**候选 C 须 >a7ae78bf 且含 f32dc2ca；候选 C 未冻结**；`8a7c77e5` 预审快照过时（pre-audit only）；dev-latest：`a7ae78bf` release 后更新（20:06：Linux `596f18d0…`/`16d0475a…`/`80432b9d…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 旧 `baee3aba…`、无 provenance），**20:14:48Z 又在变动**（assets=5：Linux 移出/重传中；release `51053611357`@`35f94e98` in_progress、`51054349749`@`7f994150` pending）→ **仍非一致集**；**F-05/CI 挂 portable+provenance 一致重发=头号卡点（主线/Lead）**；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；**F-04 待一致集**；不下载 cloud image/Windows ISO。
- **其他**：`35f94e98`（F-03 Linux 预审/install.sh 修复+WSL 实装）、`7f994150`（F-02 Linux install.sh 升级事务化）由修复 AI 落地（参考）；independent task-17 完成（IR-13/14/17 关闭；IR-18/19 OPEN；19 发现）；readiness p10 已按 7/8 跑/IR-19/IR-16 更新；**未改 CI/核心**。

## 11. 20:1x 更新：主线 B4-R7 `404c0fe9` 观察期退出（blocking）；本线 skip/count 审计与主线一致；候选 C/IR-19 未冻结；F-05 头号卡点

- **主线 `404c0fe9`（B4-R7/40）**：基于第 8 跑 `51052629058`（`f32dc2ca`）第 2 绿 + Skip/count audit → **移除 `continue-on-error`、`linux-full` 转 blocking、更名 `linux-full (ubuntu; full workspace v1)`**；计 GAP-25 Linux 宿主全量子项（不关 GAP-25 整体）；**IR-05 主线 RESOLVED 待评审**；B4-R8 看 blocking 第 3 绿（run `51055034344` head `404c0fe9` in_progress）。
- **本线 Skip/count 审计（`verify-linux-full-run8-skip-audit-2026-12-22.{md,json}` + run7/8 API 快照）**：AUDIT notice `passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`；无 `SKIP:` 注解；无 lld-link/OVMF 缺失告警（UEFI 实跑）；对账：Windows gate 1749/0/6/146 = 工作区 1747/6/144 + 2 ignored 复跑行；Linux 工作区 1636/0/6/144；1747−1636=**111=107 DAP（`#![cfg(windows)]`）+4 checks.rs cfg(windows)**；余 2=ignored 复跑行（Linux 单独步骤 PASS）；**主线口径 113=DAP 107+6 Windows 条件，数值一致、无异常**；ignored 6=6、rows 144=144、failed 0=0。
- **观察期退出清单**：①连续 2 绿 ✓；②skip/count 审计 ✓（本线+主线）；③日志/artifact 归档 **本线未取得**（`linux-full-logs` 29,827B zip 401；job logs 403；需 Lead/主线 token）；④Lead/independent 评审 + IR-05/IR-15 关闭 + L-01/M-03 计入 → **待 Lead/independent**；**不写“Linux 全量通过”/不计 1.0**。
- **候选/资产（IR-19/D107；不重下）**：候选 C 须 >`a7ae78bf` 含 `f32dc2ca`，**未冻结**；`8a7c77e5` 预审快照过时；dev-latest：`a7ae78bf` release 后更新（20:06：Linux `596f18d0…`/`16d0475a…`/`80432b9d…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 旧 `baee3aba…`、无 provenance），**20:14:48Z 在变动**（assets=5；release `51053611357`@`35f94e98` in_progress、`51054349749`@`7f994150` pending）→ **仍非一致集**；**F-05/CI 挂 portable+provenance 一致重发=头号卡点（主线/Lead）**；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；**F-04 待一致集**。
- **其他参考**：`35f94e98` F-03 Linux 预审/install.sh 修复+WSL 实装；`7f994150` F-02 Linux install.sh 升级事务化；independent task-17 完成（IR-13/14/17 关闭；IR-18/19 OPEN；19 发现）；readiness p11；**未改 CI/核心**；无 cloud image/Windows ISO 下载；WSL Rust 暂不重装。

## 12. 20:2x 更新（重要）：本地 `dist/out` 被 F-02 Inno smoke 夹具污染 → 本地 F-03 pre-audit 失效（REL-02/GL10-S4 DEFECT）；stage 已恢复 Strict OK

- **发现（只读；`verify-f03-local-preaudit-contamination-2026-12-22.md`）**：`dist/out`（及 `Man大文件\构建产物\...\dist-out` 副本）20:17–20:19 被 **F-02 Inno smoke 夹具**替换：`ManLang-Setup-0.1.0-x64.exe` 2.01MB（2,104,308B）、`ManLang-Setup-0.1.1-x64.exe` 2.01MB（2,104,309B）；**真候选 Inno（85.56MB，`788f5538…`，19:32:34）已不在本地**（全盘未找到 >50MB 备份）；`SHA256SUMS` 仍旧（19:32:37，列旧真 Inno hash）→ 汇总不一致；full/portable 仍一致（commit 0c7224aa）。
- **readiness p11（20:17–20:18 采样）**：**EVIDENCE_PRESENT 1 / PARTIAL 19 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 4**（DEFECT=GL10-S4、GL11D-06、REL-02、REL-06）；REL-02/GL10-S4 DEFECT 系此污染所致（非误报；p10 20:15 采样时仍 PARTIAL 21/DEFECT 2）；p11 保留为污染事件证据；修复后需重跑 Strict/provenance/stage 复审与 readiness。
- **`dist/stage` 已恢复（修复 AI 475 `81cdbc9a`）**：449 文件（448 清单+manifest）、commit=`0c7224aa`、files=448；本线 `-PackageDir dist\stage -ExpectCommit 0c7224aa -Strict` → **exit 0/OK**（`verify-f03-stage-recheck-2026-12-22.json`）。
- **根因/建议（交 Lead/修复 AI；本线不改 dist）**：旧 `inno-upgrade-smoke.ps1` 移动真实 stage/夹具写入真实 dist/out；修复 AI 475 已改 TEMP 布局并修 stage；但 **真候选 Inno 未恢复、夹具仍在 dist/out**。建议：从已恢复 stage 重建 Inno（build-inno；核对 85.56MB/`788f5538…` 或重记 hash/SHA256SUMS 并重跑 Strict/provenance/安装 smoke）；清理夹具/副本；smoke 加"不写真实 dist/out"守卫；恢复后本线复审。
- **状态不变**：候选 C 须 >`a7ae78bf` 含 `f32dc2ca`（IR-19；未冻结）；8a7c77e5 预审快照过时（pre-audit only）；dev-latest 仍非一致集（20:14Z 在变动；不重下）；F-05/CI 挂 portable+provenance=头号卡点；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**（本地 pre-audit 当前失效，恢复前不得作关闭依据）；F-03 未全关；F-04 待；**IR-05/IR-15 = independent task-18 `FIXED_AWAITING_REVIEW`**（接受 API/notice/skip/源码审计；artifact 401 限制）；**IR-20 本地 pre-audit 标废**；**GAP-25 不整体关闭**；blocking 第 3 绿 run `51055034344`（404c0fe9）已全绿（主线 `34ce4f98`）；B4-R8 M-01 证据刷新 `9f5383d7`（当前树 34ce4f98）。

## 13. 20:46–20:50 恢复：修复 AI 重建真 Inno（85.56MB/`788f5538…` 同 hash）+ 清夹具 + 本线复审 OK；p13/p14

- **恢复（20:46）**：真 Inno 从 stage 重建 → `ManLang-Setup-0.1.0-x64.exe` 85.56MB/`788f5538…`（**与污染前同 hash → 可复现**；20:46:12）；夹具 0.1.1 清除；`SHA256SUMS` 20:46:16 重算（Inno `788f5538…`、portable `a377b477…`、full `c0c73c49…`）；`Man大文件 dist-out` 副本同步恢复。
- **本线复审（20:50）**：`-ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` → **exit 0/OK（findings 0）**；provenance → **exit 0（assets=4、sums_ok=True、unlisted=0）**；stage 复审 OK；full/portable hash 未变。→ **本地 F-03 候选 Windows 集（pre-audit）恢复并复审 OK**。
- **readiness p13（20:49）/p14**：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（DEFECT=GL11D-06、REL-06；REL-02=PARTIAL、GL10-S4=PARTIAL）——污染已消；p11/p12 保留为事件证据（污染事件）；**事件记录保留**（IR-20 本地 pre-audit 曾标废）。
- **状态不变**：本地集仍 **pre-audit only**（D107）；候选 C 须 >a7ae78bf 含 f32dc2ca+404c0fe9/34ce4f98（IR-19；未冻结）；8a7c77e5 预审快照过时；dev-latest 仍非一致集（20:14Z 在变动；不重下）；F-05/CI 挂 portable+provenance=头号卡点；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**（恢复前不得作关闭依据，恢复后仍需 F-03 余项+independent+F-04+IR-20）；F-03 未全关；F-04 待；**IR-05/IR-15 = independent task-18 FIXED_AWAITING_REVIEW**；**GAP-25 不整体关闭**；blocking 第 3 绿 `51055034344`（404c0fe9）已全绿（主线 `34ce4f98`）；B4-R8 M-01 证据刷新 `9f5383d7`；smoke 不写真实 dist/out 守卫待修复 AI 确认（475 已改 TEMP 布局）。
- **未做**：安装器/Inno 复跑（修复 AI 证据）；F-04 clean VM；候选 C 重预审；日志归档（401/403）；不改 CI/核心/dist；不写通过。

## 14. 21:25 F-05/dev-latest 审计 **BLOCKED**（run 511 取消；dev-latest 在变动/非一致；等下一 release run 绿）

- **按 Lead 规则**（run 511 绿且 dev-latest 稳定→F-05 审计；失败/非一致→立即写 blocked、不重下/不猜；512 等）：`verify-f05-devlatest-audit-blocked-2026-12-22.{md,json}` + API 快照 `verify-f05-{release-runs,devlatest-api}-snapshot-2026-12-22-2125.json`。
- **事实（21:25 API）**：**run 511 `51067275135`（head `a2443e97`）→ cancelled**（13:24:25Z；非 success）；**run 510 `51067213893`（934c502a）in_progress** 且正在写 dev-latest（Linux 3 资产 13:24Z 更新：rpm `f6748987…`/129,310,466B、tar `0846ba43…`/174,042,431B、deb `2f08d0eb…`/172,845,370B、`SHA256SUMS-linux` `2bcef941…`；Windows full/Inno 仍 12:42Z 旧 `efd802de…`/`835beff2…`；portable 旧 12-12 `baee3aba…`；无 provenance；`SHA256SUMS` 仍旧 12:42 与 13:24 的 sums-linux 不同步）→ **dev-latest 8 资产、跨 run 混合/在变动 → 非一致集**；**新 run `51068716346`（head `b1d569b8`；含 a2443e97 F-05 hook）pending** → 下一次 F-05 目标。
- **未下载任何资产**；**F-05/IR-21 未验证；候选 C 未冻结；F-01 OPEN**；未改 CI/核心/dist。
- **审计工具已备**：`scripts/verify-f05-devlatest-audit.ps1`（API 校验 9 资产/同 commit；经代理 127.0.0.1:60721 下载 portable+provenance+sums+按需大资产到 `Man大文件\f05-devlatest-<commit>`；portable manifest/LICENSE/SBOM；provenance commit/run/sums_ok/audit findings=0/is_signed=false/is_release=false；干净审计目录 8 资产+两 sums 运行 `install-verify-artifacts -Strict` findings=0；输出 JSON；未执行）。
- **下一步**：等 510/下一 run（`51068716346`@b1d569b8）绿且 dev-latest 稳定 9 资产 → 运行脚本审计；F-05/IR-21 关闭归 independent/Lead；候选 C 冻结 Lead/independent；F-04 待环境；不写通过。

## 15. 22:2x 更新：F-05 独立审计 **OK**（run 51068716346 / b1d569b8；dev-latest 9 资产一致；strict findings=0；provenance 字段符合）

- **run `51068716346`（head `b1d569b8`）completed/success**（13:24:24Z–13:39:59Z）：linux-full success（13:29:46–13:35:42Z）+ windows-full success（13:35:45–13:39:58Z；步骤 5–12 全 success：Build full → **Build portable** → **Re-stage full** → Inno Setup → FULL Inno acceptance → clean-PATH sanity → Upload → **Audit+provenance**）；check-runs 6 项全 success；**dev-latest 9 资产**全部同 run/commit（updated 13:39:53Z）。
- **本线独立审计（`verify-f05-devlatest-audit-b1d569b8-2026-12-22.{md,json}`；经代理下载全部 9 文件到 `Man大文件\f05-devlatest-b1d569b8`（不入库）；审计目录 `Man大文件\f05-devlatest-audit-b1d569b8`）**：
  - 下载文件 SHA256 = API digest = sums/provenance 逐项一致（rpm `e4415cf1…`/129,310,021B；tar `802addbf…`/174,031,668B；deb `9eeb81ae…`/172,845,354B；full `71f1f384…`/153,457,027B；**portable 新 `cb3280e8…`/1,839,485B**（旧 `baee3aba…` 834,480 已替换）；Inno `94a8c480…`/89,787,847B；`SHA256SUMS` `15f87f0d…` 5 行含 portable 不含 provenance；`SHA256SUMS-linux` `15cb9514…` 3 行；provenance `3ed9c0e0…`/6,205B 与仓库存档字节一致）。
  - **portable**：manifest.commit=`b1d569b8…`、kind portable-zip、LICENSE=MITNC-1.0+NO CLAUDE、SBOM=LicenseRef-MITNC-1.0（无旧 MIT-only）；**tar/deb manifest**=`b1d569b8…`/llvm 23.1.7；full zip strict 通过。
  - **provenance**：commit.full=`b1d569b8…`/run_id=`51068716346`/run_url/ref main/workflow release；`is_signed=false`、`is_release=false`、`sums_ok=true`、`unlisted_in_sums=0`、assets=8；`audit.findings=0`/verdict OK/expect_commit=`b1d569b8`/mode artifacts；llvm 字段空（无 manifest 于 artifacts dir，生成器口径）；regen 佐证 exit 0（assets=8、sums_ok、unlisted=0）。
  - **strict audit**：8 资产+两 sums（不含 provenance）→ `install-verify-artifacts -ExpectCommit b1d569b8 -Strict` → **exit 0 / OK / findings=0**。
- **结论**：**F-05 端到端验证在 verify 侧独立复核通过（证据就绪）**；**F-05/IR-21 是否关闭由 independent/Lead**；**候选 C 目标 b1d569b8**（含 a2443e97 F-05 hook）**未冻结**（Lead/independent）；**F-01 保持 OPEN**；**F-03 未全关**；**F-04 未执行**（clean VM/安装/升级/回滚/离线待）；IR-05/IR-15=FIXED_AWAITING_REVIEW（待 C 绑定+独立签核）；IR-20 CLOSED；GAP-25 不整体关闭。
- **限制**：self-consistency only（非 clean-VM/安装/发布/1.0）；Inno 内部/rpm 载荷未本地读（CI step 9/10 acceptance+断言+provenance digest）；未下载 cloud image/Windows ISO；未改 CI/核心/dist；未跑安装器/cargo；provenance 非签名/非发布；dev-latest 滚动预发布；不写通过。
- **readiness**：p16 — REL-02=EVIDENCE_PRESENT（F-05 独立复核 OK；候选 C 未冻结/F-05/IR-21 待 independent/Lead/F-04 待/F-01 OPEN 写入 gaps）；GL10-S4=PARTIAL、GL11D-07=PARTIAL、REL-01=EVIDENCE_PRESENT；DEFECT=GL11D-06、REL-06；EV p8：items=14 sync 9/ok 3/missing 2/drift 6（M-01 刷新 9f5383d7 后改善；候选对齐待 C）。
- **未做/待办**：候选 C 冻结（b1d569b8）+ F-05/IR-21 独立/Lead；F-04（Windows 交互 VM ISO/许可、glibc cloud image、WSL Rust 未成）；F-01/F-03 关闭；日志归档（401/403）；不重下资产（本次已下载全部 9 项用于审计；Man大文件不入库）。

## 16. 22:3x 更新：**候选 C 冻结 b1d569b8** → F-03 在 C 全量审计完成（strict 0/内部核对/限制）；F-04 GHA clean-runner 部分；EV 对齐 C；readiness p17

- **候选 C 冻结（Lead 22:2x；`f2cc0638`；HANDOFF §候选 C 冻结）**：**C=`b1d569b8`**（>a7ae78bf；含 f32dc2ca+404c0fe9+34ce4f98+9f5383d7+0e955da6+3b28db3e+a2443e97 F-05 hook+b1d569b8）；**固定不移动**；post-C B5-R1 `8e24c6b7`（QEMU Stage2 blocking）不混入 C；independent task-19 启动 C 复评。
- **F-03 在 C 上全量审计（`verify-f03-candidate-c-full-audit-2026-12-22.{md,json}`）**：9 资产一致 @C（dev-latest 22:30 复核仍为 C 集 updated 13:39:53Z；未被 post-C release 覆盖）；strict audit（8 资产+两 sums）findings=0 @C；provenance commit=C/run=51068716346/sums_ok/audit findings=0/is_signed=false/is_release=false；provenance regen OK；Windows full strict/portable/tar/deb manifest=C；**Linux LICENSE=MITNC-1.0（tar/deb 5,245B；deb 两路径）**；**Linux tar/deb 无 SBOM**、rpm/Inno 内部未本地读（CI step 9/10/12 acceptance+断言+provenance digest）；→ **F-03 保持 OPEN**（F-01+independent/Lead+F-04+限制）；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；F-05/IR-21 归 independent/Lead。
- **F-04 部分（C；GHA clean-runner 脚本化；virtual/online；非 clean VM 交互/非离线/非真机）**：run 51068716346 步骤全 success——windows-full step 9 **FULL Inno acceptance**（bundled LLVM/CRT+clean-PATH doctor/hello+zero-residue uninstall）、step 10 clean-PATH；linux-full step 8 full package doctor/LLVM、step 10 **deb install+clean-env+uninstall**、step 12 **rpm payload+--root install/erase**（GitHub-hosted VMs；日志 401 不可读；步骤结论为据）；**仍缺**：interactive UAC、持久干净 Windows VM（ISO/许可）、glibc clean VM（cloud image 批准）、升级/降级/回滚在 clean runner/clean VM 的 C 实跑、离线/air-gap、Fedora/RHEL、Windows arm64、target §18.4b、物理；**F-04 未关**。
- **EV 对齐 C（`verify-candidate-c-ev-alignment-2026-12-22.md`；EV p9）**：candidate=C `b1d569b8`；items=14 **stale 9/ok 3（EV-H3-SOAK-1/2、EV-ARTIFACTS）/missing 2（EV-H3-OVERNIGHT、EV-SBOM-LICENSE）/drift 6**（conformance/realbench×2/manifest=34ce4f98；linux-host-audit=30c05ef6；linux-elf-repro=f4b61818）；**关键事实**：`git diff 34ce4f98..b1d569b8 -- crates Cargo.toml Cargo.lock targets` 为空 → M-01 证据树与 C 代码树等价；**EV 重生成/树等价 attestation 决策属 Lead/independent/主线 M-01 owner**（本线只计划/核对）；EV-MANIFEST/REL-06/GL11D-06 在 commit 对齐前仍 DEFECT。
- **readiness p17（对齐 C）**：候选 commit 优先读 HANDOFF §候选 C 冻结（`b1d569b8`）；本地 0c7224aa pre-audit 单列 `local_preaudit_commit`；REL-02=EVIDENCE_PRESENT（F-05 复核 OK + C 冻结 + F-03 在 C 审计 + F-04 部分；F-01/F-03 OPEN/F-04 待/F-05/IR-21 列 gaps）；REL-01=EVIDENCE_PRESENT；GL10-S4=PARTIAL；GL11D-07=PARTIAL；GL11D-08=PARTIAL（C clean-runner 部分证据 + 剩余项）；REL-04=MISSING；DEFECT=GL11D-06、REL-06（EV 对齐后复评）；不关 Gate-L/1.0；不写通过。
- **dev-latest 移动记录**：22:30 仍 C 集；后续 release 若覆盖 → **C 固定 b1d569b8，按摘要/sums 核对，不追移动集；post-C 资产不混入 C 证据**。
- **未做**：EV 重生成（主线/修复 owner）；F-04 剩余；日志归档（401/403）；cloud image/Windows ISO 下载；不改 CI/核心/dist；不重下资产（沿用 22:2x C 9 项）。

## 17. 23:xx 更新：候选 C=b1d569b8 冻结后——F-03 在 C 全量审计 + EV 在 C 重生成（p11 6/7/1）+ 云镜像已下载（F-04 进行中）；B5-R1/R2 不入 C

- **Lead/用户授权（22:5x）**：云镜像/F-04 clean Linux VM 批准；Windows 交互 clean VM 无 ISO/许可（不伪造/不盗版，留明早/用户）；修复 AI 暂停（缺陷只读取证报 Lead，不自行改 dist/代码/CI；C 固定 b1d569b8，post-C 修复由 Lead 定 C+1）；EV 在 C 重生成；F-03 在 C 全量；B5-R1/R2 不入 C。
- **C 冻结（Lead 22:2x；`f2cc0638`；HANDOFF §候选 C 冻结）**：C=`b1d569b8`（>a7ae78bf；含 f32dc2ca+404c0fe9+34ce4f98+9f5383d7+0e955da6+3b28db3e+a2443e97+b1d569b8）；固定；**B5-R1 `8e24c6b7`（QEMU Stage2）与 B5-R2 `8367cf96`（GAP-03 P0；crates 改动；测试 1749→1750；门 1750/0/6/146/821.8s）均 post-C、不入 C**；HEAD post-C 与 C 的 crates 差异非空（l-hir/l-mir/method_receiver）。
- **F-03 在 C 全量审计**（`verify-f03-candidate-c-full-audit-2026-12-22.{md,json}`）：9 项一致 @C（dev-latest 22:30 仍 C 集；未被 post-C release 覆盖）；strict findings=0 @C；provenance 字段符合；Windows 4 + Linux 3 + 两 sums + provenance 核对；Linux LICENSE=MITNC（tar/deb 5,245B）；**Linux tar/deb 无 SBOM**；rpm/Inno 内部未本地读（CI step 9/10/12 + provenance digest）；**F-03/F-01 保持 OPEN；给关闭建议**（F-01 最小条件/ Linux 无 SBOM 余项；F-03 需 F-04+independent/Lead+EV 对齐+IR-22）。
- **EV 在 C 重生成**（`verify-candidate-c-ev-alignment-2026-12-22.md`；`verify-evidence-regen-plan-2026-12-22-p11.json`；candidate=C；HEAD beeeb604）：**items=14 stale 7 / ok 6 / missing 1 / drift 5**；**ok 6**=EV-H3-SOAK-1/2、EV-LINUX-AUDIT（C worktree 重跑：`linux-host-audit.json` git_head=`b1d569b8`；rs=180/test_files=121/cfg_windows=86/test_attrs=1864/#ignore=11；wsl available）、EV-ARTIFACTS（C 9 项审计）、EV-SBOM-LICENSE（C SBOM/许可审计；Windows MITNC；Linux LICENSE MITNC/无 SBOM）、EV-VERIFY-AUDIT（readiness canonical 对齐 C）；**stale 7**=CONFORMANCE、REALBENCH-DEBUG/RELEASE、H2-NIGHTLY、ELF-REPRO、COUNTS、MANIFEST；**tree_equiv 6**（crates/Cargo/Cargo.lock/targets 对 C 零差异 → 数值适用 C 树；commit 绑定 drift 5）；**missing 1**=EV-H3-OVERNIGHT（8h 过夜）；H2 旧批需新批；→ **主线 M-01 owner 在 C 重生成或 Lead/independent 接受树等价 attestation**；本线未改主线证据/manifest；readiness GL11D-06/REL-06 仍 DEFECT 待对齐。
- **readiness canonical 对齐 C**：`docs\l9.5\verify-release-readiness-2026-12-22.json`（+p18）：`candidate.frozen_short=b1d569b8`、`local_preaudit_short=0c7224aa`；EVIDENCE_PRESENT 2（REL-01/REL-02）/PARTIAL 20/MISSING 2/ENV_BLOCKED 4/BLOCKED 1/DEFECT 2（GL11D-06/REL-06）；GL10-S4/GL11D-07/GL11D-08=PARTIAL；REL-04=MISSING。
- **F-04**：云镜像 **Ubuntu 24.04 noble-server-cloudimg-amd64.img** 已下载到 `Man大文件\f04-cloud`（607,831,552B；sha256 `8b30889c…` 与 TUNA `SHA256SUMS` 一致；qcow2 3.5GiB/580MiB；证据 `verify-f04-cloud-image-2026-12-22.txt`）；**clean Linux VM（QEMU；离线 `-nic none`；VM 标 VM）进行中**；Windows 交互 clean VM 留明早/用户 ISO；GHA clean-runner C 部分证据已记（windows step 9/10、linux step 8/10/12）。
- **F-02 余项**：rpm 只读核对可尝试 WSL 装 rpm 后 `rpm --root`（否则 blocked/留明早）；硬断电/磁盘不足/离线/clean VM 如实；不改 dist/夹具。
- **未做/待**：clean Linux VM 实跑；Windows ISO/交互 VM；真机/物理 ENV_BLOCKED；主线 EV 项重生成/树等价决定；H2/H3 夜间；F-01/F-03/F-04 关闭归 independent/Lead；不写通过。

## 19. C+1 复审 runbook 与 post-C release 实验（verify-release 就绪；2026-12-22 夜/明早）

> 来源：Lead 决策（23:5x）：C+1 = C(`b1d569b8`) + cherry-pick repair 481（fix `95052050` + docs `47ae162e`）+ manifest/EV/counts 对齐 commit；**不含 B5-R1–R4**；C+1 需重新 release/9 项一致集/审计/归档；C+1 counts **实测于 C+1**（不抄 1749 或 B5 1751/1752）；C+1 载体（纯分支/`workflow_dispatch`）与 manifest/EV/counts owner 明早定。post-C release **`51097922868`**（head `47ae162e` = B5-R4+repair 481）**仅作 post-C 实验**，不记入 C/C+1。
> C 固定/归档不变（`Man大文件\candidate-C-b1d569b8`）；不回填 C+1 到 C；F-01/F-03/IR-22/F-04 保持 OPEN；不改 CI/核心/归档；不写通过。

### 19.1 verify 已就绪工具（V-481-2）
- `scripts/install-verify-artifacts.ps1` 新增 **`-AuditLinuxInternals`**（+ `-LinuxAuditJson <path>`）：artifacts 模式下调用 `dist/linux/audit-packages.py`，只读审计 **tar/deb/rpm 内部 `sbom.spdx.json`/`LICENSE`/`manifest`/`SHA256SUMS-linux`/expect-commit**，结果写入 `linux_internals`（含 `findings`/`limits`/`packages`/`verdict`/exit），有 findings → 记 `linux-internals-findings`（`-Strict` → exit 2）；C 树无 `audit-packages.py` 时记 `linux-internals-audit-unavailable`（C 的 Linux 无 SBOM 已由 verify-f03/verify-sbom 记录为限制）。
- 已做回归：C 归档无开关 → `-Strict` OK（与既有审计一致）；C 归档 + `-AuditLinuxInternals` → 检出 tar/deb 无 SBOM 10 项 findings + rpm limitation（预期；证明集成可用；C 仍按旧证据，不入 C+1）；**默认关闭，不改变既有行为**。
- WSL：**已装 `rpm` 6.0.1（Ubuntu 26.04；非 clean OS）**；**C rpm 载荷已本地核对**（`rpm -qpl` 28 路径、`%{LICENSE}`=LicenseRef-MITNC-1.0、`--root` 安装、payload `--version`=C+LLVM 23.1.7、doctor 0/0、LICENSE MITNC、manifest commit=C/llvm 23.1.7、**无 sbom.spdx.json**、`-e` 零残留；见 `verify-f02-rpm-payload-wsl-2026-12-22.*`）；`rpm2cpio`/`cpio` 未装（`audit-packages.py --rpm` 仍 limitation；rpm 内部改用 `rpm --root` + `rpm -qpl`/`%{LICENSE}` 方法）。
  - **可复用脚本（verify-owned；WSL 内只读）**：`scripts/verify-linux-rpm-wsl.sh <rpm> <expect_commit8> [--allow-no-sbom] [--expect-llvm 23.1.7] [--out log]`：`rpm -qpl`/`%{LICENSE}`/`rpm --root -i`/payload `--version`+`doctor`/LICENSE/manifest/`sbom.spdx.json`（两路径一致+SPDX-2.3+LicenseRef-MITNC+逐文件 sha256/bytes）/`rpm --root -q/-e` 零残留；已用 C rpm 自测：`--allow-no-sbom` → **23 PASS / 0 FAIL**（C 无 SBOM 记 SKIP；manifest/files 14；C 限制确认；原始日志 `verify-f02-rpm-wsl-script-selftest-2026-12-22.txt`）；post-C/C+1 不加 `--allow-no-sbom`（缺 SBOM 即 FAIL）。
  - **C+1 rpm 复审方法（V-481-1）**：WSL `rpm -qpl <rpm>`（应见 `/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`）、`rpm -qp --qf '%{LICENSE}'`（期望 LicenseRef-MITNC-1.0）、`rpm --root` 安装后读 manifest.commit/llvm、LICENSE、sbom.spdx.json（校验 SPDX/LicenseRef-MITNC/文件清单）、payload `--version` + `doctor` 0/0；tar/deb 用 `dist/linux/audit-packages.py` 本地；provenance/sums/Strict 用 `install-verify-artifacts -AuditLinuxInternals`。**C 与 C+1 分开记录；C rpm 无 SBOM 不回填。**

### 19.2 C+1 复审步骤（V-481-1/2/3；C+1 一致集出后）
1. **来源/绑定**：C+1 commit/full、release run id、dev-latest 9 项（或 C+1 归档）→ 下载/归档 `Man大文件\candidate-cplus1-<sha>`；**先核对归档 hash = 9 项**；不重下大资产（若 dev-latest 被后续覆盖，记录；C+1 固定）。
2. **Strict 审计**：`install-verify-artifacts -ArtifactsDir <C+1 archive> -ExpectCommit <C+1> -Strict -AuditLinuxInternals -Json docs\l9.5\verify-f03-candidate-cplus1-audit-...json`（Windows 可读 tar/deb/rpm 外部 + provenance；rpm payload 本地 limitation）。
3. **内部审计**：`python dist/linux/audit-packages.py --tar <tar> --deb <deb> --rpm <rpm> --sums SHA256SUMS-linux --expect-commit <C+1> --json <audit.json>`（tar/deb 本地；rpm 若 WSL rpm+cpio 可用则本地，否则 limitation + CI step 12/`rpm -qpl`/`%{LICENSE}`）；核对：tar 根 `sbom.spdx.json`、deb 两路径 sbom/LICENSE、rpm `%{LICENSE}`/`rpm -qpl` 两路径 sbom/LICENSE、manifest 列 sbom、`LicenseRef-MITNC-1.0`、commit/llvm/bytes/sha、sums 3 行、provenance。
4. **F-01/IR-22/EV**：EV-SBOM-LICENSE 更新到 C+1（C=old limitation；C+1=Linux SBOM 落位）；EV/readiness/manifest 对齐 C+1（**counts 实测于 C+1**；manifest.commit=C+1；EV 重生成或逐项 attestation；H3-overnight 仍 OPEN）；F-01/F-03/F-04 仍不自行关（交 independent/Lead）。
5. **文档**：`verify-f03-candidate-cplus1-*`、`verify-sbom-license-audit-<C+1>-*`、EV p13+、readiness p19+、P5 §20、事实索引 §5.17；**C 与 C+1 分开**（C 的 Linux tar/deb 仍无 SBOM）；不写通过。

### 19.3 post-C release `51097922868`（head 47ae162e）只读实验审阅（不是 C/C+1）
- 内容：post-C（B5-R4 `5c7dcd92` + repair 481 `95052050/47ae162e`）真实 GHA 构建；Linux full/rpm 真实构建；tar/deb/rpm 内部 SBOM/LICENSE；`rpm -qpl`/`%{LICENSE}`；provenance；Strict。
- 规则：**只读；不记入 C/C+1**；成功 → 作为 repair 481 真实构建证据（C+1 可 cherry-pick 已由 repair 实测 + 该 run 佐证）；失败 → 写清（不掩盖）；不改 CI/核心/归档；不写通过。
- 产出：`docs/l9.5/verify-postc-release-51097922868-2026-12-22.*`（+ 下载归档 `Man大文件\postc-release-51097922868` / 干净审计目录 `Man大文件\postc-release-51097922868-linux` 不入库）；若 dev-latest 被覆盖/移动 → 记录；不等同 C+1。
- **结果（00:0x 完成）**：**51097922868 success**（47ae162e；16:01:39Z）；下载窗口内取得 **Linux 3 项 + SHA256SUMS/SHA256SUMS-linux + 47ae162e provenance**（24 路 range；tar `9b38a18a…`/174,040,342；deb `a6c0e922…`/172,850,518；rpm `e4229516…`/129,364,732；与 C 均不同）；**Strict（Linux 子集）`-AuditLinuxInternals` → OK/findings 0/exit 0**；`audit-packages.py` → OK/findings 0（tar/deb 含 SBOM `c5c98501…` 9,762B、SPDX-2.3、LicenseRef-MITNC、n_declared=15/n_payload=15/n_sbom_files=14；LICENSE `9d9ca130…` 5,165B；rpm limitation）；**WSL `verify-linux-rpm-wsl.sh`（post-C rpm；不加 allow）→ 23 PASS/0 FAIL**：`rpm -qpl` 30 路径（28+2 SBOM 两路径）、`%{LICENSE}`=MITNC、manifest commit=47ae162e/files=15、SBOM 两路径一致且 14 文件 sha256/bytes 全对、payload `--version`=47ae162e+LLVM 23.1.7、doctor 0/0、`--root -q/-e` 零残留；provenance：commit=47ae162e/run=51097922868/sums_ok=true/unlisted=[]/audit findings=0/is_signed=false/is_release=false。**repair 481 真实构建（Linux）成功；未发现缺陷；post-C 实验 only，不记入 C/C+1**；未下载 Windows/Inno（全 9 项 Strict/Inno 内部未跑；Linux3+sums+prov 子集 Strict + provenance；Lead 已同意）；`postc-release-51097922868\release-provenance.json` 一度为 5c7dcd92 旧副本（`archive.log` 非本线），47ae162e provenance 另存 `release-provenance-47ae162e.json` 并重新拉取核对；C 归档不动；C+1 明早按 P5 §19.2 复审。

## 20. C+1 收尾（2026-12-23 晨间）：release 51212950776（E=6881e9a3）成功 + V-481-1/2/3 全 9 项复审 + EV p13 + readiness(c1) + 归档；**完成后暂停（用户 09:00；中午恢复）**

> 来源：Lead 晨间指令（C+1 = C`b1d569b8` + F`1f0e715c`（repair 481 仅 dist/linux 10）+ E`6881e9a3`（manifest/EV/counts/docs 3）；候选/发布标识=E、源/打包=F；用户 dispatch release；证据提交 main 不动 candidate-c1/E；C 与 C+1 分开、不回填 C；B5 不入 C+1；完成后暂停）。

- **C+1 release**：**`51212950776`**（workflow_dispatch；candidate-c1；head **E**；**completed/success** 01:17:24Z；jobs：linux-full (ubuntu) success、windows-full (windows) success；FIFO 在 B5-R21 dispatch release `51212903296` 后、不取消）。dev-latest 在窗口内被取为 E 集（32 路 range 下载 9 项；~687.9MB；sha256=provenance/sums 全对）。
- **C+1 CI**：**`51203987608`**（candidate-c1 push @E；四 job 全 success）；linux-full check-run notice **`LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`**；windows annotation `doctor: 0 errors, 0 warnings`；匿名日志 403（job/step/check/notice 直接可得）。证据：`verify-candidate-c1-ci-2026-12-23.json`。
- **归档**：`Man大文件\candidate-c1-6881e9a3`（9 项 + `ARCHIVE-SHA256.json` + `ARCHIVE-README.md` + 日志；不入库）+ 干净审计目录 `Man大文件\candidate-c1-6881e9a3-audit`（9 项）；**C 归档 `candidate-C-b1d569b8` 不动、不回填 C**；post-C 实验 `51097922868/47ae162e` 仅引用。
- **V-481-1/2/3 复审（全 9 项；`verify-f03-candidate-c1-full-audit-2026-12-23.{md,json}` + `verify-sbom-license-audit-6881e9a3-2026-12-23.{md,json}`）**：9 项 hash=provenance=sums；**Strict `-AuditLinuxInternals -ExpectCommit 6881e9a3` → OK/findings 0/exit 0**；`audit-packages.py` → OK/findings 0（tar/deb 含 `sbom.spdx.json` SPDX-2.3/LicenseRef-MITNC/14 files；manifest commit=E/files=15；LICENSE 9d9ca130 5,165B；sbom ab5c8b99 9,762B；rpm limitation）；**WSL rpm 6.0.1 → 23 PASS/0 FAIL**（`rpm -qpl` 30 路径含两 SBOM 路径、`%{LICENSE}`=MITNC、payload E+LLVM 23.1.7、doctor 0/0、SBOM 两路径一致/14 文件哈希全对、`--root -q/-e` 零残留）；Windows full/portable zip：SBOM=LicenseRef-MITNC/447+5 files、LICENSE MITNC、manifest commit=E；**Inno 内部未读**（限制）；provenance commit=E/run=51212950776/sums_ok/audit findings=0/is_signed=false/is_release=false；repo manifest/counts commit=**F**（源约定）；**REL-06/GL11D-06 源 F/标识 E 待 independent**。
- **EV p13**（`verify-candidate-c1-evidence-regen-plan-2026-12-23-p13.json`；candidate=E/source=F）：**ok 9 / stale 4 / missing 1 / drift 4**；ok=H3-SOAK-1/2、H2-NIGHTLY（12-22 批；相对源 F/树；非 tree-equiv）、LINUX-AUDIT（C+1 重跑 git_head=E；另存 `verify-linux-host-audit-c1-6881e9a3-2026-12-23.json`；C canonical 保持 C）、COUNTS（源 F）、MANIFEST（源 F）、ARTIFACTS、SBOM-LICENSE、VERIFY-AUDIT；stale=CONFORMANCE、REALBENCH×2、ELF（tree-equiv；待 independent/重生成）；missing=H3-OVERNIGHT（OPEN）；tree_equiv 6；drift 4。
- **readiness C+1**（`verify-release-readiness-2026-12-23-c1.{json,md}`；`scripts/verify-c1-readiness.ps1`；C p18 基线+C+1 delta；31 checks）：**EVIDENCE_PRESENT 4（REL-01/02/06/GL11D-07）/PARTIAL 21/MISSING 1（REL-07）/ENV_BLOCKED 4/BLOCKED 1/DEFECT 0**；REL-06 源 F/标识 E（待 independent）；GL11D-06→PARTIAL（tree-equiv）；REL-04→PARTIAL（C clean VM+夹具；C+1 clean VM 未跑）；GL10-S4/GL11D-08 PARTIAL；**release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布**；C p18 原样保留。
- **F 状态/建议**：F-01 OPEN（C+1 真实包 SBOM/许可齐全 → 建议 independent task-21+Lead/用户签核可关；附注 C 冻结无 SBOM 限制保留、Inno 内部未读、self-consistency）；F-03 OPEN（需 F-04 + independent/Lead + IR-22 + EV tree-equiv）；F-04 OPEN（C clean VM 41P/12F+ C+1 CI/release；Windows 交互/UAC、C+1 clean VM、Fedora/RHEL、arm64、物理待）；IR-22 OPEN；F-02 余项 OPEN；H3-overnight OPEN。
- **暂停**：按用户 09:00 指示，本轮 C+1 收尾后**暂停**；independent task-21/Fedora/Rocky/Windows VM 等**中午恢复**；不启动新任务；C 固定/归档不动；B5 不入 C+1；不写通过。

## 21. 11:23 恢复后（F-04/IR-26/IR-27/F-01 签核）：Fedora clean VM（C；28/0）+ C+1 clean Linux VM（Ubuntu；C+1 资产）+ uuid.lib 根因/CI 未捕获复核 + clean-SDK link smoke + readiness 后审更新 + IR-25 更正；**C+1 非 release-ready；F-03/IR-08 重开 OPEN；F-04 OPEN**

> 来源：用户 11:23 恢复；Lead 11:24 指令（Fedora/Rocky clean VM + C+1 clean VM/离线/回滚 + Windows 由 Lead/用户）；Lead 11:3x–11:4x 通报 F-04 Windows clean VM 缺陷与 independent P8 `6d4ad299`（IR-26/IR-27；IR-08/F-03 重开；F-01 保持 closed；C+1 缺陷候选；C+2 计划=C+1+`package.ps1` 修复）。

- **F-01 / 元数据**：Lead 签核 **F-01 CLOSED_BY_REVIEW**（限制：C 历史无 SBOM、Inno 内部未读、self-consistency；F-04 非 F-01 必要）；C+1 元数据结论不受 Windows 打包缺陷影响；IR-22 FIXED_AWAITING_REVIEW；IR-25 已更正（`verify-f03-candidate-c1-full-audit` md §2 provenance 6,205B→**6,213B/`50182398…`**；JSON/archive/integrity 原已正确）。
- **F-04 Fedora clean VM（C 资产；非 C+1、不混入；QEMU TCG；离线 `-nic none`；VM）**：**28 PASS / 0 FAIL**（`verify-f04-fedora-clean-vm-2026-12-23.{md,json}` + raw + image sha 证据）。Fedora 43 Cloud Base Generic 43-1.6（583,335,936B；sha256 `846574c8…`；TUNA；镜像 EOL 注）；kernel 6.17.1-300.fc43；`NET ifaces: lo`；**原生 rpm**：`rpm -ivh` exit0（native dep check）、`rpm -q`/`-V`、`--version`=C+LLVM 23.1.7、doctor 0/0、`rpm -e` 零残留、用户文件保留；`%{LICENSE}`=MITNC；C rpm 无 SBOM（C 限制）；tar install/doctor/`lanc new hello`/uninstall 零残留；`lanc run hello` 未断言（TCG ld.lld 环境）；F-02 rpm 原生补强；RHEL/Rocky 未做。
- **F-04 Windows clean VM（Lead/用户）**：clean Win11 LTSC Eval 26100（Hyper-V Gen1 `Man-F04-Win11-BIOS`；离线）；C+1 资产 hash 与归档一致；--version=E+LLVM 23.1.7、doctor 0/0、new/--check、Inno 静默安装/卸载零残留/离线通过；portable doctor 3 errors（slim 预期）；**full 与 Inno `lanc build hello` 失败：`lld-link: error: could not open 'uuid.lib'`** → **IR-26 [P1]**。
- **根因/CI 未捕获复核（verify 只读；`verify-f04-windows-uuid-lib-rootcause-review-2026-12-23.md`）**：**确认**：`dist/package.ps1` L246 `-notmatch 'd\.lib$'`（PowerShell 大小写不敏感）套用于 SDK `ucrt`+`um` → 误排 **28 个** `d.lib` 结尾合法导入库（`Uuid.Lib`/`dxguid.lib`/`mfuuid.lib`/`ADSIid.Lib`/`taskschd.lib`/`winscard.lib` 等；SDK 10.0.26100.0 um **454** libs → C+1/C full **um=426**、**uuid=0**；Inno 同 payload；C 同缺陷）。**CI 未捕获确认**：CI `Smoke (Windows)` 用 workspace `target\debug\lanc.exe`+系统 clang（非 full zip）；release `windows-full` 的 "clean PATH" 在带 VS/SDK 的 `windows-latest` runner 上（仅清 PATH/MAN_LLVM/MAN_HOME，未清 LIB/INCLUDE、未屏蔽 VS/SDK 自动发现）→ 系统 SDK 补齐 `uuid.lib` 而通过；无包内必需库断言（`doctor` 不查 SDK lib 清单）→ **IR-27 [P2]** 成立。
- **clean-SDK link smoke 准备（verify 范围；供 C+2/CI；不改 dist/CI）**：`scripts/verify-clean-sdk-link-smoke.ps1`（`-InventoryOnly`：必需库清单+um≥454+manifest；`-RunHello`：clean-SDK env + new/--check/build/run；`-RequireCleanSdk` warning；clean VM 为真 clean 证明）。**实测**：C+1/C full zip inventory **FAIL**（um 426<454；uuid=0；missing `uuid.lib, dxguid.lib, mfuuid.lib, ADSIid.Lib, amstrmid.lib, dsound.lib, hid.lib, taskschd.lib`；`verify-f04-windows-uuid-lib-{c1,c}-inventory-2026-12-23.json`）；**C+2 应 PASS**。
- **readiness 后审更新**（`verify-release-readiness-2026-12-23-c1.{json,md}` 的 `post_review_update` + checks）：**C+1 非 release-ready**（缺陷候选；E 不移动）；**REL-02 EVIDENCE_PRESENT→DEFECT**；REL-01/REL-06/GL11D-07 EVIDENCE_PRESENT；GL11D-08/GL10-S4 仍 PARTIAL；**summary：EVIDENCE 3（REL-01/06/GL11D-07）/DEFECT 1（REL-02）/PARTIAL 21/MISSING 1（REL-07）/ENV 4/BLOCKED 1**；release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布。
- **C+1 clean Linux VM（Ubuntu 24.04 cloud；C+1 资产；C 与 C+1 分开；QEMU TCG；离线 `-nic none`；VM）**：**59 PASS / 0 FAIL / 2 NOTE**（`verify-f04-candidate-c1-clean-vm-2026-12-23.{md,json}` + raw）。镜像 607,831,552B `8b30889c…`；kernel 6.8.0-155；NET only lo；**A. C+1 tar 全新**：install exit0、`--version`=E+LLVM 23.1.7、doctor 0/0、manifest E、SBOM SPDX-2.3/MITNC、LICENSE MITNC、uninstall 零残留/用户文件保留/二次卸载幂等；**B. 真实升级/回滚（C→C+1→C，--force）**：C 基线→C+1（version E/doctor 0-0/manifest E/SBOM 出现/用户文件保留）→回滚 C（version C/doctor 0-0/**C+1-only SBOM 移除**/用户文件保留）→uninstall 零残留；**C. deb**：C+1 安装/doctor/SBOM 两路径一致 MITNC/卸载零残留；C deb→C+1 deb 升级（E/doctor/manifest E/SBOM/零残留）；**D. rpm NOTE**：apt 跳过→VM 无 rpm（C+1 rpm 由 WSL 23 PASS + audit-packages + C clean VM 覆盖）；**E. hello NOTE**：脚本顺序 A 已卸载 → exit=127 路径不存在（非 TCG 断言；C+1 hello 见 release linux-full 干净 env 验收 + CI）；**Linux 不受 Windows 打包缺陷影响**；C+1 非 release-ready（Windows IR-26/27）；C+1 E 不静默改；C+1/C 归档保留。
- **F-04/F-03 状态**：**F-04 OPEN**（Windows 未通过 IR-26/27；Fedora 28/0 = C 资产；C+1 clean Linux VM 59/0 = C+1 资产；RHEL/Rocky、arm64、物理未做）；**F-03/IR-08 重开 OPEN**；**F-01 CLOSED_BY_REVIEW（元数据）**；**IR-22 FIXED_AWAITING_REVIEW**；**IR-25 已更正**；**C+2 计划=C+1+package.ps1 修复（修复 AI WIP；Lead 定）→重打→clean Win11 复测→V-481 复审 + clean-SDK smoke（inventory+clean Win11 hello）+ clean Win11 证据→independent**；B5 不入 C+1；不写通过。
- **状态（Lead 11:4x）**：**F-01 CLOSED_BY_REVIEW**（元数据）；**IR-22 FIXED_AWAITING_REVIEW**；**IR-26/27 OPEN**；**IR-08/F-03 重开 OPEN**；**F-04 OPEN**（Windows 未通过）；**F-02 余项/H3/29 FI/P0 OPEN**；**C+1 非 release-ready**；**C+2 计划=C+1+`package.ps1` 修复（无 B5/crates/CI；Lead 定）→重打→clean Win11 复测→9 项/Strict/审计/verify/independent**；B5 不入 C+1；不写通过。
- **fix-482 预验证（`f56194ea` 提交；非候选；read-only）**：`dist/package.ps1` 修（debugOnly=ucrtd/libucrtd；um 454；required guard 6 项）；修复方自备 `dist/windows/clean-sdk-link-smoke.ps1`（F2P 旧 C+1 FAIL 14/24；修复 PASS 54）+ 重建 `Man大文件\f04-fix-482`（full 153,576,935B `c4582a3d…`；Inno 91,177,324B；stage 477 um 454/ucrt 6/uuid 1）；**verify 独立 inventory**（`verify-f04-windows-uuid-lib-fix482-inventory-2026-12-23.json`）：fix-482 重建 full → **PASS**（entries 477/libs 464/um 454/ucrt 6/msvc 3/clang 1/uuid 9/required 0 missing；manifest commit=E/llvm 23.1.7）；C+1/C 仍 FAIL（um 426）对照。**注**：重建 full manifest.commit 仍=E（lanc=E；非候选）→ C+2 须以 C+2 标识重打；**clean Win11 实测仍必需**；zip 分隔符 Python 为 `/`、.NET/PS 读重建 zip 为 `\`（inventory 脚本已归一化；C+2 审计确认 manifest/doctor）；C+2 组成/分支/标识由 Lead 定；C+2 复审清单=`verify-c2-rereview-plan-2026-12-23.md`（含预验证）。
- **下一步**：等修复/C+2 → V-481 复审 + clean-SDK smoke（inventory+clean Win11 hello）+ clean Win11 全套证据（Lead/用户）；Rocky/RHEL 可选；其余 ENV/arm64/物理。

## 22. C+2 复审（E2=`be292d70`；源 F2b=`dee27428`；release `51250121568`）：9 项/Strict/audit/WSL rpm/clean-SDK inventory `-RequireAll28` PASS（um 454/libs 464/uuid 9/28/28）+ env 代理 hello PASS + repair smoke full+Inno 56/0（Inno 28/28）+ clean Win11 PASS（Lead）+ EV p14（ok9/stale4/missing1/drift4）+ readiness c2（EVIDENCE 4/PARTIAL 21/MISSING 1/ENV 4/BLOCKED 1/DEFECT 0）；IR-26 关闭建议；F-03/F-04 余项；不写 release-ready/F-04 通过

> 触发：Lead 11:4x–12:4x（F-04 C+1 缺陷 IR-26/27 → repair 482/483 → C+2 = C+1 E + repair + E2；用户 dispatch C+2 release；Lead 做 clean Win11 C+2 复测）；证据：`verify-f03-candidate-c2-full-audit-2026-12-23.{md,json}`、`verify-sbom-license-audit-be292d70-2026-12-23.{md,json}`、`verify-f03-candidate-c2-{strict,audit-packages}-2026-12-23.json`、`verify-f03-candidate-c2-rpm-wsl-raw-2026-12-23.txt`、`verify-candidate-c2-{integrity,ci,release}-2026-12-23.json`、`verify-f04-windows-clean-sdk-{c2-inventory,c2,repair-smoke-c2,fix482,c1-fail}-2026-12-23.json`、`verify-f04-windows-clean-vm-c2-raw-2026-12-23.txt`、Lead `f04-windows-clean-vm-c2-2026-12-23.md`（main `3b0b94e2`）、`verify-linux-host-audit-c2-be292d70-2026-12-23.json`、EV p14、readiness c2。
- **身份**：C+2 = C+1 E（`6881e9a3`，缺陷候选保留）+ F2（`849fe8df` repair 482）+ F2b（`dee27428` repair 483 `-RequireAll28`+docs）+ E2（`be292d70` gate/counts/manifest）；**源/打包=F2b；候选/发布标识=E2**；E1..E2=6 文件（`dist/package.ps1`、`dist/windows/clean-sdk-link-smoke.ps1`、`docs/l7/release-clean-sdk-link-smoke.md`、gate doc、counts、manifest）；**无 B5/crates/Cargo/CI；dist/linux 同 C+1**；C/C+1 归档不动；B5 不入 C+2；post-C 实验仅引用。
- **release**：**`51250121568`**（workflow_dispatch；candidate-c2；head E2；completed/success；dev-latest updated 04:59:20Z；provenance commit=E2/run/sums_ok/audit findings=0/is_signed=false/is_release=false）；归档 `Man大文件\candidate-c2-be292d70`（9 项+ARCHIVE-SHA256/README+日志；C2_DOWNLOAD_DONE；9 项 sha=provenance=sums）；clean audit dir `candidate-c2-be292d70-audit`；**C+1 归档 `candidate-c1-6881e9a3`、C 归档 `candidate-C-b1d569b8` 不动**。
- **计数**：C+2 门 attempt2 12:28:45–12:45:04（~979s）PASS **1749/0/6**（tests 1753/ignored 6/cargo-passed 1747/reruns 2；QEMU boot smoke PASS；未单列 8/8）；**attempt1 12:19:41–12:27:28 失败**：唯一 `no_alloc_rejects_indirect_calls`（单测单独重跑通过；疑似负载 flake；如实记录）；`manifest@E2` commit=F2b/tests=1749/candidate C+2；`counts@E2` commit=F2b/1753/6/1747/1749/2；资产 commit=E2。
- **CI**：F2 `51244156779` success、F2b `51247221910` success（四 job；linux audit **1636/0/6/144/0**；windows doctor 0/0）；E2 `51249876607` 快照 in_progress（ubuntu/arm success；linux-full/windows 待完成；API 匿名 rate limit 12:54–13:46 → 待回填）。
- **审计（全 9 项）**：9 项 hash=provenance=sums；**Strict `-Strict -AuditLinuxInternals -ExpectCommit be292d70` → OK/findings 0/exit 0**；**audit-packages → OK/findings 0**（tar/deb：sbom 14 files sha `e10b3883…` SPDX-2.3/MITNC；manifest commit=E2/files=15；LICENSE 5,165B `9d9ca130…`；rpm limitation）；**WSL rpm 6.0.1 → 23 PASS/0 FAIL**（`rpm -qpl` 30 路径含两 SBOM、`%{LICENSE}`=MITNC、payload E2+LLVM 23.1.7、doctor 0/0、SBOM 两路径/14 文件哈希、`--root -q/-e` 零残留）；Windows full：**entries 477/libs 464/um 454/ucrt 6/msvc 3/clang 1/uuid 9**、manifest commit=E2/SBOM 475 files；portable 7/5 files；**Inno 内部未直接读**（限制；clean Win11 + repair smoke 安装树覆盖）。
- **IR-26/IR-27 修复验证**：`scripts/verify-clean-sdk-link-smoke.ps1`（新增 `-RequireAll28`；`-RunHello` env 代理置 `C:\__no_sdk__`）对 **C+2 full：inventory PASS（um 454/libs 464/uuid 9/28/28/required 0）+ env 代理 `-RunHello` PASS**；**repair smoke C+2 full+Inno（`-WithInstaller -RequireAll28 -ExpectCommit be292d70`；宿主 env 代理）→ 56 PASS/0 FAIL**（Inno 安装树 28/28、um 454、E2+LLVM、doctor 0/0、new/build/hello run、卸载零残留、PATH 恢复）；**F2P：C+1 full inventory FAIL（um 426/required 8 missing/28/28 missing）+ `-RunHello` FAIL（clang 失败；uuid.lib）**；fix-482 重建 full inventory+hello PASS；repair F2P 旧 C+1 14/24 FAIL → 修复 PASS 56。
- **clean Win11 C+2 正式复测（Lead；E2 资产；VM `Man-F04-Win11-BIOS`；Win11 LTSC Eval 26100；离线 Ethernet disabled；已清 C+1 残留）**：**PASS**——full/Inno `--version`=E2+LLVM 23.1.7、doctor **0/0**、new/--check/build exit0、`hello.exe` 存在且**运行 exit0**；Inno 安装/卸载 exit0、prefix 不存在、**零残留**；portable slim 预期；无 checkpoint/同 VM 限制；证据 `docs/l9.5/f04-windows-clean-vm-c2-2026-12-23.md`（`3b0b94e2`）+ raw；verify 解析 raw RESULT 复核一致。
- **EV p14**（`verify-candidate-c2-evidence-regen-plan-2026-12-23-p14.json`；candidate=E2、source=F2b、base C=b1d569b8 日期参考）：**ok 9/stale 4/missing 1/drift 4**；ok=H3-SOAK-1/2、H2、LINUX-AUDIT（C+2 重跑 git_head=E2）、COUNTS（源 F2b）、MANIFEST（源 F2b）、ARTIFACTS、SBOM、VERIFY；stale=CONFORMANCE/REALBENCH×2/ELF（tree-equiv）；missing=H3-OVERNIGHT；tree_equiv 6；drift 4；C+2 linux audit 另存 `verify-linux-host-audit-c2-be292d70-2026-12-23.json`。
- **readiness C+2**（`verify-release-readiness-2026-12-23-c2.{json,md}`；`scripts/verify-c2-readiness.ps1`；C p18 基线+C+2 delta；31 checks）：**EVIDENCE_PRESENT 4（REL-01/REL-02/REL-06/GL11D-07）/PARTIAL 21/MISSING 1（REL-07）/ENV_BLOCKED 4/BLOCKED 1/DEFECT 0**；**release_gate_ready=false**；Gate-L NOT_PASSED；1.0 未完成；无发布；**C+2 候选未冻结收口；不写 release-ready/F-04 通过**。
- **F/IR（verify 意见；P8/Lead 定）**：**IR-26** 支持关闭建议（根因修复+28/28 full/Inno+clean Win11 full/Inno hello PASS+repair/verify F2P；限制：Inno 内部未直接读、clean Win11 为 VM）；**IR-27** 根因/CI 未捕获确认；C+2 含 clean-sdk smoke（`-RequireAll28`）+ guard；**CI workflow 未改** → CI 接入为残余建议；**F-01 CLOSED_BY_REVIEW**（元数据；不重开）；**IR-22 FIXED_AWAITING_REVIEW**；**F-03/F-04 保持 OPEN**（C+2 clean Win11 基础项 PASS；余项：Windows 升级/回滚/持久 clean VM/Inno 内部、C+2 clean Linux VM、RHEL/Rocky、arm64、物理/真机、物理 air-gap；EV tree-equiv/H3/29 FI；F-02 余项/H3/P0 OPEN）；由 independent P8 + Lead 定。
- **提交/待回填**：C+2 审计/归档/EV/readiness 证据提交 main（只 add 本线）；C+1 clean VM 59/0 已于 `408cea7f` 提交（非待门）；Fedora 28/0 于 `491b951a`；API rate limit 13:46 后回填 release jobs/run 与 E2 CI；C+1/C 归档不动；B5 不入 C+2；post-C 实验仅引用；不写通过。
- **C+2 clean Linux VM（Ubuntu 24.04.5 cloud；C+2 资产；C+1 为升级/回滚基线；QEMU TCG；离线 `-nic none`；VM；与 C+1 clean VM 分开）**：**59 PASS / 0 FAIL / 2 NOTE**（`verify-f04-candidate-c2-clean-vm-2026-12-23.{md,json}` + raw2；run1 脚本 bug 48/11 已如实留 raw：`/opt/pkg-c1` 未 mkdir 致 B 段级联，非产品缺陷；run2 clean-equivalent 清理后全量 59/0）：A C+2 tar 全新（install/version E2+LLVM/doctor 0-0/manifest E2/SBOM SPDX-2.3 MITNC/LICENSE MITNC/uninstall 零残留/用户文件/二次卸载幂等）；B 真实链 **C+1→C+2→回滚 C+1**（--force；C+1 基线→C+2(E2/SBOM/用户文件)→回滚 C+1(SBOM 保留/用户文件)→uninstall 零残留）；C deb C+2 全新（SBOM 两路径一致 MITNC/零残留）+ C+1 deb→C+2 deb 升级；D rpm NOTE（Ubuntu VM 无 rpm；WSL 23 PASS + Rocky 覆盖）；E hello NOTE（脚本顺序 exit=127；release/clean Win11/CI 覆盖）。
- **F-04 Windows 余项（Lead；`f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md`，`807e1c08`）**：持久重启 PASS（LastBoot 13:15:08/uptime 6.4min；E2+LLVM、doctor 0/0、build/hello、卸载零残留）；真实包升级/回滚 PASS（fix-482 Inno E ↔ C+2 Inno E2；同版本 0.1.0 非版本号升级；外部用户数据保留；doctor/build/hello；卸载零残留；离线）；**D16 观察**（安装根 `my-notes.txt` → E-DOCTOR-MANIFEST；外部用户数据 doctor 0/0；非产品构建缺陷；交 P8/Lead）。
- **API 回填（13:47；rate limit 13:46:50 重置）**：release `51250121568` completed/success（linux-full 04:47:34–04:54:07；windows-full 04:54:11–04:59:25）；E2 CI `51249876607` completed/success（四 job；linux audit 1636/0/6/144/0；windows doctor 0/0；check-runs/annotations）；已入 release/CI/integrity/audit/readiness 证据（小提交）。
- **RHEL/Rocky clean VM 结果（完成；`verify-f04-rocky-rhel-clean-vm-2026-12-23.{md,json}` + 4 raw/证据）**：**Rocky 10.3（RHEL 10 等效；glibc 2.39+）clean VM → 33 PASS / 0 FAIL / 1 NOTE**（原生 rpm：30 路径、`%{LICENSE}`=MITNC、`rpm -ivh` native dep check、`rpm -V`、version E2+LLVM、doctor 0/0、manifest E2、SBOM 两路径一致 MITNC、`rpm -e` 零残留、用户文件保留；tar install/doctor/SBOM/new hello/uninstall 零残留；离线；C+2 资产；NOTE lanc run hello TCG 环境）→ **RHEL/Rocky 10+ 支持**。**Rocky 9.9（RHEL 9 等效；glibc 2.34）→ 不支持（真实兼容性边界，非 C+2 失败掩码）**：`bin/lanc` 需 **GLIBC_2.39**（weak not found）；bundled `llvm-as`/`clang` 经 libstdc++ 需 **GLIBC_2.38/2.36** not found；doctor 1 errors（LLVM 未找到）；tar install/uninstall 可完成、`lanc new hello` PASS；rpm 可安装/30 路径/MITNC（首测 `rpm -ivh` 失败系 overlay 残留 rpmdb 污染，清理后安装成功；非包缺陷）；静态 ELF 双证（lanc max GLIBC_2.39；llvm-as/clang 2.34+libstdc++ 2.38/2.36/GLIBCXX_3.4.30）→ **C/C+1/C+2 Linux full 构建于 Ubuntu 24.04（glibc 2.39）→ 需 glibc ≥2.39/≥2.38**。**用户已接受边界：RHEL/Rocky 10+ 支持、9 不支持并文档化**；建议文档/§18.8 注明最低 glibc 或另在旧 glibc 基础构建（不在本线改 dist/CI）；F-04/F-03/F-02 保持 OPEN（F-04 关闭口径=用户选“带限制关闭”，待 Lead/用户/P8 定；RHEL/Rocky 9 边界待入限制）；**用户 14:05 暂停：本轮 Rocky 10.3 收尾后暂停，不启动 H3 8h/29 FI/关闭/F-02 新任务**。
- **恢复轮（16:15 pause lifted；29 FI + F-04 关闭证据复核；不写 29/29 通过、P0 不 waiver）**：
  - **29 FI 执行计划+结果**：`verify-29fi-execution-plan-2026-12-23.{md,json}`（EXECUTED_VERIFY **15** / PARTIAL **11** / NEEDS_MAINLINE **2**（E01/E02 P0）/ NEEDS_DRILL **1**（C03）；不默认 waiver、P0 不 waiver）。**A 组 7/7 PASS**（`verify-fi-a-group-2026-12-23.{md,json}`）：A01 篡改 rpm→sums×2/strict exit2；A02 deb/tar 截断→sums×3+`dpkg-deb -x` exit2+`tar -tzf` exit2；A03 sums 篡改→strict exit2；A04 C+1 冒充 E2→strict 2 findings/audit-packages exit2；A05 基线 0/注入 sbom→18 findings/exit2；A06 条目 487/477/7 禁用 0；A07 审计先于 VM（C+2）。
  - **Linux clean VM 子集**（`verify-fi-linux-vm-2026-12-23.{md,json}` + raw；Ubuntu 24.04.5；`-nic none`；C+2 E2+C+1 基线；fresh overlay）：第一轮 49 PASS/4 FAIL 均脚本 bug（C04 路径/cwd；D01/4c 冲突路径）→ fix 轮修正；**B04 硬断电**（安装早期 ~2s 强杀 QEMU；重启 hp_file_count=0/无 manifest；--force/重装 rc0；E2+LLVM/doctor 0-0/卸载零残留/用户文件）；**B10/D02/E04** 工程 3 文件 sha 逐字节保留+回滚启动；**D03** 损坏 manifest 拒绝 exit1/--force 拒绝/恢复后卸载零残留；**C04/E03** 缺 LLVM→doctor rc1/4 errors（D4/D16）、--check rc0；**D04** 标记 1/1/1/0；**B09** 重复卸载/重装/零残留；**B08** 只读拒绝 PASS + 220MB loop 磁盘满 gap；**D01** 旧 tar 截断 fail-safe + payload 损坏 gap + 备份冲突 nothing changed。
  - **2 个真实 gap（交 Lead/P8；F-02 余项；非本线改 dist；非 P0 数据损坏；恢复实测可用）**：**FI-FIND-01**（`install.sh` 升级/回滚不校验 payload 完整性：0 字节旧 `bin/lanc` 仍 --force rc0 安装；随后 `lanc --version` 无输出 rc0〔bash ENOEXEC 回退〕、doctor rc0 → 静默损坏安装；有效包 --force 恢复）；**FI-FIND-02**（fresh 磁盘满留半装无 manifest；--uninstall/--force 拒绝并要求手工 rm；错误消息明确）。
  - **FI-B07 PASS**（`verify-fi-b07-rocky10-dnf-2026-12-23.{md,json}` + raw）：Rocky 10.3 SELinux **Enforcing**、dnf 4.20.0 离线本地 rpm `dnf install`/`dnf remove` rc0；E2+LLVM/doctor 0-0/SBOM 两路径/零残留/用户文件/AVC=0（RHEL 10 等效；Fedora dnf 未单独重跑）。
  - **F-04 带限制关闭证据复核**：`verify-f04-closure-evidence-review-2026-12-23.md`（对照 Lead `f04-closure-with-limitations-2026-12-23.md`，用户签核；证据存在/数字一致/限制逐项；**不代签**；待 independent 最终复核+Lead/用户落库；**不写 F-04 全过**；F-03 OPEN）；**注意**：关闭记录 §1.4 写“硬断电/磁盘满未做”，本轮 Linux FI 已做子集（早期硬断电/磁盘满/只读；含 2 gaps），Windows 侧仍待 Lead/用户——是否更新记录由 Lead/independent 定（本线不改 Lead 记录）。
  - **readiness c2**：REL-07 **MISSING→PARTIAL**；counts **EVIDENCE 4/PARTIAL 22/MISSING 0/ENV 4/BLOCKED 1/DEFECT 0**；release_gate_ready=false；C+2 冻结 E2、非 release-ready/未发布；F-04 带限制关闭待 independent/Lead；F-03/F-02/H3/29 FI/P0 OPEN；H3 8h 今晚 22:00 由 Lead 后台（verify 不启动）。
- **Lead 处置对齐（`c2ba40e0`；independent P9 `8c4550f3`；Lead 16:5x）**：**FI-FIND-01** → **阻断/P1-or-P0-candidate 待 independent（P10）定级**（不写“非 P0”轻放）；**FI-FIND-02** → **F-02**；**待修已登记（repair owner；用户已开修复 AI）**；**F-04 = CLOSED_WITH_LIMITATIONS**（用户签核 + independent P9 `8c4550f3`；非全过；限制 7 项保留；记录 §1.4 已更新为“Linux 子集已做（含 2 gaps）；Windows/物理/安装后期未做”）；**F-03 保持 OPEN**；IR-29/IR-30（P9 新，P2：D16/F-02 口径、RHEL/Rocky 9/glibc 文档）；C+2 非 release-ready/未发布。**verify 待命**：repair 修复交付后 clean VM 复测 FI-FIND-01/02（截断 payload 拒绝/恢复/无静默损坏；ENOSPC 半装清理/安全卸载）；Linux 安装后期中断补测（可选/排期）；C03 抓包窗口（排期）；Windows clean VM FI 批次（Lead/用户）；E01/E02 P0（主线/H3 22:00）；不改 C+2/归档；不默认 waiver；P0 不 waiver。
- **P8/Lead 收口（`dcc6f47f` / `8a3d4a39`；verify `33c65cbb` 已验收）**：P8：**IR-26/IR-27/IR-25 → CLOSED_BY_REVIEW**；**新增 IR-28 [P2] OPEN**（gate attempt1 `no_alloc_rejects_indirect_calls` flake；单跑过；根因未定位；CI/门观察）；**IR-08 FIXED_AWAITING_REVIEW（F-03 仍 OPEN）**；IR-06 OPEN（F-04 余项）；F-01 保持 CLOSED；**F-04/F-03/F-02/H3/29 FI/P0 OPEN**；F-04 不建议此时关闭。Lead `8a3d4a39`：**冻结 C+2 E2=`be292d70`**（源 F2b=`dee27428`；base C+1 E=`6881e9a3`；载体 `candidate-c2-be292d70`；C/C+1 保留）；**C+2 非 release-ready/未发布**；**F-04 严格口径，不书面豁免**；IR-27 CI 接入 clean-sdk smoke 为后续建议（C+2 后不改 CI）；**C+2 clean Linux VM 未跑→F-04 余项**（若排期另测；C+2 变更仅 Windows 打包+smoke；C+1 clean VM 59/0 覆盖 C+1 资产）。verify：readiness/audit 已加 `p8_update`/`lead_decision`；E2 CI/release jobs 13:46 后回填（小提交）；不写 C+2 release-ready/F-04 通过。

## 4. 未完成 / 停点 / 边界

- **未完成**：本地 WSL（未装）；本地 glibc VM/Fedora（镜像未下载）；Windows 本地 VM（ISO/许可）；Linux full 完整日志/skip 审计（无 gh/token，WSL 未就绪）；F-03 重建后 clean VM/升级/回滚/离线；F-04 回填；F-05 release.yml 挂接；F-02 余项；独立评审结论（不归本线）。
- **已做**：重启后环境审计；WHPX 实测（37.9s；串口正常；无回退）；P5 只读审计（F-03 未做写清）；Linux 第4跑事实+诊断建议；P5 追踪/事实索引更新。
- **边界**：VM≠真机；WHPX/TCG 探针 ≠ WSL/clean full/安装验收；Alpine=musl；`-nic none`=VM 层隔离（非物理 air-gap）；GHA runner=Azure VM；无 gh/token 不写 live CI；不宣称 Gate-L/Linux full/1.0/发布/真机通过；P0 GAP-03/07/25 不 waiver；IR 结论归 independent/Lead。

## 18. repair 481（task-20；post-C；C+1 候选）：Linux tar/deb/rpm 补 SBOM/许可 → verify 复审请求（2026-12-22 夜）

> 来源：Lead 夜间 **IR-22 选项①**；repair 只修子智能体（task-20）；**C=`b1d569b8` 已冻结、未动**；本修复仅在 post-C `dist/linux/*` + 文档；**C+1 载体/范围由 Lead 明早定**；**F-01/F-03/IR-22 保持 OPEN**。证据：`docs/l7/release-linux-sbom-2026-12-22.md`、`docs/l6/repair-481-linux-sbom-2026-12-22.md`。

- **修复摘要（待 C+1 真实构建后复审）**：`package-full.sh` 生成 `sbom.spdx.json` 并回填 `manifest.files`（tar 根）；`make-deb.py`/`make-rpm.py` fail-closed 校验 stage，并把 SBOM+LICENSE 落到 `/usr/lib/man-lang/` 与 `/usr/share/man-lang/`；格式与 Windows `dist/sbom.ps1` 逐字段一致（SPDX-2.3、`LicenseRef-MITNC-1.0`、host/commit/llvm、files=manifest−sbom、`DESCRIBES`+`CONTAINS`）；新增 `dist/linux/audit-packages.py`（只读审计 tar/deb/rpm/树/sums）。本地 TEMP 夹具验证（合成 commit）通过，见 repair-481；**真实 full/rpm 构建/真包 doctor 尚未跑（C+1 release）**。
- **V-481-1（F-03/F-06 复审；owner verify；C+1 后）**：C+1 一致集出后：① `install-verify-artifacts -ExpectCommit <C+1> -Strict`（同前）；② 在 Linux 宿主（或 WSL/GHA ubuntu；rpm 需 `rpm2cpio`+`cpio`）运行
  `python3 dist/linux/audit-packages.py --tar <tar> --deb <deb> --rpm <rpm> --sums SHA256SUMS-linux --expect-commit <C+1> --json <audit.json>`
  核对 tar/deb/rpm 内部 `sbom.spdx.json`/`LICENSE`/`manifest.json`（commit/llvm/bytes/sha、`LicenseRef-MITNC-1.0`、兼容拷贝一致）与 sums；③ 更新 `verify-f03-*`/EV-SBOM-LICENSE/readiness 到 C+1；rpm 无工具时如实记 limitation（**不写通过**）。
- **V-481-2（F-06 增强；owner verify）**：`scripts/install-verify-artifacts.ps1` 目前不读 tar/deb/rpm 内部（IR-22）；建议增加 Linux 包内审计（可调用/移植 `dist/linux/audit-packages.py` 逻辑），使 F-06 审计深度覆盖 Linux 内部；**repair 未改 scripts/**，是否采纳/如何接由 verify/Lead 定。
- **V-481-3（C 与 C+1 区分）**：C 的 Linux tar/deb 仍**无 SBOM**（冻结，不重建）；C 证据按 `verify-f03-candidate-c-full-audit`/`verify-sbom-license-audit` 记录限制；**不得把 C+1 的 Linux SBOM 回填成 C 的证据**；C+1 另建一致集/审计/EV/readiness。
- **给 independent（task-21/后续复评）**：IR-22 复审点 = Linux SBOM 落点/格式与 Windows 对齐（含 `-portable` 命名 quirk、creator 工具名）、C 与 C+1 区分、rpm 本地未读/真实 CI 自检证据、审计为 self-consistency（非构建来源/非 clean-VM）、F-01/F-03 关闭条件不变（F-04、F-02 余项、EV/readiness、独立/Lead 签核）；本修复**不代签**。
- **边界**：repair 未改 C/归档/B5/crates/CI/release.yml；未跑 cargo/check/QEMU/VM/真实 full 构建（WSL 夹具、TEMP 布局）；未发布/未宣告 C+1；C+1 载体/完整/发布/是否含 B5 归 Lead/用户。


### C03-RUNTIME-CAPTURE-2026-12-23（17:35 恢复后；verify）

- **C03 已执行（PASS 限定）**：`verify-c03-runtime-capture-2026-12-23.{md,json}` + raw + `verify-c03-static-audit-2026-12-23.json`；clean Ubuntu VM + user-net + QEMU filter-dump pcap + `ss` 1s 采样；install/upgrade/rollback/uninstall/lanc version/doctor/new/check 全 rc0；外部流量仅 Ubuntu OS 后台（snapd api.snapcraft.io、DNS、NTP ntp.ubuntu.com），已归因；ss 无 lanc/install 套接字、无非回环非监听；静态 install.sh 0 URL、lanc 0 URL、llvm-as 仅 llvm.org/github；**不宣称绝对零外连；非 P0**。
- 29 FI 计数更新：**EXECUTED_VERIFY 16 / PARTIAL 11 / NEEDS_MAINLINE 2 / NEEDS_DRILL 0**（仍不写 29/29）。
- 恢复状态：repair FI-FIND-01/02 修复 WIP（install.sh 改动+`docs/l6/repair-485-*`；未交付）→ 等交付后 clean VM 复测写 `verify-fi-fix-retest-*`；H3 今晚 22:00 Lead 后台（verify 不启动）；readiness 待 independent P10 定稿；Linux 后期中断可选；Windows 批次 Lead/用户；E01/E02 主线/H3。


### FI-FIX-RETEST-2026-12-23（verify clean VM；18:0x–18:11）

- **FI-FIND-01/02 复测：19/19 PASS**（`verify-fi-fix-retest-2026-12-23.{md,json}` + raw + run.sh）；repair-485 `install.sh` 快照 `38645def…`（未交付时复测；待交付 hash 确认）；离线 Ubuntu clean VM；真 220MB loop ENOSPC 自动清理无半装；旧安装器复现半装；`--uninstall --force`/`--clean-partial` 清理；损坏 payload 拒绝/旧安装完整/有效包回滚回归；corrupt manifest/非 root 拒绝；`--modify-path` marker 成对；零残留。
- **readiness c2 已按 P10 更新**：total **33**；EVIDENCE 4/PARTIAL 22/MISSING 0/ENV 4/BLOCKED 1/DEFECT **2**（REL-08 FI-FIND-01 P0/IR-31；REL-09 FI-FIND-02 P1/IR-32）；`scripts/verify-readiness-p10-overlay.py`；C+2 发布阻断/C+3 待定；不写 release-ready/29/29/F-04 全过；P0 不 waiver；L2。
- 待：repair 提交/交付 hash 确认；independent/Lead 复核 IR-31/32；C+3 决策/重建→P11；F-02/F-03；H3 22:00；Windows 批次；E01/E02。


### C3-E3-2026-12-23（C+3 候选 E3；verify）

- **D114**：C+3 = C+2 E2 `be292d70` + repair-485 `28cecbb6`（无 B5/crates/CI）；`install.sh` 第 10 个资产（`38645def…`；tar 不变；clean VM 用交付 installer）；10 项一致集；P11 交 independent；不写 release-ready/发布。
- **candidate-c3 分支**（`Man大文件\c3-worktree`；E2+repair-485；verify 建）：源 commit `3258dd67`（11 files；install.sh/smokes/docs/l6/l7/待修）；**E3 = `f989ef49`**（`docs/l9.5/candidate-c3-gate-2026-12-23.md`；manifest candidate=C+3；counts 注记；smoke logs）；已 push `origin/candidate-c3`；E2→E3 无 crates/CI/B5；base gate 1749/0/6、tests 1753/ignored 6 不变；**E3=release head**。
- verify 独立重跑 repair-485 smokes（WSL）：install-smoke **57 PASS ALL PASS**、upgrade-smoke **70 PASS ALL PASS**（`verify-c3-smoke-*.txt`）。
- 待：Lead/repair/用户触发 `candidate-c3` release（9 项）→ post-process 第 10 项 install.sh + 10 项 sums/provenance + 归档 `candidate-c3-<E3>`；verify 下载 10 项 → Strict `-ExpectCommit f989ef49`/audit-packages/clean-SDK/WSL rpm → clean VM（C+3 tar + 交付 install.sh；FI-FIND 19/19 主链/回归）→ readiness/证据 → independent P11。**不写 29/29/F-04 全过/C+2/C+3 release-ready/发布；P0 不 waiver；L2**。


### E01-E02-B5R25-2026-12-23（29FI 回填；verify 复核）

- **B5-R25 `b7ed0596`**：E01 候选 E2 证据重生成（conformance ok 15/0/0；108+118=226；target_runs=15；H2 8/12/6/5；probes 8/0；grammar 5/0；elf_repro equal）→ **verify 复核 EXECUTED_VERIFY**；E02（cargo 1747/0/6；H1 120；H2 30；fuzz smoke 2000/1000/500）→ **PARTIAL（H3 8h 22:00 待）**；**29FI 17/12/0/0**；不写 29/29；B5 不入 C+2/C+3；P10/P11 定最终。
- C+3 E3 `f989ef49` 已 push；等 `workflow_dispatch` ref=candidate-c3（9 项）→ 第 10 项/post-process/归档；**push run 51306861276 main@28cecbb6（含 B5）已 success → dev-latest 非 C+3，不使用**；工具干跑/checker/runbook 就绪。


### F02-LATE-STAGE-2026-12-23（Linux 安装后期硬中断；verify）

- 29FI/F-02 余项（Linux 后期中断）：clean VM + C+2 tar + 交付 install.sh `38645def…`；安装启动后 overlay +569MB（17.5s，复制后期）硬杀 QEMU；重启后未观察到半装（bin/lib/manifest 无）；plain uninstall rc0（no-op）、`--clean-partial` rc0、有效安装/卸载 rc0、用户文件保留、零残留。**限定**：硬杀可能丢未回写缓存→未复现半装；半装清理由 ENOSPC D1–D5/fixtures 覆盖；非 C+3 资产复测；不写 F-04 全过/F-03 关闭/C+2 release-ready/29 全过；P0 不 waiver；L2。证据 `verify-f02-late-stage-interruption-2026-12-23.{md,json,raw,run.py}`。
- C+3 阻塞：`repair-487/488` 已备 post-process 脚本/请求；**release 触发+第 10 项上传需 GitHub token（Lead/verify/repair 均无 gh/token；待 user）**；若阻塞→D114 备选本地重打+归档需 Lead/用户显式授权（不静默换，P11 声明无真实 CI run）；push runs main@fa51d4a8 等均为 B5 主线、非 C+3。


### E4-GATE-2026-12-23（E4 CI 绿；verify）

- **E4=`9b504a93`**（`candidate-c3`；父 E3 `f989ef49`；E3 作废）；E3→E4 仅 `checks.rs` +82/−11（93 行 test-only 夹具；无 B5 产品/其他 crates/CI）；E2→E4 17 文件；install.sh=`38645def…` 未变。
- **E4 CI run `51314533415` success**（event=push；branch candidate-c3；head 9b504a93；badge `ci - passing`；run/job 页 completed/success；ubuntu-latest/arm success；windows/linux-full completed；API 403 期间以 HTML+badge 核对）。本地：install 5/0；full checks run1 383/1（IR-28 flake `no_alloc_rejects_indirect_calls`；单跑过）→ run2 **384/0/1**；fmt rc0；checks bin 385/1（=E2 counts）；workspace base E2 1753/6/1747/1749（不写 1771；不假定 CI 计数，差异以 CI 为准）。
- **D116**：E4 绿 → repair 本地重打 6 包+install.sh 第 10 项+10 项 sums/local provenance → 归档 `candidate-c3-9b504a93`（或 token→GHA dispatch E4；两路径不混用）；verify 10 项/Strict `-ExpectCommit 9b504a93`/audit/clean-SDK/WSL rpm/clean VM（E4 tar+交付 installer；D4 先放 user-keep）→ readiness → P11；**E3 不用；不加 E5；不写 release-ready/29/29/F-04 全过/发布；P0 不 waiver；L2**。证据 `candidate-c3-e4-gate-2026-12-23.{md,json}`。


### C3-FULL-2026-12-23（C+3/E4 10 项审计 + clean VM 19/19 + readiness c3；verify）

- **交付面**：`Man大文件\candidate-c3-9b504a93`（D116 本地重打；10 项；非 GHA；`run_id=local`；未上传 dev-latest）；install.sh `38645def…`（第 10 项；tar 不含）；tar `dc6e629c…`（manifest.commit=E4）；sums 6/4 行；local-build provenance（assets=9/items_total=10/sums_ok/unlisted=0/is_signed=false/is_release=false/installer=38645def）。
- **审计**：10 项一致集 PASS 14/0；Strict `-ExpectCommit 9b504a93` OK/0（unlisted 仅 provenance）；audit-packages OK/0（3 包 commit=E4；sums 4 行含 install.sh）；WSL rpm 23/0/0；clean-SDK inventory PASS（477/464/454/uuid9/28-28）＋RunHello（env 代理）PASS；repair inno-smoke -Full ALL PASS（repair-491）。
- **clean VM（E4 tar + 交付 install.sh；离线）**：**19/19 PASS**（`verify-c3-clean-vm-2026-12-23.{md,json,raw,run.sh}`）；A fresh E4/doctor；FI-FIND-01 损坏拒绝/旧安装完整/有效 C+2↔C+3 升级回滚；FI-FIND-02 真 220MB ENOSPC 无半装/旧半装基线/plain 拒绝/force/clean-partial；**D4 user-keep 闭环（loop 写满前放置 → keep-me）**；corrupt manifest/非 root 拒绝；`--modify-path` 成对；零残留。
- **readiness c3**（`verify-release-readiness-2026-12-23-c3.{md,json}`；`scripts/verify-c3-readiness.py`）：33 checks；**EVIDENCE 4/PARTIAL 24/MISSING 0/ENV 4/BLOCKED 1/NOT_RUN 0/DEFECT 0**；REL-08/09 → PARTIAL（C+3 已修+复测；IR-31/32 OPEN→P11；C+2 保留 DEFECT 2）；release_gate_ready=false；C+3 非 release-ready/未发布；C+2 readiness 保留 DEFECT 2；**29FI 17/12/0/0**；E01 EXECUTED/E02 PARTIAL（H3 22:00）；C03 限定 PASS；F-04 不变/F-03/F-02 OPEN；IR-30 closed/IR-29 open/IR-34 P2 候选。
- **P11 交 independent**：E4 范围/10 项/local-build 声明/两 hash/IR-31/32/IR-34/C+2 保留/残余限制；**不写 release-ready/发布/29/29/F-04 全过/IR 闭合**；P0 不 waiver；L2。

### IR36-RECHECK-2026-12-23（IR-36 还原复核 + A01/A02 复跑 + 更正 + IR-37；verify）

- Lead IR-36 根因/还原（`ir36-c2-archive-restore-2026-12-23.md`；D118）：C+2 归档/audit/fixtures a01/a02 `SHA256SUMS` 被 repair-487 干跑硬链写为 592B/6 行（18:23:25），20:07 还原 514B/5 行 `88ff6f05…` 并解链；`C:\tmp\c3sim2`/`c3sim-archive` 删除；592B 存证。verify **未写** C+2 归档/fixtures（18:20 干跑 temp 副本）。
- **verify 复核**：C+2 ARCHIVE-SHA256 9/9 bad=0；Strict `-ExpectCommit be292d70` OK/0；sums 5/5+3/3；provenance sums_ok；hardlink 各仅自身；fixtures a01/a02=514B/88ff；**副本复跑 A01/A02 检测成立**（A01 Strict exit2/f3；A02 Strict exit2/f4；dpkg-deb rc2；tar rc2；rpm -K DIGESTS NOT OK）。
- **更正**：“C+2 归档未动/未改”在 18:23–20:07 区间不实；C+2 其余文件/C+1/C 未变；**C+3 不受影响**；C+2 归档/fixtures 后续只读；临时 sim 禁硬链。
- **IR-37**：clean-vm JSON candidate/trigger→E4 9b504a93（保留原值）；readiness c3/c2 c3_progress→E4/local（E3 作废/历史保留）；runbook E3→作废/E4；E4 gate/full-audit/readiness/P5/29FI 补 IR-36/P11 注；**readiness c3 4/24/0/4/1/0 不变**；C+2 readiness DEFECT 2 + IR-36 注。
- **P11**（`b831db43`）：C+3 复核通过；IR-31/32/33/34 CLOSED_BY_REVIEW；IR-35 OPEN；IR-36 已还原+复核；IR-37 已更正；C+3 未冻结/未 release-ready/未发布（冻结待 IR-37/P12；发布由用户）；P12 待。证据 `verify-ir36-c2-archive-recheck-2026-12-23.{md,json}`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`。

### WINFIC3-2026-12-23（Windows clean Win11 FI / C+3 资产复测——verify 复核 + 29FI/readiness 归并）

- Lead `61876013`（D119；`winfi-c3-windows-2026-12-23.md` + result/extra JSON + logs；raw `C:\ManVM\winfi-c3*`）：Win11 LTSC 26100 同一 VM 清理 baseline（非全新快照；在线未抓包）；**C+3 full PASS**（E4/LLVM 23.1.7；doctor 0/0；hello 0）；**portable PASS**（slim 预期 doctor 1/3）；**Inno C+2→C+3→C+2→C+3 升级/回滚 exit0**（C2/C3/C2/C3；doctor 0/0）；**B05/B08（文件占位 exit4 无半装；非真磁盘满/ACL）/B09（缺失→重装修复）/D03（安全卸载+损坏 manifest 未告警观察）/D04 PASS（限定）**；B01（silent PASS；交互 UAC 未自动化）/B02/B03（同版本 C+2↔C+3；0.1.0↔0.1.1 未跑）/E03（缺 LLVM/slim；DLL/CRT/入口未注入）**PARTIAL**；**D01/B04 未跑**；B10 未复跑。
- **verify 复核**（`verify-winfi-c3-review-2026-12-23.{md,json}`；只读 raw，未重跑 Win11）：raw 与 Lead 声明一致；**29FI 归并 B05/B08/B09/D03/D04 → EXECUTED_VERIFY → 22/7/0/0**（B01/B02/B03/B04/D01/E03/E02 仍 PARTIAL）；**不写 29/29**；**readiness c3 4/24/0/4/1/0 不变**（REL-07 PARTIAL）；**IR-35 仍 OPEN**（非 GHA/本地重打、musl/C+2 LLVM、Rocky/RHEL/Fedora 未复测、非全新快照/在线未抓包、版本夹具/D01/B04/E03 注入）；F-04/F-03/F-02 不因此关闭。
- **P12 `7cb9debe`**：IR-36/IR-37 CLOSED_BY_REVIEW；IR-35 OPEN；**D119：C+3 冻结为候选**（E4/归档 candidate-c3-9b504a93；D116 本地重打/run_id=local/未上 dev-latest/无签名；**非 release-ready/未发布；发布由用户；当前不建议发布**）；C+2 保留 DEFECT 2 + IR-36 注；P0 不 waiver；L2；H3 22:00。

### P13-IR38-2026-12-23（P13 f8811bdb + IR-38；verify）

- **P13**（`independent-review-p13-c3-freeze-winfi-2026-12-23.md`；`f8811bdb`）：C+3 冻结（D119）核实成立；Windows clean Win11 FI 审阅通过（限定）；**IR-38 [P2] OPEN**（D03：损坏 `install-manifest.json` 后 `--version`/`doctor` 仍 rc0、0/0 未告警；Inno 卸载安全；非 P0/P1；建议 verify Linux/C+3 clean VM 复现）；**IR-35 保持 OPEN**；P11 FI 闭合/C+3 冻结不变；housekeeping 交 Lead。
- **verify 归并已做**（`winfi review` + `29FI 22/7/0/0` + readiness c3 4/24/0/4/1/0 不变；C+2 DEFECT 2 + IR-36 注）；**IR-38 已记入 D03/readiness/P5**；**下一：Linux/C+3 clean VM 复现 D03（version/doctor/--uninstall/升级）**；不写全过/29-29/发布；P0 不 waiver；L2。

### D121-FREEZE（用户发布冻结；2026-12-23）

- **D121**（19 §4.44）：整个 Man 语言设计彻底完成前**不发布**（不发正式/pre-release/候选包；**不上传 C+3 到 dev-latest/GitHub Releases**；不对外宣告可用）；**C+3 仅内部冻结候选**；dev-latest 仅内部开发产物（是否停更待确认）；**不因发布冻结停止收口**；发布解除需完成+用户同意；P0 不 waiver；L2。verify readiness/29FI/winfi review/P5 已注；C+2 保留 DEFECT 2；IR-35/IR-38 OPEN；H3 22:00 待。

### D124-RELEASE-STOP（最终口径：只停 GitHub Release；2026-12-23）

- **D124**（承 D121→D122→D123；19 §4.47）：**只停 GitHub Release**；其他 GitHub 正常上传（源码/提交/CI/Actions artifacts 等）；不建/不更新 dev-latest、pre-release、正式、Release Assets；主线/CI 停 release.yml Release publish（Lead 不改 CI/无 token；停用前勿 push main）；内部测试包仅本地；C+3 仅内部冻结候选；已有 dev-latest=R27 历史不新增、不删/不私有化（未要求）；正式发布待全清单+全测试+用户同意；收口继续；P0 不 waiver；L2。verify readiness/29FI/winfi review/P5 已注（D124 覆盖 D121 的“dev-latest 是否停更待确认”）。

### IR38-LINUX-D03（IR-38 Linux/C+3 复现 + D125/D126；2026-12-23 20:4x）

- `verify-ir38-linux-d03-repro-2026-12-23.{md,json,raw,run.sh}`：clean Ubuntu 24.04.5（离线；E4 tar+交付 install.sh）；损坏已装 `install-manifest.json` 后 `--version`/`doctor` 均 **rc0/0/0 不告警**（与 Windows 一致→跨平台确认）；plain `--uninstall`/C+2 `--force`/E4 `--force` 重装均 **fail-closed rc1**（`refusing to guess or delete anything`；提示手工删除路径；无静默删除/半删）；Windows Inno 卸载安全；**IR-38 仍 OPEN**（P2；建议 doctor 告警/诊断码+可行动恢复；不阻断冻结/FI 闭合）；29FI D03 已 EXECUTED_VERIFY（22/7/0/0）；**D125/D126**：设计清单写入“彻底弄完前不上传 Release 包”；release.yml 已停（`56b9f52b`：push 移除/上传 if:false/contents:read）；其他 GitHub 正常；内部包仅本地；用户删已上传 Releases；dev-latest=R27 历史不新增；正式发布再恢复；不写全过/发布；P0 不 waiver；L2。

### H3-OVERNIGHT-2026-12-24（H3 8h 复核；E02/IR-24/29FI；task-22）

- **证据**：`h3-soak-night-c2-2026-12-23.json` 19,905,568B SHA **`8d71f211…`**；`h3-overnight-c2.log.txt` 606,149B SHA **`30aa0fcb…`**；SHA256SUMS 5/5；归档 `Man大文件\h3-2026-12-23\`（20MB 不入库）。
- **核对**：schema `man-h3-soak/1`；22:02:07.908→06:02:10.986；28803.08s；**5639/5639/0**；iter exit 全 0；5 指标预算内；**200-deep exit=1 为 stress_h3 允许的 0|1（非失败）**；日志（去 NUL）5639 ok=True、0 fail/OVER-BUDGET/panic、H3 SOAK PASSED、H3_EXIT=0；worktree `be292d70` clean；22:00/22:01 失败→22:02:06 重启（D136）；B6 29 提交并发→非静默基准/非性能结论；C+2 E2（非 C+3/E4 重跑）。
- **建议（待 independent P15/Lead）**：**E02 → EXECUTED_VERIFY**；**IR-24 → CLOSED_BY_REVIEW（带残余限制）**；**29FI 23 EXECUTED_VERIFY/6 PARTIAL/0/0（非 29/29）**；readiness c3 4/24/0/4/1/0 不变；**H3 不关 IR-29**；IR-28/35/38/39 OPEN；C+3 内部冻结/不发布；P0 不 waiver；L2。

### TASK24-C03-E03-WINDOW（C03 C+3 抓包 / E03-Linux / Windows round2 窗口就绪；2026-12-24）

- **C03 C+3**（`verify-c03-c3-capture-2026-12-24.*`；pcap 归档 `Man大文件\c03-2026-12-24\`）：pcap 142 包；pre-arm 119（OS boot/settle：DHCP/DNS snapd+changelogs+NTP/HTTPS Canonical）；静默 23 包=IPv6 NTP/DNS（ntp.ubuntu.com）；**IPv4=0；IPv4 egress-deny+LOG 生效（EGRESS 0 尝试）**；**IPv6 未阻断**→不写绝对零外连；无 lanc/安装器外连；`new/--check` rc0；`--run` clean VM 缺 crtbeginS.o/-lgcc（环境限制）；C03 仍 EXECUTED_VERIFY（限定）。
- **E03-Linux**（`verify-e03-linux-entry-llvm-2026-12-24.*`）：入口损坏 rc127；缺 clang→doctor rc1/2 errors+build 可行动；缺 ld.lld→build rc1；缺 LLVM→version `LLVM 未找到`+doctor rc1/4 errors+build rc1；恢复/卸载零残留；**E03 仍 PARTIAL**（Windows 待窗口）。
- **Windows round2 夹具/runbook/脚本 ready**：`Man大文件\winfi-round2-2026-12-24\`（**0.1.1 verify-only `9856abc1…`**；C3/C2/C2-CORRUPT/full/portable；SHA256SUMS/README）；`scripts/verify-winfi-round2.ps1`（B02/B03/B04/D01/E03-Windows 自动；B01 `-CollectB01`）+`run-winfi-round2.cmd`+`verify-winfi-round2-runbook-2026-12-24.md`；**待 Lead/用户 Win11 窗口（约 3–6min+B01 手工）**；0.1.1 同 E4 payload 仅版本号、不进 C+3/不发布。
- **F-03/F-02**（`verify-f02-f03-remaining-2026-12-24.md`）：仍 OPEN，不擅自关；29FI 23/6/0/0（不写 29/29）；C+3 内部冻结/不发布；P0 不 waiver；L2。

### WINFIR2-RUN1-REVIEW（Windows round2 run1 raw 复核；2026-12-24 07:5x）

- raw：`C:\ManVM\winfi-round2\winfi-round2-result.json`（86KB）+ log → 副本 `verify-winfi-round2-run1-raw.json`；**复核 `verify-winfi-round2-raw-review-2026-12-24.{md,json}`；不按通过归并**。
- **有效**：B02（manifest 0.1.0→0.1.1）、B03（→0.1.0）、B04（强杀→半装 LLVM 缺/doctor 4 errors→重装恢复）、D01（损坏 C2 exit1 安全/缺失无操作/合法 C2 回滚 be292d70/C3 升级）、E03 入口不可执行（Start 异常）、DLL=0（static CRT）、缺 clang/LLVM→doctor D6/D4/D5/D16 检出。
- **脚本缺陷**：uninstaller 异步未等待→B03/B04 假残留；竞态→D01 起 unins=false/uninstall ran=false（待 v2 确认，不判产品）；`Invoke-Cmd` 无 WorkingDirectory→E03B build=null、E03C/C2/D/E/F `hello 已存在`（构建注入未验证）；E03A -998=预期不可执行。**env.admin=true→B01 非管理员/UAC 待手工**。
- **v2 修正** `scripts/verify-winfi-round2.ps1`（parse OK；夹具目录同步）：WorkingDirectory/uninstaller 轮询/Clean-Baseline/E03 baseline build/doctor fails/hello 清理。**待 v2 重跑 + B01 手工**；29FI 23/6/0/0、readiness 4/24/0/4/1/0 不变；E03 仍 PARTIAL；不写 29/29；F-03/F-02 不关；L2。

### C03-V2（C+3 全协议 egress-deny/LOG+正控；2026-12-24 08:0x）

- `verify-c03-c3-capture-v2-2026-12-24.{md,json,raw}`；pcap 归档 `c03v2.pcap`（SHA `fe7564cd…`）。IPv4+IPv6 LOG 在 DROP 前；正控 UDP 1.1.1.1:123/2620:2d:4000:1::3f:123 → EPERM + EGRESS4/EGRESS6 各 1；pcap 116（pre-arm 115 OS 后台；post-arm 1 链路本地多播）；armed 窗口 OS DNS/NTP 尝试 235（DNS4 117/DNS6 108/NTP 8）被拦归因；无 443/80/产品尝试；install/version/doctor/new/check rc0；卸载零残留；**v1 LOG 顺序错→EGRESS 0 作废（pcap 保留）**；不写绝对零外连；C03 仍 EXECUTED_VERIFY（限定）；29FI 23/6；P0 不 waiver；L2。

### WINFIR2-V2-B01（B01 手工 + v2 重跑归并；2026-12-24 08:4x）

- **B01 → EXECUTED_VERIFY（限定）**：手工非管理员（env.admin=false）/当前用户/**未弹 UAC**（用户观察）；E4/LLVM 23.1.7/doctor 0/0/manifest 0.1.0/menu3/reg/path1；hello/--run rc0（用户观察）；raw `verify-winfi-round2-b01-raw.json`（SHA `72fc5541…`）。
- **v2（EXIT=0；admin=true；6/6 SHA；raw SHA `c9f51686…`）**：B02/B03（manifest 0.1.0→0.1.1→0.1.0；B03 卸载 exit0/1s/全清）→EXECUTED；D01（损坏/缺失/合法 C2→be292d70/C3；卸载全清）→EXECUTED；**B04 未通过/缺陷候选**：中断 unins=True→重装 rc0 完整→**卸载 exit=1/90s/全残留**；D01_clean 再卸 exit=1；fresh 正常→非脚本/环境；待 `scripts/verify-winfi-b04-repro.ps1` 根因/定级（不轻放；P0 不 waiver）；E03 覆盖补齐仍 PARTIAL（baseline rc0；A/B/C2/D/F 检出；C ld.lld N/A；E ucrt 未触发；DLL N/A）。
- **29FI 27/2/0/0**（余 B04/E03；**不写 29/29**）；readiness 4/24/0/4/1/0 不变；F-02/F-03 仍 OPEN；C+3 冻结/不发布；L2。
- 复核 `verify-winfi-round2-v2-review-2026-12-24.{md,json}`；B04 repro 待 Lead/用户；independent P19c。

### B04-P19C-CORRECTION（B04 归因更正 + repro v2；2026-12-24 09:0x）

- **P19c `9cb4c11f` / D150 更正**：B04 中断遗留**陈旧 unins000**；重装**新建 unins001/注册表→unins001**（双卸载器）；v2 脚本/旧 repro 硬编码 `unins000`→跑的是陈旧路径（exit1/90s/残留）；`D01_clean` 非 fresh；**真实用户路径（注册表 unins001/开始菜单）未测**；**不写"重装未修复/产品卸载失败"**。
- 真实异常=中断遗留部分 uninstaller+重装未清理陈旧 unins000（双卸载器/恢复清理不完整）；**FI-FIND-05 候选 P2（真实路径失败或残留 unins*→P1；P0 不成立）；IR-41 [P2] 候选 OPEN（P19c 登记；Lead D150）**；**B04 保持 PARTIAL+候选、不关闭**；29FI 27/2、readiness 4/24 不变；v21 41/OPEN 8（P0 3；P2 5）；F-03/F-02 OPEN；不写 29/29；P0 不 waiver；L2。
- **repro v2** `scripts/verify-winfi-b04-repro.ps1`：枚举 `unins*`；注册表 `UninstallString`/开始菜单快捷方式；陈旧对照；真实路径 unins001/开始菜单各卸一次；记录残留；**待 Lead/用户（clean guest；约 3–4min）→ P19d**。旧 repro 仅陈旧路径对照。

### B04-REPRO-V3（repro v2 挂起复盘 + v3；2026-12-24 09:2x）

- **v2 挂起**：PSDirect 08:45:39 打开、08:45:43 cleanup+复制；之后 >13min 无结果；无卸载弹窗；guest shell 卡住；主机无结果；helper 日志仅到 copied（328B）。**高置信卡在 `Run-StartMenuUninstall`**（`Start-Process .lnk -PassThru` 启动交互卸载器，无 `/VERYSILENT`；不可见/模态）+ **end-only 输出无进度** + helper 无外部超时；因无 partial 无法证明具体行；旧 v1 repro 被 v2 清理停掉（无结果；陈旧路径对照用 v2 raw）。
- **v3**（`scripts/verify-winfi-b04-repro.ps1`；schema v3；PS parse OK）：不执行 `.lnk`/UI（读快捷方式 target，`/VERYSILENT`；`interactive_click=false`）；硬超时+Kill（stale 8s/卸载 25s/安装 90s）；**增量 `progress.log`+`.partial.json`**；启动自动清残留；`MaxSeconds=280`；A=late-kill→重装→陈旧 unins000 对照→注册表 unins001；B=late-kill→重装→开始菜单快捷方式 target（silent）；记录 residual/unins*。
- **待**：用户重启 VM→guest 控制台/带超时 PSDirect 跑 v3（约 2–3min）→回传 `b04-repro/`（progress/partial/final/unins-*.log）→**P19d 定级**（干净→P2；失败/残留 unins*→P1）；B04 保持 PARTIAL+候选；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN；不写 29/29；P0 不 waiver；L2。

### B04-REPRO-PARTIAL-V31（v2 实际卡点=hash 锁 + partial 证据 + v3.1；2026-12-24 09:3x）

- **实际卡点不是 .lnk**：partial 日志（`C:\ManVM\winfi-b04-repro-partial\`；归档 `Man大文件\winfi-round2-2026-12-24\b04-repro-v2-partial\`；`b04-repro-v2.log` 4,922B SHA `b9d21cbd…`）显示 `[B] reinstall C3` 后 `Get-UninsFiles` 对锁定 `unins001.dat` `Get-FileHash` → null → terminating error（08:48:21→08:51:40）；end-only 无进度。
- **partial 证据（重要）**：fresh clean（exit0/1s/全清）；A stale unins000 exit1 全残留；**A 注册表真实路径 unins001 exit0/waited=90s 但残留 `unins000.dat,unins000.exe` + prefix**（uninser log: Removed all? Yes；目录删除失败 145 因陈旧 unins000*）→ **满足 P19c 的 P1 条件（真实卸载后残留 unins*；P1 证据候选，最终 P19d/Lead/independent）**；B（Start Menu）未执行。
- **v3.1**（`scripts/verify-winfi-b04-repro.ps1`；PS parse OK）：安全 `Get-FileSha`（重试/FileShare.ReadWrite/失败记 null+locked/永不 throw）；Get-UninsFiles/Get-Residual/Snap/清理不抛；重装前 Kill+等待+失败重试；其余同 v3（不执行 `.lnk`/UI；硬超时；增量 progress/partial；自动清理；预算 280s）；**待跑→P19d**。
- B04 保持 PARTIAL+候选（不关闭）；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN；不写 29/29；P0 不 waiver；L2。

### B04-V31-HANG-V4（v3.1 挂起复盘 + v4 分段短版；2026-12-24 12:2x）

- **v3.1 挂起**：09:05:41 `uninstall[fresh] done` 后停（partial phase=fresh_install；11,537B）；停点=Run-RegistryUninstall return→Save-State→Scenario A 之间；console.err 0B；根因未定案；fresh 安装/卸载 clean 有效；partial 归档 `b04-repro-v31-partial/`。
- **v4** `scripts/verify-winfi-b04-repro.ps1`：Mode A（陈旧 unins000 对照→注册表 unins001）/ Mode B（开始菜单快捷方式 target silent）；各约 60–90s；无 fresh 对照；无 log_tail/大状态；每步+Save 前后日志；安全 hash；硬超时+Kill；预算 120s；自动清理；待重启 VM/guest 控制台跑→**P19d**。
- P19d 定级：A registry 已有 unins000* 残留（P1 条件证据）；v4 复核 A/B；真实路径失败或残留 unins*→**P1**；P0 不成立；B04 保持 PARTIAL+候选、不关闭；FI-FIND-05/IR-41 待 P19d；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN；不写 29/29；P0 不 waiver；L2。

### B04-V4-P1（v4 A/B 确证 P1 条件；2026-12-24 12:4x）

- **raw** `C:\ManVM\winfi-b04-repro-v4\final\`（归档 `Man大文件\winfi-round2-2026-12-24\b04-repro-v4\final\`；docs `verify-winfi-b04-repro-v4-result-A/B.json` + `-progress-A/B.txt`）：A 33s、B 25s、**无挂起**；env.admin=true。
- **A**：中断（unins000.dat/.exe）→重装（unins000+unins001；注册表→unins001）→陈旧 unins000 exit1/8s/全残留→**注册表真实 unins001 exit0/20s**；reg/menu/PATH 清；**残留 unins000.dat(0B, sha e3b0c442…)+unins000.exe(4,452,610B, sha 53bc37b9…)+prefix**；Inno 145×3/`Removed all? Yes`。
- **B**：中断→重装→**开始菜单快捷方式 target=unins001**（interactive_click=false，/VERYSILENT）→**exit0/20s**；同样残留 unins000.dat(0B)+unins000.exe(4,452,610B)+prefix；cleanup 后 final 全清。
- **结论**：A/B 两条真实用户路径均 **exit0 但残留陈旧 unins000* + prefix → D61 零残留违反 → P1 条件确证**；fresh clean；stale unins000 exit1；**FI-FIND-05 = P1；IR-41 = P1 OPEN（不关闭）**；**P0 不成立**（应用可用/无数据丢失/安全/启动阻断；卸载 exit0；reg/menu/PATH 清）；**B04 保持 PARTIAL+候选**；不写"产品卸载失败/重装未修复"（unins001 真实卸载成功；问题=中断遗留陈旧 unins000* 未在重装/恢复时清理/双卸载器/恢复清理不完整）；**repair task-36** 修复；P19e 待 verify+independent；29FI 27/2、readiness 4/24 不变；不写 29/29；F-03/F-02 OPEN；P0 不 waiver；L2。

### IR42-R20-VERIFY（R-12 → IR-42 [P0]；R20 CI/回填暂缓 + R21 快照；2026-12-24 13:0x）

- **R20 CI/回填核对**：R20 `ff6bc1b3` 门 976.5s/1794；**无 R20 backfill**（仅 R19 回填 70f38784）；manifest/HANDOFF/D159 均“R20 CI 待回填/暂缓”→ **R20 不计 clean 收口；不得写 clean/no-defect；若回填须标 IR-42 [P0]**；R21 hotfix 优先；GAP-03/GL-11c OPEN；P0 不 waiver。
- **R-12/IR-42**（P20 `a78dbcee`）：同函数先 Vec 元素借用 + R18 字段到字段 Vec：旧 a3 FP + **新 b3 接受 exit0（unsound FN）**；R20 回归高置信（R19 vs R20 重建/二分待主线）。
- **verify 快照（补充；非验收）**：R20 二进制 11:53 已被 12:26:41 R21 WIP 覆盖；verify 复制 P20 11 用例（`scripts/verify-r12-cases/`）→ 当前 WIP 二进制 12:26:41（sha `43c2706a…`；check.rs +45 未提交）**11/11 符合正确语义**（FP K/B→Allow；FN P2/P4/P7/P11→Reject b3；P6/P10 Reject；C/E/F Allow）——**临时观察，非验收**；待 R21 提交+正式回归测试+门/CI+independent。
- **复跑脚本** `scripts/verify-r12-ir42-repro.ps1 -Lanc <R21 构建> -Label R21`；证据 `verify-r12-ir42-r20-2026-12-24.{md,json}`、`verify-r12-ir42-r21-wip-2026-12-24.{json,raw.txt}`。
- **B04/task-36**：inno.iss +10（`unins???.exe/.dat` 清理陈旧；repair 496）未提交；B04 PARTIAL；IR-41 P1 不关；P20b 待；C+3 不含 R20 不受影响（sums 未变）；29FI 27/2；readiness 4/24；v24 42/OPEN 9（P0 4）；F-03/F-02 OPEN；不写 29/29；L2。

### R21-IR42-P20B（R21 验收 + B04 repair-496/P20b；2026-12-24 13:4x）

- **R21 `4c6c80c2`**：门 805.9s/1795/0/6/146+QEMU 8/8；borrow 63（R20 +1、R21 +1；新 `same_fn_vec_borrow_then_field_vec_move` 4 子例；R20 测试保留）；R21 CI/回填待；R20 CI run 51507322840 success 但 HOLD/不 backfill/不 clean。
- **verify R21 构建 12:29:00（sha `5538864a…`；非 12:26 WIP）11/11 正确**：FP K/B→Allow；FN P2/P4/P7/P11→Reject（b3）；P6/P10 Reject；C/E/F Allow；**正式验收证据**（`verify-r12-ir42-r21-2026-12-24.{json,raw.txt}`；`verify-r21-ir42-2026-12-24.*`）。
- **归因冲突未定案**：P20 判 R20 回归 vs R21 分诊非 R20（R5 非入口块 vec_push + R18 依赖 + R1 静态回退）；R21 机制自洽但无 R19/R20 构建/二分实证；P20 为相关性推断；待 **independent P21**；IR-42 仍 OPEN；GAP-03/GL-11c OPEN；R20 HOLD；C+3 不受影响。
- **B04 repair-496**：`89e7dfbe`/`4c014919`（`[InstallDelete]`+`[UninstallDelete]` unins???.exe/.dat）；smoke **31 ALL PASS**；full TEMP `feb2fe1d…` 91,348,943B A/B/fresh 零残留；基线 F2P；证据已审。**P20b 待干净 VM**：`scripts/verify-winfi-b04-p20b.ps1`（Fresh/A/B/L；重装单一 `unins000`、reg/菜单 target=`unins000.exe`、卸载 exit0、prefix/unins/menu/reg/path 全清；双卸载器或残留=FAIL）；归档 `Man大文件/winfi-round2-2026-12-24/b04-p20b/`；需 Lead/用户 VM；B04 保持 PARTIAL；IR-41 P1 不关闭；C+3 不动。
- 29FI 27/2；readiness 4/24；v24 42/OPEN 9（P0 4）；F-03/F-02 OPEN；不写 29/29/全过/发布；P0 不 waiver；L2。

### P21-IR42（P21 定论非 R20；IR-42 仍 OPEN；2026-12-24 13:2x）

- **P21 `60cdf009`**：IR-42 **非 R20 回归**（R5 `c318feaa` 非入口块 vec_push + R1 `4eec1911` 静态回退既有；R18 依赖；R18/R19/R20 受影响；R20 非引入者）；**P20 “R20 回归高置信”撤回**；R21 修复验证 **verify 11/11 + P21 24/24**；门 805.9s/1795/borrow 63。
- **IR-42 仍 OPEN**：待 R21 CI run `51512273795` 完成/回填（verify API 13:02 `in_progress`；git 无 R21 backfill）、docs R-12 更正（task-42；manifest ir42 title 仍旧）、R18/R19 复现确认或代码链接受（P21 代码链已给）、P21b/Lead；IR-42 关闭由 independent/Lead；**R20 HOLD/不 backfill/不 clean**；GAP-03/GL-11c OPEN；P0 不 waiver；C+3 不受影响。
- 证据：`verify-r21-ir42-2026-12-24.{md,json}` §5；P21 报告 `independent-review-p21-ir42-attribution-r21-b04-2026-12-24.md`；v25 42/CLOSED 24/OPEN 9（P0 4）。

### P20B-PASS + R21 CI（2026-12-24 13:2x）

- **P20b clean-VM PASS 4/4**（run3 13:03:37–13:06:36；Fresh 30s/A 21s/B 24s/L 20s）：单一 `unins000`（dat 103,911B/104,005B + exe 4,436,226B；无 unins001）；reg/菜单 target=`unins000.exe`；卸载 exit0；`prefix=false/unins=[]/menu=0/reg=0/path=0`；fresh clean；**L 旧 C3 中断（unins000.exe 4,452,610B）→ fixed 新装→单一 `unins000`**；4 unins 日志 `Original Uninstall EXE=unins000.exe`；145 出现 2–3 次（自身 in-use）后 `Removed all? Yes`、无残留。归档 `Man大文件/winfi-round2-2026-12-24/b04-p20b/vm-2026-12-24-run3/`（27 文件+SHA）；docs `verify-winfi-b04-p20b-*`。
- **B04 保持 PARTIAL+候选；IR-41/FI-FIND-05 P1 OPEN 不提前关闭**（待 independent P20b/Lead/C+4/关闭流程）；P0 不成立；C+3 不动；不发布；P0 不 waiver；L2。
- **R21**：CI run `51512273795` completed/success（4 job 全绿）+ 回填 `dd410ec0`；归因/docs 更正 `d83dba06`（非 R20）；R20 无 backfill/HOLD；**IR-42 仍 OPEN**（R18/R19 复现确认或代码链接受 + P21b/Lead）；GAP-03/GL-11c OPEN。

### P21B-CLOSED（2026-12-24 13:4x；`0693c4c3` / D165 `674952be`；verify 同步）

- **IR-42 → CLOSED_BY_REVIEW（P0）**：非 R20（P20 撤回）；R18/R19/R20 各 5/11、R21 11/11（R22 `a62031e6` 矩阵 + P21b 复跑）；R21 修复 verify 11/11 + P21 24/24；R21 CI 51512273795 success + 回填 dd410ec0；docs d83dba06；R20 HOLD/不 backfill/不 clean；GAP-03/GL-11c 仍 OPEN；P0 不 waiver。
- **IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**；P20b clean VM 4/4（verify 8aeed473；P21b）；B04 修复后构建 → **EXECUTED_VERIFY（限定非 C+3；TEMP full）**；**C+3/E4 旧构建 B04 仍 PARTIAL；C+4 待用户**。
- **29FI 28/1/0/0**（B04 fixed-build PASS 非 C+3；E03 PARTIAL；非 29/29）；**readiness c3 4/24**；**v26 42/CLOSED 26/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4）**。
- **R22** `a62031e6`（borrow 64；测试 1796；门 910.1s/1796；无核心改动）；**R22 CI run 51517506048 待回填**（回填后核仅 ci/release 未触发）；R20 HOLD；R23 待续；**P21c 待 R22 CI/C+4**；C+3 冻结；无发布；P0 不 waiver；L2。

### C4-P20B-AUDIT（C+4 验证；2026-12-24 14:4x；task-48；暂停）

- **Windows P20b + 图标：PASS 4/4**（C+4 installer `9fd24720…`；Fresh/A/B/L；`failed_checks=[]`；single `unins000`；reg/菜单 target=`unins000.exe`；exit0；零残留；L 旧 C3→C+4 单一 000；图标全断言通过：man.ico canonical/`7b72b228…`、manifest、shortcuts `{app}\man.ico,0`、DisplayIcon、setup/unins bitmap `e5f0438c…`；`lanc.exe` PE 图标 known limitation）；raw `Man大文件/b04-c4-p20b-results/`（27 文件+SHA）；`verify-c4-p20b-2026-12-24.*`。
- **Archive audit：PASS 24/24**（`candidate-c4-7539ff37`；pinned `7539ff37`；10 items；SHA/SBOM；无 R23；C+3/C+2 未动；无 Release/dev-latest；release.yml 停用；图标；Linux tar/deb/rpm/install.sh 静态）；`verify-c4-audit-2026-12-24.*`。
- **R22**：CI run `51517506048` success + 回填 `fee5bfc9`（post-pin docs-only；4 job 全绿；仅 ci；release 未触发）；archive pin 时 pending 标记保留不重打；R20 HOLD；R23 不入 C+4。
- **Linux clean VM：PENDING**（phase1 staged；phase2 未跑；暂停不再启 VM；rpm NOTE/ENV）；**C+4 29FI 28/1**（B04 fixed C+4；E03 PARTIAL；非 29/29；C+3 旧 B04 PARTIAL 保留）；readiness c3 4/24 保持、C+4 独立 4/24；C+4 非 release-ready；待 independent P21c/Lead；不代签；不发布；P0 不 waiver；L2；暂停。

### C4-D176（C+4 final；2026-12-24 18:1x；D176）

- **Linux clean VM PASS 43/0/1**（QEMU TCG/Ubuntu 24.04.5；phase1 在线 staging→phase2 `-nic none`；tar/deb/install.sh 安装/卸载/零残留/SBOM/sums；rpm NOTE/ENV；`verify-c4-linux-2026-12-24.*`；raw `Man大文件/c4-linux-results/`）。
- **IR-43 [P0] 独立复现**：C+4 pinned portable lanc `377eba05…` → C1/C2/C3 rc=0（UNSOUND_FN）；L1 rc=1 E-BORROW-CONFLICT；A/B 对照符合；rustc 1.100.1 C1–C3 E0506、L1 E0499+E0506；`verify-ir43-repro-2026-12-24.*`；未用 target/debug（R23 WIP）。
- **结论：C+4 证据已齐（P20b+图标 4/4；audit 24/24；Linux 43/0/1；IR-43 复现）但含 IR-43 [P0] → 不可验收/非 release-ready/不可关闭；final DEFERRED；不重打；P0 不 waiver；不发布**；29FI 28/1（事实证据；C+3 旧 B04 PARTIAL 保留）；readiness c3 4/24；C+4 独立 4/24；v29 44/CLOSED 27/OPEN 8（P0 4）；IR-44 CLOSED_BY_REVIEW；C+3 冻结/C+2 只读；R20 HOLD；R23 修复不进 C+4；待 independent/Lead；L2；不代签。

### IR45-R25（verify；2026-12-24 19:4x；task-58；R25 residual）

- **R25 `57e69437` 部分修复 IR-45 [P0]**：独立临时构建（`git archive`+cargo，R25 rebuild sha `d1727035…`；R24 rebuild `21d77589…`）：**A/B/G1–G5 9/9 拒**（E-BORROW-CONFLICT）；**13/13 对照允**；R24 回归 old 允/new 拒；R25 `borrow_soundness` **67/67**；R-12 **11/11**；Rust 1.100.1 9/9 **E0506**。
- **R24 基线 FN 7 类**（A1/B1/G1/G2/G3/G4/G5；A2/G3b 在 R24 已拒；与 P23/v31 一致）；R24 N5 4/4 FN。
- **N5 residual**：N5/N5a/N5b/N5c 在 R25 rebuild **4/4 exit0=FN**（Rust 4/4 E0506；K8–K12 对照允）→ **R25 只是部分修复；IR-45 保持 OPEN**；R26 WIP 修 N5 族（未提交；verify 未构建）→ 待 R26 提交/门/CI/回填后复核 N5 拒 + 回归。
- **R25 门/CI**：门 848.2s/1799/0/6/146+QEMU 8/8（R25 记录；verify 未重跑）；CI `51573236079` **success**（4 job 绿；该 head 仅 `ci`；release 未触发；`releases=[]`）；回填 `1eac7c22` docs-only；C+4 不含 R23–R26、仍冻结/deferred/不重打/不发布；C+3/C+2 不动；R20 HOLD；不发布/P0 不 waiver/L2；不代签/不关闭 IR-45。
- 证据：`verify-ir45-repro-2026-12-24.{md,json}`、`verify-ir45-r12-{r25,r24}.json`、`verify-ir45-rust-results.json`；raw `Man大文件\ir45-verify-2026-12-24\`（62 文件+SHA）；脚本 `scripts/verify-ir45-repro.ps1`、`scripts/verify-ir45-cases/`（28）、`scripts/verify-ir45-rust-cases/`（25）。

### IR45-R26（verify；2026-12-24 20:1x；task-58 最终）

- **R26 `f646277b` 复核（从提交临时构建 `06eee960…`）**：**R25 9/9 拒保持；N5/N5a/N5b/N5c 4/4 拒（E-BORROW-CONFLICT b3）；13/13 对照允；R24 回归 old 允/new 拒；R-12 11/11；`borrow_soundness` 68/68；Rust N5 4/4 E0506**。
- **R26 门/CI/回填**：门 19:34:01–19:47:50/829.1s/1800/0/6/146+QEMU 8/8（R26 记录；verify 未重跑）；**CI `51578632026` success（4 job 绿；仅 ci；release 未触发；`releases=[]`）；回填 `d8a5bb22` docs-only**。
- **IR-45 仍 [P0] OPEN**（R25 部分修复→R26 修 N5 族；待 independent P24 复核/Lead 关闭）；**verify 不代签/不关闭**；R24 基线 FN 7 类（+N5 4=11）；R25 9/9、R26 N5 4/4、R12/Rust/测试 67→68/1799→1800；与 P23/v31 一致。
- **D178 `5f4b0ded`**：**暂不做 C+5；C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）；C+4 不含 R23–R26**；下一候选 B6 40/40 或 Gate-L 里程碑；C+3/C+2 不动；R20 HOLD；不发布/P0 不 waiver/L2。
- 证据：`verify-ir45-repro-2026-12-24.{md,json}`（最终）、`verify-ir45-r26-repro.json`、`verify-ir45-r12-r26.json`；raw `Man大文件\ir45-verify-2026-12-24\`（R26 + SHA）。

### IR45-P24（verify 记录；2026-12-24 20:1x）

- **independent P24 `ba71e6aa`：IR-45 → CLOSED_BY_REVIEW（P0）；v32 45/CLOSED 29/OPEN 7（P0 3：IR-01/02/03；P2 4）**；R26 N5 族修复经 P24 独立 worktree 构建 `D9660A48…` 复核（N5 R25=0→R26=1；R25 A/B/G=1；K8–K12=0；R24 回归一致），与 verify R26 rebuild `06eee960…` 结果一致（verify：N5 4/4 拒；R25 9/9；13 对照；R24 回归；R12 11/11；R26 68/68；Rust N5 4/4 E0506）。verify 不代签/不关闭；D178 C+4 冻结留档/不验收/不重打/不发布/final DEFERRED/暂不做 C+5；C+4 不含 R23–R26；C+3/C+2 不动；R20 HOLD；不发布/P0 不 waiver/L2。

### IR46-R27（verify；2026-12-24 21:0x；task-64；P25 对齐）

- **R27 `a45b1880` 修复 IR-46 [P0] 复核（临时构建 85f8db52…；R26 baseline 081a71f0…）**：**R26 基线 FN 5 类**（M0 写 x、M1 写 x、M1b 写 y、M2 写 x、M3 写旧 z exit0）→ **R27 5/5 拒**（E-BORROW-CONFLICT）；allow5 5/5 允（M0b/仅*q/q 死后/无关）；**M1c：R26 允→R27 拒（保守 FP；Rust 允）**；**q-live 重赋 r：R27 拒（保守；Rust 1.100.1 等价 rc=0；doc「rustc 亦拒」不准确；P25 记保守）**；**Rust M0/M1/M1b/M2/M3 5/5 E0506**。
- **回归**：R-12 11/11（R27/R26）；R23 IR-43（C1–C3/L1 拒、对照符合、无 FN）；R24–R26（R25 9/9 拒、13 对照允、R24 回归、N5 4/4 拒）；R27 `borrow_soundness` **69/69**（`ref_local_reassignment_candidates` 实际 **6 拒+5 允**，P25/v34 更正；R27 doc 9+4 偏高；M1c 不在测试）。
- **R27 门/CI/回填/范围**：门 20:16:46–20:31:52/905.9s/1801/0/6/146+QEMU 8/8（R27 记录；verify 未重跑）；**CI `51585696897` success（4 job 绿；仅 ci；release 未触发；`releases=[]`）；回填 `7b9f5275` docs-only（4 文件 +11/-10）**；crates 仅 `check.rs`+`borrow_soundness.rs`（2 文件 +197/-47）；R27 遗留 Gate/17/21 WIP 非代码未触碰/未提交。
- **P25 `4147f146`：IR-46 → CLOSED_BY_REVIEW（P0）；v34 46/CLOSED 30/OPEN 7（P0 3：IR-01/02/03；P2 4）**；verify 独立复核与 P25 一致；不代签/不关闭；**C+4 不含 R23–R27、仍冻结/deferred（D178；C+5=A）**；C+3/C+2 不动；R20 HOLD；R28 WIP 未触碰；不发布/P0 不 waiver/L2。
- 证据：`verify-ir46-repro-2026-12-24.{md,json}`、`verify-ir46-r12-{r27,r26}.json`、`verify-ir46-r23-ir43-regression.json`、`verify-ir46-r24-r26-regression.json`、`verify-ir46-rust-results.json`；raw `Man大文件\ir46-verify-2026-12-24\`（SHA）；`scripts/verify-ir46-repro.ps1`、`verify-ir46-cases/`（12）、`verify-ir46-rust-cases/`（11）。

### IR47-R28（verify；2026-12-24 21:4x；task-69；P26 对齐）

- **R28 `110b9d2b` 修复 IR-47 [P0] 复核（临时构建 R28 `ce4b03b8…`；R27 baseline `badbd8dd…`）**：**R27 基线 FN 必需 8 例**（R1 x、Q4b x/else y、R3b else y、R2b x、R5b/R6 x、Q5b else y）+ 额外 2 例（R3b x、Q5b x）= **10 例 exit0**；**R1b 旧 z FP**（R27 拒）；→ **R28 必需 8/8 + 额外 2/2 拒**（E-BORROW-CONFLICT）；**R1b 旧 z 允**（P26：R27 拒/R28 允/**Rust 带 q 拒**；无 q 三者允）；**Q4b/Q5b 旧 z 三者均拒**（R27/R28 拒、Rust E0506）；**Q4b else y 独立 0→1**；Q4b/Q5b 仅 `*q`/q 死后 4/4 允。
- **回归**：R-12 11/11（R28/R27）；R23 IR-43（C1–C3/L1 拒、对照符合、无 FN）；R24–R26（R25 9/9、13 对照允、R24 回归、N5 4/4 拒）；R27（5/5 拒、allow5、M1c/q-live 保守）；**R28 `borrow_soundness` 70/70**（新测试 7 拒+3 允）；Rust 17 例：**13 E0506 + 4 rc=0**（R1b 带 q / 旧 z 条件 E0506；与 P26 对齐）。
- **R28 门/CI/回填/范围**：门 20:58:35–21:12:30/834.9s/1802/0/6/146+QEMU 8/8（R28 记录；verify 未重跑）；**CI `51592276033` success（4 job 绿；仅 ci；release 未触发；`releases=[]`）；回填 `2876e8a7` docs-only（5 文件 +10/-10）**；crates 仅 `check.rs`+`borrow_soundness.rs`（2 文件 +263/-1）；**R28 clean**。
- **P26 `80d14220` / D188 `1b8e9306` / v36：IR-47 → CLOSED_BY_REVIEW（P0）；47/CLOSED 31/OPEN 7（P0 3：IR-01/02/03；P2 4）**；verify 独立复核与 P26 一致；不代签/不关闭；**B6 中止 R28/40 → B7 R1–R40；B7 R1 WIP 未审、未触碰**；**C+4 不含 R23–R28、冻结/deferred（D178；C+5=A）**；D185/D186 白帽可选组件仅记录；C+3/C+2 不动；R20 HOLD；不发布/P0 不 waiver/L2。
- 证据：`verify-ir47-repro-2026-12-24.{md,json}`、`verify-ir47-r12-{r28,r27}.json`、`verify-ir47-r23-ir43-regression.json`、`verify-ir47-r24-r26-regression.json`、`verify-ir47-r27-regression.json`、`verify-ir47-rust-results.json`；raw `Man大文件\ir47-verify-2026-12-24\`（SHA）；`scripts/verify-ir47-repro.ps1`、`verify-ir47-cases/`（17）、`verify-ir47-rust-cases/`（17）。

**IR47 措辞对齐 P26（independent-review 21:4x；仅措辞、数据/结论不变）**：R1b 旧 z（带 q）R27 拒 = **Rust 带 q 一致（不称 R27 为 rustc FP）**；R28 允 = 语义安全但**宽松方向**（不与 Rust 带 q 对齐）；无 q 三者均允；Q4b/Q5b 旧 z 三者均拒；Q4b else y 0→1；不新开 IR；verify 不代签/不关闭；IR-47 关闭依据=P26 `80d14220`/D188 `1b8e9306`/v36。

### B7-R1-R18/IR48-62（verify；2026-12-25 09:2x；task-72；P27/v38 对齐）

- **B7 R1–R18 / IR-48..62 [P0] 独立复核完成**：临时构建 R28 基线 `ce4b03b8…` + R1..R18（`491069a1…`..`8f6ebb3a…`；未用 target/debug；R19 WIP 未触碰）；**54 探针 × 19 构建；195/195 检查通过**；**R28 FN 34/36 拒探针 + FP 2（S4、R9 GE）+ 16/16 allow** → **R18 36/36 拒、16/16 allow、2/2 FP→允**。
- **R5/R6/R9**：S4（R5 FP→R6 允）、T1（拒）、GE（R8/R28 FP→R9 允）、GB（拒）、&mut 复制（Man 保守拒；Rust 隐式重借用 rc0）；数组 sibling/T4 允；P27 全量 6 FP→允；R5 仅测试。
- **Rust 40 例：20 拒 + 20 允**；每候选真实拒例（IR-48 E0506、IR-49 E0499、IR-50/51 E0506、IR-52 E0499、IR-53 KD E0506、IR-54 E0499、IR-55 E0502、IR-56 E0506、IR-57 E0271、IR-58 E0506、IR-59 CL3b E0506/CL3c E0524、IR-60 UA E0506/UD E0499、IR-61 E0499、IR-62 E0506）；保守口径对齐 P27：R8 HB/HA/IA、R15 CL3/CL3d/TA、R16 TB Rust NLL 允（R18 保守拒）；R9 单次 &mut 复制 Rust rc0；IR-54 GB Rust E0506（文档“rustc 允”不准确）。
- **回归**：R-12 11/11（R28 + R1/R4/R7/R8/R10/R12/R14/R16/R18 共 10 构建）；R23 IR-43、R24–R26、R27、R28 回归 on R18 全通过；R18 `borrow_soundness` 88/88；总 1820。
- **18 门/CI/回填/范围**：18 门全通过（R1 850.2/1803、R2 774.3/1804、R3 739.3/1805、R4 771.9/1806、R5 779.4/1807、R6 725.6/1808、R7 735.8/1809、R8 737.1/1810、R9 734.7/1811、R10 726.6/1812、R11 744.4/1813、R12 737.8/1814、R13 731.5/1815、R14 727.8/1816、R15 738.3/1817、R16 760.6/1818、R17 769.2/1819、R18 786.7/1820；R1/R2/R9 尝试1 失败已注）；CI 18/18 success（4 job；仅 ci；release 未触发；R18 51694150486）；18 backfill 全 docs-only；crates 仅 check.rs+borrow_soundness（R5 仅测试）；R5 门树 debug 注记；**R1 旧 10 R28=0→R18=1（P27）**。
- **P27 `b4dd78e5` / D190 `74551ea8` / v38：IR-48..62 → CLOSED_BY_REVIEW（P0；15/15）；62/CLOSED 46/OPEN 7（P0 3：IR-01/02/03；P2 4）**；verify 不代签/不关闭；**R19 WIP/IR-63 未审、不属 task-72**；C+4 不含 R23–R28/B7 R1–R18、冻结/deferred；C+5=A；D185/D186/D189/D190 仅记录；不发布/P0 不 waiver/L2；**用户 09:10 指令：本轮后暂停**。
- 证据：`verify-b7-r1-r18-ir48-62-repro-2026-12-25.{md,json}`、`verify-b7-r12-rounds.json`、`verify-b7-{r23-ir43,r24-r26,r27,r28}-regression.json`、`verify-b7-rust-results.json`、`verify-b7-r1-r18-gate-ci-data.json`；raw `Man大文件\b7-r1-r18-verify-2026-12-25\`（builds R28+R1..R18、cases 54、rust-cases 40、json/logs、SHA）；`scripts/verify-b7-*`。

### B7-R19/IR63（verify；2026-12-25 12:0x；task-75；P28/D198 对齐）

- **R19 `aa2cdc55` / IR-63 [P0] 独立复核**：临时构建 R18 `c047f8e9…` + R19 `26889848…`（未用 target/debug；R20 WIP 未触碰）；**R19 部分修复**：R18 FN 3（YA 动态 q 后 `sv.v=nv`、YB 动态 q 后 push、YC 动态 idx 0/1 写 z2）→ **R19 3/3 拒**；**YD（const idx 0 写 z2）R18/R19 仍允 = 残留 FN**（Rust E0506；R1 K4 同形 R18/R19 拒；YC 拒；R19 报告“YD 安全顺序写”不成立；P28/D198）；额外变体 YD2（条件恒 0 非直线块）R18 允→R19 拒；YL/YM/YN 3/3 允；R1 K4 控 R18/R19 拒。
- **Rust**：9 例（6 拒 rc=1：YA E0506、YB E0499、YC E0506、YD E0506、YD2 E0506、R1 K4 E0506；3 允 rc=0：YL/YM/YN）。
- **回归**：R-12 **11/11**（R18/R19）；R23–R28 回归在 R19 全通过；**B7 R1–R18 54 探针在 R19 = 54/54 与 R18 一致**；**R19 `borrow_soundness` 89/89**（新测试 3 拒+3 允，不含 YD）；总 1821。
- **门/CI/回填/范围**：R19 门 **08:54:09–09:13:13/1144.4s/1821/0/6/146+QEMU 8/8/TOTAL 34/0**（尝试1 通过；窗口含 Lead D190/token-slim/docs WIP；verify 未重跑）；**CI `51700005618` success**（4 job；仅 ci；release 未触发；`releases=[]`）；**回填 `6ae72c4c` docs-only**（8 文件）；crates 仅 `check.rs`+`borrow_soundness.rs`（2 文件 +136/-2；+1 测试；borrow 88→89；总 1820→1821）。
- **P28 `92502d10` / D198：IR-63 保持 OPEN（P0）；不给 v40；v39 63/CLOSED 46/OPEN 8（P0 4：IR-01/02/03/63；P2 4）**；R20 必做 YD；**R20 WIP 未审、不属 task-75**；verify 不代签/不关闭；C+4 不含 R23–R28/B7 R1–R19、冻结/deferred；C+5=A；D193–D196/D197/D198 仅记录；不发布/P0 不 waiver/L2。
- 证据：`verify-b7-r19-ir63-repro-2026-12-25.{md,json}`、`verify-b7-r19-rust-results.json`、`verify-b7-r19-r12-{r18,r19}.json`、`verify-b7-r19-{r23-ir43,r24-r26,r27,r28,r18}-regression.json`；raw `Man大文件\b7-r19-verify-2026-12-25\`（R18/R19 builds、cases 9、rust-cases 9、json/logs、SHA）；`scripts/verify-b7-r19-*`。

### B7-R19-YD/R20/IR63-64（verify；2026-12-25 12:3x；task-78；P29/D200 对齐；R21–R24 待加入）

- **R19 YD 复检**：R18→R19→R20：YD1 直 const0 R18/R19 允（R19 残留 FN）→ **R20 拒**；YD2 条件恒 0（R19 已拒）→ R20 拒；YD3 非直线 const0（R19 已拒）→ R20 拒；YA/YB/YC R18 允→R19/R20 拒；YL/YM/YN 允；R1 K4 控 R18/R19/R20 拒；Rust YD×3/K4/YC E0506、YL/YM/YN rc0；P29 `other_elem_write` R20 拒。
- **R20/IR-64**：真新 FN 7 = F1/F3/F4/G4/G6/G7/G8（R19 允→R20 拒；Rust 拒）；**G5 回归**（R18/R19/R20 拒，非新 FN）；**G7 补测**（不在测试；R19=0→R20=1）；R20 测试实际 **10 拒+5 允**（含 G5+YD×3；非 9+5）；allow G1/G2/G3/H1/H2/H3/YL 保持；Rust 8 拒+7 允。
- **回归**：R-12 11/11；R23–R28 回归；B7 54 探针 on R20 = 54/54；verify 矩阵 75/75；P29 R1–R18 152 探针 0 diff；R20 `borrow_soundness` **90/90**；总 **1822**。
- **R20 门/CI/回填/范围**：门 991.7s/1822/0/6/146+QEMU 8/8（尝试1；verify 未重跑）；CI `51723172241` success（4 job；仅 ci；release 未触发；`releases=[]`）；回填 `cfa85843` docs-only（8 文件）；crates 仅 `check.rs`+`borrow_soundness.rs`（2 文件 +208/-26；+1 测试；borrow 89→90；总 1821→1822）。
- **状态**：IR-63/IR-64 保持 OPEN；v40 64/CLOSED 46/OPEN 9（P0 5：IR-01/02/03/63/64）；不预判 v41/不关闭；P29 未 commit（D200 `6a270f3a`/`c58c3451`/`cfa85843`）；R21–R24 待加入（R25+ 不属本任务）；C+4 冻结/C+5=A；D193–D200 仅记录；不发布/P0 不 waiver/L2。
- 证据：`verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、`verify-b7-r19-yd-r20-r24-matrix-raw.json`、`verify-b7-r20-ir64-rust-results.json`、`verify-b7-r20-r12.json`、`verify-b7-r20-{r23-ir43,r24-r26,r27,r28,r1-r19}-regression.json`；raw `Man大文件\b7-r19-yd-r20-r24-verify-2026-12-25\`；`scripts/verify-b7-r19-yd-r20-r24-*`、`scripts/verify-b7-r20-*`。

### B7-R21/R22（IR-65/IR-66）与 R20/R19-YD 合并（verify；2026-12-25 14:0x；task-78；D201/P29 对齐；R23–R24 待加入）

- **R20**：R19 YD 修（YD×3 拒）；IR-64 真新 FN 7=F1/F3/F4/G4/G6/G7/G8；G5 回归；G7 补测；R20 测试 10+5；borrow 90/1822；门 991.7s；CI 51723172241 success；回填 cfa85843；R-12 11/11；R23–R28；B7 54/54；R1–R18 152/0 diff（P29）。
- **R21/IR-65**：N3/M1/M4/M3 R20 允→R21 拒；本复核额外 N6/N7 亦 R20 允→R21 拒；N5 R18/R19 允→R20/R21 拒；N2 保持拒；M5/M7/M10/M11 允；Rust 9 拒+3 允（M5 Rust E0502 vs 报告；M7/M11 q 未用）；测试 4+4；borrow **91/1823**；门 902.3s；CI **51727863991 success**（4 job）；回填并入 R22。
- **R22/IR-66**：Q2g/Q2k R21 允→R22 拒（真新 FN 2）；Q2b/Q2o 回归拒（非新 FN）；Q2e/Q2p/Q2n/Q2 允；Q2j or-pattern Man 解析不支持；Rust 4 拒+4 允（Q2o E0506 vs 报告 E0502）；测试 4+4；borrow **92/1824**；门 1088.0s；CI **51735550568 completed/failure（P-18 偶发；重跑/回填待，D203）**。
- **矩阵/回归**：45 探针（IR-63 10+IR-64 15+IR-65 12+IR-66 8）× R18–R22 = **225/225 checks**；R-12 11/11（R20/R21/R22）；R23–R28 回归；B7 54/54（R20/R21/R22）；P29 R21/R22 复核通过（未 commit；D201）。
- **状态**：IR-63/64/65/66 保持 OPEN；v41 66/CLOSED 46/OPEN 11（P0 7）；B7 22/40=55%；不预判 v42/不关闭；R22 CI/回填待；**R23–R24 待加入**；P29 待 R23–R24；C+4 冻结/C+5=A；D193–D201 仅记录；不发布/P0 不 waiver/L2。
- 证据：`verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、`verify-b7-r19-yd-r20-r24-matrix-raw.json`、`verify-b7-r2{0,1,2}-*`；raw `Man大文件\b7-r19-yd-r20-r24-verify-2026-12-25\`；`scripts/verify-b7-*`。

> **D203 更正（2026-12-25 14:1x）**：R22 CI `51735550568` = **completed/failure（attempt1；P-18 偶发族：`crates/manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`；linux-full；R20/R21 同测试绿；R22 仅 l-borrow+borrow_soundness；重跑/回填待）**——不再写 in_progress；**R21 回填 `78ec2668`**；R22 回填待；**R23–R24 待**；IR-63/64/65/66 保持 OPEN/v41；不预判 v42/不关闭；verify 证据已按 D203 更新。

### D206 更新（2026-12-25 17:4x；task-78 恢复）

- **R22 CI/回填最终**：attempt1 `51735550568` completed/failure（P-18 偶发：`crates/manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`；R20/R21 同测试绿；R22 仅 l-borrow+borrow_soundness）；**重跑 `78ec2668` run `51736958315` = completed/success（4/4 job；仅 ci；release 未触发；`releases=[]`）**；**回填 `97328c74` docs-only（8 文件；0 crates）**；R22 未 clean/未独立复核；IR-63/64/65/66 保持 OPEN/v41；不预判 v42/不关闭；**R23–R24 恢复后待加入**。
- 证据：`verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、`verify-b7-r22-ci-rerun-backfill.json`；raw `Man大文件\b7-r19-yd-r20-r24-verify-2026-12-25\` 更新。

### R23/IR-67 加入（verify；2026-12-25 18:2x；task-78；D208/P29 对齐；R24 待加入）

- **R23 `2f5aae87`/IR-67**：临时构建 `080cdfb8…`；**真新 FN 3 = R1f/R2c/R2d**（R22 允→R23 拒；Rust E0506）；**R2b 回归**（R22/R23 拒；Rust E0499）；R9/R10 保持拒（R10 Rust rc0 隐式重借用，Man 保守）；R1b/R2e/R2f/R7 允；测试 4+4；Rust 5 拒+5 允；borrow **93/1825**；门 969.2s/1825；**CI 51768314744 in_progress/回填待**；R23 未 clean/未复核。
- **回归/矩阵**：55 探针×R18–R23 = **330/330**；R-12 11/11；R23–R28 回归；B7 54/54；R1–R22 探针保留。
- **状态**：IR-63/64/65/66/67 保持 OPEN；v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭）；B7 23/40=57.5%；不预判 v43/不关闭；**R24 待加入**；P29 R23/IR-67 复核通过（未 commit）；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- 证据：`verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、`verify-b7-r19-yd-r20-r24-matrix-raw.json`、`verify-b7-r23-*`；raw `Man大文件\b7-r19-yd-r20-r24-verify-2026-12-25\`；`scripts/verify-b7-r23-*`。

### D211/D212 最终（verify；2026-12-25 18:3x；task-78；R23 CI/回填 + P29 收口）

- **R23 CI/回填**：CI `51768314744` success（4/4；仅 ci；release 未触发；`releases=[]`）；回填 `1866879a` docs-only（8 文件；0 crates；含 D208 IR-67 OPEN/v42 + D210 更正）；R23 CI/回填完成；R23 未 clean/未独立复核。
- **P29/D212 收口 R19–R23**：**IR-63/64/65/66/67 → CLOSED_BY_REVIEW**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4）**；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭；B7 23/40=57.5%；**R24–R28 另派 P30（R24 仅 check.rs WIP；未提交/无报告/未审；不预判 v44）**；verify 不代签/不关闭；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- 证据：`verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.{md,json}`、matrix-raw（55×R18–R23=330/330）、R23/R22 CI/回填记录；raw `Man大文件\b7-r19-yd-r20-r24-verify-2026-12-25\`。

> **D212 收尾**：task-78 收尾 R19–R23 证据；**R24–R28 → P30 task-83**；IR-63/64/65/66/67 CLOSED_BY_REVIEW（v43 67/OPEN 7；P0 3；P2 4）；verify 不代签/不关闭；不预判 v44。

### B7-R24-R29/IR-68..72（verify；2026-12-26 16:3x；task-83；P30/P30 对齐；D215/D216；暂停前收尾）

- **P30 范围**：B7 R24–R29（R24 b5a4e039/IR-68、R25 d8245cf9/IR-69、R26 f2c2bc48/IR-70、R27 3ac30fc1/IR-71、R28 16162997/IR-72、R29 8275d8d7 无新 IR FP 修复）；R30–R40 未跑；B8 R21 WIP 未碰/未审。
- **独立复核**：临时构建 R23 基线+R24–R29（未用 target/debug）；**66 新探针×R23–R29 = 462/462；old 55×R24–R29=330/330；B7 54×R24–R29=324/324；合计 1116/1116**；Rust 31=20 拒+11 允；R-12 11/11（R24–R29）；R23–R28 回归 on R29 通过；borrow 94/95/96/97/98/99（总 1826–1831）；Rust H6 E0499（R27“rustc 允”更正）、H9 E0503、N6b E0502、N7b E0506、R1/P16 E0499（Man R23–R29 残留允；B8-R1 修）。
- **逐轮新 FN/FP**：R24 S6/S6c/S6d/S3b（4）；R25 Q1/Q2/Q7（3；S2b 修）；R26 C1/C3（2）；R27 G1/G3/G5/G6/G7/G8（新 FN；G2 保持）；R28 N1/N17/N18+N2/N14（N2/N14 R23 拒→R24–R27 允→R28 拒）；R29 P1/P3/P9/P13/P15 R27/R28 拒→R29 允（P2/P4/P5/P11/P14 保持拒；P12 允）；H6 R23–R26 允→R27+ 拒（R27 报告“既有”更正）；R1/P16 残留。
- **门/CI/回填/范围**：门 982.7/819.1/865.8/974.5/939.2/906.3s（1826–1831；verify 未重跑）；CI 51773760666/51778422827/51782728167/51788558705/51794124338/51799130362 全 success（4 job；仅 ci；release 未触发；releases=[]）；回填 ecf36a01/599c05a4/7a6c7436/ca367533/5e81e9d2/2acacf4b 均 docs-only（8 文件/0 crates；R24 回填为独立 commit）；crates 仅 check.rs+borrow_soundness（+98/-3…+139/-20）。
- **P30/状态**：P30 复核通过（IR-68..72 候选有效；R29 FP 有效；R1/P16→B8-R1/IR-73 候选）；**IR-68..72 待 Lead 登记/收口；v43 不变 67/OPEN 7（P0 3；P2 4）；不预判 v44**；B7 归档 29/40；B8 20/40；C+4 冻结/C+5=A；不代签/不关闭；不发布/P0 不 waiver/L2；**D216 暂停：本单元完成并提交后暂停**。
- 证据：`verify-b7-r24-r29-ir68-72-repro-2026-12-26.{md,json}`、matrix-raw、rust-results、r12×6、r29 regressions×4；raw `Man大文件\b7-r24-r29-verify-2026-12-26\`（R23–R29 builds、66 新+old55+B7 54 cases、31 rust-cases、JSONs、logs、SHA）；`scripts/verify-b7-r24-r29-*`。

### B8-R1-R21/IR-73..77（verify；2026-12-26 17:5x；task-86；P31/P31 对齐；D219/D220；不预判 v45）

- **范围**：B8 R1–R21（R1–R5 → IR-73..77 候选；R6–R21 边界修复，无新 IR；R21 S6 残余 FP→R22）；B7 归档 29/40；B8 21/40；B8 R22 `0b2b508c` 不入 P31、未触碰/未审。
- **独立复核**：R0=B7 R29 `080cdfb8…` + R1–R21 临时构建（未用 target/debug）；**171 探针×22=3762/3762 checks**（0 violations；raw matrix）；R-12 11/11×21；borrow 100–120 全复跑；总 1832–1852；Rust 54=29 拒+25 允；B7 回归：old55 55/55；B7 54 54/54；IR68–72 66/66（4 项有意变更：CL3 R7 窗口允；H9 R10 拒；R29 R1/P16 R1 拒；均 Rust 对齐）。
- **逐轮**：R1 IR-73（two(a,a)/P16 拒；T1 sh2(a,*a) FP 修）；R2 IR-74（C1/C2/C4/C7/C12/WR2 拒）；R3 IR-75（F1/J1/J2/J4/J7/J8 拒）；R4 IR-76（L1/L5/L7/L9 拒；M1/M3/M5 q-unused 允=文档表更正）；R5 IR-77（P1/P4/P5/P6 拒）；R6 G1/G2 允；R7 T1/T4/T9 允；R8 N1a/M7 允；R9 M1/M1b/M1g/C3 允；R10 N1/N2/N5 拒；R11 B1/B3/C1 允；R12 D2/D6/F1 拒；R13 T1/T2/T3/T5/T7 允；R14 X3/X5/X6/X11 允；R15 TR1/TR2/TR5/TR10/TR11 允；R16 F_self_compound/F_ref_local_field_self 允、F_ref_local_field_orig/R_a_orig_direct 拒；R17 N1/N8 允；R18 H1/H2/H7 允；R19 A5/B5/C1/C5 允；R20 G1–G6 等允；R21 S2/S5/R3/R4 允（S6 残余 FP）。
- **门/CI/回填/范围**：门 21/21 报告（937.3/802.1/794.0/893.7/931.7/855.9/908.0/923.1/916.2/943.8/964.8/907.5/910.1/902.3/893.3/917.3/924.4/894.9/886.0/938.0/859.8s；1832–1852；verify 未重跑）；CI 21/21 最终 success（**R8 attempt1 51885420875 failure P-18 族→rerun 51887151721 success 4/4**）；回填 21/21 docs-only；范围 R1–R18 check.rs+borrow；R19 +nll.rs；R20–R21 l-mir/lower.rs+borrow。
- **更正/边界**：IR-76 M1/M3/M5 q-unused 允（Rust 允；bare E-UNUSED-RESULT；doc 表不适用）；M2 Rust 实测 allow（doc E0506 更正）；R10–R12/窗口（R13–R18 逐步收敛；无新 P0）；R21 S6 残余 FP（Rust allow→R22）；R8 CI 重跑。
- **P31/状态**：P31 复核通过（IR-73..77 有效；R6–R21 边界；R21 S6→R22；v44 保持 72/OPEN 7；closed 57；P0 34/31；不预判 v45）；IR-73..77 待 Lead 登记/收口；不代签/不关闭；C+4 冻结/C+5=A；B8 R22 未审/未碰；不发布/P0 不 waiver/L2。
- 证据：`verify-b8-r1-r21-ir73-77-repro-2026-12-26.{md,json}`、matrix-raw、rust-results、r12×21；raw `Man大文件\b8-r1-r21-verify-2026-12-26\`；`scripts/verify-b8-r1-r21-*`。

### P32/B8-R22 首单元（verify；2026-12-26 18:1x；task-91；P32a 对齐；D222/D223；R23–R31 待）

- **R22 `0b2b508c`/回填 `0cc293a6`**：R21 残留 S6 收口 / R11 边界收口（不新增 IR）；R21→R22 **S6/S6d（及 verify 额外观察 C4 赋值）拒→允**；S6g/S6h/R1/R2 保持拒；**C1–C3 残留 FP→R23+**；R-12 11/11；borrow 121/121；Rust 12=4拒+8允；B8 171 探针仅 1 diff（R21_S6）；B7 175 0 diff；探针 201/201。
- **门/CI/回填/范围**：门尝试1 flake（cli doctor D10 lsp 超时 3 测试）→尝试2 通过 1086.1s/1853；CI 51927171521 success 4/4；回填 0cc293a6 docs-only；crates 仅 check.rs+borrow_soundness；R22 未 clean/未收口。
- **状态**：P32a 独立 R22 通过；v45 不变（77/OPEN 7）；不预判 v46；R23 `57fa1a0d` 已提交但无回填/门/CI 未核（WIP；不碰/未审）；R24–R31 待；P32 批次未到齐；不代签/不关闭；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- 证据：`verify-b8-r22-r31-p32-2026-12-26.{md,json}`、`verify-b8-r22-matrix-raw.json`、`verify-b8-r22-rust-results.json`、`verify-b8-r22-r12.json`；raw `Man大文件\b8-r22-verify-2026-12-26\`；`scripts/verify-b8-r22-*`。
