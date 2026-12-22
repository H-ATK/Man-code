# D61 Windows 安装器：包完整性 preflight + 升级/降级/回滚/故障注入 smoke（F-02 第一片；2026-12-22）

> 口径：**Gate-L 未过、无已发布版本、1.0 未完成**；本页描述已执行的本地 smoke 与仍开放项；**不写“发布就绪/已发布/真机全验”**。
> 关联：`docs/l9.5/release-fault-injection-2026-12-22.md`（29 例 FI 目录；本页覆盖 B 组 D61/Windows 安装器子集）、`docs/l9.5/release-checklist-2026-12-22.md`（REL-04/REL-07、R-11）、`dist/windows/install.ps1`、`dist/windows/install-upgrade-smoke.ps1`、`dist/windows/install-smoke.ps1`、`dist/windows/install-snapshot.ps1`。

## 1. 本轮修复的真实缺口（旧 `dist/windows/install.ps1`）

1. **包完整性未校验（fail-open）**：安装器只检查 `bin\lanc.exe` 与 `manifest.json` **存在**；manifest 不解析也不校验 `sha256`、不校验 PE 魔数。→ 损坏/截断/缺件的包可被安装；且 `-Force` 升级时**先删旧安装再装新包**，坏包会让旧版被删、换成坏包（实测旧安装器：坏包 `exit 0`、既有 v9.9.8 被覆盖为 v9.9.7、README/lanc 被替换）→ 「无法启动/无法回滚」风险（P0 类）。
2. **硬编码复制清单漏装真实载荷**：旧代码只复制 `bin\lanc.exe` + `README.md/mans.toml/manifest.json/LICENSE/sbom.spdx.json`（+ `targets/`）：**`manifest.json` 列出的 `mans.lock`、`lib/man/llvm/**`（full 自包含的私有 LLVM/LLD）、MSVC sysroot libs、其它嵌套载荷全部漏装**→ full 便携包经 D61 安装器安装后缺 LLVM/缺文件，与包 manifest 不一致（旧安装器实测：嵌套载荷/manifest 中 4 个文件缺失）。

## 2. 修（`dist/windows/install.ps1`；仅发布线安装器；不碰语言核心/CI）

- **新增 preflight（在任何既有安装被触碰之前；fail-closed）**：
  - manifest 必须可解析；`product == 'man-lang'`；`version` 非空；`files` 非空；
  - 每个条目：有 `path`、`sha256` 为 64 位 hex、路径非绝对且不逃逸包目录（`GetFullPath` + 前缀校验，覆盖 `../`、绝对路径、UNC）；
  - 每个列出文件存在且 **sha256 与 manifest 一致**；
  - 必须列出 `bin/lanc.exe`，且其文件头为 **PE `MZ`**；
  - 失败时 `Fail`（exit 1）且**既有安装完全不动**（可继续启动/可回滚）。
- **manifest 驱动复制**：按校验过的 `files` 逐项复制到安装根（保留相对路径/建目录）；`manifest.json` 自身最后复制；`targets/` 兜底只补未安装文件（旧布局兼容）。
- 既有 D61 行为保留（install-manifest、`-Force` 升级清理旧清单、`-Uninstall` 只删清单内、PATH 精确增删、不跟随 reparse point、重复卸载 no-op）。

## 3. 新 smoke：`dist/windows/install-upgrade-smoke.ps1`

隔离环境（临时 prefix + HKCU 测试键 `MAN_INSTALL_PATH_KEY`；不触碰真实用户 PATH）；夹具为**合法 manifest 包**（product/version/files+sha256、PE `MZ` 假 lanc、嵌套 `lib/man/llvm/bin/fake-llvm.txt` 与 `sub/data/nested.txt`、A/B 两版）：

| # | 场景 | 断言 |
|---|---|---|
| 1 | 新装 A（9.9.8） | exit 0；manifest 版本；嵌套载荷/manifest 列出的全部文件已装且 hash 一致；PATH 恰一次 |
| 2 | 升级 A→B（`-Force`） | 版本/README/嵌套载荷变 B；A-only 旧文件被清；B-only 装入；hash 全对；PATH 不重复；用户文件（prefix 内 `my-notes.txt`）与外部工程目录保留 |
| 3 | 降级/回滚 B→A（`-Force`） | 回到 9.9.8；B-only 清；A-only 回；嵌套载荷回 A；hash 全对；PATH 一次；数据保留 |
| 4 | 故障注入（`-Force` 均须 exit≠0 且**既有 A 原样**：版本/README/lanc/嵌套载荷/A-only/hash/PATH 全查） | 4a 载荷字节篡改（sha 不符）；4b 非 PE `lanc.exe`（manifest hash 自洽但无 MZ）；4c manifest 非法 JSON；4d manifest 列出缺失文件；4e manifest 路径逃逸 `../`；4f 既有安装未加 `-Force` |
| 5 | 回滚后卸载 | 清单内文件（含嵌套/`manifest.json`/`install-manifest.json`）删除；**用户文件与外部工程保留**；PATH 精确恢复 `C:\Existing` |
| 6 | 恢复与幂等 | 卸载后可重装 A（版本+PATH 正常）；再卸 PATH 恢复；第三次卸载 `nothing to uninstall` |

## 3b. 追加（第 470 轮）：`install-manifest.json` 损坏 / 部分旧安装（fail-closed）

- **缺口**：旧 `install.ps1` 对**已安装**的 `install-manifest.json` 直接 `ConvertFrom-Json`：损坏时抛裸 JSON 解析错误（`Invalid object passed in, ':' or '}' expected`），`-Uninstall` 与 `-Force` 升级都不给明确原因；虽在删除前中止（旧代码实测文件未被删），但诊断不可行动、且行为未在清单/测试中固化。
- **修**：`install.ps1` 新增 `Read-InstalledManifest` + `Test-InstalledManifestShape`（可解析 + `schema=1` + `product=man-lang` + `files` 存在）；`Uninstall-FromManifest` 校验失败即 `Fail "… corrupt or not a Man install manifest …; refusing to guess or delete anything. Remove manually: <root>"`（exit 1），**不删任何文件/不删 manifest**；`-Uninstall` 与 `-Force` 升级同路径生效（升级在删旧前中止，旧安装原样）。
- **smoke 新增 4g**：装入 A(9.9.8) → 备份 manifest → 写坏 `{broken json` → `-Uninstall` 须 exit≠0 且消息含 corrupt/not a Man install manifest/refusing、产品文件未删、坏 manifest 仍在 → `-Force` 升级 B 须 exit≠0 同消息且 A 原样（版本/README/lanc/嵌套载荷/hash/PATH 全查）→ 还原 manifest 后 A 完好；**步骤 5** 先删一个清单内文件（`targets/A-only.txt`）模拟部分旧安装 → 卸载仍 exit 0、零残留。
- **验证（第 470 轮）**：新安装器 × `install-upgrade-smoke.ps1` → **ALL PASS**（含 4g、部分安装卸载）；既有 `install-smoke.ps1`、`install-snapshot.ps1` → **ALL PASS**（回归）；**旧安装器（HEAD）× 新 smoke → FAILED**（4g：`ConvertFrom-Json` 裸错误，无明确 corrupt/refusing 消息；升级虽中止但无清晰诊断）。
- **仍未覆盖（F-02 余项）**：断电/中断、磁盘不足、权限/只读目录（升级中复制失败的事务性回滚）、卸载器损坏（Inno）、离线、Linux deb/rpm/tar 升级/回滚、clean VM。

## 3c. 追加（第 471 轮）：升级事务化（备份→失败回滚）——针对复制期故障/权限/只读/冲突

- **缺口（旧代码实测）**：`install.ps1 -Force` 先按旧清单卸载、再复制新包；若复制阶段失败（权限/只读/磁盘不足/路径冲突），旧安装已被删，用户既无旧版也无完整新版（旧安装器 × 4h 实测：升级失败后 manifest 消失、README/lanc 变 B、A-only 丢失、B-only 残留 → **A 被毁/混合状态**，属 P0 类「无法启动/无法回滚」）。
- **修**（`install.ps1`；仅升级路径）：
  1. **先备份**：旧 `install-manifest.json` + 旧清单内仍存在的全部文件 → `%TEMP%\man-upgrade-backup-<guid>`（备份失败 → 中止且**未改任何东西**）；旧 manifest 先校验（损坏则拒绝，见 §3b）。
  2. 再卸载旧安装、复制新载荷、写新 manifest（原流程）。
  3. **任何一步异常 → 回滚**：删除本次已复制的新文件/新建目录 → 从备份恢复旧文件与旧 manifest → 补回旧 PATH 条目（幂等）→ 删除备份 → `Fail "upgrade failed: …; previous install restored (v<old>)"`（exit 1）。若回滚本身失败 → `Fail "… AUTOMATIC RESTORE FAILED … Previous files kept at: <backupDir>"`（**保留备份目录**供手工恢复）。
  4. 成功 → 删除备份目录；正常升级/回滚语义不变。
- **smoke 新增 4h**（真实故障注入，无测试钩子）：在 `{prefix}\z-conflict.txt` 放一个**目录**（B 包新增根文件同名冲突），`-Force` 升级 B → 中途复制失败 → 断言 exit≠0 + 输出含 `previous install restored` + **A 原样**（版本 9.9.8/README/lanc/嵌套载荷/A-only/无 B-only/manifest hash/PATH 恰一次）→ 清理冲突目录。B 夹具新增 `z-conflict.txt`（升级后存在、回滚后清除）。
- **验证（第 471 轮）**：新安装器 × `install-upgrade-smoke.ps1` → **ALL PASS**（含 4h；1/2/3/4a–4g/5/6 全回归）；既有 `install-smoke.ps1`、`install-snapshot.ps1` → **ALL PASS**；**旧安装器（HEAD）× 新 smoke → FAILED**（4h：无 `previous install restored`，A 被毁：version 空、README/lanc/嵌套载荷变 B、A-only 丢失、B-only 残留）；无 `man-upgrade-backup-*` 残留。
- **仍未覆盖（F-02 余项，如实）**：**硬断电/强杀**（无 journal/事务日志，进程被杀可能停在半途；备份目录可能残留；未验）；**磁盘不足**（备份先失败 → 中止安全；但备份占旧安装同等空间；复制期满 → 回滚需先删新文件再恢复，若仍不足则走「AUTOMATIC RESTORE FAILED + 保留备份」路径，未实测）；Inno 卸载器损坏；离线；Linux deb/rpm/tar 升级回滚；clean VM。

## 3d. 追加（第 477 轮）：卸载空中间目录残留修复 + 硬杀（TerminateProcess）探针

- **发现（旧 `install.ps1`）**：`Ensure-Dir` 用 `New-Item -Force` 创建缺失祖先（`lib`、`lib\man`、`lib\man\llvm`…），但 `Record-Dir` 只记叶子（如 `lib\man\llvm\bin`）→ 卸载后残留空中间目录（旧安装器 × 新 smoke：`\lib, \sub, \lib\man, \lib\man\llvm`；真实 full 包会留 `lib\man\llvm`、`lib\man\msvc\lib\x64` 等骨架）→ D61「零残留」不成立。
- **修**：`Ensure-Dir` 先收集 root 内缺失的各级目录，`New-Item -Force` 后按浅→深逐一 `Record-Dir`；manifest `dirs` 含中间层，卸载最深先删。`install-upgrade-smoke.ps1` 步骤 5 后新增断言：卸载后 `Get-ChildItem -Recurse -Force` 恰为 1 项且为 `my-notes.txt`。
- **验证**：新安装器 × upgrade smoke **ALL PASS**（含新断言）；旧安装器（HEAD）× 新 smoke **FAILED**（residue 列表见上）；`install-smoke`/`install-snapshot` **ALL PASS**（回归）。
- **硬杀探针（`-Force` 升级中途强杀）**：B 夹具含 200MB `blob.bin`；升级启动 ~2.3s `Stop-Process -Force`（TerminateProcess，catch/EXIT trap 不执行）→ 旧 manifest 已删、`README` 缺、`lanc`=B、`blob` 存在、`A-only` 缺、用户文件在；**自动回滚不发生**；**备份目录保留** `%TEMP%\man-upgrade-backup-*`（旧 manifest + 旧文件 8 个）。**手工恢复实测**：备份 `files\*`+manifest 覆盖回 → A hash 全对（problems=[]）；删 B 残留 `blob.bin`（保留用户文件）；补回 PATH；`-Uninstall` → exit 0、仅剩用户文件、PATH 恢复。
- **边界**：硬杀=无自动恢复（仅备份+手工步骤，需知道备份惯例；备份在 `%TEMP%`）；未做硬杀时间点矩阵/断电；磁盘不足/只读回滚未实测；rpm/离线/clean VM/arm64 未做。

## 3e. 追加（第 478 轮）：只读/权限失败与回滚失败路径（备份保留 + 手工恢复）

- 探针：装 A → `icacls <prefix> /deny "<user>:(W)"`（实测写入被拒）→ `-Force` 升级 B。
- 结果：**exit 1**；`backed up previous install (8 files)` → `upgrade failed: Access to the path 'bin' is denied.` → `rolling back...` → `rollback error: Access to the path '…\A-only.txt' is denied.` → **`AUTOMATIC RESTORE FAILED. Previous files kept at: %TEMP%\man-upgrade-backup-*`**；失败后 prefix 无产品文件（旧已卸、新未拷）、用户文件保留、PATH=`C:\Existing`（无悬空）、**备份保留（8 文件）**。
- **恢复**：`icacls <prefix> /remove:d <user>` → 备份 `files\*` + manifest 复制回 → 9.9.8、hash problems=[]、无 B 残留；补 PATH；`-Uninstall` → exit 0、**仅剩用户文件**、PATH 恢复。
- 结论：只读/权限 **fail-closed**；自动回滚在目标仍不可写时**必然失败** → 保留备份、修权限后手工恢复可行；备份在 `%TEMP%`（若该处也受限则不可用，未测）。**磁盘真满未实测**；硬杀（477：无自动回滚+手工恢复）；断电/时间点矩阵未做。

## 3f. 追加（第 479 轮）：硬杀时间点矩阵（5 采样状态 + 恢复指引）

- 夹具 A(7 文件)/B(8 文件，含 200MB `blob.bin`)；每 offset 新 prefix：装 A → 写用户文件 → 启 `-Force` 升级 B → 到点 `Stop-Process -Force` → 记录。
- 结果（实测）：
  - **700ms / 1300ms**（启动/preflight）：A 完好（9.9.8、README/lanc=A、A-only 在、用户文件在、无备份、PATH 含 prefix\bin）→ 尚未触碰旧安装。
  - **2300ms**：备份完成、**旧卸载进行中**（PATH 条目已移除、文件/manifest 未删）→ A 文件完好、用户文件在、**PATH=`C:\Existing`（bin 条目缺失）**、备份 1 个。
  - **2600ms**：备份完成、卸载前 → A 完好 + 备份 1 个 + PATH 含 bin。
  - **5000ms**：升级已完成（killed=False）→ B 完整（9.9.9、README/lanc=B、A-only 无、B-only+blob 在、用户文件在、备份 0、PATH 含 bin）。
  - （复制中期半装：见 §3d 的 477 探针。）
- 共同点：**用户文件始终保留**；成功时备份自动清；硬杀**无自动回滚**（catch/EXIT trap 不执行）；需时备份保留（`%TEMP%\man-upgrade-backup-*`）可手工恢复。
- **恢复指引**：① 有备份 → 修权限/空间后把 `files\*`+manifest 复制回、补 PATH（旧 manifest `path_entries`）、删 manifest 外额外文件、保留用户文件，再 `-Uninstall`；② 旧安装完好无备份 → 直接重跑升级；③ 2300ms 窗口（A 完好、PATH 缺 bin、备份在）→ 补回 PATH 即可、备份可删；④ 已完成 → 无需恢复。
- 边界：时序随负载波动（采样非精确相位）；**断电/磁盘真满未测**；rpm/离线/clean VM/arm64 未做。

## 4. 验证（2026-12-22 本机；`powershell` 5.1）

| 运行 | 结果 |
|---|---|
| 新安装器 × `install-upgrade-smoke.ps1` | **ALL PASS**（exit 0；6 组 + 6 个故障注入） |
| 新安装器 × `install-smoke.ps1`（既有 D61 验收入口，夹具已升级为合法 manifest 包） | **ALL PASS**（exit 0） |
| 新安装器 × `install-snapshot.ps1`（零残留快照） | **ALL PASS**（exit 0） |
| **旧安装器（`HEAD:dist/windows/install.ps1`）× `install-upgrade-smoke.ps1 -InstallSrc <old>`** | **FAILED（exit 1）**：嵌套载荷/manifest 4 文件漏装；**损坏包被接受（exit 0）→ 既有 v9.9.8 被覆盖为坏包 v9.9.7** → 证明 fail-closed preflight 与 manifest 驱动复制是真实修复 |

> 边界：smoke 用**夹具包**（非真实 full 载荷）；真实 full 包重建/校验属 F-03；Inno 安装器走独立 `inno.iss`（不受本次 `install.ps1` 改动影响，其升级/回滚仍未覆盖）。

## 5. F-02 仍开放（未做，不宣称完成）

- **Inno 升级/降级/回滚**（`inno.iss` 旧→新、新→旧、卸载器损坏/install-manifest 损坏）；
- **Linux deb/rpm/tar 升级/降级/回滚**（clean env）；
- **离线**（Linux `unshare -n` / 隔离环境）；
- **断电/中断/磁盘不足/权限/只读目录**（FI-B04/B08）、**卸载器损坏**（FI-B09）、**`install-manifest.json` 损坏**；
- **clean Windows VM / Fedora-RHEL / 干净 Linux VM / arm64 / 网络隔离** 实跑（F-04；`ENV_BLOCKED`）；
- 真实候选资产集上的完整 FI 执行（需 F-03 + 隔离环境 E-13）。
- 本页只是「F-02 第一片（D61/Windows 安装器）」的已执行证据；**P0 损失（无法回滚/无法启动/数据损坏）仍需在隔离环境完成全量 FI 后才能判定**。
