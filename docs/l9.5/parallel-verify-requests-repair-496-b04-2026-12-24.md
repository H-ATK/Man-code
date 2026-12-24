# repair 496（task-36；FI-FIND-05 P1 / B04 v4 修复）→ verify / independent / Lead 请求与事实索引（2026-12-24）

> 来源：Lead D156/D157 采纳 B04 v4 A/B **P1**（FI-FIND-05/IR-41 P1 OPEN；B04 PARTIAL+候选；P0 不成立）；repair task-36 修复。**C+3 E4 `9b504a93` 冻结未动/未重打/未发布**；本修仅 post-C `dist/windows/inno.iss` + 新回归 smoke；**不宣告 FI-FIND-05/IR-41 关闭、不写 B04 通过、不写 1.0/发布**；关闭须 verify P20 干净 VM 复测 + independent/Lead。证据：`docs/l6/repair-496-fi-find-05-b04-p1-2026-12-24.md`、`docs/l7/release-fault-injection-smoke-inno.md` §8、`docs/l6/repair-496-b04-*`。

## 事实（供 P20/复审；非结论）

- **根因**：中断安装留 `unins000.exe`(4,452,610B)+`unins000.dat`(0B)、manifest 未写；恢复重装创建 `unins001.*` 并更新注册表/开始菜单（双卸载器）；`unins001` 卸载只删自己拥有的文件，陈旧 `unins000.*` 留下 → `Failed to delete directory (145)` 两次（exit 仍 0 / `Removed all? Yes`）→ `prefix`+`unins000.*` 残留。本机用 C+3 真 full 安装器（`fb79f43c…`，TEMP/隔离 PATH、未动归档）复现 A/B，与 B04 v4 raw 一致（`docs/l6/repair-496-b04-baseline-A/B-2026-12-24.json`）。
- **修（`inno.iss`；仅两层 4 行 + 注释）**：
  - `[InstallDelete]`：`Type: files; Name: "{app}\unins???.exe"` + `unins???.dat`（重装/升级/恢复先删旧/陈旧卸载器对；Setup 重建当前 `unins000`；修复后中断→重装只剩单一 `unins000.*`，无 `unins001`/双卸载器）。
  - `[UninstallDelete]`（`dirifempty {app}` 之前）：同两条（兜底清理修复前安装/共存态的陈旧对；运行中自身 exe/.dat 由 Inno 自清，in-use 32 属预期；`{app}` 随后可删）。
  - `unins???` 仅匹配 Inno `unins`+3 字符命名；`uninstall-helper.exe`/`my-notes.txt` 不匹配；用户文件保留实测。
- **新 smoke** `dist/windows/inno-interrupt-recovery-smoke.ps1`（TEMP 夹具 + 真实 `inno.iss`；不碰真实 dist/stage|out；不发布）：A 注册表 target / B 开始菜单 target / C fresh / D 用户文件；断言中断态（dat=0B、manifest 无）、重装单一当前卸载器、target==当前卸载器、卸载 exit0、零残留、用户文件仅 `my-notes.txt` 保留、真实 PATH 未动、基线干净；finally 清理。
- **本机验证（TEMP；非 clean VM/非 C+4 真 full）**：committed smoke **ALL PASS（31 PASS）**（`inno.iss` sha `91bf341c…`；A/B 重装单一 `unins000`、target `unins000`、卸载 exit0、prefix/unins/reg/menu/path 全清；fresh 零残留；user 文件保留；真实 PATH 未动；证据 `repair-496-b04-smoke-evidence-2026-12-24.json`）；`inno-smoke` ALL PASS（含 task-35 图标/D61）；`inno-upgrade-smoke` ALL PASS（A→B→回滚/4i 损坏卸载器恢复/图标；真实 `dist\out` `788f5538…` 未变）。
- **未做/边界**：干净 Win11 VM 的 B04 v4 **P20 待 verify**（下一候选）；修复后重装不再产生 `unins001`/陈旧 `unins000` → v4 的「陈旧 `unins000` 对照」步骤在新安装器上不再适用（应记录 N/A；**真实路径卸载后若仍残留 unins*/prefix 或重装仍双卸载器 = FAIL**）；`[InstallDelete]` 删旧卸载器在「旧卸载器正运行」并发场景未实测；fixture 假 `lanc.exe`（基线为真 full C3）；C+3 仍无本修/图标；B04 保持 PARTIAL+候选。

## 请求

- **V-496-1（verify；P20 复测，owner verify）**：在干净 Win11 VM 用**含本修的下一候选（C+4/Lead 定）**安装器复跑 B04 v4 流程：A 注册表 `UninstallString` target、B Start Menu Uninstall target、fresh 对照；预期：`uninstall exit=0`、`prefix=False`、`uninsFiles=[]`、reg/menu/PATH 清；reinstall 后应只有单一 `unins000`（无 `unins001`/陈旧 `unins000`）；陈旧 `unins000` 对照步骤按 N/A 记录（不可用旧判据误判）；保留 raw（result-A/B、unins 日志、progress）并归档；更新 B04/29FI/readiness/IR-41 证据。**repair 不代签、不自行关闭**。
- **V-496-2（verify；runbook）**：`verify-winfi-round2-runbook`/`docs/l7/acceptance-18.8.md` 下次构建条目建议纳入：`inno-interrupt-recovery-smoke.ps1`（夹具回归）+ P20 v4 干净 VM 证据 + 「reinstall 后单一 uninstaller」断言；C+3 记录仍为“无本修/无图标”。（本线未改 runbook/acceptance/status/HANDOFF/19/AGENTS；归 verify/Lead。）
- **V-496-3（independent；review）**：复核点：两层清理（install + uninstall）与 `unins???` 模式；修复后重装 unins 命名由 `unins001` 变为单一 `unins000`（B04 P20 判据需适配）；用户文件保留；并发旧卸载器边角未测；本机为 TEMP fixture + 基线 C3 full（非 clean VM）；C+3 未动；不写关闭/通过。
- **L-496-1（Lead）**：① 定 C+4/下一候选并用新 `inno.iss` 重打 Inno（图标+unins 修）；② 同步 `HANDOFF`/`status/manifest`/`19`/`acceptance`/待修（本线未改共享/状态）；③ FI-FIND-05/IR-41 关闭须 P20 + independent/Lead；B04 保持 PARTIAL+候选；④ 注意与 task-35（已提交 `f4668ab7`/`f128acfb`）分层：本修复 commit 只增 `inno.iss` unins 两层 + 新 smoke；C+3 不动；不发布；P0 不 waiver；L2。
- **边界**：未改 C+3/归档/发布/`release.yml`/crates/status/HANDOFF/19/AGENTS/acceptance；未发布；不写已关闭/1.0；P0 不 waiver；L2。
