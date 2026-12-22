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

## 4. 未完成 / 停点 / 边界

- **未完成**：本地 WSL（未装）；本地 glibc VM/Fedora（镜像未下载）；Windows 本地 VM（ISO/许可）；Linux full 完整日志/skip 审计（无 gh/token，WSL 未就绪）；F-03 重建后 clean VM/升级/回滚/离线；F-04 回填；F-05 release.yml 挂接；F-02 余项；独立评审结论（不归本线）。
- **已做**：重启后环境审计；WHPX 实测（37.9s；串口正常；无回退）；P5 只读审计（F-03 未做写清）；Linux 第4跑事实+诊断建议；P5 追踪/事实索引更新。
- **边界**：VM≠真机；WHPX/TCG 探针 ≠ WSL/clean full/安装验收；Alpine=musl；`-nic none`=VM 层隔离（非物理 air-gap）；GHA runner=Azure VM；无 gh/token 不写 live CI；不宣称 Gate-L/Linux full/1.0/发布/真机通过；P0 GAP-03/07/25 不 waiver；IR 结论归 independent/Lead。
