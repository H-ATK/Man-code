# 独立评审 P19c：Windows round2 / 29FI 27/2 + B04 缺陷候选独立审（v21；新 IR-41 + 建议 FI-FIND-05）（2026-12-24 08:35–09:2x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-32，L2 只读）。触发：Lead 08:3x “请领取 task-32 做 P19c…重点 B04 缺陷候选…建议是否新增 FI-FIND/IR 及 P0/P1/P2 定级；用户/Lead 正跑 `verify-winfi-b04-repro.ps1`，结果回后补审”。范围：verify `5b9e0304`/`f0a2fbb4`/`e5fac99f` + B04 raw 独立审 + C03/E03-Linux/Windows 证据边界 + R16 CI/R17/R18 + IR-39/40/OPEN 7 + 状态/矩阵 v21。
> **结论（P19c；不代签/不发布/P0 不 waiver/L2）**：
> - **B04 独立审（关键）**：**确认存在状态相关的真实异常（中断→重装→“卸载”exit1/90s/残留），但 verify 原归因“产品卸载失败/重装未修复该 uninstaller”需收窄/更正**——raw 显示 **B04_reinstall 的注册表 `UninstallString` 已指向 `unins001.exe`**（中断遗留的 `unins000.exe` 仍在），而 **verify 脚本 `Uninstall-Product` 与 repro 脚本 `Run-Uninstall` 均硬编码运行 `unins000.exe`**；因此 v2“B04_uninstall exit1/90s/残留”是**运行陈旧/部分 `unins000.exe` 的路径**，**真实用户路径（App列表/开始菜单 → 注册表 `unins001.exe`）在 v2 raw 与当前 repro 中均未测**。`D01_clean` 亦用陈旧 `unins000.exe`（两次 exit1），非 fresh；fresh B02/B03/D01/E03 均用 `unins000.exe` 且 exit0/1s/全清。**故“产品卸载在真实用户路径失败”尚未成立；成立的是：中断留下部分卸载器、重装新建 unins001 且注册表指向它，但未清理陈旧 unins000（重装后存在 unins000+unins001 双卸载器；陈旧 unins000 exits 1）；恢复/清理不完整**。**不建议按 P1/P0 定级（当前证据不足）**；**建议 FI-FIND-05 + IR-41 [P2] OPEN（缺陷候选；待真实路径 repro）**；**若注册表 unins001/开始菜单卸载失败或残留 → 升 P1**；**P0 不成立（应用重装后正常、无数据丢失/安全/启动阻断）**；**B04 保持 PARTIAL+候选**。
> - **B04 repro 现状**：`verify-winfi-b04-repro.ps1` 仍在跑（08:36 PSDirect 启动；无结果；VM 运行中；P19b 时已复制）；**repro 脚本本身存在同源缺口**：`Run-Uninstall`/`Get-Residual`/`UninsInfo` 只认 `unins000.exe/.dat`，不枚举 `unins*`、不读注册表 `UninstallString`/开始菜单快捷方式目标；**其结果只能复现陈旧 unins000 路径，不能单独判定用户路径/P1**。**建议 repro 补：枚举 `unins*.exe/.dat` 大小/SHA、按注册表 UninstallString（unins001）与开始菜单 Uninstall 快捷方式目标各跑一次、记录卸载后 unins* 残留**；结果回后 P19d 补审。
> - **29FI/readiness**：**可采纳 verify 27 EXECUTED_VERIFY / 2 PARTIAL / 0 / 0（B01/B02/B03/D01 限定 EXECUTED；B04 候选、E03 PARTIAL；非 29/29）**；**readiness 4/24/0/4/1/0 可暂采纳（计数不变；REL-07/09 仍 PARTIAL；B04/IR-41 记 notes；不因候选改 DEFECT 计数；是否记 DEFECT 由 verify/Lead 在 repro 后定）**；**F-03/F-02 仍 OPEN**；P0 不 waiver（P0 路径 B04/E03 仍 PARTIAL）；C+3 冻结/不发布。B01 手工非管理员（env.admin=false；用户观察未弹 UAC；raw 完整）；B02/B03 同 E4 payload 仅版本号（elevated）；D01 损坏/缺失/合法回滚/再升级（elevated）；E03 PARTIAL（ucrt 未触发/ld.lld N/A/DLL N/A；E03-Linux baseline 构建受 clean VM 缺 crt/gcc 环境限制；Windows baseline build rc0/入口/缺 clang 等可行动）；C03 v2 全协议限定 PASS（IPv4+IPv6 正控；235 次 OS DNS/NTP 被拦；无产品尝试；不写绝对零外连；v1 LOG 顺序错已更正）。
> - **R16/R17/R18**：R16 CI 已回填 `8e0cb7e4`（仅 ci；release 未触发）；R17 `08ff3d6b` + 回填 `15999906`（门尝试1 764.5s/1791/0/6/146+QEMU 8/8；仅 ci；release 未触发；**“TOTAL 29/29”= docs 示例 29/29，非 29FI**）；**R18 在途**（manifest stage B6-R18；字段到字段 Vec 移动；borrow_soundness 60/测试 1792 为未提交 WIP；无门/CI/提交；不计证据）；GAP-03 OPEN/P0 不 waiver/H3 非性能基准/B6 不入 C+3/仅 core writer。
> - **IR-39/40 CLOSED；OPEN 7（P0 3；P2 4）**；**新增 IR-41 [P2] OPEN（B04 候选：中断恢复留下陈旧 unins000/双卸载器；用户路径 unins001 未测；待 repro）→ v21：41 发现；CLOSED_BY_REVIEW 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/41；P1 0）**；另**建议 Lead 登记 FI-FIND-05**（FI-FIND-01..04 已用；B04 原 FI-FIND-03 只记“早期强断点限制”，不覆盖本次）。
> - **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结；dev-latest 已删/无 Release；无发布；P0 不 waiver；L2**；F-03/F-02 OPEN；F-04 CWL；29FI 27/2（限定采纳）；readiness 4/24（暂采纳）；R18 WIP；B04 repro 待。

## 1. B04 独立审（raw/日志/脚本逐步；核心）

### 1.1 已确认事实（v2 raw + 日志 + 脚本）
| 步骤 | raw 事实 | 备注 |
|---|---|---|
| fresh B03/B02/D01/E03 | 安装后注册表 `uninstall`=**`unins000.exe`**；卸载（`Uninstall-Product` 运行 `unins000.exe`）**exit=0 / waited=1s / residual 全清** | 对照：fresh 路径正常 |
| B04_clean | residual 空；snap 干净 | 基线干净 |
| B04_interrupted | killed `ManLang-Setup-C3-0.1.0-x64:7840`+`.tmp:6260`；snap：prefix=true、lanc=true、**manifest=false**、**unins=true**（脚本仅测 `unins000.exe`）、version rc0（“LLVM 未找到”）、doctor 4 errors、menu/reg/path 0 | 半装（非静默成功）；已留下部分 `unins000.exe` |
| B04_reinstall | run exit=0；snap：完整（manifest 0.1.0、E4/LLVM、doctor 0/0、menu3/reg1/path1）；**注册表 `uninstall`=`unins001.exe`** | 重装**新建了** `unins001.exe` 并把注册表指向它；陈旧 `unins000.exe` 仍在（snap unins=true） |
| B04_uninstall | **脚本运行 `unins000.exe`**（L97 硬编码）→ **exit=1、residual 循环 90s、prefix/unins/path/menu/reg 全在**（reg 指向 `unins001.exe`） | 失败对象是**陈旧 unins000**，非注册表 unins001 |
| D01_clean | 名为 clean：`Clean-Baseline` 循环 `Uninstall-Product`（仍 `unins000.exe`）→ 日志两次 exit=1/90s；随后**移动 prefix 到 `Man-prev-081735`**；reg 残留 1（unins001） | 非 fresh；未测 unins001 |
| D01 fresh | 移动 prefix 后新装：注册表 `uninstall`=**`unins000.exe`**；D01_uninstall **exit=0/1s/全清**（含旧 reg） | fresh 路径再次正常；unins001 注册残留被新装+卸载清掉 |
| 脚本/复现 | `scripts/verify-winfi-round2.ps1` L97 `Uninstall-Product` 用 `unins000.exe`、L58/L85 只测 `unins000.exe`；`verify-winfi-b04-repro.ps1` L37/L40/L71 同样只认 `unins000.exe/.dat` | **真实用户路径未测** |

### 1.2 独立判断：产品/安装恢复缺陷 vs 环境/脚本
- **不是环境问题**：同 VM/同 admin=true；fresh 卸载 exit0/1s/全清；B04 失败状态相关、可重复（B04_uninstall + D01_clean 两次 exit1）。
- **不是 run1 的脚本缺陷复发**：run1 的异步等待/WorkingDirectory 缺陷在 v2 已修正（fresh 与 B04 均用同一等待逻辑；90s 残留循环）；v2 失败不是“未等待”导致。
- **但“产品卸载在真实用户路径失败”尚未成立（verify 原归因过强）**：真实用户卸载走 **注册表 `UninstallString`（B04 重装后=`unins001.exe`）**/开始菜单 Uninstall 快捷方式；v2 脚本与 repro 都硬编码运行陈旧 `unins000.exe`。**“重装未修复该 uninstaller”不准确**：重装**新建了 unins001 并更新了注册表**；只是**未清理/未修复陈旧 unins000**。
- **成立的产品/安装恢复问题（候选）**：①中断安装留下部分 `unins000.exe`（dat 状态未知）；②重装恢复应用后**不清理陈旧 unins000**，出现 unins000+unins001 双卸载器；③陈旧 unins000 运行 exit1（残留全在）；④重装/卸载恢复路径未处理该半卸载器状态（恢复不完整）。若用户/开始菜单/注册表 unins001 能完整卸载且不残留 unins000，则影响=陈旧卸载器/恢复清理（**P2 候选**）；若 unins001 也失败或卸载后 unins000/dat 残留（违反零残留 D61），则升 **P1**。
- **定级建议**：**当前不宜 P1/P0**；**P2 候选（IR-41，待 repro）**；**P0 不成立**（应用重装后完整可用、无数据丢失/安全/启动阻断）；**若真实路径确认失败 → P1（不 P0）**；若真实路径干净且仅陈旧 unins000 存在 → P2/甚至信息级，由 Lead/repair 定。**B04 保持 PARTIAL+缺陷候选；不写通过**。
- **对 verify 的建议**：更正 v2 review 的归因句（“B04_uninstall 运行 unins000；注册表 unins001 未测”；“D01_clean 非 fresh”）；**repro 补测真实路径**（枚举 unins*.exe/.dat 大小/SHA；读注册表 `UninstallString` 与开始菜单 Uninstall 快捷方式目标；分别用 unins000 与 unins001 卸载并记残留）；结果回后 P19d 复核定级。
- **FI-FIND/IR 建议**：**建议新 FI-FIND-05**（B04 Windows 中断恢复：陈旧 unins000/双卸载器；真实路径待测；P2-candidate/P1-if-confirmed）+ **IR-41 [P2] OPEN（候选；本报告登记）**；FI-FIND-01..04 已用（FI-FIND-03 是旧 B04 早期断点限制，不含本次），故取 05。

## 2. 29FI / readiness / C03 / E03-Linux / Windows 边界（可采纳意见）

- **29FI 27/2/0/0 可采纳（限定）**：B01 手工非管理员（env.admin=false；用户观察未弹 UAC；raw：prefix/lanc/manifest/unins=true、E4/LLVM、doctor 0/0、menu3/reg1/path1；单次观察）；B02/B03（0.1.1=同 E4 payload 仅版本号；升级/降级版本号/manifest/无重复/无残留；elevated）；D01（损坏 C2 exit1→C3 完整；缺失→无操作；合法 C2 回滚 rc0→C2；再升级 C3；卸载 exit0 清；elevated）；**B04 PARTIAL+候选**；**E03 PARTIAL**；非 29/29；P0 不 waiver（B04/E03 P0 路径仍 PARTIAL）；C+3 冻结/不发布。
- **readiness 4/24/0/4/1/0 可暂采纳**：计数不变；REL-07/09 仍 PARTIAL；B04/IR-41 记 notes；不因候选改 DEFECT 计数（是否记 DEFECT/限制由 verify/Lead 在 repro 后定）；F-03/F-02 仍 OPEN；不 release-ready。
- **C03 v2**：限定 PASS（IPv4+IPv6 egress LOG+DROP + 正控；armed 窗口 236 次尝试中 235=OS DNS/NTP + 2 正控；无产品/lanc/安装器外连；post-arm 无单播；**不写绝对零外连**；单 VM/约 6.5min；v1 `EGRESS_ATTEMPTS=0` 因 LOG 顺序错作废，pcap v1 保留）；**非 P0**。
- **E03-Linux**：入口 rc127；缺 clang/ld.lld/LLVM→doctor/构建可行动；**baseline 构建因 clean VM 缺 crtbeginS.o/libgcc（环境）rc1**→不能算构建基线通过；E03 仍 PARTIAL。
- **E03-Windows**：baseline build rc0；入口损坏→无效应用（非静默）；缺 clang→doctor 2 errors+D16+build rc1；lld-link 缺→build rc1；LLVM 目录缺→version/doctor 可行动；**ld.lld 缺 build rc0、ucrt 未触发、libvcruntime 缺 build rc1、DLL N/A（static CRT）**→E03 仍 PARTIAL（如实）。
- **边界**：B04 v2 为 admin=true/elevated；B01 手工 admin=false；B02/B03/D01/E03 elevated token；0.1.1 同 payload；B04=静默强杀非断电/快照；单 VM/单次；B04 repro 待；不写 29/29/全过/发布。

## 3. R16/R17/R18、IR/状态

- **R16**：CI 回填 `8e0cb7e4`（R16 688ca501；仅 `ci`；release 未触发；dev-latest 已删）；R16 门 750.2s/1790/0/6/146+QEMU 8/8；GAP-03 OPEN/P0 不 waiver/B6 不入 C+3。
- **R17**：`08ff3d6b`（GAP-03 多级移动链）；回填 `15999906`：门尝试1 764.5s/1791/0/6/146+QEMU 8/8；仅 ci；release 未触发；**“TOTAL 29/29”=docs 示例 29/29（gate 内）**；R17 不入 C+3；GAP-03 OPEN。
- **R18 在途**：manifest `stage`/`mainline_round`=B6-R18（字段到字段 Vec 移动；borrow_soundness 60；测试 1792；门/CI/提交待回填）；未提交（gap-03-field-to-field-vec-move 未跟踪；check.rs/borrow_soundness/rounds 等 WIP）→**不计证据**；仅 core writer；R19+ 待续；P19d/P20 核。
- **IR-39/40**：CLOSED；`open_ir` v20（40/CLOSED 24/OPEN 7；P0 3；P2 4：IR-28/29/35/38）；release API 已核（P19b）；dev-latest 已删；release.yml 停用；无发布；C+3 未上传。
- **状态同步（需 Lead）**：manifest `fi29` 仍 23/6（verify 24 版=27/2）；AGENTS/HANDOFF 仍 29FI 23/6、R16 CI 待回填；19 最新 D148（无 D149/D150）；readiness 部分旧 note（22/7）与新 `winfi_round2_v2`（27/2）并存；**须同步**：`fi29`→27/2、readiness notes/measurements、AGENTS/HANDOFF 29FI/rounds/R16 CI/R17/R18/B04/IR-41、19 D149/D150、`open_ir` v21（IR-41）、`independent_commit`=P19c commit、`ir41` 字段；B04 repro 后 P19d。

## 4. 计数（v21）

- **41 发现**：`CLOSED_BY_REVIEW` **24**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P2 5**：IR-28/29/35/38/**41**；P1 0）。
- 校验：24+1+4+4+8=41；P0 4（1/3）；P1 11（7/2/1/1）；P2 26（16/2/3/5）。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126）；无发布；P0 不 waiver；L2**；29FI 27/2（限定采纳）；readiness 4/24（暂采纳）；F-03/F-02 OPEN；F-04 CWL；B04 PARTIAL+候选；IR-41 P2 候选；R18 WIP；repro 待。

## 5. 已核/待核/需 Lead 同步

- **已核**：verify `5b9e0304`/`f0a2fbb4`/`e5fac99f`；v2 raw（SHA c9f51686…）/B01 raw（72fc5541…）/run1 raw（60c230ab…）与 `C:\ManVM\winfi-round2\` 原件一致；B04 逐步 raw/日志/脚本；29FI 27/2；readiness 4/24；C03 v2；E03-Linux/Windows；R16 CI `8e0cb7e4`；R17 `08ff3d6b`+`15999906`；R18 WIP；IR-39/40；release freeze；C+3 归档未变。
- **待核（P19d/补审）**：B04 repro 结果（`b04-repro-result.json`/`unins-*.log`；当前仍在跑）；真实路径（注册表 unins001/开始菜单）与 unins*.exe/dat 残留；据此定 B04 P2/P1；R18 门/CI/提交；R19+；IR-28/29/35/38；F-03/F-02；docs 下轮。
- **需 Lead/verify/用户**：
  1. **verify**：更正 v2 review B04 归因（unins000 路径 vs 注册表 unins001 未测；D01_clean 非 fresh）；**repro 补测真实路径**（enumerate unins*、registry UninstallString、Start Menu 快捷方式；记录残留）；结果回后 P19d。
  2. **Lead**：登记 **FI-FIND-05**（候选；P2；P1-if-confirmed）+ **IR-41 [P2] OPEN**（候选；本评审已登记；Lead 同步 manifest `ir41`/`open_ir` v21/`open_p2` +IR-41/`independent_commit`=P19c；AGENTS/HANDOFF/19 **D149/D150**）；同步 29FI 27/2、readiness notes、R16 CI 回填、R17、R18 WIP、B04/IR-41；`fi29` 23/6→27/2；不写 29/29；P0 不 waiver；C+3 冻结；发布冻结；无发布；F-04 不动。
  3. **用户**：B04 repro（进行中；若需真实路径补测按 verify 修订脚本）；IR-39 已完成（dev-latest 已删）；其余无新增。
  4. **不动**：F-04 结论/限制/签核；H3/E02/IR-24；readiness 计数（暂）；C+2/C+3/归档；P0 不 waiver；L2。

## 6. 证据

- verify：`5b9e0304`、`f0a2fbb4`、`e5fac99f`；`verify-winfi-round2-v2-review-2026-12-24.{md,json}`；`verify-winfi-round2-v2-raw.json`（156,758B；SHA `c9f5168611c9376455241f30c5cb83f69435af73eb71a71a25245dce38bf420c`）；`verify-winfi-round2-b01-raw.json`（6,558B；SHA `72fc55413131da26a02785a5e778dc45759df05a37f49886eaf6387886a9176d`）；`verify-winfi-round2-run1-raw.json`（87,927B；60c230ab…）；`verify-winfi-round2-v2-log.txt`（与 `C:\ManVM\winfi-round2\winfi-round2.log` 一致）；`verify-c03-c3-capture-v2-2026-12-24.*`；`verify-e03-linux-entry-llvm-2026-12-24.*`；`verify-29fi-execution-plan-2026-12-24.*`（27/2）；`verify-release-readiness-2026-12-24-c3.*`（4/24）。
- 脚本：`scripts/verify-winfi-round2.ps1`（L58/L85/L97：只认/运行 unins000）；`Man大文件\winfi-round2-2026-12-24\verify-winfi-b04-repro.ps1`（L37/L40/L71：只认/运行 unins000）；`C:\ManVM\winfi-b04-repro-run.*`（08:36 启动；无结果）；`C:\ManVM\winfi-round2\winfi-round2-v2-result.json`（156,758B；c9f51686…）。
- R16/R17/R18：`8e0cb7e4`；`08ff3d6b`；`15999906`；`docs/l9.5/mainline-40-rounds-2026-12-23-b6.md`（R17 764.5s/1791/“TOTAL 29 passed”）；manifest `stage`=B6-R18；未跟踪 `gap-03-field-to-field-vec-move-2026-12-24.md` 等 WIP。
- 状态：manifest `open_ir` v20/`fi29` 23/6/`stage` R18；AGENTS/HANDOFF（R16 CI 待回填/29FI 23/6 旧句）；19 D148；readiness `winfi_round2_v2` 27/2；F-04 07:32 未动；release API/`[]`（P19b）；C+3 归档 10/10（98d3fd81）；C+2 9/9（88ff6f05）。
- 范围：只读；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未跑门/构建/VM；未干扰 VM/repro；锁 08:26:08 未抢/未释。

## 7. 签署与限制

- 本意见为独立评审 L2 只读复核（P19c；task-32）：**B04 真实异常成立（陈旧 unins000 路径）；“用户路径卸载失败”未成立/待 repro（注册表 unins001 未测；verify/repro 硬编码 unins000）→ 不建议 P1/P0；建议 FI-FIND-05 + IR-41 [P2] 候选；B04 保持 PARTIAL；若真实路径失败→P1**；29FI **27/2/0/0 可采纳（限定）**；readiness **4/24 暂采纳**；C03 限定 PASS；E03 PARTIAL；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；dev-latest 已删/无 Release；R16 CI 已回填、R17 已回填、R18 WIP；**v21：41 发现；CLOSED 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/41）**；不新增其他 IR；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 仅写 `docs/l9.5/independent-review-*`。
