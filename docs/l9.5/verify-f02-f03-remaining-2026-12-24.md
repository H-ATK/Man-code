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
| **B01 交互双击/UAC** | FI-B01 | **EXECUTED_VERIFY（限定）**：手工非管理员（env.admin=false）双击 C3、当前用户、**未弹 UAC**（用户观察）；E4/doctor0/manifest0.1.0/hello rc0；raw `verify-winfi-round2-b01-raw.json` | 已执行（手工/UAC 用户观察/单次；截图+hello 记录在用户/Lead 处） | 无需（归档截图可选） |
| **B02/B03 0.1.0↔0.1.1 版本夹具** | FI-B02/B03 | **EXECUTED_VERIFY（限定）**：v2 manifest 0.1.0→0.1.1→0.1.0；B03 卸载 exit0/1s/全清；0.1.1=同 E4 payload（verify-only） | 已执行（同 payload/elevated token/单次） | 无需 |
| **B04 Windows 中断** | FI-B04 | **PARTIAL（未通过；FI-FIND-05/IR-41 候选）**：中断遗留**陈旧 unins000**；重装 rc0 完整且**新建 unins001/注册表→unins001**（双卸载器）；脚本硬编码 unins000→陈旧路径 exit1/90s/残留；D01_clean 非 fresh；**真实路径（注册表 unins001/开始菜单）未测**；fresh 卸载 exit0 全清 | **归因更正（P19c/D150）**：不写"产品卸载失败/重装未修复"；真实异常=双卸载器/恢复清理不完整；**FI-FIND-05 候选 P2（真实路径失败或残留 unins*→P1；P0 不成立）；IR-41 [P2] 候选**；repro v2 实际卡点=hash 锁（`[B] reinstall C3` 后对锁定 `unins001.dat` `Get-FileHash`→null→terminating error；非 `.lnk`）；**partial 回收：A 注册表 `unins001` 卸载 exit0 但残留 `unins000.exe/.dat` → P1 证据候选**；B 未执行；**repro v4**（安全 hash 重试/不抛；重装重试；增量 progress/partial；硬超时；不执行 `.lnk`）待跑→P19d；**B04 不关闭；不轻放；P0 不 waiver** | **Lead/用户**（clean guest 跑 repro v2，约 3–4min）+ Lead/independent（P19d 定级） |
| **D01 Windows 回滚失败** | FI-D01 | **EXECUTED_VERIFY（限定）**：损坏 C2 exit1 安全、缺失无操作、合法 C2→be292d70、C3→E4；卸载 exit0 全清 | 已执行（损坏夹具=前1MiB截断；elevated token） | 无需 |
| **E03 Windows DLL/CRT/入口** | FI-E03 | **PARTIAL（覆盖补齐）**：v2 baseline build rc0；入口不可执行；DLL=0 static CRT N/A；缺 clang/lld-link/LLVM/libvcruntime 检出+可行动；缺 ld.lld build rc0（Windows N/A）；缺 ucrt.lib build rc0（未触发）；Linux 入口/LLVM/lld 已覆 | **仍 PARTIAL**：ucrt.lib 未验证/ld.lld N/A/DLL N/A/CRT 未逐一（Lead 口径；可选追加）；不阻断 | verify 已做；可选 Lead/用户 |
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
- **窗口 run1 + v2 + B01 已完成 → 复核归并（`verify-winfi-round2-v2-review-2026-12-24.*`；29FI 27/2/0/0；不写 29/29）**：B01 手工非管理员/未弹 UAC→EXECUTED（限定）；B02/B03→EXECUTED；D01→EXECUTED；**B04 保持 PARTIAL+候选（P19c/D150 更正：中断遗留陈旧 unins000；重装新建 unins001/注册表→unins001；脚本硬编码 unins000 跑陈旧路径；真实路径未测；FI-FIND-05 P2/IR-41 P2 候选；P0 不成立；repro v2 待→P19d）**；E03 仍 PARTIAL（覆盖补齐）；F-02/F-03 仍 OPEN；不发布；P0 不 waiver；L2。
- **未执行/阻塞**：Windows 窗口项（B01/B02/B03/B04/D01/E03-Windows）→ **需 Lead/用户窗口**（用户醒着；脚本/夹具已备，约 3–6 分钟）；物理/arm64/真实断电→ENV_BLOCKED/需用户签；C+3 Rocky/RHEL/Fedora→环境/可选；Inno 内部→限制。
- **不写**：不写 29/29、不关 F-03/F-02、不发布；C+3 内部冻结/非 release-ready；P0 不 waiver；L2。
- **B04 repro v3.1 挂起 + v4（2026-12-24 12:2x）**：v3.1 停点=fresh uninstall 后/Save-State 前后（partial 已回收）；v4 拆分 Mode A/B（各约 60–90s；无 fresh；无 log_tail；每步+Save 前后日志；安全 hash；硬超时；预算 120s）待重启 VM/guest 控制台跑→P19d；B04 保持 PARTIAL+候选；F-03/F-02 仍 OPEN。
- **B04 v4 结果（2026-12-24 12:16–12:17）**：A 注册表 unins001 + B Start Menu target 均 exit0；reg/menu/PATH 清；残留 unins000.exe/.dat + prefix；**P1 条件确证 → FI-FIND-05 P1 / IR-41 P1 OPEN**；P0 不成立；B04 保持 PARTIAL+候选；repair task-36；P19e；F-03/F-02 仍 OPEN（不关）。
- **IR-42 [P0] OPEN（R-12/R20 回归；2026-12-24 13:0x）**：R20 回归（旧 a3 FP + 新 b3 unsound FN）；R20 CI/回填暂缓/无 backfill；R20 不计 clean 收口；若回填须标 IR-42；R21 WIP（check.rs +45 未提交；12:26:41 快照 11/11 临时观察非验收）；GAP-03/GL-11c OPEN；C+3 不受影响；B04 task-36 WIP（inno.iss +10；未提交）；IR-41 P1 不关；F-03/F-02 仍 OPEN；29FI 27/2；P0 不 waiver；L2。
- **B04 repair-496 + R21（2026-12-24 13:4x）**：repair `89e7dfbe`/`4c014919`（`[InstallDelete]`+`[UninstallDelete]` unins???；31 ALL PASS；full TEMP `feb2fe1d…` A/B/fresh 零残留；基线 F2P）证据已审；**P20b 干净 VM 待跑**（`scripts/verify-winfi-b04-p20b.ps1`；single unins000/target=unins000/exit0/零残留）；B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 不关闭；R21 `4c6c80c2` 门过/verify 11/11（R21 CI/回填待；R20 HOLD；归因待 P21；IR-42 OPEN）；F-03/F-02 仍 OPEN；C+3 不受影响；29FI 27/2；P0 不 waiver；L2。
- **P21 归因定论（2026-12-24 13:2x）**：IR-42 非 R20（P20 撤回；R5+R1 既有；R18 依赖；R18/R19/R20 受影响）；R21 修复 11/11+24/24；IR-42 仍 OPEN（R21 CI 51512273795/回填、docs 更正、R18/R19 确认/代码链接受、P21b）；R20 HOLD；B04 P20b 待跑；F-03/F-02 仍 OPEN；C+3 不动；29FI 27/2；P0 不 waiver；L2。
- **B04 P20b PASS + R21 CI（2026-12-24 13:2x）**：**P20b clean-VM PASS 4/4**（Fresh/A/B/L；单一 `unins000`；target=`unins000.exe`；卸载 exit0；prefix/unins/menu/reg/path 全清；fresh clean；L 旧 C3 中断→新装→单一 000；无残留/双卸载器）；归档 `b04-p20b/vm-2026-12-24-run3/`；**B04 保持 PARTIAL+候选；IR-41/FI-FIND-05 P1 OPEN 不提前关闭**（待 independent P20b/Lead/C+4/关闭流程）；R21 CI `51512273795` success + 回填 `dd410ec0`；归因/docs 更正（非 R20）；R20 HOLD；**IR-42 仍 OPEN**（R18/R19 或代码链接受 + P21b）；F-03/F-02 仍 OPEN（B04 P1 修复不等同 F-03/F-02 关闭）；C+3 不动；29FI 27/2；P0 不 waiver；L2。
- **P21b 闭环同步（2026-12-24 13:4x）**：**IR-42 CLOSED_BY_REVIEW（P0）；IR-41 CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**；B04 修复后构建 → **EXECUTED_VERIFY（限定非 C+3；P20b 4/4）**；**C+3/E4 旧构建 B04 仍 PARTIAL；C+4 待用户**；29FI **28/1/0/0**（E03 PARTIAL；非 29/29）；v26 42/CLOSED 26/OPEN 7（P0 3）；readiness c3 4/24；R22 a62031e6 门 910.1s/1796、CI 51517506048 待回填；R20 HOLD；**F-03/F-02 仍 OPEN**（B04 fixed-build 不等同 F-03/F-02 关闭）；C+3 冻结；无发布；P0 不 waiver；L2。
