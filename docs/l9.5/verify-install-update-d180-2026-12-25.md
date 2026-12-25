# D180 语言安装器更新流程（先卸载旧版→再安装新版）实现与证据（task-62；2026-12-25）

> **状态**：**语言侧安装器代码已改（Inno / Linux tar / deb-rpm 测试与证据）；本机 + WSL fixture 测试通过**；**clean VM 未跑（ENV_BLOCKED）**；**GAP-35 仍 OPEN**；**不发布、不改语言/ABI/默认 release、不碰 C+4/C+5/C+3/C+2/候选树/优化线**；编辑器侧待 Gate-E（仅语言侧+证据）。**不写“更新已支持/已验收/已实现（对外）”；GAP-35 关闭需 clean VM 更新演练 + 复核。**
> **依据**：D180（`设计文档/19` §5.3）、`设计文档/14` §3.9.3/§3.9.4/§3.9.10、`15` 安装验收、`22` GAP-35；Lead 确认的 0 风险/例外口径（D173/D174 不恢复优化；D180 范围仅 Inno/tar/deb/rpm；便携 zip `install.ps1` 本轮不做）。
> **范围**：`dist/windows/inno.iss` + `dist/windows/update-helper.ps1`（新）+ `dist/windows/inno-upgrade-smoke.ps1`（改写）；`dist/linux/install.sh`、`dist/linux/install-upgrade-smoke.sh`；`dist/linux/make-update-fixture-stage.py`（新）、`dist/linux/install-update-deb-rpm-smoke.sh`（新）；证据 `docs/l9.5/verify-install-update-d180-2026-12-25-{windows,linux,deb-rpm}/`。
> **未做/禁区**：不改语言/ABI/默认 release/优化；不碰 `crates/`、主线 WIP、C+4/C+5/C+3/C+2 归档或候选树；不重打 C+4；不发布；不跑全量门；clean VM 不由 repair 运行。

---

## 1. 结论摘要

| 平台 | 实现方式 | 本机/WSL 测试 | 结果 |
|---|---|---|---|
| **Windows Inno** | `PrepareToInstall` 调用 `update-helper.ps1`：检测合法旧版（`install-manifest.json` + 注册表/unins/产品文件）→静默运行旧 uninstaller→校验旧安装项清空→再安装；失败中止、不覆盖兜底；单 unins；无 manifest 中断残余走 B04 恢复 | `inno-upgrade-smoke.ps1`（D180 改写）**105 PASS / 0 FAIL**；`inno-smoke` **36/0**；`inno-interrupt-recovery-smoke`（B04 无 manifest 恢复）**31/0**；旧代码对照 **24 FAIL（预期 F2P）** | **本机 fixture 通过**；clean Win11 VM 未跑 |
| **Linux tar** | `install.sh`：已装旧版时默认（或 `--update`/`--force`）备份旧→执行旧 manifest 卸载→校验旧项清空→安装新版；旧卸载失败/未清空→中止并从备份恢复旧；`--modify-path` 选择跨更新保留；无 manifest 残余仍仅 `--uninstall --force` | `install-smoke` **57/0**；`install-upgrade-smoke`（D180 改写）**91/0**；旧代码对照 **40 FAIL（预期 F2P）** | **WSL 通过**；clean Linux VM/真实 full tar 未跑 |
| **deb/rpm** | **包管理器升级事务**（dpkg/rpm）移除旧载荷/安装新载荷；**不做 preinst 强删**、**不是** Inno/tar 字面“旧卸载器→安装”；测试验证 old-only 移除、无旧 manifest、单包、用户文件/配置保留、降级、purge/erase 零残留 | `install-update-deb-rpm-smoke.sh`：**53 PASS / 0 FAIL**（deb fake root + rpm `unshare -Ur` fake root；均 ALL PASS） | **WSL fake root 通过**；真实 Fedora/Debian/clean VM 未跑 |
| **便携 zip `install.ps1`** | **本轮不改**（D180 范围外；旧 `-Force` 原地升级仍在） | — | 遗留；D180/GAP-35 注明 |
| **编辑器** | 设计已在编辑器 16/24（`b4965c1`）；实现待 Gate-E | — | 不在本轮 |

**判定**：D180 要求的三类语言安装器均按确认口径实现并有本机/WSL 证据；**clean VM 更新演练（Windows + Linux 真实发行版）未做 → GAP-35 保持 OPEN**；不对外写“已支持/已验收”；`C+4/C+5` 未动、未重打；不发布；P0 不 waiver；L2。

---

## 2. 改动明细

### 2.1 Windows Inno（`dist/windows/inno.iss` + `dist/windows/update-helper.ps1`）
- `inno.iss`：
  - 新增 `#define AppIdPlain`（`{GUID}`，无 Inno 指令花括号转义），传给 helper 以正确查 `HKCU/HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall\{GUID}_is1`。
  - `[Files]` 新增 `Source: "update-helper.ps1"; Flags: dontcopy`（**不安装**；`ExtractTemporaryFile` 到 `{tmp}`）。
  - **`PrepareToInstall`**（不是 `InitializeSetup`）调用 helper：`InitializeSetup` 时 `{app}` 未初始化（实测 `Runtime error … expand "app" constant before initialized`）；`PrepareToInstall` 在 `InstallDelete`/`[Files]` 之前且 `{app}` 可用。返回非空错误串即中止，不进入覆盖安装；保留 legacy InstallDir 不一致的严格中止（不再询问“Continue anyway”）。
  - `update-helper.ps1` 在 `%TEMP%\man-lang-update.log` 追加日志；Inno 日志记录 helper 退出码；Helper 退出码：`0` 可继续；`2` 旧卸载失败/未清空；`3` 无法验证的注册旧安装（无 manifest 且在别的根）；`1` 内部错误。
- `update-helper.ps1` 状态机：
  1. **合法旧版** = 候选根（HKCU/HKLM Inno 卸载键 `InstallLocation`/`UninstallString`、`HKCU\Software\ManLanguage InstallDir`、目标 `{app}`）中存在 `install-manifest.json`。  
     - 旧卸载器选择：注册表 `UninstallString`/`QuietUninstallString` 指向且存在、非 0 字节优先；否则根内 `unins???.exe` 中非 0 字节者（跳过 0 字节/截断）。无可用卸载器 → **ABORT(2)**（不覆盖兜底）。
     - 静默运行旧卸载器：`/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-`，超时 180s → 杀并 ABORT(2)；非 0 退出 → ABORT(2)。
     - 20s 重试校验：旧 manifest、产品文件（`bin/lanc.exe`、`README.md`、`mans.toml`、`mans.lock`、`manifest.json`、`LICENSE`、`sbom.spdx.json`、`man.ico`、`manifest-helper.*`、`unins*`、`lib\man`/`targets`/`bin` 非空内容）、旧 AppId 卸载注册项、旧 PATH 条目、旧开始菜单/桌面快捷方式（`Uninstall*.lnk`/`Man Language Docs.lnk`）均须清空；根目录内用户文件允许保留。
     - PATH 精确残留由 helper `Remove-PathDir` 清理后再验证（测试中旧卸载器在本场景留下 scratch PATH 条目，helper 清理；**真实用户 PATH 未被触碰**，断言通过）；其它残留 → ABORT(2)（不安装新版）。
     - 跨根：旧版在 registry 指向的另一个根（如 alt 目录）、新版装到新目标目录时同样被检测并先卸载（测试步骤 6）。
  2. **无 manifest 中断残余（B04 例外）**：不当作合法旧版、不运行 stale uninstaller；清理 target 的 stale Inno `unins???.exe/.dat` 与指向 target/空/不存在根的 AppId 卸载键；产品载荷由新 setup 的 `[InstallDelete]` 替换；用户文件保留；fresh 安装后单 unins。保留 `inno-interrupt-recovery-smoke`（A/B/C/D 全 PASS）。
  3. **无法验证的注册旧安装**：无 manifest 且注册 root 在别的目录且存在产品/Inno 标记 → ABORT(3)（不猜测、不覆盖、不删用户文件，提示手工清理）；legacy `InstallDir` 指向其它真实目录 → ABORT(3)。
  4. **FRESH**：无旧版 → 直接继续。
- 测试改写 `inno-upgrade-smoke.ps1`（保留 `-InnoIss` 旧代码对照、TEMP 布局、不触碰真实 `dist/stage|out` 并做真实 Inno 哈希守卫）：
  1. 装 A（0.1.0）并建用户文件/外部工程/`unins999.*` stale 对；2. 默认更新 A→B（无 `--force`）：helper 日志含 `uninstalling old version`/`old uninstaller exit code: 0`/`old install cleared`/`RESULT: OK`；A-only 清除、B-only 安装、单 `unins000.exe/.dat`、stale `unins999` 清除、PATH 恰一次、用户文件/外部工程保留、图标/快捷方式/卸载项 0.1.1；3. 降级 B→A 同流程；3b. `--force` 兼容别名；4. 失败注入 4a 旧 unins 截 0 字节 → 更新 exit≠0、ABORT(2)、A 完整、B 未安装、用户文件保留；4b 旧 unins 换成非 Inno exe（`where.exe`）→ exit≠0、ABORT(2)、A 完整；5. 卸载 A 零残留；6. 跨根（A@alt→B@target）registry 检测、旧 alt 清除、用户文件保留、PATH 只新 bin、单 unins、卸载零残留。
- **边界/语义变化（须记录）**：B04 旧“**合法安装**但 uninstaller 损坏 → 重装覆盖修复”不再成立：D180 下合法旧版（manifest 存在）uninstaller 不可用/失败 → **中止**；**只有无 manifest 的中断残余**才自动清理恢复。已验证后者（interrupt smoke）；前者验证为中止（4a/4b）。旧安装是否合法以 **`install-manifest.json` 存在**为判据（D61 起每个安装都写）；用户文件若放在产品目录（`bin`/`lib\man`/`targets`）内可能使“旧项清空”校验失败而中止（保守；根下用户文件允许）——文档记录，未单独测试。

### 2.2 Linux tar（`dist/linux/install.sh`）
- 新增 `--update`；已装合法旧版时**默认执行更新**（不再要求 `--force`）；`--force` 保留兼容别名（同样 D180 流程）；`--update` 在无旧安装时报错；`--uninstall`、`--clean-partial` 语义不变。
- 更新流程：校验 incoming payload（fail-closed，不动旧）→ 校验旧 manifest 形状/损坏拒绝 → 备份旧 manifest+文件+profile 记录（回滚用）→ `do_uninstall`（与 `--uninstall` 同一实现）→ **D180 校验旧清空**（旧 manifest、`bin/lanc`、`lib/man/bin/lanc`、`lib/man/manifest.json`、旧 manifest 列出的所有 file/symlink、旧 profile marker 块）→ 通过后才复制新版。
- 失败语义：
  - 旧卸载失败/校验有残留 → `die`；EXIT trap 从备份恢复旧安装（`previous install restored`；若恢复校验失败则 `AUTOMATIC RESTORE FAILED` + 保留备份）；**不安装新版**。
  - 新版复制/校验失败 → 回滚旧（既有机制）。
  - 为使旧卸载失败也能走恢复，`rollback_upgrade`/`cleanup_fresh`/`on_exit`/`trap` 定义前移到升级块之前（此前 trap 在旧卸载之后才安装，4b 首次实测暴露“旧卸载失败未回滚”→ 已修）。
- **`--modify-path` 跨更新保留**：若旧安装有 profile marker 且更新未显式带 `--modify-path`，旧卸载移除 marker 后在新安装阶段按旧 profile 记录重新加回同一标记块（`update: preserved previous --modify-path block`），并写入新 manifest 的 `profile_edits`；用户 profile 内容不删；卸载只删标记块。原 `--modify-path` 显式路径不变。
- 无 manifest 半装仍只能 `--uninstall --force`/`--clean-partial`（不当作合法旧版、不自动覆盖）；损坏 manifest 拒绝且不动文件。
- 测试改写 `install-upgrade-smoke.sh`：默认更新 A→B（验证旧清空消息在新安装 report 之前出现）、`--update` 降级、`--force` 兼容、`--modify-path` 保留（marker 恰一次 + 用户 profile 内容保留）、损坏旧 manifest 拒绝、**旧卸载失败注入**（`chmod 500 lib/man` → 更新 exit≠0、`old install was not fully removed`、`previous install restored`、A 可运行、B 未安装、用户文件/配置保留）、mid-copy 失败回滚、5c 损坏旧载荷恢复失败保留备份、卸载只留用户文件、半装清理；旧代码对照（`--installer` 旧 HEAD）预期失败（默认更新/`--update` 不支持、无 D180 标记）。

### 2.3 deb/rpm（包管理器升级事务；`dist/linux/make-update-fixture-stage.py` + `install-update-deb-rpm-smoke.sh`）
- **机制**：deb/rpm 的更新由 `dpkg`/`rpm` 升级事务完成：包管理器替换/移除旧包文件并安装新包；**未加 preinst 强删旧文件**、**不冒充** Inno/tar 字面“先运行旧卸载器”；这是与 Inno/tar 的**有意差异**（GAP-35/报告必须写明）。
- 夹具：`make-update-fixture-stage.py` 生成通过 `package_meta.validate_stage_tree` 校验的最小 full stage（A=0.1.0 + `lib/man/llvm/share/A-only.txt`；B=0.1.1 + `B-only.txt`；README/manifest/SBOM 对应版本）；用真实 `make-deb.py --full-tree`/`make-rpm.py` 构建两版包（TEMP；不入库、不碰 `dist/out`）。
- 测试（`--evidence-dir` 时把 `*.log` 复制为 `.log.txt`，因 `.gitignore` 忽略 `*.log`）：
  - deb `dpkg --root=<fake> --force-not-root --force-depends`：装 A（`/usr/bin/lanc`、A-only、manifest 0.1.0、dpkg 单条 installed）→ 升 B（B-only 在、**A-only 移除**、manifest 0.1.1、单包 0.1.1、dpkg 文件列表仅当前载荷）→ 降级 A（A-only 回、B-only 移除）→ purge（`/usr/bin/lanc`、`/usr/lib/man-lang`、`/usr/share/man-lang`、`/usr/share/doc/man-lang` 无；`/usr` 下文件数 0；无包记录）；用户工程/`~/.config/man/settings.toml`/`/etc/man/user.conf` 全程保留。`--force-depends` 仅因 fake root 无 libc6 包记录（依赖解析不在本测试范围）。
  - rpm：`unshare -Ur`（uid 1000 无 sudo，userns 内 root）`rpm --root=<fake> --initdb --nodeps --noscripts`：装 A→`-U` B（A-only 移除/B-only 在/manifest/单包）→ `-U --oldpackage` A→`-e`（零残留/用户文件保留）。`rpm_available=true`（本 WSL 有 rpm/rpmbuild + userns）；真实 Fedora/RHEL 未验。
- 未声称：deb/rpm 是包管理器事务而非字面旧卸载器；不宣称真实发行版/clean VM 通过。

### 2.4 范围边界
- **便携 zip `install.ps1` 本轮不做**（D180 范围仅 Inno/tar/deb/rpm；旧 `-Force` in-place 升级仍在）→ D180/GAP-35 遗留项；不触碰。  
- 编辑器更新实现待 Gate-E；本轮仅语言侧 + 证据。  
- `C+4` 冻结（`pinned 7539ff37`）、`C+5=A`、`C+3/C+2` 未动；未重打任何候选/归档；未发布；优化线未恢复；不碰主线 WIP（`crates/l-borrow/...` 等未改）。

---

## 3. 测试/证据（提交于 `docs/l9.5/verify-install-update-d180-2026-12-25-*`）

| 测试 | 命令（摘要） | PASS/FAIL | 证据 |
|---|---|---|---|
| Inno D180 更新（改写） | `powershell -File dist\windows\inno-upgrade-smoke.ps1 -EvidenceDir <win>` | **105 / 0** | `windows/inno-d180-update.log.txt`、`summary.json`、`helper-full.log.txt`、`setupA/B.log.txt`、`abort0/1.log.txt`、`rollback.log.txt` |
| Inno fresh 回归 | `inno-smoke.ps1 -StageDir <fixture> -OutDir <tmp> -EvidenceDir <win>` | **36 / 0** | `windows/inno-smoke.log.txt`、`icon-evidence.json`、`man-ico.png` 等 |
| Inno B04 中断恢复（无 manifest 例外） | `inno-interrupt-recovery-smoke.ps1 -Json <win>\interrupt-recovery.json` | **31 / 0** | `windows/inno-interrupt-recovery.log.txt`、`interrupt-recovery.json` |
| Inno 旧代码对照（HEAD 旧 `inno.iss`） | `inno-upgrade-smoke.ps1 -InnoIss C:\tmp\d180-old-inno.iss` | **81 PASS / 24 FAIL（预期 F2P）** | `windows/old-code-contrast/run.log.txt`、`summary.json` |
| Linux tar 安装回归 | `sh dist/linux/install-smoke.sh` | **57 / 0** | `linux/install-smoke.log.txt` |
| Linux tar D180 更新（改写） | `sh dist/linux/install-upgrade-smoke.sh` | **91 / 0** | `linux/install-upgrade-smoke.log.txt` |
| Linux tar 旧代码对照（HEAD 旧 `install.sh`） | `install-upgrade-smoke.sh --installer /tmp/d180-old-install.sh` | **51 PASS / 40 FAIL（预期 F2P）** | `linux/old-code-contrast.log.txt` |
| deb/rpm D180 更新（改写/新增） | `sh dist/linux/install-update-deb-rpm-smoke.sh --evidence-dir <deb-rpm>` | **53 / 0** | `deb-rpm/run.log.txt`、`summary.json`、`deb-*.log.txt`、`rpm-*.log.txt`、`stageA/B.log.txt` |
| 真实完整 Installer/候选 | **未重打/未跑**（`dist/stage|out`、C+4/C+5 未触碰；升级 smoke 对真实 `dist\out` Inno 做哈希守卫） | — | — |
| clean VM（Win11 / Linux 真实发行版） | **未跑（ENV_BLOCKED；repair 不启动 VM）** | — | 待 verify/用户 |
| 全量门 / CI | **未跑**（不抢门/锁；不在本轮范围） | — | 待主线/Lead |

**旧代码对照 F2P**：旧 `inno.iss` 无 D180 旧卸载/标记，且失败注入下会覆盖安装 B（测试报 `update unexpectedly succeeded`/B-only 泄漏）；旧 `install.sh` 默认更新直接 `already exists (use --force ...)`、无 `--update`、无旧清空校验/顺序标记。新代码全部通过 → 证明测试确实覆盖 D180 新行为（非仅回归）。

---

## 4. 未验证 / 限制 / 风险（GAP-35 仍 OPEN）

- **clean VM**：Windows clean Win11（旧版→新版；旧文件/旧注册/旧快捷方式/旧 PATH 残留；用户工程保留；旧卸载失败中止）与 Linux clean VM/真实发行版（Debian/Ubuntu/Fedora/Rocky；真实 full tar/deb/rpm）**未跑** → GAP-35 关闭条件未满足；不得宣称“更新已支持/已验收”。
- **真实 full 包/候选**：未重打 C+4/C+5/C+3/C+2；未用真实 full installer（Inno full 85MB/完整 tar）演练；本轮只用 fixture（TEMP/伪 full stage 经真实 make-deb/rpm 校验与打包）；真实 `dist/stage|out` 未触碰（Inno 升级 smoke 哈希守卫 PASS）。
- **Inno 未注入的故障路径**：旧 uninstaller 退出 0 但残留（验证逻辑存在，未构造该故障）；旧卸载超时（180s 逻辑未实测）；legacy `ManLanguage` 键不一致（代码存在、未测试）；用户文件位于产品目录内的边界；多旧安装并存（代码按候选根遍历，未穷举测试）；`/DIR` 跨版本不同（已测 alt→target）；权限拒绝/磁盘满/断电未测。**已测**：旧 uninstaller 0 字节不可用、非 Inno exe 非 0 退出 → 中止且 A 完整/B 未装；B04 无 manifest 恢复；stale `unins999` 清除；跨根 registry 检测。
- **Linux tar 未覆盖**：真实 full tar（仅 fixture）；root/只读前缀/ENOSPC/硬断电；profile 保留已测（`.profile`）；多 shell profile 选择未穷举；`--update` 在无旧安装时的错误未加入 smoke（代码路径存在）。
- **deb/rpm**：fake root + `--force-depends`（依赖解析未测）；rpm 使用 `unshare -Ur` userns + `--nodeps --noscripts`；真实 `apt`/`dnf`/Fedora/Debian/clean VM 未验；包管理器升级期间可能有短暂旧/新文件并存（最终态无旧-only、无旧 manifest、单包），这是包管理器事务语义，与 Inno/tar 字面卸载先行不同——已如实写入。
- **便携 zip `install.ps1`**：未改，仍为 `-Force` in-place 升级；D180 遗留（需另行决定/派工）。
- **编辑器**：Gate-E 后实现；本轮未动。
- **GAP-35**：**OPEN**；关闭需 clean VM 证据 + 文档/清单同步 + 复核；本报告只交付实现与本地/WSL 证据，不关闭、不写“已实现/已验收”对外口径。

---

## 5. 复现命令（摘要）

```powershell
# Windows Inno（TEMP fixtures；真实 dist\stage|out 不触碰）
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-upgrade-smoke.ps1 -EvidenceDir docs\l9.5\verify-install-update-d180-2026-12-25-windows
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-smoke.ps1 -StageDir C:\tmp\d180-stage-fixture -OutDir C:\tmp\d180-inno-smoke-out -EvidenceDir docs\l9.5\verify-install-update-d180-2026-12-25-windows
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\inno-interrupt-recovery-smoke.ps1 -Json docs\l9.5\verify-install-update-d180-2026-12-25-windows\interrupt-recovery.json
# Linux tar / deb-rpm（WSL；TEMP）
wsl -d Ubuntu -- bash -lc "cd '/mnt/c/Users/20823/Desktop/Man语言开发' && sh dist/linux/install-smoke.sh"
wsl -d Ubuntu -- bash -lc "cd '/mnt/c/Users/20823/Desktop/Man语言开发' && sh dist/linux/install-upgrade-smoke.sh"
wsl -d Ubuntu -- bash -lc "cd '/mnt/c/Users/20823/Desktop/Man语言开发' && sh dist/linux/install-update-deb-rpm-smoke.sh --evidence-dir '/mnt/c/Users/20823/Desktop/Man语言开发/docs/l9.5/verify-install-update-d180-2026-12-25-deb-rpm'"
```
- 旧代码对照：`git show HEAD:dist/windows/inno.iss` / `git show HEAD:dist/linux/install.sh`（提取到 TEMP，LF 字节），分别以 `-InnoIss` / `--installer` 运行，预期 FAIL（F2P）。
- 证据 `*.log` 在仓库中以 `.log.txt` 保存（`.gitignore` 忽略 `*.log`）；`summary.json`/`interrupt-recovery.json`/`icon-evidence.json` 原样提交。

**文件**：`dist/windows/inno.iss`、`dist/windows/update-helper.ps1`（新）、`dist/windows/inno-upgrade-smoke.ps1`；`dist/linux/install.sh`、`dist/linux/install-upgrade-smoke.sh`、`dist/linux/make-update-fixture-stage.py`（新）、`dist/linux/install-update-deb-rpm-smoke.sh`（新）；`docs/l9.5/verify-install-update-d180-2026-12-25.md`、`docs/l9.5/verify-install-update-d180-2026-12-25.json` 及三个证据目录。
**下一步（Lead/verify）**：verify clean VM 更新演练（Win11 + Linux 真实发行版；旧卸载失败/残留/PATH/快捷方式/用户文件）；docs/清单同步 D180/GAP-35；决定便携 zip `install.ps1` 是否纳入；编辑器 Gate-E；GAP-35 关闭前不写“已支持/已验收”。**本轮不发布、P0 不 waiver、L2；C+4/C+5/C+3/C+2 未动；优化线未恢复。**
