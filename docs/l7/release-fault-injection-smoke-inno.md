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
