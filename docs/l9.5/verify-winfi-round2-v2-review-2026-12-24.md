# Windows round2：B01 手工 + v2 重跑 raw 复核与 29FI 归并（**B04 归因更正版**）— verify；2026-12-24 08:3x–08:5x（task-24）

> 触发：Lead 08:3x 转来 B01 raw + v2 raw 要求复核归并；**08:4x Lead 转 P19c（`9cb4c11f`）更正**：B04 原归因过强，须更正并补测真实用户路径。本文件 = 更正版；raw 副本 `verify-winfi-round2-b01-raw.json`（SHA `72fc5541…`）、`verify-winfi-round2-v2-raw.json`（SHA `c9f51686…`）+ 日志；归档 `Man大文件\winfi-round2-2026-12-24\`；**B04 repro v2 `scripts/verify-winfi-b04-repro.ps1`（PS parse OK；待 Lead/用户跑）**；**只读 raw；不写 29/29；不关 F-03/F-02；P0 不 waiver；L2**。
>
> **B04 更正（P19c；verify 接受）**：① 中断留下**陈旧 `unins000.exe`**（部分 uninstaller）；② 重装**已新建 `unins001.exe` 并更新注册表 `UninstallString→unins001.exe`**（双卸载器）；③ 原 `Uninstall-Product`（v2 脚本 L97）与旧 repro `Run-Uninstall`（L71）**都硬编码 `unins000.exe`** → 跑的是陈旧 unins000 → exit1/90s/残留；**不是"重装未修复/产品卸载失败"**；④ `D01_clean` **非 fresh**（Clean-Baseline 也跑陈旧 unins000→exit1；随后移动 prefix；D01 fresh 安装+卸载 exit0 全清）；⑤ **真实用户路径（注册表 `UninstallString`=unins001 / 开始菜单 Uninstall 快捷方式）尚未测试**；⑥ 成立的异常 = **中断遗留部分 uninstaller + 重装未清理陈旧 unins000（双卸载器/恢复清理不完整）**；陈旧 unins000 运行 exit1。**定级：FI-FIND-05 候选 P2；若真实路径失败或真实卸载后残留 `unins*` → P1；P0 不成立**；**IR-41 [P2] 候选（P19c 登记；Lead 同步）**；**B04 保持 PARTIAL + 候选（不关闭）**。

## 1. 归并结论（29FI：**27 EXECUTED_VERIFY / 2 PARTIAL / 0 / 0**；**非 29/29**）

| 案例 | 判定 | 依据（raw） | 限制/残余 |
|---|---|---|---|
| **B01** 交互双击/UAC | **EXECUTED_VERIFY（限定）** | 手工非管理员（`env.admin=false`）；双击 C3、当前用户安装；**用户观察未弹 UAC**；prefix/lanc/manifest/unins=true；manifest 0.1.0；E4/LLVM 23.1.7；doctor 0/0；menu3（Man Language/Docs/Uninstall）；reg `Man Language 0.1.0`；path1；目录截图确认 `%LOCALAPPDATA%\Programs\Man`；`lanc new hello`/`lanc --run` rc0（用户/Lead 观察） | 手工观察（UAC/向导/截图/hello 输出非自动采集；raw 仅状态）；单次；截图/hello 记录在用户/Lead 处 |
| **B02** 0.1.0→0.1.1 | **EXECUTED_VERIFY（限定）** | v2：C3 rc0→manifest 0.1.0；0.1.1 夹具 rc0→manifest **0.1.1**；E4/LLVM 23.1.7；doctor 0/0；menu3/reg1/path1（无重复） | 0.1.1=同 E4 payload 仅版本号（verify-only）；elevated token |
| **B03** 0.1.1→0.1.0 | **EXECUTED_VERIFY（限定）** | v2：C3 rc0→manifest **0.1.0**；E4；doctor 0/0；`B03_uninstall exit=0/waited=1s/residual 全清` | 同 payload；elevated token |
| **B04** Windows 中断/恢复 | **PARTIAL（未通过；缺陷候选 FI-FIND-05 / IR-41 候选）** | v2：中断（unins000 存在、manifest=False、version "LLVM 未找到"、doctor 4 errors、menu/reg/path 0）→**重装 rc0 完整**（manifest 0.1.0/E4/doctor 0/0/menu3/reg1/path1；**新建 unins001、注册表→unins001**）→ 脚本硬编码运行**陈旧 unins000**→ exit=1/90s/残留；`D01_clean` 非 fresh 再跑陈旧 unins000→exit=1；D01 fresh 卸载 exit=0/1s/全清 | **真实用户路径（注册表 unins001 / 开始菜单快捷方式）待测（repro v2）**；双卸载器/恢复清理不完整=成立的异常候选；P2（真实路径失败或残留 unins* → P1）；P0 不成立；B04 不关闭；不轻放 |
| **D01** Windows 回滚失败 | **EXECUTED_VERIFY（限定）** | v2：损坏 C2 `exit=1`→C3 完整；缺失→无操作；合法 C2 rc0→C2 `be292d70`/doctor0；C3 rc0→E4；D01 fresh 卸载 exit=0/1s/全清；**D01_clean 非 fresh（说明：先跑陈旧 unins000 exit1→移动 prefix；D01 新装后正常）** | 损坏夹具=前 1MiB 截断；elevated token；B04 残留 reg/menu/path 由 D01 新装+卸载清掉 |
| **E03** DLL/CRT/LLVM/入口 | **PARTIAL**（按 Lead/P19c 口径；覆盖大幅补齐） | v2：baseline build rc0；A 入口→Start 异常不可执行；DLL=0（static CRT；N/A）；B 缺 clang→doctor rc1/2 errors（D6 E-DOCTOR-CLANG+D16）+build rc1；C 缺 ld.lld→build rc0（Windows 用 lld-link；N/A）；C2 缺 lld-link→build rc1；D 缺 LLVM→version `LLVM 未找到`+doctor rc1/4 errors（D4/D5/D6/D16）+build rc1；E 缺 ucrt.lib→build rc0（未触发）；F 缺 libvcruntime→build rc1（lld-link 打不开）；各步恢复；E03 卸载 exit0/全清 | 仍 PARTIAL：ucrt.lib 未验证；ld.lld Windows N/A（Linux 已验）；DLL N/A；CRT 未逐一；elevated token |

- **29FI**：B01/B02/B03/D01 → EXECUTED_VERIFY；B04、E03 → PARTIAL → **27/2/0/0**；**不写 29/29**；P0 不 waiver（P0 路径 B04/E03 仍 PARTIAL）。
- **readiness 计数 4/24/0/4/1/0 不变**（REL-07/09 仍 PARTIAL；B04/IR-41 记 notes/候选；F-03/F-02 仍 OPEN）；C+3 内部冻结/未发布；不发布；L2。

## 2. B04 事实与归因（更正）

- **raw 事实**：B04_interrupted：killed `ManLang-Setup-C3-0.1.0-x64:7840`+`.tmp:6260`；prefix/lanc=True、manifest=False、**unins000 存在**、version rc0 但 "LLVM 未找到"、doctor 4 errors、menu/reg/path 0。B04_reinstall：rc0；完整；**注册表 `UninstallString` → `unins001.exe`**；陈旧 `unins000.exe` 仍在（Snap 仅测 unins000→true）；**双卸载器**。B04_uninstall：脚本运行 **`unins000.exe`**（硬编码）→ exit=1/90s/残留（reg 仍指向 unins001）。D01_clean：非 fresh（Clean-Baseline 仍跑陈旧 unins000→exit1；随后移动 prefix；reg 残留 1）。D01 fresh：注册表→unins000；卸载 exit0/1s/全清（含旧 reg）。同环境 fresh B02/B03/D01/E03 卸载均 exit0/1s/全清。
- **更正后归因**：**不是"重装未修复/产品卸载在真实路径失败"**；重装**新建 unins001 并更新注册表**。**成立的异常**：①中断安装留下部分 `unins000.exe`（dat 状态未知）；②重装恢复应用后**不清理陈旧 unins000**，出现 unins000+unins001 双卸载器；③陈旧 unins000 运行 exit1/残留；④恢复路径未处理该半卸载器状态。**真实用户路径（注册表 unins001 / 开始菜单 Uninstall 快捷方式）未测** → 不能写"用户卸载失败"。
- **定级（P19c；verify 接受）**：**FI-FIND-05 候选 P2**（陈旧卸载器/恢复清理不完整）；**若真实路径（unins001/开始菜单）卸载失败或真实卸载后残留 `unins*` → P1**；**P0 不成立**（应用重装后完整可用、无数据丢失/安全/启动阻断）；**IR-41 [P2] 候选（P19c 已登记；Lead 同步）**；**B04 保持 PARTIAL + 候选；不写通过；不轻放；P0 不 waiver**。

## 3. B04 repro v2（改正硬编码；待 Lead/用户跑）+ 旧 repro

- **旧 repro**（08:36 启动；硬编码 unins000）：只能复现**陈旧路径**（作为对照组）；结果回后照收/归档，不据此下"产品卸载失败"结论。
- **新 repro v2**（`scripts/verify-winfi-b04-repro.ps1`；PS parse OK；已复制夹具目录；`b04-repro/winfi-b04-repro-result.json` + `unins-*.log`）：
  1. 断言 clean baseline；枚举 `unins*.exe/.dat`（size/SHA）；读注册表 `UninstallString`/`DisplayName`/`Version`；读开始菜单 Uninstall 快捷方式 target/args。
  2. **fresh 对照**：装 C3 → 枚举/注册表 → 按注册表 target 卸载（`/LOG`）→ 记录 exit/waited/residual。
  3. **Scenario A（陈旧对照 + 真实注册表路径）**：装 C3→等到 unins*.exe 出现→强杀（late-kill）→记录中断态（unins*/manifest/version/doctor）→重装→记录 unins* 列表+注册表（应 unins001）→**跑陈旧 unins000**（对照，15s）→**跑注册表 UninstallString（unins001）**→记录 exit/waited/residual/unins* 残留。
  4. **Scenario B（真实开始菜单路径）**：装 C3→强杀→重装→枚举 unins*/注册表/开始菜单快捷方式→**通过开始菜单 Uninstall 快捷方式卸载**（Shell 启动；失败回退 target）→记录 exit/waited/residual/unins* 残留。
  5. 清理 Man 残留（move prefix / 清 Man reg/menu/PATH）；记录 notes（D01_clean 非 fresh；P19c 更正；FI-FIND-05/IR-41 候选；B04 不关闭）。
- **验收点（P19d 定级依据）**：真实路径 unins001/开始菜单能卸载且 **prefix/unins*/menu/reg/path 全清** → 影响=陈旧 unins000/恢复清理（P2 候选）；若真实路径 exit≠0 或卸载后 **unins000*.exe/.dat 等残留** → **P1**（D61 零残留/恢复清理）；记录 unins* 残留清单/SHA。
- **请 Lead/用户**：确保 guest clean（旧 repro 收尾/清理；新脚本会断言，不 clean 则报错退出）→ 运行：
  `powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\man\Desktop\WinFI-R2V2\verify-winfi-b04-repro.ps1 -FixturesDir C:\Users\man\Desktop\WinFI-R2V2`
  → 回传 `b04-repro\winfi-b04-repro-result.json` + `unins-*.log`；verify 复核 → P19d 复核定级。
- 其它需 Lead/用户：B04 候选定级/是否新增 FI-FIND-05+IR-41（P19c 已建议；Lead 同步）；B01 截图/hello 记录如需入库；E03 仍 PARTIAL（可选补 ucrt/CRT；不阻断）。

## 4. 限制/边界

- v2 在 **admin=true**（PS Direct）下；B01 手工为 **admin=false**（非管理员；UAC 用户观察）→ B01 非管理员/UAC 证据成立；B02/B03/D01/E03 为 elevated token 上下文；B04 v2 为 elevated token。
- 0.1.1=同 E4 payload 仅版本号（verify-only）；B04=静默强杀非断电/快照；B01 手工观察单次；E03 ucrt 未触发/ld.lld N/A/DLL N/A；B04 真实路径待 repro v2；旧 repro=陈旧路径对照。
- **不写 29/29/全过/发布；不关 F-03/F-02；不关闭 B04；P0 不 waiver；L2**；C+3 内部冻结/非 release-ready。

---

## 5. repro v2 挂起复盘 + repro v3（2026-12-24 09:1x–09:2x）

- **v2 挂起事实**：helper 08:45:37 启动；08:45:39 PSDirect opened；08:45:43 cleanup OK + v2 脚本复制；之后 **>13min 无结果**；guest **无 Man Language 卸载确认/向导弹窗**；VM shell 卡住无法输入新命令；主机无 `b04-repro` 结果；`C:\ManVM\winfi-b04-repro-v2-run.log` 仅到 copied（328B）。
- **诊断（高置信）**：卡在 **`Run-StartMenuUninstall`**——`Start-Process -FilePath <Uninstall .lnk> -PassThru` 启动快捷方式（**无 `/VERYSILENT`**）→ 交互式卸载器在 PS Direct 会话内不可见/模态；`WaitForExit(180000)` + 锁文件清理/或 Start-Process 等待使其超出名义超时；**且 v2 结果/日志 end-only**（`Out-String` 缓冲、结束才写 JSON）+ helper 无外部超时 → 完全无法定位进度。因无增量日志/partial（v2 helper 启动时清理了 guest `b04-repro`），无法证明具体阻塞行；**不再用交互 `.lnk` 复测**。
- **旧 v1 repro**：被 v2 helper 清理停止，未产生结果；陈旧路径对照已有 v2 raw（`B04_uninstall`/`D01_clean` exit1），不依赖旧 repro。
- **repro v3（`scripts/verify-winfi-b04-repro.ps1`；schema v3；PS parse OK；已复制夹具目录）**：
  1. **不执行 `.lnk`/UI**：读开始菜单 Uninstall 快捷方式 target/args；对 target 以 `/VERYSILENT` 运行（`interactive_click=false`；注明"真实交互点击未做"）——避开 v2 挂起点。
  2. **每进程硬超时+Kill**：stale 8s/卸载 25s/安装 90s；超时记 `timedOut` 并继续；清理前 Kill `unins*`/setup 进程。
  3. **增量进度**：每步写 `progress.log` + `winfi-b04-repro-result.partial.json`（不再 end-only）；结束写 final。
  4. **自动清残留**：启动 move prefix/清 Man reg/Start Menu/PATH（记 `pre_clean`；`-NoAutoClean` 可关）——适配旧 run 残留。
  5. **预算**：`MaxSeconds=280`（≤~5min；正常约 2–3min）；预算不足跳过并记录。
  6. 场景：fresh 对照（注册表卸载）；Scenario A=late-kill→重装（记录 unins*/注册表）→**陈旧 unins000 对照**→**注册表 unins001 真实路径**；Scenario B=late-kill→重装→**开始菜单快捷方式 target（silent）真实路径**；记录 residual/unins* 残留。
- **运行建议**：用户重启 VM 后，helper 停旧进程/重启/清 baseline（v3 也会自动清）；把 v3 复制到 `WinFI-R2V2`；**建议在 guest 控制台直接运行**（可见进度、无 GUI/模态；PS Direct 亦可但建议外层 Job 超时 360s 并回传 `progress.log`/`*.partial.json`）；回传 `b04-repro\` 目录。**P19d 定级**：真实路径干净且无 unins* 残留→P2；真实路径 exit≠0 或残留 `unins*`→P1。
- **状态**：B04 保持 PARTIAL+候选（不关闭）；FI-FIND-05 候选 P2/IR-41 [P2] 候选；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN；不写 29/29；P0 不 waiver；L2。
