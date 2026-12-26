# D180 便携 zip `install.ps1`「先卸载旧版→校验清空→再安装新版」修复与证据（task-88；2026-12-26）

> **状态**：**便携 zip（Windows portable zip 内 `install.ps1`）D180 代码已改 + 本机 TEMP fixture 测试通过**；**GAP-35 保持 OPEN**（clean-env ENV_BLOCKED；真实 full portable zip/干净 Windows VM/编辑器 Gate-E 未验）；**不写“已支持/已验收/已实现（对外）/1.0 安装通过”**；不发布/P0 不 waiver/L2；不代签。
> **范围**：仅 `dist/windows/install.ps1`（D180 改造）、`dist/windows/install-upgrade-smoke.ps1`（改写）、证据 `docs/l9.5/verify-install-update-d180-portable-2026-12-26*`。**不改** core/B8 R22+ WIP/候选/C+4/C+5/C+3/C+2/其他 docs/`install-smoke.ps1`/Inno/tar/deb/rpm/编辑器。
> **依据**：D180（19 §5.3；用户“安装新版本时先卸载旧版，再安装新版；否则冲突”）、14 §3.9.10、22 GAP-35；Lead D219 窗口/任务 task-88（只做可修便携 zip）；task-62/81 已完成（语言 Inno/tar/deb-rpm 已改）。
> **基线/测试环境**：提交 parent `0cc293a6`（B8-R22 收口回填；R22 提交 `0b2b508c`；两者旧 `install.ps1` blob 相同）；R22 门（`17:17:52–17:51:52`）期间只在 TEMP 设计/测试；`17:52:34` 取锁后才改仓库并跑仓库内测试/提交（本机 TEMP fixture；非 clean VM）。旧 `install.ps1` blob=`13cd563d…`（`b1d569b8` 内容）；新 `install.ps1` sha256=`62d2d3d1…`、新 smoke sha256=`8d470282…`（见 `evidence/summary.json` 与 git）。

## 1. 改动

### 1.1 `dist/windows/install.ps1`（D180）
- **旧行为**：已安装时默认 `error: ... already exists (use -Force to upgrade...)`；`-Force` 为原地升级（备份→旧 manifest 卸载→直接复制新文件，**无“旧清空”校验**；旧卸载 warn 后仍继续；无默认更新/`-Update`；`-ModifyPath` 需每次传；回滚不清理本次新加 PATH）。
- **新行为（D180；与 Inno/tar 同口径，适配 zip 安装器）**：
  - **合法旧版** = 存在 `install-manifest.json`（且形状有效 `schema=1/product=man-lang/files`）；无 manifest/损坏 manifest **不猜**（拒绝，保留手工提示）。
  - **默认执行更新**（无需 `-Force`）；`-Update` = 显式更新（无旧安装时报错 `-Update: no existing install ...`）；`-Force` 保留兼容别名（同一 D180 流程；fresh 时仍视为普通安装）。
  - 更新顺序：**校验 incoming 包**（既有 F-02 preflight：manifest/product/version/files/path 安全/sha256/bin/lanc PE MZ；失败不动旧）→ **备份旧**（manifest+旧清单内现有文件；失败即中止、未动旧）→ **旧 manifest 卸载**（与 `-Uninstall` 同一实现）→ 清理旧 PATH 精确残留（第二层）→ **校验旧清空**（`install-manifest.json`、`bin\lanc.exe`、旧 manifest 列出的每个文件路径、旧用户 PATH 条目；任一残留 → 失败）→ **才安装新版**（manifest 驱动复制、targets 兜底、写新 manifest；单 `install-manifest.json`）。
  - **失败/中止**：旧卸载失败/有残留 → 抛错 `old install was not fully removed: ...; refusing to install the new version` → 既有回滚从备份恢复旧（文件+旧 manifest+旧 PATH）→ `upgrade failed: ...; previous install restored (v...)`；**不安装新版、不原地覆盖**；回滚失败保留备份并 `AUTOMATIC RESTORE FAILED`。新装阶段失败（如 mid-copy 冲突）同样回滚（并清理本次已加 PATH 条目后再恢复旧 PATH）。
  - **`-ModifyPath` 跨更新保留**：旧 manifest 记录的用户 PATH 条目在更新未显式 `-ModifyPath` 时自动重新加入并写入新 manifest（`update: preserved previous -ModifyPath entry`）；显式 `-ModifyPath` 时正常记录当前 bin；用户 profile/工程文件不删；卸载仍精确移除安装器加的 PATH 条目。
  - **用户文件/工程保留**：仅删旧 manifest 列出项；根目录用户文件、外部工程不动；旧 manifest 列出路径若是用户目录/目录冲突 → 旧清空校验失败 → 中止+恢复（保守）。
  - **`-Uninstall`**：不变（manifest 精确删除；pre-D61 无 manifest 拒绝；`nothing to uninstall` 幂等）。
  - **日志标记**（供 D180 断言）：`update: backed up previous install`、`update: uninstalling the old version first (D180)`、`update: old install uninstalled and verified cleared; installing the new version`、`update: preserved previous -ModifyPath entry`、`update: previous version uninstalled and verified cleared before installing this version (D180).`；失败见上。
  - **边界/未改**：便携 zip 无独立 uninstaller exe（旧卸载=manifest 卸载）；**无进程停止/单实例锁**（仍是 CLI；运行中 `lanc`/文件锁定未测；旧卸载失败会中止/恢复）；**无缓存**（manifest `cache_roots=[]`）；**无 manifest 残余不自动清理**（不猜/手工移除；不同于 Inno B04 自动清 stale 簿记、tar `--uninstall --force`/`--clean-partial`）；硬杀/断电不回滚（备份保留，既有 F-02 边界）。

### 1.2 `dist/windows/install-upgrade-smoke.ps1`（改写为 D180 测试）
- 保留隔离方式（TEMP prefix + HKCU scratch PATH 键 `HKCU:\Software\ManLangD180Portable\Env`/`Env2`；不碰真实用户 PATH；不碰 `dist/out`/真实安装）；`-InstallSrc` 旧代码对照；新增 `-EvidenceDir`（保存 `installer-invocations.log.txt` + `summary.json`）与 `-KeepTemp`。
- 用例：1 装 A（`-ModifyPath`）+ 用户文件/外部工程；**2 默认更新 A→B**（无 `-Force`/`-ModifyPath`；D180 标记/顺序；A-only 清、B-only 装、单 manifest/旧 manifest 替换、PATH 恰一次、旧 `-ModifyPath` 保留、用户文件/工程保留）；**3 `-Update` 降级**；**3b `-Force` 兼容**；**3c 默认降级**；4 默认更新下的 fail-closed preflight（坏 hash/non-PE/非法 manifest/缺件/路径逃逸；A 不动）；4f `-Update` fresh 拒绝 + 无 manifest 拒绝（不猜，A 不动）；4g 损坏已装 manifest：`-Uninstall`/默认更新拒绝，A 文件/PATH 不动；**4h 旧卸载失败注入**（旧清单文件 `A-only.txt` 被非空目录占位 → 更新 exit≠0 + `old install was not fully removed`/`previous install restored` + A 恢复、无 B 泄漏、用户文件/PATH）；**4i mid-copy 失败**（B-only `z-conflict.txt` 目录占位 → 旧已卸载后新装失败 → 回滚恢复 A、用户文件保留）；**4j PATH 回滚卫生**（旧无 PATH + `-ModifyPath` 更新失败 → PATH 精确保持、旧 manifest 无新增 PATH）；5 卸载恢复/零残留；6 重装/幂等。
- **旧代码对照（F2P）**：`-InstallSrc` = HEAD 旧 `install.ps1`（`b1d569b8` 内容；D180 前）：旧默认更新直接拒绝、`-Update` 不存在、`-Force` 无 D180 标记/无旧清空校验/旧卸载失败不中止 → 预期 FAIL。

## 2. 测试与证据

| 测试 | 命令（TEMP fixtures；无 clean VM） | 结果 | 证据 |
|---|---|---|---|
| 新代码 × upgrade smoke（D180） | `powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-upgrade-smoke.ps1 -EvidenceDir <ev>\evidence` | **157 PASS / 0 FAIL（ALL PASS）** | `new-code.log.txt`、`evidence/installer-invocations.log.txt`、`evidence/summary.json` |
| 回归 `install-smoke.ps1`（D61 安装/卸载/escape/`-Force` 兼容/legacy；Lead 要求） | `powershell ... -File dist\windows\install-smoke.ps1` | **25 PASS / 0 FAIL（ALL PASS）** | `install-smoke.log.txt` |
| 额外回归 `install-snapshot.ps1`（未改；同安装器） | `powershell ... -File dist\windows\install-snapshot.ps1` | **19 PASS / 0 FAIL（ALL PASS）** | `install-snapshot.log.txt` |
| 旧代码 F2P 对照 | `install-upgrade-smoke.ps1 -InstallSrc <old install.ps1>` | **58 PASS / 99 FAIL（预期 F2P；旧默认拒绝/`-Update` 未知/`-Force` 无 D180 标记；旧卸载失败不中止）** | `old-code-contrast.log.txt`、`old-code-contrast-summary.json` |
| 真实 portable zip / clean VM / Inno/tar/deb-rpm/编辑器 | **未做**（本轮仅本机 TEMP fixtures；clean-env ENV_BLOCKED；真实 zip 未重打） | — | 见 §3 |

- 旧代码来源：旧 `dist/windows/install.ps1` blob `13cd563da36e50905ddd714ff388c91e2b7b2a20058e167f06733ef64b2da3b5`（`b1d569b8` 内容；`0b2b508c`/`0cc293a6`/task-88 提交前均未改）；`F2P` 证明新 smoke 不是只回归旧行为。
- 证据文件：`docs/l9.5/verify-install-update-d180-portable-2026-12-26/`（`new-code.log.txt`、`install-smoke.log.txt`、`install-snapshot.log.txt`、`old-code-contrast.log.txt`、`old-code-contrast-summary.json` + `evidence/installer-invocations.log.txt`、`evidence/summary.json`）；`*.log` 以 `.log.txt` 入库（`.gitignore` 忽略 `*.log`）。
- 仓库内运行（17:52:34 取锁后）：`new-code` 157/0；`install-smoke` 25/0；`install-snapshot` 19/0；旧代码 F2P 58/99；无 `man-upgrade-backup-*`/测试 prefix/HKCU 残留（smoke finally 清理；scratch 键 `HKCU:\Software\ManLangD180Portable` 删除）。
- 复现：
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-upgrade-smoke.ps1 -EvidenceDir docs\l9.5\verify-install-update-d180-portable-2026-12-26\evidence
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-smoke.ps1
# F2P（旧代码，D180 前）：提取旧 install.ps1 到 TEMP 后
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-upgrade-smoke.ps1 -InstallSrc <old-install.ps1>
```

## 3. 边界/未验证（GAP-35 仍 OPEN）

- **非 clean VM**：本机 TEMP fixtures + scratch HKCU PATH；**clean-env ENV_BLOCKED**（Windows Sandbox 无；Hyper-V 非提权无法管理/无 UAC；无干净 Linux VM/容器；见 `verify-install-update-d180-clean-env-2026-12-25.md`）；未在干净 Windows VM 跑便携 zip 更新；真实用户 PATH/被杀软/权限/只读/磁盘满未验。
- **真实 full portable zip 未重打**：`dist/out` portable zip 仍 2026-12-22（D180 前）；C+4 冻结/C+5=A；D180 未进候选/发布；本轮只用夹具（A/B 9.9.8/9.9.9）。真实 zip/安装器验收待候选构建 + clean VM。
- **便携 zip 残留**：无 manifest 残余不自动清理（拒绝+手工；是否加 `-Uninstall -Force`/B04 清理待 Lead/verify 决定；Inno B04 清理与 tar force-clean 不自动适用于 zip）；停进程/单实例（运行中 lanc/文件锁）未实现/未测；硬杀/断电不自动回滚（备份保留，既有 F-02 边界）；4h 旧卸载失败注入用“旧清单文件被目录占位”，非真实权限/锁定；4j 失败发生在加 PATH 前，直接“移除本次已加 PATH”路径未单独故障注入（代码审阅 + 4h/4i PATH 恢复）；多旧安装/自定义前缀/空目录/符号链接未穷举；`install-snapshot.ps1` 未重跑（仅按 Lead 要求跑 `install-smoke` 回归）；真实 `cache` 无。
- **文档/静态引用**：`docs/l7/release-fault-injection-smoke-d61.md`、`docs/l7/acceptance-18.8.md`、`docs/l9.5/gap-35-residual-matrix-2026-12-25.md`（G4 便携 zip 行）、`docs/manual/README.md` D180 节等仍写便携 zip 未改/`-Force` 语义；本轮未改其他 docs（Lead 范围）；**待 Lead/docs 下一批同步**（D180 便携 zip=代码已改+本机证据；clean VM/真实 zip/编辑器未验；GAP-35 OPEN）。
- **GAP-35 状态**：**OPEN**（不关闭）；clean-env ENV_BLOCKED；编辑器 Gate-E、真实 full 包/候选、真实 Windows/Linux 干净机验收、独立 verify 未完成；不写“已支持/已验收”。
- **未改**：core/B8 R22+ WIP/候选/C+4/C+5/C+3/C+2/Inno/tar/deb/rpm/编辑器/其他 docs；未抢全量门（B8 R22 门期间先 TEMP，窗口内才取锁/改仓库/测试/提交）；未发布/P0 不 waiver/L2；不代签。

## 4. 下一步（Lead/verify/docs）

1. Lead/docs 同步：GAP-35 残项矩阵 G4→“便携 zip D180 代码已改+本机 fixture 证据；真实 zip/clean VM 未验”；`14 §3.9.10`/`19 D180`/`15`/`manual`/`docs/l7/release-fault-injection-smoke-d61.md`/`acceptance-18.8.md` 同步；不写已支持/已验收。
2. verify/independent 复核本提交 + F2P + install-smoke；如需 clean VM：用含 D180 的真实 portable zip（候选）在干净 Windows VM 跑（A→默认更新 B、失败注入、卸载零残留、用户文件/PATH）；clean-env 仍 ENV_BLOCKED。
3. 决策：便携 zip 无 manifest 残余是否加显式 force-clean/B04 自动清理；停进程/单实例/编辑器 LSP Gate-E；真实 full 包/候选纳入（C+4/C+5 不动）。
