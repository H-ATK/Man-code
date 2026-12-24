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

## 5. repro v2 挂起复盘（实际根因）+ 回收 partial 证据 + repro v3.1

- **实际卡点不是 `.lnk`**（Lead/用户回收 partial 日志更正）：`C:\ManVM\winfi-b04-repro-partial\b04-repro-v2.log`（4,922B；SHA `b9d21cbd…`）显示 **08:48:21 `[B] reinstall C3`** 后，`Get-UninsFiles` 对 **`unins001.dat`** 做 `Get-FileHash` → **"being used by another process"**（多次 ReadError）→ `(Get-FileHash ...).Hash.ToLower()` 对 null 调方法 → 多次 terminating error → **08:51:40 `ERROR: You cannot call a method on a null-valued expression`** → 之后无输出（end-only；final `Get-Residual` 再撞锁）→ VM shell 卡住。**v2 未走到 Start Menu 路径**。此前"高置信 `.lnk` 交互卸载器"推断作废。
- **回收的 partial 证据（重要）**：
  - **fresh**（`unins-fresh.log`）：`exit=0/waited=1s/prefix=False/uninsFiles=空`；Inno 日志 `Uninstallation process succeeded / Removed all? Yes` → 干净。
  - **A 陈旧 unins000 对照**：`exit=1/waited=15s/prefix=True`；uninsFiles=`unins000.dat,unins000.exe,unins001.dat,unins001.exe`（陈旧路径失败全残留）。
  - **A 注册表真实路径（unins001）**：`exit=0/waited=90s/prefix=True`；**uninsFiles=`unins000.dat,unins000.exe`**（`unins-A-registry.log`：删除安装文件/unins001 → `Failed to delete directory (145)`（因陈旧 unins000* 残留）→ `Uninstallation process succeeded / Removed all? Yes`）→ **真实注册表路径卸载成功，但残留陈旧 `unins000.exe/.dat` + prefix 目录**；waited=90s 系 v2 残留轮询把 unins* 当未清（并非卸载慢）；随后 cleanup 移走 prefix 到 `Man-b04-leftover-084818` 并清 PATH/reg/menu。
  - **B**：在 reinstall 后 hash 锁定处崩溃，**Start Menu 路径未执行**（v3.1 待测）。
- **判定（verify 意见；最终定级 P19d/Lead/independent）**：按 P19c 判据"真实路径失败或真实卸载后残留 `unins*`/dat（违反 D61 零残留）→ P1"——**注册表真实路径已满足 P1 条件（卸载 exit0 但残留 `unins000.exe/.dat` + prefix）**；Start Menu 路径待 v3.1 确认。**B04 保持 PARTIAL+候选、不关闭；FI-FIND-05/IR-41 定级由 P19d 评估（P1 证据候选）**；不写 29/29；P0 不 waiver；F-03/F-02 OPEN。
- **repro v3.1**（`scripts/verify-winfi-b04-repro.ps1`；schema v3.1；PS parse OK；已复制夹具目录）：
  - **`Get-FileSha`**：4×重试（200ms）+ `FileShare.ReadWrite` 读取；仍失败→`sha256=null/locked=true` 记录，**永不 throw**；`Get-UninsFiles`/`Get-Residual`/`Snap`/`Remove-ManLeftovers` 全 try/catch 不抛；**unins.dat 锁只记录，不当致命**。
  - **重装稳健**：reinstall 前 `Kill-ManProcesses` + 等进程退出（≤3s）+ 失败重试 1 次 + 500ms settle；Scenario B 不再因 hash 锁崩。
  - 其余同 v3：不执行 `.lnk`/UI（快捷方式 target `/VERYSILENT`；`interactive_click=false`）；硬超时+Kill（stale 8s/卸载 25s/安装 90s）；**每步 `progress.log`+`.partial.json`**；启动自动清残留；`MaxSeconds=280`；A=陈旧 unins000 对照→注册表 unins001；B=开始菜单快捷方式 target（silent）；记录 residual/unins* 残留。
- **跑法**：VM 已 clean、夹具在 `WinFI-R2V2`；跑 v3.1（约 2–3min；PS Direct 或 guest 控制台；建议外层超时 360s，超时也回传 `b04-repro\`：`progress.log`/`*.partial.json`/`unins-*.log`）→ 回传 → **P19d**。
- **状态**：B04 保持 PARTIAL+候选（FI-FIND-05；P1 证据候选）；29FI 27/2、readiness 4/24 不变；F-03/F-02 OPEN；C+3 冻结/不发布；不写 29/29；P0 不 waiver；L2。

---

## 6. B04 repro v3.1 挂起复盘 + v4（分段短版；2026-12-24 12:1x–12:2x）

- **v3.1 挂起事实（partial 回收）**：`C:\ManVM\winfi-b04-repro-v31\`（归档 `Man大文件\winfi-round2-2026-12-24\b04-repro-v31-partial\`；docs 副本 `verify-winfi-b04-repro-v31-progress.txt`/`-console.txt`）：helper 09:05:01 启动、09:05:02 PSDirect opened、09:05:03 script copied；progress：09:05:06 baseline clean → 09:05:07 fresh install → 09:05:33 fresh uninstall via registry → **09:05:41 `uninstall[fresh] done: exit=0/1s/prefix=False/uninsFiles=`** → **之后无进度**；`partial.json` phase=`fresh_install`（11,537B；mtime 09:05:33）；console.out 同止、console.err 0B；09:11:03 外层 360s 超时（exited=false/exit=-999）→ guest 进程被杀。
- **停点定位**：`Run-Uninstaller` 打出 done 之后、`Log Scenario A` 之前。代码路径：`Run-RegistryUninstall` return → **`Save-State 'fresh_uninstall'`**（当时 ConvertTo-Json+Set-Content，无 start/done 日志）→ Scenario A Log。无 stderr/无进度 → **无法证明**是 Save-State（含 `fresh_uninstall` 的 `log_tail`/大对象）还是 return/PS Direct 重定向控制台/句柄继承/文件路径停顿；端到端 PSDirect 无分段输出。**v3.1 唯一根因未最终定案**；fresh 安装/注册表卸载 clean 证据有效。
- **v4（分段短版；`scripts/verify-winfi-b04-repro.ps1`；PS parse OK；已复制夹具目录）**：
  - **拆分 `-Mode A` / `-Mode B`**（各自独立，约 60–90s；`ModeBudgetSec=120`；`-Mode All` 可选）；**不再跑 fresh 对照**（已有 v3.1 partial/早前 raw 的 fresh clean）。
  - **A**：interrupt→reinstall（记录 unins*/注册表）→**陈旧 unins000 对照**→**真实注册表 `UninstallString`（unins001）**→residual/unins*；**B**：interrupt→reinstall→读 Start Menu Uninstall 快捷方式 target（COM）→target `/VERYSILENT`（`interactive_click=false`；不执行 `.lnk`/UI）→residual/unins*。
  - **可定位**：每步/每进程 start/done 日志；**Save 前后写 progress**；**状态只含小对象（不存 log_tail/大日志）**；逐步 `result-<mode>.partial.json` + final；即使卡住也能看到最后一步。
  - **防锁/防挂**：poll unins 只查文件名（不 hash）；install 后 settle 1.2s 再安全 hash（3×重试 + FileShare.ReadWrite；锁定→sha256=null/locked，永不 throw）；`Get-UninsFiles`/`Get-Residual`/`Snap`/cleanup 全 try/catch；每进程硬超时+Kill（stale 8s/卸载 20s/安装 75s/poll 8×0.5s）；reinstall 前 Kill+等待+失败重试 1 次；自动清残留；结束清理；预算 120s/mode。
  - **跑法**：VM 重启（`C:\ManVM\winfi-vm-restart.ps1`；密码 123456；夹具 WinFI-R2V2 在）→ 复制 v4 → **建议 guest 控制台直接运行**：
    `powershell -NoProfile -ExecutionPolicy Bypass -File .\verify-winfi-b04-repro.ps1 -Mode A -FixturesDir C:\Users\man\Desktop\WinFI-R2V2`；再 `-Mode B`；输出 `b04-repro-v4\`（progress/result/unins 日志）回传。若 PSDirect：每 mode 单独跑、外层超时 150s，超时也回传 `b04-repro-v4\`。
- **P19d 定级（verify 意见）**：既有 v2 partial：A 注册表 `unins001` 卸载 exit0 但残留 `unins000.exe/.dat` + prefix → **P1 条件（真实卸载后残留 unins*）；P1 证据候选**；v4 复核 A（注册表 unins001）与 B（Start Menu target）的真实 residual/unins*：真实路径失败或残留 unins* → **P1**；若 B 干净但 A 仍残留 → 仍 **P1**（真实注册表路径残留）；P0 不成立；FI-FIND-05/IR-41 定级由 P19d/Lead/independent；**B04 保持 PARTIAL+候选、不关闭**；不写"产品卸载失败/重装未修复"（卸载本身成功，问题是陈旧 unins000* 残留/恢复清理不完整）；不写 29/29；F-03/F-02 OPEN；P0 不 waiver；L2。

---

## 7. repro v4 结果（2026-12-24 12:16–12:17；**A/B 两条真实用户路径均确证 P1 条件**）

> raw：`C:\ManVM\winfi-b04-repro-v4\final\`（11 文件；归档 `Man大文件\winfi-round2-2026-12-24\b04-repro-v4\final\` + SHA256SUMS）；docs：`verify-winfi-b04-repro-v4-result-A.json`（29,568B；SHA `f73107da…`）、`-result-B.json`（24,592B；SHA `8166ffcb…`）、`-progress-A/B.txt`；`unins-A-registry.log`/`unins-B-startmenu.log`（61,493/61,494B，归档）。A 33s、B 25s、**无挂起**；env.admin=true；VM 重启后 guest 控制台跑。

- **A（注册表真实路径）**：12:16:02 中断（saw unins000.dat/.exe；killed setup:5200 + .tmp:5240；manifest=False）→ 12:16:07 重装 rc0 attempts=1（unins000* + unins001*；**注册表 target→unins001.exe**）→ 陈旧 unins000 对照 **exit=1/8s/prefix=True/全残留** → **真实注册表 unins001 exit=0/20s**；之后：**prefix=True；`unins000.dat` 0B（SHA `e3b0c442…`）、`unins000.exe` 4,452,610B（SHA `53bc37b9…`）残留**；pathMan=[]、menu=0、reg=0；Inno 日志：Original Uninstall EXE=`unins001.exe`；`Failed to delete directory (145)` ×3；`Uninstallation process succeeded`；`Removed all? Yes`；cleanup 移走 prefix→`Man-b04-leftover-121634`；final 全清。
- **B（Start Menu 快捷方式真实路径）**：12:16:40 中断（killed setup:2820 + .tmp:5216；unins000.dat/.exe）→ 重装 rc0（unins000*+unins001*；注册表 target→unins001）→ **开始菜单 `Uninstall Man Language.lnk` target=`unins001.exe`（args 空）** → `shortcut-target-silent`（**`interactive_click=false`**；不执行 `.lnk`/UI）→ **exit=0/20s**；之后：**prefix=True；`unins000.dat` 0B、`unins000.exe` 4,452,610B 残留**；pathMan=[]、menu=0、reg=0；Inno 日志：Original Uninstall EXE=`unins001.exe`；`Failed to delete directory (145)` ×3；`succeeded / Removed all? Yes`；cleanup→`Man-b04-leftover-121704`；final 全清。
- **fresh 对照**（v3.1 partial）：fresh install rc0 → 注册表 unins000 卸载 **exit0/1s/prefix=False/uninsFiles 空** → 干净（无陈旧 unins000）。
- **结论（确证）**：**两条真实用户路径（A 注册表 `UninstallString`→unins001；B 开始菜单快捷方式 target→unins001）卸载均 exit=0，注册表/开始菜单/PATH 均清；但磁盘残留陈旧 `unins000.exe`（4,452,610B）+ `unins000.dat`（0B, 空文件）+ prefix 目录**（因陈旧 unins000* 导致目录删除 145）→ **真实卸载后残留 unins* + prefix = 违反 D61 零残留 → P19c 的 P1 条件在 A/B 均成立**。
- **定级（verify 意见；P19e/independent/Lead 定稿）**：**FI-FIND-05 = P1；IR-41 = P1 OPEN（不关闭）**；**P0 不成立**（应用可用；无数据丢失/安全/启动阻断；卸载 exit0；reg/menu/PATH 清；残留=陈旧 `unins000.*` 文件 + 空目录；陈旧 unins000 自身 exit1）；**B04 保持 PARTIAL+候选、不关闭**；不写"产品卸载失败/重装未修复"——unins001 真实卸载成功，问题=**中断遗留陈旧 `unins000*` 未在重装/恢复时清理（双卸载器/恢复清理不完整）**；不写 29/29；F-03/F-02 OPEN；P0 不 waiver；L2。
- **修复（repair task-36 准备；verify 不实现）**：重装/升级/恢复或卸载收尾清理陈旧 `unins*`（`unins000.exe/.dat` 等）与遗留 prefix；或安装器检测双卸载器并清理；修后 verify 复跑 v4 Mode A/B 预期：真实路径 exit0 后 `prefix=False`、`uninsFiles=[]`、menu/reg/path=[]（零残留）；B04/P1 复核；不提前关闭。
- **限制**：elevated token；B=快捷方式 target silent（`interactive_click=false`；真实交互 UI 点击未做）；A/B 单次；静默强杀（非断电/快照）；VM；不写 29/29/F-03/F-02 关闭/发布；P0 不 waiver；L2。

> **v22（P19d/P20 采纳，independent c43e4b7b）**：**v22（P19d/P20 采纳，independent c43e4b7b）**：41 发现 / CLOSED 24 / OPEN 8（P0 3：IR-01/02/03；**P1 1：IR-41**；P2 4：IR-28/29/35/38）；**FI-FIND-05 P1；IR-41 P1 OPEN**；B04 保持 PARTIAL+候选；P0 不成立；repair task-36；P19e。
