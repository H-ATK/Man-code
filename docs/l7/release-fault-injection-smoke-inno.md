# Inno Setup 安装器：升级 / 降级 / 回滚 / 升级残留修复 + smoke（F-02 第二片；2026-12-22）

> 口径：**Gate-L 未过、无已发布版本、1.0 未完成**；本页描述已执行的本地 smoke 与仍开放项；**不写“发布就绪/已发布/真机全验”**。
> 关联：`docs/l7/release-fault-injection-smoke-d61.md`（D61/Windows 便携安装器片）、`docs/l9.5/release-fault-injection-2026-12-22.md`（FI-B02/B03/B10/D04/E04）、`dist/windows/inno.iss`、`dist/windows/inno-upgrade-smoke.ps1`、`dist/windows/inno-smoke.ps1`。

## 1. 发现的问题（旧 `inno.iss`；旧代码实测）

- Inno 原地升级**不会运行旧版卸载器**；`inno.iss` 只在自己卸载时清理。→ 升级/回滚后**旧版独有文件残留**（本 smoke：升级 A→B 后 `targets/A-only.txt` 残留；回滚 B→A 后 `targets/B-only.txt` 残留），且 `install-manifest.json`（`[Code]` 安装后扫描 `{app}` 生成）会**把旧版残留列为产品文件**（混合版本；D61 清理/审计口径被污染）。
- 旧版卸载器日志不包含新版新增文件；若残留未被新安装清理，后续升级/卸载的“零残留/不混合版本”不可保证（FI-B02/B03/B10）。

## 2. 修（`dist/windows/inno.iss` 新增 `[InstallDelete]`；仅发布线）

- 安装/升级/回滚**开始时**（`[InstallDelete]`，在 `[Files]` 前执行）清理产品托管载荷与包根文件：
  - 目录：`{app}\bin`、`{app}\targets`、`{app}\lib\man`（`filesandordirs`；`{app}\lib` `dirifempty`）；
  - 包根文件：`README.md`、`mans.toml`、`mans.lock`、`LICENSE`、`manifest.json`、`sbom.spdx.json`、`manifest-helper.ps1`、`install-manifest.json`（均由 `[Files]`/`[Code]` 重建）。
- **不触碰用户文件**（`{app}` 下未知文件如 `my-notes.txt` 保留；见 smoke 断言）；不触碰 PATH/开始菜单/卸载项（既有逻辑）。
- 其它不变（AppId/DefaultDirName/AppVersion、`[UninstallDelete]`、`AddToPath/RemoveFromPath` 隔离键、`InitializeSetup` 守卫）。

## 3. 新 smoke：`dist/windows/inno-upgrade-smoke.ps1`

- 由 `inno.iss` + 两个**夹具 stage**（0.1.0=A、0.1.1=B；`bin/lanc.exe` 带 `MZ`、嵌套 `lib/man/llvm/bin/fake-llvm.txt`、`targets/A-only.txt`/`targets/B-only.txt`）用 ISCC 编译出两个安装器（真实 `dist\stage` 先备份、finally 还原；`-InnoIss <path>` 可换 iss 做旧代码对照）。
- 流程：① 静默装 A（`/VERYSILENT /DIR=<temp> /MERGETASKS=addtopath`；PATH 经 `MAN_INNO_ENV_KEY` 隔离到 HKCU 测试键）→ 版本/文件/嵌套载荷/PATH 一次/开始菜单/卸载项；建用户文件 `my-notes.txt` 与外部工程；② 升级 A→B（新版安装器覆盖）→ 版本 0.1.1/README/lanc/嵌套载荷=B、**A-only 清理**、B-only 装入、install-manifest 无 stale 且嵌套 hash 当前、PATH 一次、数据保留、卸载项→0.1.1；③ 降级/回滚 B→A（旧版安装器覆盖）→ 回到 0.1.0、**B-only 清理**、A-only 回、manifest 无 stale、数据保留、卸载项→0.1.0；④ 卸载 → 文件/manifest/开始菜单/卸载项删、**residue=0 产品文件（仅用户文件保留）**、PATH 精确恢复、真实用户 PATH 未动。

## 4. 验证（2026-12-22 本机；ISCC 6.7.3）

| 运行 | 结果 |
|---|---|
| 新 `inno.iss` × `inno-upgrade-smoke.ps1` | **ALL PASS**（两夹具安装器编译成功；升级/回滚清理、manifest 无 stale、卸载零残留、数据保留、PATH 恢复全 PASS） |
| 新 `inno.iss` × 既有 `inno-smoke.ps1`（slim；正常装/卸） | **ALL PASS**（回归不破坏既有 D61 验收） |
| **旧 `inno.iss`（`HEAD`）× 新 upgrade smoke** | **FAILED（exit 1）**：`after upgrade: stale targets/A-only.txt left behind`；`after upgrade: install-manifest still lists stale targets/A-only.txt`；`after rollback: stale targets/B-only.txt left behind`；`after rollback: install-manifest still lists stale targets/B-only.txt`（卸载残留断言在旧版下通过；旧版主要问题是升级/回滚混合残留与 manifest 污染） |

> 边界：夹具安装器（非真实 full 载荷；真实候选重建/审计属 F-03/F-06）；smoke 只在本机用 ISCC；Inno **完整 full** 安装（`-Full` 需真实 static-CRT lanc + LLVM stage）未在本轮重跑；clean VM 未跑。

## 5. F-02 仍开放（未做，不宣称完成）

- **断电/中断/磁盘不足/权限/只读目录**（FI-B04/B08）、**卸载器损坏**（FI-B09）、**`install-manifest.json` 损坏**；
- **离线**（Linux `unshare -n` / 隔离环境）、**Linux deb/rpm/tar 升级/降级/回滚**；
- clean Windows VM / Fedora-RHEL / 干净 Linux VM / arm64 / 网络隔离（F-04；`ENV_BLOCKED`）；
- 真实候选资产集上的完整 FI 执行（需 F-03 + 隔离环境 E-13）。
- 本页是「F-02 第二片（Inno 升级/回滚）」的已执行证据；**P0 损失（无法回滚/无法启动/数据损坏）仍需隔离环境全量 FI 后才能判定**。

## 6. 第 475 轮：卸载器损坏（`unins000.exe`）行为/恢复 + smoke TEMP 布局

- **行为（真实候选 `ManLang-Setup-0.1.0-x64.exe` 探针）**：写坏 `unins000.exe`（31 字节非 PE）→ 运行它**无法启动**（`RUN-ERR`），安装文件/manifest/卸载项仍在（不能自清）。
- **恢复**：**重新运行安装器覆盖安装**（同版本）→ exit 0、`unins000.exe` 重建 → 正常卸载 exit 0、PATH 恢复、**residue=0**。（若卸载器与安装记录同时丢失需重装/手清；更坏情况未探。）
- **smoke 4i**（`inno-upgrade-smoke.ps1`）：损坏 `unins000.exe` → 卸载失败 + 文件仍在 → 重装 → `unins000.exe` 重建 → **A 原样** → 继续正常卸载零残留；新布局 × `inno-upgrade-smoke.ps1` **ALL PASS**。
- **布局加固（及事故）**：旧脚本把真实 `dist\stage` 移走备份再还原；一次运行因 `clang.exe` 被其它进程占用 → `Move-Item` 半途失败，`dist\stage` 残缺（448 缺 441）。已从 full zip（`0c7224aa`）重解压恢复（448/0；`-PackageDir -Strict` findings=0）。脚本改为 **TEMP 布局**（`$T\layout\{windows,stage,out}` + `$T\LICENSE`；`LicenseFile=..\..\LICENSE` 相对 `$T\layout\windows` → `$T\LICENSE`），**永不触碰真实 `dist\stage`**；`finally` 清理指向 `$T` 的 HKCU 卸载项与本测试创建的开始菜单组；已清失败运行遗留的键/组。
- **余项**：Inno 卸载器与安装记录同时损坏的恢复；硬断电/`kill -9`、磁盘不足/只读回滚（Windows/Inno）；clean Windows VM（F-04）。

## 7. 第 495 轮（task-35；D153 图标接入）：Inno/快捷方式/打包图标 + smoke 断言

> 口径：C+3 E4 `9b504a93` 冻结、未重打/未发布；本轮只做**下一次构建的源码接线** + TEMP 验证（`%TEMP%\repair495`）；**不宣告 C+4/C+3 就绪**。详见 `docs/l6/repair-495-icon-integration-2026-12-24.md`。

- **图标**：D153 定稿 `assets/brand/man-icon/man-icon.ico`（70,332B，sha256 `7b72b228…`；旧 D129 归档不用）。
- **inno.iss 接线**：`SetupIconFile={#IconFile}`（默认 `..\..\assets\brand\man-icon\man-icon.ico`；安装器/卸载器 exe 图标）；`UninstallDisplayIcon={app}\man.ico`；`[Files]` 新增 `{#StageDir}\man.ico` → `{app}\man.ico`（**必需**，缺图标编译失败）；`[Icons]` 3 条（Start Menu Docs、Uninstall、Desktop Docs）全部 `IconFilename: "{app}\man.ico"`；`[InstallDelete]` 增 `{app}\man.ico`。`dist/package.ps1` 把规范 ico stage 为 `man.ico`（进 manifest.files/SBOM/zip/D16；缺失/哈希不符 fail-closed）。
- **smoke 断言**：`inno-smoke.ps1` 增：stage ico=规范；安装 `{app}\man.ico` sha=规范；install-manifest 列 `man.ico`；Start Menu Docs/Uninstall `.lnk` 的 `IconLocation`=`{app}\man.ico,0`；`Setup.exe`/`unins000.exe`/`man.ico` 关联 32×32 位图哈希一致（`e5f0438c…`）；HKCU `DisplayIcon`→man.ico；卸载后 `man.ico` 清除；`-Full` 列表加 `man.ico`；`-EvidenceDir` 写 JSON+PNG。`inno-upgrade-smoke.ps1` 夹具含 `man.ico` + TEMP 镜像 `assets`，升级/回滚/卸载断言 ico 哈希/manifest/Uninstall 快捷方式 IconLocation。
- **TEMP 布局参数**：`inno-smoke.ps1 [-StageDir <abs>] [-OutDir <abs>] [-EvidenceDir <dir>]`（可选；默认仍为 repo 布局）；ISCC 用 `/DStageDir=<abs>` + `/O<abs>` 编译真实 `inno.iss` 到 TEMP，**不碰真实 `dist\stage`/`dist\out`**。
- **验证**（slim fixture stage + 真实 `inno.iss`；非真实 full/C+4）：`inno-smoke` **ALL PASS**（ISCC 6.7.3 1.328s；Setup 2,251,975B TEMP；setup/unins/ico bitmap `e5f0438c…` 一致）；`inno-upgrade-smoke` **ALL PASS**（A/B 升级/回滚/损坏卸载器恢复/卸载均带 ico 断言；真实 `dist\out` 旧安装器 `788f5538…` 未变）；`package.ps1` 隔离假仓：stage/manifest/SBOM/zip 含 `man.ico`、`doctor` D16 `[ok]（校验 7 个文件）`（旧 `HEAD` package.ps1 无 `man.ico` = F2P）；旧 `dist/out` Inno 图标 `2024f80a…` ≠ man（F2P）。
- **未做/边界**：真实 full Inno（含 LLVM/CRT）与 clean Win11 视觉检查待下一次构建 + F-04/FI；桌面快捷方式（`desktopicon` 默认未选）仅静态配置，smoke 不写真实桌面；**`lanc.exe` 无嵌入图标**（PE 无 `.rsrc`；需 Rust/cargo 资源改动 → 请求主线；快捷方式暂指 `{app}\man.ico`）；安装器向导品牌图（WizardImageFile）未改；Linux/编辑器/Pure 图标未做。

## 8. 第 496 轮（task-36；FI-FIND-05 P1 / B04 v4）：中断→重装→卸载陈旧 `unins000*` 清理/零残留

> 口径：**C+3 E4 `9b504a93` 冻结不动/未重打/未发布**；本修只在 post-C `dist/windows/inno.iss` + 新回归 smoke；**不宣告 FI-FIND-05/IR-41 关闭/B04 通过**（verify P20 干净 VM 复测 + independent/Lead 后）。详见 `docs/l6/repair-496-fi-find-05-b04-p1-2026-12-24.md`、请求 `docs/l9.5/parallel-verify-requests-repair-496-b04-2026-12-24.md`。

- **根因（B04 v4 raw + 本机复现）**：中断安装留下不完整 `unins000.exe`（4,452,610B）+ `unins000.dat`（0B）、manifest 未写；恢复重装改用 `unins001.*` 并更新注册表/开始菜单 → 双卸载器；`unins001` 卸载只认自己（删产品文件+自身），陈旧 `unins000.*` 不在其日志 → `dirifempty {app}` 两次 `Failed to delete directory (145)`（Inno 仍 `exit 0`、`Removed all? Yes`）→ `prefix`+`unins000.*` 残留（D61 零残留违反）。本机 C+3 真 full 安装器（`fb79f43c…`）TEMP 复现 A/B 与 raw 一致。
- **修（`inno.iss` 两层，均 `unins???.exe`/`unins???.dat`：仅匹配 `unins`+3 字符 Inno 命名，不碰用户文件）**：
  - `[InstallDelete]`：重装/升级/恢复先删旧/陈旧卸载器对 → Setup 重建自己的当前卸载器（修复后中断→重装只剩单一 `unins000.*`，不再双卸载器/不再 `unins001`）；陈旧对立即清除。
  - `[UninstallDelete]`（`dirifempty {app}` 之前）：兜底清理修复前安装/共存态的陈旧对；运行中自身 exe/.dat 由 Inno 自清（日志 in-use 32 属预期）；`{app}` 随后可删、零残留。
  - 不改 D61 manifest/PATH/菜单/卸载项/图标/退出码语义；`inno.iss` 之前未清理陈旧 `unins*`。
- **新 smoke `dist/windows/inno-interrupt-recovery-smoke.ps1`**（TEMP 夹具 + 真实 `inno.iss`；`/DStageDir`+`/O`；不碰真实 stage/out）：A 注册表 target / B 开始菜单 target / C fresh / D 用户文件；断言中断态（dat=0B、manifest 无）、重装后**单一**当前卸载器、target==当前卸载器、卸载 exit0、**零残留**、用户文件仅 `my-notes.txt` 保留、真实 PATH 未动、基线干净、finally 清理。
- **验证（本机 TEMP；非 clean VM/非真实 C+4 full）**：`inno-interrupt-recovery-smoke.ps1` **ALL PASS（31 PASS）**（`inno.iss` sha `91bf341c…`；修后 A/B：重装单一 `unins000`；注册表/开始菜单 target `unins000`；卸载 exit0；prefix/unins/reg/menu/path 全清；fresh 零残留；user 文件保留；真实 PATH 未动）；`inno-smoke.ps1` **ALL PASS**（含图标/D61）；`inno-upgrade-smoke.ps1` **ALL PASS**（升级/回滚/4i 损坏卸载器恢复/图标；真实 `dist\out` `788f5538…` 未变）；基线 C+3 真 full 安装器 A/B 复现残留（F2P；JSON 见 `docs/l6/repair-496-b04-baseline-*`）；**修后 full 尺寸安装器**（TEMP stage=dist/stage 477+man.ico；ISCC 110.2s；91,348,943B sha `feb2fe1d…`）A/B/fresh：重装单一 `unins000`、target 正确、卸载 exit0、**零残留**（`repair-496-b04-fullfix-*`）。
- **未做/边界**：干净 Win11 VM 的 B04 v4 **P20 复测待 verify**（下一候选）；修复后 VM 上重装应只剩 `unins000`（陈旧 `unins000` 对照步骤将不再适用；若仍双卸载器=FAIL）；`[InstallDelete]` 早期删旧卸载器在「旧卸载器正在运行」并发场景未实测（Inno 会退化新建 `unins001`，`[UninstallDelete]` 兜底）；用户文件恰名 `unins???` 极端边角；C+3 仍无本修/图标（冻结）；B04 保持 PARTIAL+候选；P0 不 waiver；L2。
- **C+4 步骤**：Lead 定新候选 → 用新 `inno.iss` 重打 Inno（含图标+unins 修）→ `inno-smoke -Full` + `inno-upgrade-smoke` + `inno-interrupt-recovery-smoke` → verify P20 干净 VM v4 复测 → B04/29FI/readiness/FI-FIND-05/IR-41 复核（independent/Lead）；C+3 归档不动；不发布。
