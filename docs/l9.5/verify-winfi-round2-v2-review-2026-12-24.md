# Windows round2：B01 手工 + v2 重跑 raw 复核与 29FI 归并 — verify；2026-12-24 08:3x（task-24）

> 触发：Lead 08:3x 转来 B01 raw（`C:\ManVM\winfi-round2\winfi-round2-b01.json`）与 v2 raw（`winfi-round2-v2-result.json` 156,758B；EXIT=0；env.admin=true；夹具 6/6；`WinFI-R2V2`；08:11:19–08:19:22），要求复核归并、判 B04_uninstall、列需 Lead/用户项。**只读 raw；不写 29/29；不关 F-03/F-02；P0 不 waiver；L2**。
> 证据：本文件 + `...v2-review-2026-12-24.json`；raw 副本 `verify-winfi-round2-b01-raw.json`（6,558B；SHA `72fc5541…`）、`verify-winfi-round2-v2-raw.json`（156,758B；SHA `c9f51686…`）+ 日志；归档 `Man大文件\winfi-round2-2026-12-24\`（16 文件+SHA256SUMS）；run1 raw 保留 `verify-winfi-round2-run1-raw.json`；v2 脚本 `scripts/verify-winfi-round2.ps1`；**B04 定向复现脚本 `scripts/verify-winfi-b04-repro.ps1`（PS parse OK；待 Lead 窗口跑）**。

## 1. 归并结论（29FI：**27 EXECUTED_VERIFY / 2 PARTIAL / 0 / 0**；**非 29/29**）

| 案例 | 判定 | 依据（raw） | 限制/残余 |
|---|---|---|---|
| **B01** 交互双击/UAC | **EXECUTED_VERIFY（限定）** | **手工非管理员**（`env.admin=false`）；双击 C3、选"当前用户"安装；**用户观察：未弹 UAC**；prefix/lanc/manifest/unins=true；manifestVersion 0.1.0；version E4/LLVM 23.1.7；doctor 0/0；menu 3（Man Language/Docs/Uninstall）；uninstallReg `Man Language 0.1.0`；pathMan 1；目录截图确认 `%LOCALAPPDATA%\Programs\Man`；`lanc new hello`/`lanc --run` rc0（用户/Lead 观察） | 手工观察（UAC/向导/截图/hello 输出非自动采集；raw 仅状态采集；单次；截图/hello 记录在用户/Lead 处） |
| **B02** 0.1.0→0.1.1 | **EXECUTED_VERIFY（限定）** | v2：C3 rc0→manifest 0.1.0；0.1.1 夹具 rc0→manifest **0.1.1**；version E4/LLVM 23.1.7；doctor 0/0；menu3/reg1/path1（无重复） | 0.1.1=同 E4 payload 仅版本号（verify-only）；elevated token（PS Direct） |
| **B03** 0.1.1→0.1.0 | **EXECUTED_VERIFY（限定）** | v2：C3 rc0→manifest **0.1.0**；E4；doctor 0/0；menu3/reg1/path1；`B03_uninstall exit=0, waited=1s, residual 全清`（prefix/unins/menu/reg/path 均空） | 同 payload；elevated token |
| **B04** Windows 中断/恢复 | **PARTIAL（未通过；缺陷候选）** | 中断：killed `ManLang-Setup-C3-0.1.0-x64:7840` + `.tmp:6260`；中断态 prefix/lanc=True、manifest=False、**unins=True**、version rc0 但 "LLVM 未找到"、doctor rc1/4 errors、menu/reg/path 0（半装，非静默成功）；**重装 rc0→完整（manifest 0.1.0/E4/doctor 0/0/menu3/reg1/path1）**；**卸载：`exit=1`、waited_s=90、residual 全在（prefix/lanc/manifest/unins/menu3/reg1/path1）；D01_clean 处再次尝试仍 exit=1；随后手工移走 prefix；D01 新装后卸载 exit=0 全清** | **卸载失败=真实问题候选（非脚本/环境；见 §2）**；B04 不通过；需 unins 日志/哈希根因 + 定级；中断残留半装需重装恢复（记录观察） |
| **D01** Windows 回滚失败 | **EXECUTED_VERIFY（限定）** | v2：损坏 C2 `exit=1`→C3 完整（manifest/E4/doctor0/menu3/reg1）；缺失旧资产→无操作/C3 完整；合法 C2 rc0→version **C2 `be292d70…`**/doctor0/manifest0.1.0；C3 rc0→E4；`D01_uninstall exit=0, waited=1s, residual 全清`（并清掉 B04 残留的 menu/reg/path） | 损坏夹具=前 1MiB 截断；elevated token；B04 残留 reg/menu/path 由 D01 新装+卸载清掉（记录） |
| **E03** DLL/CRT/LLVM/入口 | **PARTIAL**（按 Lead 口径；覆盖大幅补齐） | v2：**baseline build rc0**（hello.exe）；**A 入口损坏**→Start 异常 "not a valid application"（不可执行/非静默）；**DLL=0（static CRT；DLL 注入 N/A）**；**B 缺 clang**→doctor rc1/2 errors（D6 E-DOCTOR-CLANG + D16）+ build rc1 `跑不了 clang：program not found`；**C 缺 ld.lld**→build rc0（Windows 用 lld-link，ld.lld 不参与 → N/A）；**C2 缺 lld-link**→build rc1 `program not executable`；**D 缺 LLVM**→version `LLVM 未找到` + doctor rc1/4 errors（D4/D5/D6/D16）+ build rc1；**E 缺 ucrt.lib**→build rc0（hello 未触发该库 → 未验证）；**F 缺 libvcruntime.lib**→build rc1（`lld-link: could not open 'libvcruntime.lib'`）；各步恢复；E03 卸载 exit=0 全清 | 仍 PARTIAL：ucrt.lib 缺失未被 hello 触发（未验证）；ld.lld Windows N/A（Linux 已验）；DLL N/A（static CRT）；CRT 库清单未逐一；elevated token |

- **29FI 更新**：B01/B02/B03/D01 → EXECUTED_VERIFY；B04、E03 仍 PARTIAL → **27 EXECUTED_VERIFY / 2 PARTIAL / 0 / 0**；**不写 29/29**；P0 不 waiver（P0 案例：B01/B03/D01/E01/E02 EXECUTED；**B04 PARTIAL（缺陷候选）**、E03 PARTIAL）。
- **readiness 计数不变 4/24/0/4/1/0**（REL-07/09 仍 PARTIAL：B04 缺陷候选/E03 PARTIAL/IR-35/38/物理/arm64/F-02/F-03）；更新 measured/gaps/notes；**F-03/F-02 仍 OPEN（不擅自关）**；C+3 内部冻结/未发布；不发布；L2。

## 2. B04_uninstall 结论（重点）

- **事实**：v2 中 B04：中断态 **`unins=True`**（安装器已写出 uninstaller 文件后被强杀）→ 重装 rc0 完整 → **卸载 `exit=1`、等 90s、residual 全在**；`D01_clean` 再尝试卸载仍 **exit=1**（日志：08:15:58 与 08:17:33 两次 `uninstall: exit=1 waited=90s residual prefix=True unins=True menu=3 reg=1 path=1`）；之后 prefix 被移走（残留 reg 1 条，由 D01 新装+卸载清掉）。**同环境、同脚本、同参数下，B03/D01/E03 的 fresh 安装卸载均 `exit=0, waited=1s, residual 全清`**。
- **归因**：**不是脚本参数/等待问题**（fresh 路径同一函数成功；等待 90s 不恢复）；**不是权限/环境**（admin=true 下 fresh 卸载成功）；**是 B04 中断→重装路径的状态相关失败**：run1 中断时 `unins=False`→卸载 exit0（但异步残留，当时误判为脚本等待）；v2 中断时 `unins=True`→重装后卸载 exit1 全残留。**高置信指向：中断留下部分 uninstaller（unins000.exe 存在、`unins000.dat` 可能缺失/不完整）；重装未修复该 uninstaller，导致卸载器启动即失败（exit 1，全部残留）**。→ **真实产品/安装恢复缺陷候选（非脚本/环境）**；B04 **不通过**；**待 unins 日志/哈希确认根因**（见 §3）。
- **定级**：不轻放、不擅自定级；B04 属 P0 FI 路径（Windows 中断/恢复），建议 Lead/independent 评估 **新 FI-FIND/IR 及 P0-candidate/P1**；在确认前 B04 保持 **PARTIAL + 缺陷候选**；**P0 不 waiver**。
- **观察（非新缺陷但需记录）**：B04 中断后为**半装**（lanc 在、LLVM 缺、doctor 4 errors、无 manifest；v2 还有 unins 残留），需重装恢复；重装后应用功能/版本/doctor 正常，但卸载异常（上）；不能写"中断无残留/完全恢复"。

## 3. 需 Lead/用户项（B04 根因定向复现）

- 脚本已备：**`scripts/verify-winfi-b04-repro.ps1`**（PS parse OK；已复制夹具目录；guest 当前 clean（v2 final 全清）即可跑；约 2–3min；PS Direct admin=true 照记）。内容：①断言 clean；②fresh 安装→记录 `unins000.exe`/`.dat` 大小+SHA→卸载(`/LOG`) 作对照；③**late-kill**：装 C3，轮询到 `unins000.exe` 出现后 100ms 强杀→记录中断态（unins exe/dat 是否有/大小/SHA、manifest/version/doctor）→重装→记录 unins exe/dat 哈希（与 fresh 比较）→卸载 `/LOG=...`→记录 exit/等待/residual/log 尾；若失败→**第二次重装**→再卸载（验证是否可修复）；④**early-kill**（500ms，可能 unins 未出现）作对照；⑤清理 Man 残留；写 `b04-repro/winfi-b04-repro-result.json` + `unins-*.log`。
- **请 Lead/用户**：在 Win11 VM（当前 clean）跑：
  `powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\man\Desktop\WinFI-R2V2\verify-winfi-b04-repro.ps1 -FixturesDir C:\Users\man\Desktop\WinFI-R2V2`
  （或对应路径；`WinFI-R2V2` 已有夹具）→ 回传 `b04-repro\winfi-b04-repro-result.json` + `unins-*.log`。verify 复核后给最终根因/定级建议；**independent P19c 可先按"B04 未通过/缺陷候选（待 repro）"审阅**。
- B01：无剩余动作（已按手工+raw 归并；截图/hello 记录由用户/Lead 留存，如需入库请放 `Man大文件\winfi-round2-2026-12-24\`）。
- E03：按 Lead 口径仍 PARTIAL；如需进一步，可追加 `ucrt.lib`/其它 CRT 库或 `lanc --run` 工作负载注入（非必需；不阻断）。
- 不写 29/29；F-03/F-02 不关；C+3 内部冻结/不发布；P0 不 waiver；L2；task-24 保持 in_progress 待 B04 repro/Lead 收口。

## 4. 限制

- v2 在 **admin=true**（PS Direct）下；B01 手工为 **admin=false**（非管理员）→ B01 非管理员/UAC 证据成立（用户观察）；B02/B03/D01/E03 为 elevated token 上下文。
- 0.1.1=同 E4 payload 仅版本号（verify-only）；B04=静默强杀非断电/快照；B01 手工观察单次；E03 ucrt.lib 未触发；DLL N/A（static CRT）；`ld.lld` Windows N/A；B04 根因待 repro 日志。
- 不写 29/29/全过/发布；不关 F-03/F-02；C+3 内部冻结/非 release-ready；P0 不 waiver；L2。
