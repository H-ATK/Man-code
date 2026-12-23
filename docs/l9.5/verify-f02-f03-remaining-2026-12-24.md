# F-03 / F-02 余项状态与并行推进（verify；2026-12-24 07:3x；task-24）

> **口径**：F-03/F-02 **仍 OPEN，不擅自关闭**；F-04 带限制关闭不变；C+3 内部冻结/非 release-ready/未发布；不发布；P0 不 waiver；L2。本文件 = 逐项"执行/未执行/阻塞/需要谁"，供 Lead/independent P18 与后续收口。**不写 29/29**；29FI 当前 **23/6/0/0**（余 B01/B02/B03/B04/D01/E03；本 task 正在并行推进）。
> 关联：`verify-29fi-execution-plan-2026-12-24.{md,json}`、`verify-release-readiness-2026-12-24-c3.{md,json}`、`verify-winfi-round2-runbook-2026-12-24.md`、`verify-c03-runtime-capture-2026-12-23.*`、`verify-winfi-c3-review-2026-12-23.*`、`verify-ir38-linux-d03-repro-2026-12-23.*`。

## 1. F-02（故障注入/安装健壮性）余项

| 项 | 映射 | 现状（2026-12-24 07:3x） | 执行/未执行/阻塞 | 需要谁 |
|---|---|---|---|---|
| Linux A 组 7/7 | FI-A01..A07 | EXECUTED（含 IR-36 副本复跑 A01/A02） | 已执行（限定：只读/副本） | — |
| Linux deb/rpm/tar 安装/卸载/升级/回滚 | B06/C01/C02/B04/D01/D03/D04 | EXECUTED（clean VM 19/19、ENOSPC、后期硬中断限定、IR-38 复现） | 已执行（VM/TCG 限定） | — |
| Rocky 10 dnf / Fedora / RHEL | B07 | Rocky 10 dnf EXECUTED；Fedora 43 dnf 未单独重跑；C+3 Rocky/RHEL/Fedora 未复测 | 部分；C+3 未复测（IR-35） | 环境/Lead（C+3 复测可选） |
| Windows C+3 full/portable/Inno、C+2↔C+3 升级/回滚、B05/B08/B09/D03/D04 | — | EXECUTED（Lead WinFi 20:1x；verify 复核限定：同一 VM 清理/在线/无抓包） | 已执行（限定） | — |
| **B01 交互双击/UAC** | FI-B01 | **PARTIAL**（silent 非管理员 PASS；交互/UAC 未自动化） | **脚本/runbook/夹具已备（`verify-winfi-round2-runbook`；`scripts/verify-winfi-round2.ps1`；0.1.1 `9856abc1…`）→ 待窗口** | **Lead/用户**（用户醒着；UAC/向导点击） |
| **B02/B03 0.1.0↔0.1.1 版本夹具** | FI-B02/B03 | **PARTIAL**（同版本 C+2↔C+3 PASS；版本夹具未跑） | **0.1.1 夹具已构建（verify-only；`9856abc1…`）+ 夹具目录/SHA；脚本自动 0.1.0→0.1.1→0.1.0 → 需窗口** | **Lead/用户**（Win11 窗口；静默自动） |
| **B04 Windows 中断** | FI-B04 | **PARTIAL**（Linux 早期+后期限定；Windows 中断/快照恢复未做） | **脚本含静默安装强杀+重装恢复（非断电/快照）；需窗口** | **Lead/用户** |
| **D01 Windows 回滚失败** | FI-D01 | **PARTIAL**（Linux 旧资产截断/备份冲突/自动回滚；Windows 失败注入未做） | **脚本含损坏 C+2/缺失旧资产/合法回滚（`C2-CORRUPT` 夹具）；需窗口** | **Lead/用户** |
| **E03 Windows DLL/CRT/入口** | FI-E03 | **PARTIAL**（full 缺 LLVM/portable slim 已验；DLL/CRT/入口未注入） | **Linux 入口/LLVM/lld 注入已完成（`verify-e03-linux-entry-llvm-2026-12-24.*`；入口 rc127/clang/ld.lld/LLVM 可行动）**；**仍 PARTIAL**：Windows 入口/LLVM/lld-link/CRT 库注入待窗口（脚本）；full static CRT 无独立 DLL（如实记录） | verify（Linux 已做）/ **Lead/用户**（Windows） |
| 物理硬断电 / 真实 UEFI / arm64 / 真实 air-gap | B04 物理侧/C01 等 | **ENV_BLOCKED/需用户签**（VM/TCG 非物理；C03 限定） | 未执行；不 waiver | **用户**（环境/签核；如无硬件则记录限制） |
| Inno 内部未本地读 | — | 限制（记录）；rpm 经 WSL 审；Inno 内容非本地解包 | 未执行（限制） | 记录限制 |
| C03 运行态抓包 | C03 | 前次 C+2 限定；**C+3 v1（pcap；LOG 顺序错已更正）+ v2（IPv4+IPv6 LOG+DROP+正控；OS 尝试 235 被拦归因；无产品尝试；post-arm 无单播 egress）** | **已执行（限定）**：`verify-c03-c3-capture-2026-12-24.*`（v1+更正）、`...-v2-2026-12-24.*`；不写绝对零外连 | verify |
| B10 外部数据 | B10 | EXECUTED（既有）；本轮未复跑 | 已执行（不重复计） | — |

- **F-02 关闭条件（不擅自关）**：上面 Windows 窗口项（B01/B02/B03/B04/D01/E03）执行并复核（或 Lead/用户明确限制/接受）；物理/arm64/真实断电有结论或明确限制；C+3 Rocky/RHEL/Fedora 边界明示；Inno 限制记录；C03 补证；F-03/Lead/independent 评估。**当前仍 OPEN**。

## 2. F-03（发布准备度/证据收口）余项

| 项 | 现状 | 阻塞/需要谁 |
|---|---|---|
| C+3 交付面/10 项/clean VM/审计/P11–P16 | E4 `9b504a93`；10 项一致集/Strict/audit/WSL rpm/clean-SDK/clean VM 19/19；P11/P12/P13/P14/P15/P16 复核；D119 冻结候选（内部）；D124–D126 发布冻结 | 无新增；**非 release-ready/未发布**；发布由用户 |
| F-04 | CLOSED_WITH_LIMITATIONS（用户签核+P9；非全过；限制保留） | 不变；不因本 task 改 |
| F-01 | closed（P11/P12 复核）；Linux SBOM 等已覆盖 C+2/C+3 | 不变 |
| F-02 余项 | 见 §1；Windows 窗口项 + 物理/arm64 + C03 补证 | **Lead/用户窗口** + 用户环境/签核 + verify 复核 |
| F-03 证据/P0 signoff | 29FI 23/6（本 task 目标推进）；P0 IR-01/02/03/GAP-03/07/25 OPEN；Gate-L NOT PASSED；1.0 未完成；IR-28/29/35/38/39 OPEN；IR-39 dev-latest R27 仍存在（待用户删/决定，未删前不写已删） | **主线/Lead/用户**（P0/Gate-L/IR-39）；F-03 不关 |
| C+3 冻结/发布冻结 | 内部冻结候选（D119）；发布冻结（D121–D126）；正式发布待 1.0 全清单+全部门+全测试/验收+用户同意 | 用户决定；不发布 |

- **F-03 关闭条件**：F-02 余项收口/明确限制 + P0/Gate-L/29FI/证据链 + 发布检查表/签核由 Lead/用户/independent 定；verify 不代签、不关闭。**当前 F-03 OPEN；F-04 带限制关闭；F-02 OPEN**。

## 3. 本 task-24 并行执行清单（截至 07:3x）

- **已备（verify 范围）**：0.1.1 verify-only Inno 夹具（`9856abc1…`；`Man大文件\winfi-round2-2026-12-24\`，SHA256SUMS/README；不进 C+3/不发布）；`scripts/verify-winfi-round2.ps1` + `run-winfi-round2.cmd`（B01 collect / B02 / B03 / B04 / D01 / E03-Windows 自动采集；PS 语法解析 OK）；`verify-winfi-round2-runbook-2026-12-24.md`（精确步骤/预期/判定/限制；报 Lead/用户窗口）。
- **已执行（限定）**：C+3 clean VM C03 抓包 + IPv4 egress-deny/LOG（`verify-c03-c3-capture-2026-12-24.*`；IPv4=0；IPv6 漏；OS 后台归因）；E03-Linux 注入（`verify-e03-linux-entry-llvm-2026-12-24.*`；入口/LLVM/lld；E03 仍 PARTIAL）。
- **窗口 run1 已跑（Lead/用户；EXIT=0；6/6 夹具 SHA；env.admin=true）→ raw 复核（`verify-winfi-round2-raw-review-2026-12-24.*`）**：**不按通过归并**；有效=B02/B03/B04/D01 核心 + E03 入口不可执行/DLL=0/缺 clang·LLVM doctor；**脚本缺陷**=uninstaller 异步未等待（SD1/SD2→B03/B04 假残留、D01 起 unins=false/uninstall ran=false）与 `Invoke-Cmd` 无 WorkingDirectory（SD3→E03B build=null、E03C/C2/D/E/F `hello 已存在`，构建级注入未验证）；有效证据内**未发现真实产品缺陷**（unins 待 v2 确认）；B04 半装=中断预期残留（重装恢复）；**待 v2 重跑（约 5–6min；清 leftover hello）+ B01 手工非管理员双击/UAC + `-CollectB01`**；结果回来 verify 复核再按实际归并（E03 仍 PARTIAL；29FI 仍 23/6；不写 29/29）。
- **未执行/阻塞**：Windows 窗口项（B01/B02/B03/B04/D01/E03-Windows）→ **需 Lead/用户窗口**（用户醒着；脚本/夹具已备，约 3–6 分钟）；物理/arm64/真实断电→ENV_BLOCKED/需用户签；C+3 Rocky/RHEL/Fedora→环境/可选；Inno 内部→限制。
- **不写**：不写 29/29、不关 F-03/F-02、不发布；C+3 内部冻结/非 release-ready；P0 不 waiver；L2。
