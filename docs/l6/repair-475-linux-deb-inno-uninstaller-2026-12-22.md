# 待修专项第 475 轮（修复 AI 新窗口 463–502 第 13 轮）：Linux deb 无 root 生命周期（装/升/降/卸）+ Inno 卸载器损坏与恢复 + Inno smoke 临时布局加固（2026-12-22）

> 修复 AI 新窗口（463–502）第 13 轮；项目 **475**；goal 轮次头 14/40。
> 来源：待修 **F-02 余项**：Linux deb/rpm 安装/升级/回滚；Inno 卸载器损坏。
> 范围：本轮不改产品代码；新增/加固 smoke（`dist/windows/inno-upgrade-smoke.ps1` 4i + TEMP 布局）、文档（`docs/l7/release-fault-injection-smoke-{inno,linux}.md`）；**不碰核心/CI/主线 WIP**。

## 1. Linux deb 无 root 生命周期（WSL fake root；真实 run-503 deb `8a7c77e5`）

- 方法：`dpkg --force-not-root --force-script-chrootless --root=/tmp/debroot --log=… --force-depends -i/-r`（WSL 用户非 root、无 passwordless sudo；fake root 无 libc6 记录 → `--force-depends`；**非真实系统安装**）。
- **装** 0.1.0（真实 run-503 `man-lang_0.1.0_amd64.deb` 164.8MB）：exit 0、状态 `ii`；`/usr/bin/lanc`（launcher，硬编码 `/usr/lib/man-lang` → fake root 内不可直接运行，真实系统路径一致）+ `/usr/lib/man-lang/bin/lanc`；解出 lanc 干净环境 `--version` = commit `8a7c77e5…` + **LLVM 23.1.7**、`doctor` **0 errors, 0 warnings**；包 `manifest.json` version 0.1.0。
- **升级** 0.1.1（用同一 tar 在 WSL 以 `dist/linux/make-deb.py --version 0.1.1` 本地构建；仅 deb control 版本变、包内 manifest 仍 0.1.0 —— 夹具产物，非产品问题）：`dpkg -i` exit 0、状态 0.1.1；lanc 23.1.7、`doctor` 0/0；用户文件（fake root `/usr/local/share/user-notes.txt`）保留。
- **降级/回滚** 0.1.1→0.1.0（`--force-downgrade`）：dpkg 警告 `downgrading man-lang (0.1.1) to (0.1.0)`、exit 0、状态 0.1.0；manifest 0.1.0；lanc 23.1.7、`doctor` 0/0；用户文件保留。
- **卸** `dpkg -r man-lang`：exit 0；`/usr/bin/lanc`、`/usr/lib/man-lang` 均不存在（0 entries）；`dpkg -l` 无包；用户文件保留。
- **rpm**：**未测（环境阻塞）**：WSL 无 `rpm/rpmbuild/rpm2cpio/cpio`，且 `sudo` 需密码无法 `apt install rpm`；CI run 503 的 `linux-full` job 有 `rpm2cpio|cpio` 解包 + `rpm --root` 安装/查询/卸载断言（CI 日志/结果）——**本地 rpm 装/升/回滚仍未验证**。

## 2. Inno 卸载器损坏（`unins000.exe`）行为与恢复

- **探针**（真实候选 `dist\out\ManLang-Setup-0.1.0-x64.exe`，临时 prefix + `MAN_INNO_ENV_KEY` 隔离 PATH 键）：装 0.1.0 → 写坏 `unins000.exe`（31 字节非 PE）→ 运行它：**无法启动**（`RUN-ERR`，"not compatible…"）；安装文件/manifest/卸载项仍在（无法自清）。
- **恢复**：**重新运行安装器覆盖安装**（同版本）→ **exit 0**，`unins000.exe` 重建、卸载项/文件正常 → 之后正常卸载 **exit 0**、PATH 恢复 `C:\Existing`、**residue=0**。
- **smoke 4i**（`inno-upgrade-smoke.ps1`，夹具可重复）：损坏 `unins000.exe` → 卸载失败 + 文件仍在 → 重装 → `unins000.exe` 重建 → **A 原样**（`Assert-Common`：版本/README/lanc/A-only/无 B-only/嵌套载荷/manifest/PATH/用户文件）→ 继续正常卸载零残留。
- 结论：Inno 卸载器损坏**不能自愈**（预期）；**恢复路径 = 重装覆盖**（已实测/已固化 smoke）；若卸载器与安装记录同时丢失，需重装或手动清理（未做更坏情况探针）。

## 3. Inno smoke 布局加固（及一次真实 `dist/stage` 事故的修复，如实）

- **事故**：`inno-upgrade-smoke.ps1` 旧实现把**真实 `dist\stage`** 移到 `%TEMP%` 备份再还原；本轮一次运行期间 `dist\stage\lib\man\llvm\bin\clang.exe` 被其它进程占用 → `Move-Item` 半途失败 + finally 的 `Remove-Item/Move-Item` 叠加，导致 `dist\stage` 变成「局部 `lib/` + 嵌套备用目录」→ 448 文件中缺 441。
- **修复**：从本轮 469 产出的完整 full zip（`dist/out\man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`，commit `0c7224aa`）重新解压为 `dist\stage` → **448 文件、missing=0**；`install-verify-artifacts.ps1 -PackageDir dist\stage -ExpectCommit 0c7224aa -Strict` → **exit 0、findings=[]**（恢复一致）。
- **加固**：`inno-upgrade-smoke.ps1` 改为 **TEMP 布局**：`$T\layout\windows\{inno.iss,manifest-helper.ps1}` + `$T\layout\stage`（夹具）+ `$T\layout\out` + `$T\LICENSE`（`LicenseFile=..\..\LICENSE`）；**永不触碰真实 `dist\stage`**；`finally` 清理测试残留（指向 `$T` 的 HKCU 卸载项、本测试创建的开始菜单组）；清理了失败运行遗留的 HKCU 卸载键与开始菜单组。
- 验证：新布局 × `inno-upgrade-smoke.ps1` **ALL PASS**（含 4i）；`dist\stage` 保持 448/0 未被触碰。

## 4. 验证汇总（本机 WSL/Windows；非 clean OS）

| 运行 | 结果 |
|---|---|
| deb 无 root 生命周期（0.1.0 真 CI deb → 0.1.1 → 回滚 0.1.0 → `dpkg -r`） | 各步 exit 0；`ii` 状态/版本切换正确；lanc commit `8a7c77e5` + LLVM 23.1.7、`doctor` 0/0（装/升/降后）；卸载零残留；用户文件保留 |
| Inno 卸载器损坏探针 + 4i 恢复 | 损坏→卸载失败/文件留；重装恢复；再卸载零残留；smoke 4i **PASS** |
| `inno-upgrade-smoke.ps1`（TEMP 布局） | **ALL PASS**；真实 `dist/stage` 未触碰 |
| `dist/stage` 修复后 PackageDir Strict | **exit 0、findings=[]**（448 文件） |
| `install-upgrade-smoke.ps1` / `install-smoke.ps1` | 本轮未改 D61/install.sh（474 已 PASS）；未重跑 |

## 5. 边界 / 余项（如实）

- deb 为 **fake root 无 root dpkg**（`--force-not-root --force-depends`），非真实系统 `/usr` 安装；WSL 非 clean OS；**rpm 未测**（无 rpm 工具/无 sudo；CI 侧有断言）；**真实旧/新两版 deb 升级/回滚**用本地构建 0.1.1 夹具（manifest 未随版本改，已注明）；deb/ rpm 卸载残留/升级旧文件清理未深测（dpkg 只删自有文件；用户/额外文件保留）。
- Linux tar 升级事务化、`--force` 回滚已在 474 覆盖；Inno 卸载器损坏恢复已覆盖；**硬断电/`kill -9`、磁盘不足/只读回滚、离线、arm64、clean Linux/Windows VM** 仍未做；候选 C 未冻结（F-03/D107）。
- 口径：**Gate-L 未过、无发布、1.0 未完成**；测试数不变（本轮只改 smoke/文档）。

## 6. 待修清单同步

- **F-02 余项**：+ Linux deb 无 root 生命周期（装/升/降/卸）+ Inno 卸载器损坏/恢复 + Inno smoke TEMP 布局；**剩**：rpm 装/升/回滚（本地环境阻塞；CI 有断言）、硬断电/强杀、磁盘不足/只读回滚、离线、clean VM/arm64。
- F-03/F-05/F-04/临时目录卫生余项/§18.8/DAP 长期不动。

## 7. 主线 / 锁 / 清理

- 主线 B4-R6 完成（观察期未退出）；本轮无门/锁冲突；提交按 owner 校验取/放；未触碰主线/并行 WIP；`C:\tmp\ilayout`、`wsl-deb.sh`、`inno-corrupt-uninst.ps1`、日志已清；`Man大文件` 只读未改。

> **补记（476）**：475 期间（TEMP 布局修复前）`inno-upgrade-smoke.ps1` 旧版曾把夹具 Inno 编译进真实 `dist/out`，覆盖了真实 `ManLang-Setup-0.1.0-x64.exe`（85.56MB→2.01MB 夹具）并留下 0.1.1 夹具；已在 476 恢复（Inno 重建 sha256 `788f5538…` 一致、full/portable 未变、Strict audit findings=0、provenance 重生成；见 `docs/l6/repair-476-*.md` §8 与 `docs/l7/release-candidate-assets-2026-12-22.md` §6）。475 的 `dist/stage` 事故与本事故同源（脚本触碰真实构建目录）；TEMP 布局 + 真实资产 hash 守卫已防止再发。
