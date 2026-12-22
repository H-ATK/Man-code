# 独立评审 P3 恢复后 delta 只读复核（task-15；2026-12-22 18:50 恢复后）

> 角色：独立评审 AI `independent-review`（L2 只读；task-15 P3）。
> 窗口：2026-12-22 18:50 用户重启后恢复 → 19:0x 快照（**只读**：文件/git/既有 JSON·transcript/只读脚本；**未跑 cargo/check/QEMU/VM/构建/安装器**；**未改被审对象**；未抢锁；无 gh/token → 不写 live CI 通过）。
> 写入范围：仅 `docs/l9.5/independent-review-*`。本文件是 task-9 矩阵/状态/复评计划的 **P3 delta addendum**；不改变首期报告 `bf31096b` 与 task-9 结论；不替修复/主线/verify 宣布已修；不宣告候选 C / Gate-L / 1.0 / 发布。
> 同批交付：`independent-review-candidate-c-readiness-2026-12-22.md`（候选 C 准备清单）；矩阵/状态/复评计划已同步 P3 更新。

---

## 0. 结论摘要（P3）

**结论不变：Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；无正式发布；P0（GAP-03/07/25、P0 损失/故障注入）不得 waiver；L2 保持（L3 由用户定）；R-09/GAP-31 未签核。**

- **首期 13 项：仅 IR-13（P2，HTML 同步）关闭；新增 IR-14（P2，HANDOFF）关闭；P0/P1 0 项关闭。** IR-07（F-01）仍 **`FIXED_AWAITING_REVIEW`**（F-03 未做；按 Lead 默认等 F-03 + `-Strict`）。
- **P0 全 OPEN**：IR-01（Gate-L/1.0 不可过）、IR-02（GAP-03/07/25 仍 PARTIAL，无关闭证据）、IR-03（29/29 故障注入未执行；P0 损失无安装级/隔离证据）。
- **IR-05 仍 OPEN**：Linux full 四跑——首跑 preflight 失败（已修）；**第 2/3/4 跑 preflight 通过但 `cargo test --workspace` 均 exit 101（约 6.7–7min），未进 ignored/QEMU/H1；失败日志不可读（403/401）；第 4 跑 TAIL 注解未出现（check-run 仍仅 exit 101）**；观察期 `continue-on-error`；**未绿、不计 GAP-25/L-01/1.0**；B4-R6 恢复后优先本地 WSL/glibc VM 完整日志。
- **IR-06 更新为“VM 部分可做/待实跑 vs 真机 ENV_BLOCKED”**：重启后 Hyper-V/HypervisorPlatform/VirtualMachinePlatform/WSL 功能 Enabled、HypervisorPresent=True、vmms/vmcompute Running；本地 QEMU **Alpine TCG 最小探针 PASS（58.9s，18:17）**；**WHPX 探针实测成功（37.9s，18:53，in-flight）**；但 **WSL 仍未安装/更新未完成**、Alpine 是 musl live（**不能**替代 glibc full/cargo test/clean 安装）；**无 clean Windows VM/glibc VM/Fedora/RHEL/离线/回滚/Linux full 验证**；**真机/物理 UEFI/板卡/NPU/物理 air-gap 仍 ENV_BLOCKED**；VM≠真机。
- **F 线**：F-01 `0ad68c9d`（待 F-03+Strict）、F-07 `3a46d68e`、F-05/F-06 `20b3299e`、DAP flake `d34a9985`、F-02 两片 `c79e4db3`/`0c7224aa` 已提交；**F-03 未做**（`dist/out` 仍旧；审计 8 findings、stage 3）；F-02 余项（断电/权限/离线/Linux/卸载器损坏/clean VM）、F-04、F-05 `release.yml` 挂接未做；**F-02/F-05/F-06 证据仅本机夹具/脚本级，不等于 29 例、clean VM、真实候选资产**。
- **新增发现 3 项**（P3）：**IR-15 [P1]** Linux full exit 101 未定位 + 日志/注解链失效（含静态根因候选：GHA `shell: bash` 默认 `-e` 使 TAIL/注解代码不可达）；**IR-16 [P2]** VM/ENV 证据与口径混合（VM 可用 vs 多处仍写干净 VM/Fedora/RHEL/离线 ENV_BLOCKED；探针≠clean full/真机；JSON 解析字段失真）；**IR-17 [P2]** D0.7 F8（开区间切片 `s[i..]` 不支持）与 F1/F2/F4/F8 未登记 22/GAP（F8 待 Lead 路由；已知限制表与权威 GAP 表不一致风险）。
- **候选 C**：**未冻结、不可复评**；冻结前必做见 `independent-review-candidate-c-readiness-2026-12-22.md`。
- 本轮 **未关闭任何项**；IR-13 增量（六期 2b11e209）已独立核实，**待复评的是 docs 七期 WIP 新增量**；IR-14 单份复核通过（**不重开**）。

---

## 1. 快照/方法

- **起点**：task-9 提交 `afbceb14`/`dc8b5415`（17:58–18:00）；暂停 `479f3c3d`（18:17）；恢复 `3879f705`（18:50，报告时 HEAD）。
- **本轮复核区间的提交**（按时间）：`6b40e066`（status/task-9）、`20b3299e`（F-05/F-06）、`efe1b0f0`（Linux 失败注解）、`d34a9985`（DAP harness）、`c79e4db3`（F-02 第一片）、`2b11e209`（docs 六期/D0.7/HTML 306,698/F8）、`0c7224aa`（F-02 第二片）、`027fb10f`（B4-R5 暂停收口/TAIL/多跑记录）、`6042dd14`+`5d3b88f3`（VM 探针/矩阵/P4）、`be157e1d`/`6aa0b1c5`/`6e3d4795`/`71000039`（D106）、`b4608abb`（Linux 第 4 跑回填）、`3879f705`（18:50 恢复）。另见 `6aa0b1c5` 等中间提交。
- **只读核对手段**：`git log/show/diff --stat`；`read`/`grep` 文档与 JSON；静态计数（`dogfood/editor-core/src/*.man` 16 文件/4,631 行/81 `#[test]`）；committed-md 临时重建 HTML 比对（`%TEMP%`，已清理）；读取 verify P4/P5 既有审计 JSON（P5 为 untracked in-flight，仅作事实参考，**非已提交证据**）；读取 WHPX 探针 JSON/transcript（in-flight）。
- **未做**：cargo/check/全量门/QEMU/VM 启动/安装器/构建/下载镜像/gh/token；未改任何被审文件；未替代 verify/docs/修复；未与任何线协调结论。
- **审计时在途（未提交/未审，不计入）**：verify P5（`parallel-verify-requests-p5`、`verify-linux-full-run4`、WHPX 探针、postrestart 审计、P5 审计 JSON、`verify-vm-env-plan` 修改、证据索引修改、脚本修改）；docs 七期（教程 md 18:52:28、`gl-05-fragments*`、`fragments-templates.json`、`manual-fragments-verify.ps1`、dogfood `multi_cursor.man`/`path_util.man`）；修复 F-03（审计时无提交/WIP 落盘）；主线 B4-R6（WSL/VM 日志定位，`hardwarecheck`/`lanc`/`wsl` 进程可见；审计时无新提交）。
- **无 gh/token**：GitHub Actions 运行/日志/artifact 与 release 资产均未独立读取；对 CI 只做仓库记录/脚本静态核对。

---

## 2. Delta 逐项复核

| # | 提交/对象 | 声明（摘要） | 本评审独立核对（只读） | 结论/边界 |
|---|---|---|---|---|
| D1 | **F-02 第一片** `c79e4db3` | D61 Windows 安装器 fail-closed 包校验 + manifest 驱动复制 + 升级/降级/回滚/数据保持/6 故障注入/卸载恢复/幂等；旧安装器 × 新 smoke FAILED（坏包覆盖旧版）；余项 Inno/离线/Linux/中断/权限/clean VM | 读 `docs/l6/repair-467-*`、`docs/l7/release-fault-injection-smoke-d61.md`、`git show --stat`：改动 `dist/windows/install.ps1`+`install-upgrade-smoke.ps1` 等；fixture 包（非真实 full 载荷）；新安装器 × 3 入口 ALL PASS、旧安装器 FAILED 为负对照；证据为**本机夹具**；真实候选 full 重建=F-03；未 clean VM/离线/Linux/断电/权限 | **F-02 局部有效**；**F-02 仍开放**；不计 29 例/P0 损失/clean VM；IR-03/IR-08 维持 OPEN；**不替修复宣布已修** |
| D2 | **F-02 第二片** `0c7224aa` | Inno `[InstallDelete]` 清旧载荷 + `inno-upgrade-smoke.ps1`：装 A→升级→回滚→卸载；旧 iss × 新 smoke 4 FAIL（残留 A-only/B-only/stale） | 读 `docs/l6/repair-468-*`、`docs/l7/release-fault-injection-smoke-inno.md`：夹具 A=0.1.0/B=0.1.1 安装器（真实 stage 备份还原）；旧 iss 负对照 FAILED；`-Full` Inno 未重跑；clean VM 未跑；余项：断电/权限/离线/Linux/卸载器损坏/clean VM | **F-02 局部有效；仍开放**；不计 clean VM/真实 full；IR-08 维持 OPEN |
| D3 | **F-05/F-06** `20b3299e` | provenance 生成器（commit/run/LLVM/assets/SHA256SUMS/audit digest/limits；is_signed=false/is_release=false；`-Strict` 坏 sums exit 2）+ 候选资产审计 SOP（4 步/决策表/归档）；删 F-06；F-05 留 `release.yml` 挂接 | 读 `docs/l6/repair-465-*`、`docs/l7/release-candidate-audit.md`；`dist/provenance.ps1`（228 行，新增）与 SOP 存在；SOP 明确：无 run id 的本地 provenance **不能当 CI 来源证据**；F-05 余项 release.yml 挂接未做；F-03 未做 → 无候选资产/无候选 provenance | **F-06 审计步骤已落**；**F-05 未完成（hook 待）**；不计候选 C/发布；IR-08/IR-10 维持 |
| D4 | **DAP flake** `d34a9985` | 两测试 20s→60s + `MAN_DAP_RECV_TIMEOUT_SECS` 可调 + 失败带秒数；仅 harness；dap 107 不变；未复现门满载 flake | `git show --stat`：仅 `crates/lanc/tests/dap.rs`（+20/−2）+证据/待修；无产品代码；修复说明如实“未复现根因”；属 harness 超时缓解 | **harness 缓解，非产品缺陷修复证据/非根因证明**；dap 计数未变；记录，不单列新发现 |
| D5 | **docs 六期** `2b11e209` | GL-06 D0.7 16 模块/81 tests/4,631 行；GL-05 QEMU 8/8；顶层片段清点；QEMU CI 提案；F1–F8 路由；教程/HTML 306,698 | 静态计数：16 文件/4,631 行/81 `#[test]`，与 `gl-06-dogfood-d0.json` 一致；QEMU JSON `summary={total:8,examples:7,passed:8,failed:0,new_flow:PASS}`（18:10:18；`lanc` 13:12 未重建；x86_64 QEMU 目标机）；**从 `2b11e209` 取教程 md 临时重建 → 306,698 B/`10f743b9…` = 桌面 HTML（18:16:54）→ MATCH**；F1–F8 路由文档：F1–F5/F8 边界/限制、F6/F7 正面证据、借用误报 0 | **D0.7 计数/QEMU 8/8/HTML 六期增量均核实**；**GL-05/GL-06 仍未完成**；F1–F7 Lead 决定暂不改 22、**F8 待路由** → 新发现 IR-17；IR-13 六期增量核实（七期 WIP 另计） |
| D6 | **主线 Linux full** `027fb10f`/`b4608abb`（含 `efe1b0f0` 注解） | 四跑：首跑 preflight 失败；2/3/4 跑 preflight 通过、`cargo test --workspace` exit 101；TAIL 注解未出现（仍仅 exit 101）；加 `::error::TAIL:` 末 15 行；B4-R5 暂停收口；未绿；下一轮本地 WSL/VM 完整日志或 step summary/不重定向/分 crate | 读 `linux-full-ci-job`、台账 R5、manifest `linux_full_ci.runs`；`git show 6aa0b1c5:.github/workflows/ci.yml` 确认 TAIL 代码在 run 4 提交内；**代码静态分析（IR-15）**：step 用 `shell: bash`，GHA 默认模板启用 `-e`（`bash --noprofile --norc -eo pipefail {0}`），脚本仅 `set -uo pipefail`、未 `set +e`；`cargo test ... > log` 返回 101 时 **`-e` 立即退出**，`code=$?`/tail/注解/`exit $code` 不会执行 → 与“TAIL 从未出现、仅 exit 101”一致；`Ignored` 步骤同写法；无 gh 无法验证运行器实际 shell，但可静态确认显式脚本未清 `-e`；日志/artifact 403/401 不可读；4 次 run id/commit/时间见 §4 | **Linux full 未绿（4 跑，2–4 跑 exit 101，未进 ignored/QEMU/H1）；不计 GAP-25/L-01/1.0**；**IR-05 维持 OPEN**；新增 **IR-15 [P1]**；IR-10/11 维持 PARTIAL；不写 live CI 通过 |
| D7 | **D105/D106 NPU/VM 口径** | D105：1.0 NPU 项按模拟/契约基线（GAP-32a；不要求真实硬件）；真实硬件/性能/认证另列 GAP-32b（不宣称）。D106：真实卡目标收窄华为 Ascend（Ascend 310P/910B、Atlas 300I 等；其他品牌不承诺/不实现/不测试；硬件数月后；首选 PCIe 推理卡，开发板非必需；宿主 Linux+PCIe+CANN；CANN 软件开源≠硬件/驱动/固件开源） | 读 `19` §4.28/§4.29、`25` §8/§9、`22` GAP-32a/32b、`HANDOFF`/`AGENTS`：口径一致；**仅设计 v0.1；无实现/模拟后端/契约证据；无硬件**；GAP-32a/32b 均 ⬜；D105 不改变 Gate-L 定义/顺序；1.0 仍要求全部设计清单项（NPU 模拟基线须在 1.0 前完成，但不属 Gate-L）；未发现“已支持 NPU/1.0 NPU 已完成”宣称 | **口径记录，不改变 Gate-L/候选 C 的 L2 复评范围**；**1.0 仍未完成（GAP-32a 开放）**；不得写 NPU 已支持；候选 C（Gate-L）≠ 1.0 发布候选 |
| D8 | **VM 探针/P4** `6042dd14`/`5d3b88f3` | VM/clean-env 矩阵；本地 QEMU Alpine 最小探针（TCG，58.9s）；VM≠真机；不下载/不 cargo/不构建；P4 审计 | 读 `verify-vm-minimal-probe.{md,json,transcript.txt}`：Alpine 3.22.8/kernel 6.12.115-0-virt；TCG；`-nic none`；仅 `wget`、无 rustc/cargo/clang/gcc/make/git/python3/curl/ld.lld/llvm-as；PID1=init/root；`NET_OK`；`ok=True`；JSON `parsed.net_interfaces`/`root_entries` 受 ANSI/echo 影响（transcript 权威，L61–62 `lo`）；**探针≠clean full/安装升级回滚/离线验收/Linux full/真机**；P4 明示边界与待办；WSL/镜像/ISO 待资源 | **VM 路线最小可行性证据成立**；不关闭 IR-06/F-04；不写 clean VM/真机通过；IR-06 更新为“VM 部分 vs 真机”；探针解析问题并入 IR-16 |
| D9 | **VM 重启后/WHPX（in-flight，未提交）** | 重启后 Hyper-V/WSL 功能 Enabled；WHPX 探针成功；WSL 未安装/更新慢；postrestart 审计；P5 审计 | 读 untracked `verify-vm-whpx-probe.*`（18:53:33，37.9s，`success=True`；QEMU 输出 `Windows Hypervisor Platform accelerator is operational`；`-kernel/-initrd/console=ttyS0` 串口正常；Alpine 同前；`/sys/class/net`=`lo`；仅 `wget`；非致命 WHPX MSI 警告；显式 labels/not_verified）与 `verify-vm-env-audit-postrestart.json`（features Enabled、HypervisorPresent=True、vmms/vmcompute Running；`wsl --version` 报需 install；wsl.exe 更新进行中）；P5 readiness（1/17/4/6/1/2）、regen（stale 12/ok 0/missing 2/drift 8）、dist/out 8 findings | **WHPX 可用（实测）；WSL 当前不可用；glibc VM 需 cloud image 同意；Windows VM 需 ISO/许可**；P5 **未提交** → 不作为已落盘证据；VM 口径/环境列表问题 → IR-16；不关闭 IR-06 |
| D10 | **HANDOFF** | 单份；IR-14 规则；“18:50 恢复/IR 状态/F 线/VM” | 现 `HANDOFF.md` **64 行/7,041 字符/1 个 H1**；无旧副本追加；行 41/42 有重复句（“Linux 全量=…”“锁空闲；…”重复）与部分滞后（IR-05 仍写“首跑 preflight 失败/新 run 待”；F-02 仍写 WIP；task-11 写六期进行中；IR-13 增量只列五期 305,529；VM 条同时含旧“干净 VM ENV_BLOCKED”与新增“VM 可用”） | **IR-14 维持 CLOSED（P2）**；无旧副本追加；行文重复/滞后记入 IR-12/IR-16；再追加旧副本即重开 |

---

## 3. 新增发现（P3）

### IR-15 [P1] Linux full 第 2/3/4 跑 `cargo test` exit 101 未定位；失败日志不可读、TAIL 注解未生效（CI 诊断/可观测性缺口）

- **事实**：四跑（run id/commit 见 §4）；第 2–4 跑 preflight 通过，`cargo test --workspace --no-fail-fast` exit 101（约 6.7–7min）；ignored/QEMU/H1 均 skipped；check-run 仅 `Process completed with exit code 101`（+Node warning）；`linux-full-logs` artifact 需鉴权（403/401），本机无 gh/token 不可读；第 4 跑已含 `::error::TAIL:` 末 15 行注解代码仍未见注解。
- **静态根因候选（本评审代码阅读，需主线/Lead 验证）**：`ci.yml` 的 `cargo test` step 用 `shell: bash`（GHA 默认模板 `bash --noprofile --norc -eo pipefail {0}`，即 `-e` 开启）；脚本只写 `set -uo pipefail`、**未清 `-e`**；`cargo test ... > linux-full-test.log 2>&1` 返回 101 时 `-e` 立即终止该 step，后续 `code=$?`/`tail`/`::error::`/`exit $code` 均不可达 → 与“仅 exit 101、TAIL 从未出现”一致（`Ignored gate tests` step 同写法亦受同样影响）。本机无法访问 GHA 运行器/日志，故这是**静态解释候选**，非已证根因。
- **影响**：无法区分编译/链接错误、测试 FAILED/panic、OOM/被杀、QEMU/工具差异；GAP-25/L-01/IR-05 无法推进；CI 观察期无法定位首因；`continue-on-error` 下更不应把“工作流绿”误读为通过。
- **关闭条件**：取得**可读完整日志**（本地 WSL/glibc VM 或 GHA token/归档/step summary/不重定向/分 crate）；定位并修复首因；`linux-full` 自身 conclusion=success + 无 FAILED/panicked + 跳过仅 expected（skip audit）+ 工具版本/日志归档；观察期退出；之后才可计 GAP-25/L-01。
- **Owner**：主线（Linux full 修复/CI 诊断）+ Lead（CI 改动批准）+ verify（日志/skip 审计/环境）。
- **建议**：① 把 step 改 `set +e` 或 `cargo test ... || code=$?`（并核 `shell: bash` 默认 `-e`）；② 失败时 `tail`/grep 写 `$GITHUB_STEP_SUMMARY` 或直接输出（不重定向），artifact 保留；③ 分 `--no-run` + 分 crate/测试定位；④ 本地 WSL（待装）或 QEMU glibc VM（WHPX 已实测可用，需镜像同意）取完整日志；⑤ 未定位前**不得写 Linux full 通过/L-01 关闭/GAP-25 关闭**。
- **性质**：CI 诊断/证据缺口，**非产品缺陷证据**；不改变 P0 不 waiver。

### IR-16 [P2] VM/ENV 证据与口径混合：VM 可用（部分）vs 多处仍写“干净 VM/Fedora/RHEL/离线 ENV_BLOCKED”；探针≠clean full/真机

- **事实**：重启后 Hyper-V/HypervisorPlatform/VirtualMachinePlatform/WSL 功能 **Enabled**、HypervisorPresent=True、vmms/vmcompute Running；QEMU 9.2.94（tcg+whpx）；**Alpine TCG 探针 PASS（18:17，58.9s）**、**WHPX 探针成功（18:53，37.9s；串口正常）**；**WSL 未安装/更新未完成**（`wsl --version` 报需 install；wsl.exe 更新进行中）；本地 glibc VM 需 cloud image 同意（未下载）；clean Windows VM 需 ISO/许可；GHA clean runners 可行（无 gh 回填受限）；**clean full 安装/升级/回滚/离线、glibc full/deb/rpm、Fedora/RHEL、Linux full 完整日志、真机/物理 UEFI/板卡/NPU/物理 air-gap 均未验证**。
- **口径不一致（证据）**：
  - `AGENTS.md` §2 环境条仍写“本机无 WSL/Docker/Linux VM”“**真机/干净 VM/Fedora/RHEL/离线/arm64 仍 ENV_BLOCKED**”；
  - `env-audit-and-ci-decision` §1/§2 仍为重启前“没有 WSL/Linux VM”；§5 已改“VM 可用于 clean OS/安装/升级/回滚/离线/Linux full（标 VM；不冒充实机）”；
  - `docs/l7/release-notes-1.0.md` L32/L34/L58 仍写“干净 Windows VM 未验（ENV_BLOCKED）”“真机/干净 Linux VM/离线/arm64 ENV_BLOCKED”；L69 仍写“无自动化回滚/降级脚本与演练（R-11/F-02 待做）”（F-02 两片已落，虽未 clean VM）；
  - `17` §3.6.2 #3 仍写“LICENSE=MIT 已加；Linux/VM/arm64 未跑；当前安装面 slim、full 自包含未完成”；#6 “Linux 宿主已 QEMU smoke、arm64/VM 未跑”；L7p 行“签名/rpm/干净 VM 未做”；
  - `verify-release-readiness` P4/P5 的 `ENV_BLOCKED` 列表（GL11D-01/02/03/07/08、REL-05）未按 VM 部分能力分层；
  - `HANDOFF` 行 41 同一行并存旧“真机/clean VM/Fedora/离线/arm64 仍 ENV_BLOCKED”与新“VM 可用于 clean OS/…；真机/物理 UEFI/板卡/NPU 仍 ENV_BLOCKED”。
- **影响**：候选 C/1.0 环境清单与 F-04/IR-06/GL-11d 判定可能被误读：① 把“VM 可行/已探针”写成“clean VM 已验/真机通过”；或 ② 把已可做的 VM 路线仍标 ENV_BLOCKED 而阻塞 F-04/安装升级回滚证据。VM 探针 JSON `parsed.net_interfaces=[]`、`root_entries` 带 ANSI 转义（transcript 权威）→ JSON 不能单独当字段证据。
- **关闭条件**：统一口径（AGENTS/env-audit §1–2/17 §3.6.2 #3/#6/release notes/readiness/HANDOFF）：**VM 路线可行但 clean 安装/升级/回滚/离线/glibc/Fedora/RHEL 仍“待实跑”（标 VM；非 ENV_BLOCKED 的“不可用”，也非通过）**；**真机/物理 UEFI/板卡/NPU/物理 air-gap 保持 ENV_BLOCKED**；明确哪些 VM 证据计入 IR-06/F-04（建议：VM 结果可作 clean-env/离线/升级回滚证据但必须标 VM，不替代真机/物理/认证）；修探针解析（ANSI/echo）；WSL/cloud image/Windows ISO 决策与窗口。
- **Owner**：Lead（口径/17/AGENTS/release notes/环境决定）+ mainline/verify（执行与证据）+ independent/Lead（哪些计入 IR-06）。
- **关联**：IR-06 保持 OPEN（真机/物理仍 ENV_BLOCKED；clean VM/Fedora 等未跑）；IR-12 部分（release notes 回滚/VM 陈述滞后）；F-04 待环境回填。

### IR-17 [P2] D0.7 F8（开区间切片 `s[i..]` 不支持）与 F1/F2/F4/F8 未登记 22/GAP

- **事实**：D0.7 新发现 **F8**：`let t: &str = s[i..]` → `E-PARSE-EXPR: 这里需要表达式，却看到 ]`；`s[i..3usize]` 通过；需显式终点。分类：解析器/人体工学（GL-04f/GAP-19 候选；非安全/非误报）。F1（含 `&str` 字段结构体不可从函数返回，GAP-01/GL-04b）、F2（`Vec<String>` 非 Copy 只读访问，GAP-03/GL-11c）、F4（`i32 as char` 非法，GL-11c/GL-04f）、F3/F5 已文档化；F6/F7 正面证据；借用误报 0（4,631 行）。
- **现状**：`gl-06-d0-findings-routing` 已分诊并给路由建议；**Lead 决定 F1–F7 暂不改 22 章**（保留路由文档，后续决定 F1/F2/F4 是否登记 GAP 备注）；**F8 待 Lead 路由**；未改核心/测试/22。
- **影响**：**已知限制未进权威 22/GAP 表**（F8/F1/F2/F4），候选 C/1.0 冻结时可能被误读为“无此边界”或重复发现；F8 影响教程/手册写法与 D1 设计输入；不属 P0/Gate-L 安全缺陷，不影响本次不通过结论。
- **关闭条件**：Lead 对 F8（及 F1/F2/F4）作出路由：登记为 22 GAP/GL-04f/GAP-19 备注（一句话+最小复现指针）或明确“接受为已文档化限制（不进 22）”并同步教程/`14`；候选 C 冻结前完成决策；不改语言行为除非 Lead 另立需求。
- **Owner**：Lead（路由）+ 主线（如需核心/22）+ docs（教程/文档同步）。
- **关联**：GL-04f/GAP-19/GAP-01/GAP-03/GL-11c；D0.7 证据；F1–F8；IR-17 新。

---

## 4. Linux full 四跑事实表（主线记录；本评审未读 GHA 日志）

| 跑 | run id | commit/head | Preflight | `cargo test --workspace` | 备注 |
|---|---|---|---|---|---|
| 1 | `51025163299` | `afd2f32f` | **失败**：缺 `qemu-system-riscv64/32` | 未进测试 | `d78d3c94` apt 追加 `qemu-system-riscv` |
| 2 | `51027014642` | `d78d3c94` | 通过（13 工具 + LLVM 23.1.7 + QEMU/OVMF） | **exit 101**（约 7min） | 失败行注解无命中；artifact 27,028B 需鉴权；ignored/QEMU/H1 skipped |
| 3 | `51030744259` | `23a6f005`（含 `efe1b0f0` 注解） | 通过 | **exit 101**（约 6.7min） | 注解仅 exit 101 |
| 4 | `51033858287` | `6aa0b1c5`（含 `027fb10f` TAIL 注解） | **通过** | **exit 101** | TAIL 注解未出现（仅 Node warning + exit 101）；logs 403/artifact 401 |

- 观察期 `continue-on-error: true`：`linux-full` 自身失败；**不计 GAP-25/L-01/1.0**；不得写 Linux 全量通过。
- 本评审静态核对：`git show 6aa0b1c5:.github/workflows/ci.yml` 含 TAIL/错误注解代码；step 仅 `set -uo pipefail`（未清 GHA 默认 `-e`，见 IR-15）。
- 下一步（主线/Lead/verify）：WSL（未装/更新慢）或 QEMU glibc VM（WHPX 已实测可用；需 cloud image 同意）取完整日志；或 CI 诊断修复（`$GITHUB_STEP_SUMMARY`/不重定向/分 crate/`set +e`）；定位后修复 → 连续绿 → 移除 `continue-on-error` → 再计 L-01/M-03。**候选 C 前必须完成**（见 checklist）。

---

## 5. 矩阵状态变化（P3；详情见矩阵/状态 JSON）

| IR | 严重度 | task-9 后 | P3（18:50–19:0x） | 依据/备注 |
|---|---|---|---|---|
| IR-01 | P0 | OPEN | **OPEN** | 无 Gate-L 通过变化；P5 readiness 1/17/4/6/1/2、ready=false；P0 三 GAP 未关 |
| IR-02 | P0 | OPEN | **OPEN** | 22 GAP-03/07/25 仍 PARTIAL；无关闭证据；B4-R5 仅 Linux CI 迭代；P0 不 waiver |
| IR-03 | P0 | OPEN | **OPEN** | 29/29 executed=0；F-02 两片仅本机夹具局部 FI/升级回滚；P0 损失无隔离/clean-VM 验证 |
| IR-04 | P1 | PARTIAL | **PARTIAL** | P5：stale 12/ok 0/missing 2/drift 8；conformance `4dd21e9`；realbench/linux-audit `30c05ef6`；elf `cde047e`；候选 C 未冻结；原始门日志未归档 |
| IR-05 | P1 | OPEN | **OPEN** | Linux 4 跑；2–4 跑 exit 101；TAIL 未出现；日志不可读；未绿；观察期；本地 WSL/VM 待；新发现 IR-15 |
| IR-06 | P1 | OPEN/ENV_BLOCKED | **OPEN（VM 部分 vs 真机 ENV_BLOCKED）** | Alpine TCG 探针 PASS（58.9s）；WHPX 探针成功（37.9s，in-flight）；Hyper-V/WSL 功能 Enabled；WSL 未装；clean VM/glibc/Fedora/RHEL/离线/回滚未跑；真机/物理 ENV_BLOCKED；新发现 IR-16 |
| IR-07 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | F-01 `0ad68c9d` 已核；**F-03 未做**；F-05 hook 未做；`dist/out` 8 findings、stage 3；按 Lead 等 F-03+Strict；**未关闭** |
| IR-08 | P1 | OPEN | **OPEN** | F-03 未做（dist/out 旧；SHA 12-19；Inno exe 18:16 未入 sums/manifest）；F-02 余项；F-05 hook；F-04 未回填；F-06 done；F-07 done；F-01 等 F-03 |
| IR-09 | P1 | PARTIAL | **PARTIAL** | 本 P3 交付；仍 L2 只读、无候选 C 复评/响应闭环/L3；R-09/GAP-31 未签核；GL-09/10/11 仍 PARTIAL/未关 |
| IR-10 | P2 | PARTIAL | **PARTIAL** | R-06 已落；B4-R4 门 912.6s 记录；R-06 docs step 本地门 PASS；R4 CI（`51025163299`）主线程记 windows/ubuntu/arm matrix 绿（含 R-06 step）——**无 gh 未独立核验**；R5 四跑仅 linux-full 记录；失败日志 403/401；原始门日志未归档；F-05 provenance hook 未做 |
| IR-11 | P2 | PARTIAL | **PARTIAL** | 18 §1/§7、BI、R-06 已落；`contract-bi` 0 fail/0 warn（task-9 独立）；R-06 CI 实跑/日志待回填/核验；R-03 termcheck/BI 单一源未决；R-06 新注解链失效（IR-15） |
| IR-12 | P2 | PARTIAL | **PARTIAL** | F-07 release notes 已重写（2026-12-22 草案；但回滚“待做”/VM ENV_BLOCKED 陈述滞后）；manifest 更新（B4-R5、`linux_full_ci.runs`、commit 027fb10f）；**仍陈旧**：`gates.gate_l`（2530 字）、`open_p0`/`open_p1`（22）、`22` GAP-07/GAP-31、17 §3.6.2 #3/#6（LICENSE=MIT 等）、AGENTS/env 口径、HANDOFF 行 41/42 重复；历史标签说明 |
| IR-13 | P2 | CLOSED_BY_REVIEW | **CLOSED_BY_REVIEW**（六期增量已核） | 六期 `2b11e209`：committed-md 重建 306,698/`10f743b9…` = 桌面 HTML（18:16:54）→ MATCH；五期 305,529 增量随六期 md 已覆盖；**docs 七期 WIP**（tutorial md 18:52:28 未重建）→ 增量待复评，不重开（提交后复核） |
| IR-14 | P2 | CLOSED_BY_REVIEW | **CLOSED_BY_REVIEW** | HANDOFF 64 行/7,041 字符/1 H1；无旧副本追加；F-02/F-05/F-07 行已更新；行 41/42 重复句、IR-05/F-02/增量描述滞后 → IR-12/IR-16 记；再追加旧副本即重开 |
| IR-15 | P1（新） | — | **OPEN** | Linux full exit 101 未定位/日志不可读/TAIL 未生效（静态根因候选 `-e`） |
| IR-16 | P2（新） | — | **OPEN** | VM/ENV 口径混合；VM 部分（探针/WHPX）vs clean full/真机；探针 JSON 解析失真 |
| IR-17 | P2（新） | — | **OPEN** | F8 待 Lead 路由；F1/F2/F4/F8 未登记 22/GAP；已知限制表一致性 |

- **关闭数**：首期 13 项仅 IR-13（P2）关闭；新增 IR-14（P2）关闭；**P0/P1 0 项关闭**；当前 `CLOSED_BY_REVIEW`=2（IR-13/IR-14），其余 15 项未关闭（IR-01..IR-12 除 IR-13、IR-15/16/17）。

---

## 6. 在途/未覆盖

- **在途（未提交/未审）**：verify P5（WHPX/postrestart/Linux-run4/P5 审计/plan/索引/脚本）；docs 七期（教程/片段/dogfood 2 新模块/HTML 待重建）；修复 F-03（审计时未落盘）；主线 B4-R6（WSL/glibc VM 日志定位）；QEMU CI 提案（docs 已提，Lead 原则批准；未实现）；F-04 环境回填。
- **未覆盖（L2 限制）**：cargo/check/全量门/QEMU/VM/安装器/构建/下载镜像；GitHub Actions/release 实际运行与日志/artifact（无 gh/token）；候选 C 冻结与复评；L3/外部审计；真实硬件/物理 UEFI/板卡/NPU/物理 air-gap/多机；损坏性/断电/权限/离线实跑；NPU 模拟基线实现（未做）。
- **不作为证据**：P5/untracked JSON、WIP 脚本/文档、WHPX 探针（in-flight）、QEMU 目标机（≠真机）、夹具包（≠真实 full 载荷）、本地宿主测试（≠clean VM/隔离）、VM 探针（≠clean full/Linux full/真机）、`continue-on-error` 工作流绿（≠linux-full 通过）。
- **无候选 C / 无 Gate-L / 无 1.0 / 无发布声明。**

---

## 7. 待 Lead/用户决策（P3）

1. **Linux full exit 101 / 日志**：WSL 更新继续/取消/换 MSI；是否批准下载 cloud image（Debian/Ubuntu/Fedora/Rocky ≈0.3–0.7GB）做本地 QEMU glibc VM；Windows ISO/许可（本地 Windows VM）或仅 GHA windows-latest；CI 诊断改动（`set +e`/step summary/不重定向/分 crate）与 token/E-11。
2. **VM 口径/证据计入**：确认 IR-16 分层（VM 可行但未跑/待做；真机/物理 ENV_BLOCKED）；哪些 VM 结果计入 IR-06/F-04（建议：可作 clean-env/离线/升级回滚证据，必须标 VM，不替代真机）；修探针解析。
3. **F-03/F-01/F-02/F-04/F-05**：F-03 重建窗口（修复优先）；F-01 关闭范围（默认等 F-03+Strict）；F-02 余项/F-04 环境/F-05 release.yml 挂接 owner（Lead/verify/主线）与批准。
4. **F8/F1/F2/F4 路由**：登记 22/GAP/GL 备注，或明确接受为已文档化限制（候选 C 前定）。
5. **IR-12 刷新**：`22` GAP-07/GAP-31、`manifest.gate_l`/`open_*`、17 §3.6.2 #3/#6、AGENTS/env、release notes（VM/回滚）、HANDOFF 重复/滞后、历史标签说明。
6. **R-06 CI 实跑/回填**：Windows/matrix 与 docs step 的 run id/日志/结果；CI 注解链修复；原始门日志归档。
7. **D105/D106**：1.0 NPU 模拟基线（GAP-32a）纳入后续 1.0 清单/候选 C 之后；真实华为卡 GAP-32b 不阻塞 Gate-L；不宣称；预算/购买时机用户定。
8. **候选 C**：冻结时点/编排/证据包/复评范围（L2 或 L3）/R-09/GAP-31 签核；见 checklist。
9. **HANDOFF 追加风险**：两次复现已立规则；本轮单份；若再追加请立即修并重开 IR-14。

---

## 8. 诚实声明

- 本文件为 **L2 只读** P3 delta；未运行 cargo/check/QEMU/VM/构建/安装器；未访问 GitHub 运行/日志/资产；未改被审对象；未宣告候选 C/Gate-L/1.0/发布通过；未替任何线宣布修复；未 waiver P0。
- 所引 verify P4/P5、docs、修复、主线证据均为**原线声明/记录**；本评审仅对可只读核对部分独立核实（提交/文件/计数/hash/脚本/JSON/transcript/docs）；未核实部分明确标注“未独立核验/待回填/在途”。
- 结论：**Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；P0 不得 waiver；L2 保持；候选 C 未就绪**。
