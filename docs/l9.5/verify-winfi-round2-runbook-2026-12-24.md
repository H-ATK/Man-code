# Windows clean Win11 round2 runbook（29FI 余项 B01/B02/B03/B04/D01/E03-Windows）— verify；2026-12-24 07:3x

> **目的**：29FI 剩余 6 PARTIAL 中需 Windows 窗口的项（B01 交互双击/UAC；B02/B03 0.1.0↔0.1.1 版本夹具；B04 Windows 中断；D01 Windows 回滚失败；E03 Windows DLL/CRT/入口注入）。**verify 无 PS Direct/Windows 窗口控制权**；本 runbook + 脚本 + 夹具交由 **Lead/用户**在 `Man-F04-Win11-BIOS`（Win11 LTSC 26100；用户 `man` 非管理员；**同一 VM 先清理 baseline**）执行；verify 复核 raw JSON/log 后归并 29FI/readiness。**不写 29/29；F-03/F-02 不擅自关；不发布；P0 不 waiver；L2**。
> 夹具：`Man大文件\winfi-round2-2026-12-24\`（6 文件 + SHA256SUMS + README；**verify-only，非 C+3 归档/发布**；0.1.1 夹具 SHA `9856abc1…`）；脚本：`scripts/verify-winfi-round2.ps1` + 本目录 `run-winfi-round2.cmd`；结果 JSON：`winfi-round2-result.json`（guest 桌面 `WinFI-R2`）+ 日志。

## 1. 准备（Lead/用户；约 2 分钟）

1. 在 Win11 `Man-F04-Win11-BIOS`（用户 `man`，非管理员；可 PS Direct）把 `Man大文件\winfi-round2-2026-12-24\` 复制到 `C:\Users\man\Desktop\WinFI-R2`（含 6 资产 + README + SHA256SUMS + run cmd）；把 `scripts\verify-winfi-round2.ps1` 复制到同目录。
2. 打开 **非管理员** PowerShell 窗口（不要“以管理员身份运行”；B01 要验证用户态免提权）：
   ```powershell
   cd C:\Users\man\Desktop\WinFI-R2
   Get-FileHash * -Algorithm SHA256 | Format-Table -AutoSize   # 可与 SHA256SUMS 对
   powershell -NoProfile -ExecutionPolicy Bypass -File .\verify-winfi-round2.ps1 -FixturesDir . -OutJson .\winfi-round2-result.json
   ```
   脚本自动：clean baseline → B02/B03（0.1.0→0.1.1→0.1.0，静默）+ 卸载 → B04（静默安装中强杀→重装恢复）+ 卸载 → D01（C+3 上损坏 C+2→缺失旧资产→合法 C+2 回滚→C+3 升级）+ 卸载 → E03-Windows（入口/LLVM/lld/CRT 库注入）+ 卸载 → 写 JSON/日志。**约 3–6 分钟**。
3. **B01 交互双击/UAC（手工，用户/Lead）**：脚本跑完后（或之前）在干净态（脚本已保证 final clean）**双击** `ManLang-Setup-C3-0.1.0-x64.exe`：
   - 记录：**是否弹出 UAC/管理员提示**（期望：无）；安装向导选择“仅为我安装/默认用户态”→ 装到 `%LOCALAPPDATA%\Programs\Man`；完成后 `lanc --version`/`doctor`/hello；开始菜单/Uninstall 项；卸载。
   - 采集：`powershell -File .\verify-winfi-round2.ps1 -CollectB01`（只记录状态/manifest/registry/PATH，不装/不卸载）→ 结果并入 `winfi-round2-b01.json` 或截图/文字记录（UAC 有无、安装向导页面、完成页）。
   - 若用户同意，可由 Lead 通过 PS Direct **在会话 1 交互桌面**启动安装器，用户点 UAC/向导（verify 不假称自动化）。
4. 把 `winfi-round2-result.json`（及 B01 记录/截图/日志）放回 `C:\ManVM\winfi-round2\` 或报 Lead；verify 复核。

## 2. 场景与预期（脚本自动采集；逐项）

| 场景 | 操作 | 预期（验证点） | 判定口径 |
|---|---|---|---|
| **B02 升级 0.1.0→0.1.1** | 静默装 C3 0.1.0 → 静默 `0.1.1` 夹具覆盖 | 两次 exit0；`install-manifest.json.version` 0.1.0→**0.1.1**；Inno Uninstall `DisplayVersion`=0.1.1；`lanc --version` 仍 E4/LLVM 23.1.7；doctor 0/0；Start Menu/Uninstall 各 1（无重复） | 版本号升级成功（同 E4 payload；非不同二进制） |
| **B03 降级/回滚 0.1.1→0.1.0** | 静默装 C3 0.1.0 覆盖 0.1.1 | exit0；manifest.version 0.1.1→**0.1.0**；DisplayVersion=0.1.0；version E4；doctor 0/0；无重复；卸载零残留 | 版本号回滚成功 |
| **B04 Windows 中断** | 静默装 C3 0.1.0；约 1–2s 后强杀安装进程（脚本自动 `Stop-Process` 匹配 `ManLang-Setup-C3-0.1.0*`/子进程）；记录状态；再正常静默装 C3 0.1.0 | 中断后：如实记录状态（可能部分 prefix/无 manifest/无 uninstaller）；**不静默错值**；重装 exit0、version E4、doctor 0/0、manifest/Start Menu/Uninstall 正确；卸载零残留 | 中断+重装恢复；如实记录残留/半装（若出现） |
| **D01 Windows 回滚失败** | C+3 已装；尝试运行 **损坏 C+2**（`ManLang-Setup-C2-CORRUPT-0.1.0-x64.exe`）→ 失败；再模拟旧资产**缺失**（不存在路径）→ 无操作；再运行**合法 C+2 Inno** → 回滚 exit0/version C+2；再 C+3 升级 → E4 | 损坏 C+2：非零/失败、**C+3 安装完整**（version E4、doctor 0/0、manifest 完整）；缺失：无变化；合法 C+2：exit0、version C+2 `be292d70`、doctor 0/0；C+3 恢复；卸载零残留 | 回滚失败安全（旧安装完整、不半装/不静默损坏）；合法回滚仍可用 |
| **E03-Windows 入口/LLVM/CRT** | C+3 full 安装后依次注入（每步恢复）：A) `bin\lanc.exe` 损坏/截断；B) 缺 `lib\man\llvm\bin\clang.exe`；C) 缺 `ld.lld.exe`；C2) 缺 `lld-link.exe`；D) 缺 `lib\man\llvm` 目录；E) 缺 CRT 库 `lib\man\msvc\lib\x64\ucrt\ucrt.lib`；F) 缺 `lib\man\msvc\lib\x64\msvc\libvcruntime.lib` | A：lanc 不可执行（非 0/错误）；B：version/doctor；`lanc build` 失败且**可行动错误**；C/C2：build/link 失败且可行动；D：`--version` 显示 LLVM 未找到、doctor 非 0/errors、build 失败；E/F：build 失败且可行动；每步恢复后 normal | **DLL 缺失**：full 包为 static CRT（zip 内无产品 DLL；如实记录"无独立 DLL 可注入"），以 CRT 库缺失/LLVM/lld/lld-link/入口替代；E03 仍 **PARTIAL**（不冒充 DLL 注入） |

- **B01 交互双击/UAC**：用户观察 UAC/向导；预期**无 UAC/无需管理员**、用户态安装、version/doctor/hello 正常；记录截图/文字。
- **脚本输出**：`winfi-round2-result.json` 含每步 exit/state/version/doctor/manifestVersion/DisplayVersion/StartMenu/UninstallReg/PATH；`winfi-round2.log` 文本日志。**失败/异常如实记录**（脚本不伪造通过）。
- **限制**：0.1.1 夹具 = 同 E4 payload 仅版本号（非不同二进制；验证版本迁移/注册表/卸载/菜单）；同一 VM 清理 baseline（非全新快照）；在线；B04 为静默安装强杀（非断电/快照恢复，快照恢复待）；B01 UAC 以用户观察为准；E03 DLL 无独立 DLL（static CRT）；不写 29/29/全过/发布。

## 3. 归并/边界（verify 收到 raw 后）

- B01 若交互安装确认**无 UAC/用户态** + version/doctor/hello → B01 可 **EXECUTED_VERIFY**（B01 原余项=交互双击/UAC；silent 已 PASS）。
- B02/B03 若版本迁移/回滚 exit0、manifest/DisplayVersion 正确、无重复/零残留 → **EXECUTED_VERIFY**（限：同 payload；非不同二进制）。
- B04 若中断+重装恢复/如实残留 → **EXECUTED_VERIFY（限定）**（静默强杀；非断电/快照恢复；Windows 中断余项按实际）。
- D01 若损坏/缺失旧资产失败安全 + 合法回滚/升级正常 → **EXECUTED_VERIFY（Windows 回滚失败路径）**。
- E03 若入口/LLVM/lld/CRT 注入被检出 + 可行动 → 仍 **PARTIAL**（DLL 无独立 DLL；不冒充）；记录覆盖。
- 29FI 最多 **27–28/6→2** 等（按实际）；**不写 29/29**；P0 不 waiver；F-03/F-02 不擅自关；C+3 内部冻结/不发布；L2。若窗口暂不可用→保持 PARTIAL/阻塞（需要 Lead/用户窗口）。

---

## 4. run1 raw 复核结论 + v2 重跑（2026-12-24 07:5x；`verify-winfi-round2-raw-review-2026-12-24.*`）

- **run1（EXIT=0；6/6 SHA；env.admin=true）**：有效=B02/B03/B04/D01 核心 + E03 入口不可执行/DLL=0/缺 clang·LLVM doctor；**脚本缺陷**：① uninstaller 子进程异步未等待→B03/B04 uninstall 快照假残留（稍后已清）；② 竞态连锁→D01_install_C3 起 unins=false、D01/E03 uninstall ran=false（**不判产品缺陷，待 v2 确认**）；③ `Invoke-Cmd` 无 WorkingDirectory→`lanc new hello` 建在脚本目录→E03B build=null、E03C/C2/D/E/F `hello 已存在`（构建级注入未验证）；④ E03A -998=Start 异常（有效"不可执行"）；env.admin=true→B01 非管理员/UAC 未验证。**有效证据内未发现真实产品缺陷**。
- **v2 脚本（`scripts/verify-winfi-round2.ps1` 已更新；PS parse OK；夹具目录同步）**：显式 WorkingDirectory；uninstaller 轮询 ≤90s+residual；每组前 Clean-Baseline（并移走 leftover `hello`）；E03 增 baseline build、doctor fails；保留 E03A 异常；记录 admin 限制。
- **重跑步骤**：① 用户/Lead 先在 guest 清理 `C:\Users\man\Desktop\WinFI-R2\hello`（v2 也会自动移走）；② 非管理员/或现 PS Direct（会记 admin=true）运行 `run-winfi-round2.cmd`（约 5–6min，覆盖 `winfi-round2-result.json`）；③ B01 仍以**非管理员手工双击** + `-CollectB01` + 截图为准；④ 回传 `winfi-round2-result.json`/log/B01；verify 复核后按实际归并（E03 仍 PARTIAL；**不写 29/29**）。
- **预期验收点**：install 后 unins=True；uninstall 后 prefix/unins/menu/reg/path 全清；E03 baseline build rc0；缺 clang/lld/lld-link/LLVM/ucrt/libvcruntime→build rc≠0 且可行动。

---

## 5. B01 + v2 结果（2026-12-24 08:3x–08:4x；`verify-winfi-round2-v2-review-2026-12-24.*`）

- **B01（手工；admin=false）**：双击 C3/当前用户/**未弹 UAC**（用户观察）；E4/LLVM 23.1.7/doctor 0/0/manifest 0.1.0/menu3/reg/path1；hello/--run rc0（用户观察）→ **EXECUTED_VERIFY（限定）**。
- **v2（EXIT=0；admin=true；6/6 SHA；08:11:19–08:19:22）**：B02/B03 通过（B03_uninstall exit0/1s/全清）；D01 通过（卸载 exit0/1s/全清）；**B04 归因更正（P19c/D150）**：中断遗留**陈旧 unins000**；重装新建 **unins001/注册表→unins001**（双卸载器）；脚本硬编码 unins000 跑的是**陈旧路径**（exit1/90s/残留）；D01_clean 非 fresh；**真实路径未测**；B04 保持 PARTIAL+候选（FI-FIND-05 P2/IR-41 P2；P1 if confirmed；P0 不成立）；E03 覆盖补齐但仍 PARTIAL（baseline rc0；A/B/C2/D/F 检出；C ld.lld N/A；E ucrt 未触发；DLL N/A）。
- **29FI 27/2/0/0**（余 B04、E03）；**不写 29/29**；F-02/F-03 OPEN；P0 不 waiver；L2。
- **B04 repro v2 真实卡点 + v3.1（2026-12-24 09:3x）**：**不是 `.lnk`**；v2 partial 日志显示 `[B] reinstall C3` 后 `Get-UninsFiles` 对锁定 `unins001.dat` 做 `Get-FileHash` → null → terminating error（08:48:21→08:51:40）；end-only 无进度。**partial 证据：A 注册表 `unins001` 卸载 exit0 但残留 `unins000.exe/.dat` + prefix（P1 证据候选）；fresh clean；A stale exit1；B 未执行**。**v3.1**（`scripts/verify-winfi-b04-repro.ps1`；schema v3.1；PS parse OK）：`Get-FileSha` 4×重试+`FileShare.ReadWrite`+失败记 `sha256=null/locked`（永不 throw）；`Get-UninsFiles`/`Get-Residual`/`Snap`/清理全不抛；reinstall 前 Kill+等待+失败重试 1 次；其余同 v3（不执行 `.lnk`/UI、快捷方式 target silent、硬超时+Kill、增量 progress/partial、自动清理、预算 280s）；输出 `b04-repro/`。**待跑（clean VM；约 2–3min）→ P19d**；旧 v1 repro 无结果（对照用 v2 partial/raw）。

---

## 7. B04 repro v3.1 挂起复盘 + v4（2026-12-24 12:2x）

- **v3.1 挂起**：09:05:41 `uninstall[fresh] done` 后停；partial phase=fresh_install（11,537B）；停点=Run-RegistryUninstall return→Save-State→Scenario A 之间；console.err 0B；根因未定案；fresh 安装/注册表卸载 clean 有效。
- **v4**（`scripts/verify-winfi-b04-repro.ps1`；PS parse OK）：`-Mode A`（interrupt→reinstall→陈旧 unins000 对照→注册表 unins001→residual/unins*）与 `-Mode B`（interrupt→reinstall→开始菜单快捷方式 target `/VERYSILENT`→residual/unins*）拆开；各约 60–90s；无 fresh 对照；无 log_tail/大状态；每步+Save 前后日志；安全 hash（安装后 settle 再 hash；锁定记 null）；硬超时+Kill；预算 120s/mode；自动清残留。
- **跑法**：重启 VM（`C:\ManVM\winfi-vm-restart.ps1`；密码 123456）→ 复制 v4 → **guest 控制台直接运行** `-Mode A` 再 `-Mode B`；输出 `b04-repro-v4\` 回传；PSDirect 则每 mode 单独跑+外层 150s 超时。P19d 定级：真实路径失败或残留 unins*→P1；否则（A 仍残留 unins000*）→P1 条件；P0 不成立。

---

## 8. B04 repro v4 结果（2026-12-24 12:16–12:17）

- **A（33s）**：中断→重装（unins000+unins001；注册表→unins001）→陈旧 unins000 对照 exit1/8s/全残留→**注册表真实 unins001 exit0/20s**；reg/menu/PATH 清；**prefix 残留 + unins000.dat(0B) + unins000.exe(4,452,610B)**；Inno `Failed to delete directory (145)`×3 / `Removed all? Yes`。
- **B（25s）**：中断→重装→**开始菜单快捷方式 target=unins001.exe**（`interactive_click=false`，/VERYSILENT）→**exit0/20s**；reg/menu/PATH 清；**同样残留 unins000.dat(0B)+unins000.exe(4,452,610B)+prefix**。
- **结论**：A/B 两条真实用户路径均确证 **P1 条件**（真实卸载 exit0 但残留 unins* + prefix，违反 D61 零残留）；fresh clean；stale unins000 exit1；**FI-FIND-05 P1 / IR-41 P1 OPEN**；**P0 不成立**；**B04 保持 PARTIAL+候选**；**repair task-36** 修复后 verify 复跑 v4 A/B 验证零残留；P19e 待 independent。不写 29/29；不关 F-03/F-02；P0 不 waiver；L2。

---

## 9. B04 repair-496 / P20b（2026-12-24 13:4x）

- repair `89e7dfbe`/`4c014919`：`[InstallDelete]`+`[UninstallDelete]` `unins???.exe/.dat`；smoke 31 ALL PASS；full TEMP `feb2fe1d…`（91,348,943B）A/B/fresh 零残留；基线 F2P；证据已审。
- **P20b 干净 VM**：归档 `Man大文件\winfi-round2-2026-12-24\b04-p20b\`（fixed full installer + `verify-winfi-b04-p20b.ps1` + SHA256SUMS）复制到 guest `WinFI-R2V2`；guest 控制台：`powershell -NoProfile -ExecutionPolicy Bypass -File .\verify-winfi-b04-p20b.ps1 -Installer .\ManLang-Setup-FullFix-0.1.0-x64.exe -OldInstaller .\ManLang-Setup-C3-0.1.0-x64.exe -FixturesDir C:\Users\man\Desktop\WinFI-R2V2 -Mode All`；输出 `b04-p20b\summary.json` 等；**预期各 mode PASS：单一 `unins000`、reg/菜单 target=`unins000.exe`、卸载 exit0、prefix/unins/menu/reg/path 全清；双卸载器或残留=FAIL**；需 Lead/用户 VM；B04 保持 PARTIAL；IR-41 P1 不关闭；C+3 不动。

---

## 10. P20b 结果（2026-12-24 13:03:37–13:06:36；PASS 4/4）

- run3：Fresh 30s PASS；A 21s PASS；B 24s PASS；L 20s PASS；单一 `unins000`；reg/菜单 target=`unins000.exe`；卸载 exit0；prefix/unins/menu/reg/path 全清；fresh clean；L 旧 C3 中断→fixed 新装→单一 000；无 unins001/残留。
- 归档 `Man大文件\winfi-round2-2026-12-24\b04-p20b\vm-2026-12-24-run3\`（27 文件+SHA）；docs `verify-winfi-b04-p20b-*`；helper 首跑编码失败（13:02；无数据）；run3 成功。
- 判定：**P20b PASS（4/4）**；**B04 保持 PARTIAL+候选；IR-41/FI-FIND-05 P1 OPEN 不提前关闭**；待 independent P20b/Lead/C+4/关闭流程；C+3 不动；不发布；P0 不 waiver；L2。

---

## 11. P21b 闭环（2026-12-24 13:4x）

- **IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭；IR-42 → CLOSED_BY_REVIEW（P0）**（P21b `0693c4c3` / D165 `674952be`）。
- **B04**：修复后构建（`feb2fe1d…`）→ **EXECUTED_VERIFY（限定：clean VM P20b 4/4 + Legacy；非 C+3/E4；TEMP full）**；**C+3/E4 旧构建 B04 仍 PARTIAL**；**C+4 待用户**；B04 非 29/29。
- 29FI **28/1/0/0**（E03 PARTIAL；非 29/29）；readiness c3 4/24；v26 42/CLOSED 26/OPEN 7（P0 3）；R22 `a62031e6` 门 910.1s/1796、CI 待回填；R20 HOLD；F-03/F-02 OPEN；C+3 冻结；无发布；P0 不 waiver；L2。

---

## 12. C+4 验证（2026-12-24 14:4x；task-48；暂停）

- Windows P20b+图标 **PASS 4/4**（C+4 `9fd24720…`；raw `b04-c4-p20b-results/`；`verify-c4-p20b-2026-12-24.*`）；archive audit **PASS 24/24**（10 items/pinned/无 R23/C+3+C+2 未动/无 Release；`verify-c4-audit-2026-12-24.*`）；R22 CI success+回填 `fee5bfc9`（post-pin；仅 ci；archive pending 不重打）；Linux clean VM **PENDING**（phase1 staged；phase2 未跑；暂停）；C+4 29FI **28/1**（C+3 旧 B04 PARTIAL 保留）；readiness c3 4/24；C+4 非 release-ready；不代签/不发布/P0 不 waiver/L2；暂停。

---

## 13. C+4 final / D176（2026-12-24 18:1x）

- Linux clean VM **PASS 43/0/1**（`verify-c4-linux-2026-12-24.*`；raw `Man大文件/c4-linux-results/`）；IR-43 独立复现 C1–C3 FN、L1 拒、rustc E0506/E0499（`verify-ir43-repro-2026-12-24.*`）；**C+4 含 IR-43 [P0] → 不可验收/非 release-ready/不可关闭；final DEFERRED；不重打；P0 不 waiver；不发布**；29FI 28/1（事实证据；C+3 旧 B04 PARTIAL 保留）；readiness c3 4/24；v29 44/CLOSED 27/8（P0 4）；C+3 冻结/C+2 只读；R23 修复不进 C+4；待 independent/Lead；L2；不代签。
