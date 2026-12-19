# 待修专项第 286 轮：Inno 安装器 full 化（D53 对外默认 full 自包含）+ 发布流程（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 286 轮 = 项目 **144/160**（续期窗口 14/30）。
> 来源：第 285 轮 §18.8 复核“③ Inno/deb 仍 slim（D53 缺口）”。
> 范围：`dist/windows/inno.iss`、`dist/windows/inno-smoke.ps1`、`dist/package.ps1`（提示）、`.github/workflows/release.yml`（windows-full 增加 Inno 构建/验收/上传）、本证据、`docs/l7/acceptance-18.8.md`、待修清单；不改编译器/测试/语言。

## 1. 问题（285 复核）

- `dist/windows/inno.iss` 的 `[Files]` 只复制 `bin/lanc.exe` + README/mans.toml/manifest.json/targets + manifest-helper → **即使 stage 是 full，安装器也丢私有 LLVM/CRT/SDK 库**（且未装 LICENSE/mans.lock/sbom.spdx.json）；即 D53“对外默认 full 自包含”在安装器层面未达；
- 另：`[Icons]` 3 行含乱码非 ASCII（`鏂囨。`/`鍗歌浇`，历史 UTF-8 被当 ANSI 的产物）——文件头声明 ASCII-only；
- `inno-smoke.ps1` 只测 slim 形态，无 full 载荷/干净 PATH 断言。

## 2. 修改

**`dist/windows/inno.iss`**
- Header：full 构建说明（`package.ps1 -Full -KeepStage -SkipBuild -LlvmBin <dir>` → `ISCC /DAppVersion=0.1.0 inno.iss`）；slim stage 仍可构 slim 安装器；
- `[Files]` 增加：`LICENSE`、`mans.lock`、`sbom.spdx.json`、`lib\man\llvm\*` → `{app}\lib\man\llvm`、`lib\man\msvc\*` → `{app}\lib\man\msvc`（`skipifsourcedoesntexist`，slim stage 仍可编译）；
- `[Icons]` 乱码改 ASCII：`Man Language Docs` / `Uninstall Man Language`；
- `[UninstallDelete]` 增 `lib\man\llvm\bin`、`lib\man\llvm`、`lib\man\msvc\lib\x64\{msvc,ucrt,um,clang}`、…、`lib` 的 `dirifempty`（深到浅；只删空目录）。

**`dist/windows/inno-smoke.ps1`**
- 新增 `-Full`：stage 缺失或非 full 时用 `package.ps1 -Full -KeepStage -SkipBuild` 构建；
- `-Full` 安装后断言：`lib\man\llvm\bin\{clang,ld.lld,lld-link,llvm-as}.exe`、`lib\man\msvc\lib\x64\msvc\libcmt.lib`、`lib\man\msvc\lib\x64\ucrt\ucrt.lib`、`LICENSE`、`mans.lock`、`sbom.spdx.json` 均在 `{app}`；
- `-Full` **干净 PATH**（`C:\Windows\System32;C:\Windows`；清 `MAN_LLVM`/`MAN_HOME`）：安装后 `bin\lanc.exe --version` 含 `LLVM 23.1.7`、`doctor` **0 errors, 0 warnings**、`new/--check/build/run hello` exit 0；
- 既有 D61 断言全部保留（manifest/sha256/path_entries/scratch PATH/真实 PATH 不变/Start Menu/卸载项/卸载零残留）。

**`.github/workflows/release.yml`（windows-full）**
- `package.ps1 -Full ... -KeepStage`（保留 full stage 供 Inno）；
- 新步骤：安装 Inno Setup（先找 `INNO_ISCC`/常见路径，否则 `choco install innosetup -y --no-progress`）→ 设 `INNO_ISCC`；
- 新步骤：`./dist/windows/inno-smoke.ps1 -Full`（在 runner 上编译 full 安装器 + 静默装/卸 + 干净 PATH doctor/hello 验收）；
- 上传步骤重构：先上传 `*-full.zip` + `ManLang-Setup-*.exe` → 再由 dev-latest Windows 资产 digest 重建 `SHA256SUMS`（含安装器行）→ 替换上传。

**`dist/package.ps1`**：结尾提示更新（Inno full 构建方式；剩余缺口 WiX/rpm/deb full/签名/干净 VM）。

## 3. 本地实测（快照 `C:\tmp\man-origin-282` @ `ddd33e7`；release lanc `--version` 带 `commit ddd33e7`）

- full stage：`package.ps1 -Full -KeepStage -SkipBuild -LlvmBin C:\Users\20823\llvm\bin -Commit ddd33e7` → 449 文件（`lib\man\llvm` + `lib\man\msvc` + bin/README/mans.toml/mans.lock/LICENSE/manifest/sbom）；
- `inno-smoke.ps1 -Full` → **ALL PASS，exit 0**：
  - `ISCC compile exit 0` → `dist\out\ManLang-Setup-0.1.0-x64.exe` **89,474,700 B（~85.3MB）**（lzma2/max 从 446MB full stage 压出）；
  - 静默安装 exit 0；`bin\lanc.exe`、manifest-helper、`install-manifest.json`（schema/product/install_root/created_root/sha256/path_entries）、scratch PATH、真实 PATH 不变、Start Menu、HKCU 卸载项均 PASS；
  - full 载荷 9 项文件全部安装（clang/ld.lld/lld-link/llvm-as/msvc libcmt/ucrt lib/LICENSE/mans.lock/sbom）；
  - **干净 PATH**：`--version` = `lanc 0.1.0 (commit ddd33e7)` / `LLVM 23.1.7` / `host x86_64-pc-windows-msvc`；`doctor` **0 errors, 0 warnings**；`new/--check/build/run hello` **exit 0**；
  - 静默卸载 exit 0：files/install-manifest/安装根（含 `lib`）全部移除、scratch PATH 精确恢复、真实 PATH 不变、Start Menu/卸载项移除 → **零残留**。

## 3b. 发布首跑失败与修复（286b，2026-12-19 15:25–15:37）

- 首跑 **run `50459401938`（`f480ce7`）**：`linux-full` success；`windows-full` 步骤 5（package -Full -KeepStage）/步骤 6（Inno 安装 choco）success，**步骤 7 `inno-smoke -Full` 失败**；日志（job 155695240960）：`ISCC compile exit 0 (89549227 bytes)`、静默安装 exit 0、full 载荷 9 项/干净 PATH/卸载断言**全部 PASS**，唯一失败是 **`install-manifest.json missing`**（连带 manifest 相关 6 项与校验/卸载残留相关均 PASS）。
- **根因**：`inno.iss` `[Code] WriteManifest` 用裸名 `Exec('powershell.exe', ...)`；GitHub runner 以 pwsh 7 启动，其 PATH **不含 `WindowsPowerShell\v1.0`**（本机 PATH 含 → 本地通过）→ Exec 找不到 powershell.exe，helper 未运行，manifest 未写。
- **修复（286b）**：
  - `inno.iss`：`PsExe := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe')`（不存在才回落 `powershell.exe`）；`Log` 命令与结果；写后轮询 `install-manifest.json` ≤10s；
  - `inno-smoke.ps1`：安装加 `/LOG=$T\setup.log`（先 `New-Item $T`，避免 /LOG 目录不存在导致安装器 exit 1）；manifest 缺失时打印 setup.log 尾部（CI 可见根因）。
- **本地复验**：`inno-smoke -Full` **ALL PASS**（同一套 36 项断言；manifest/哈希/PATH/卸载零残留全过）。
- 二改推送后 release run 结果见轮次报告与待修回填。

## 4. 发布流程（待 release 实跑回填）

- 推送含 `dist/**`/`release.yml` 的提交 → `release`：`windows-full` 新增 Inno 步骤（choco 安装/编译/`inno-smoke -Full`/上传安装器+SHA256SUMS）；验收点：windows-full job 绿、dev-latest 出现 `ManLang-Setup-0.1.0-x64.exe`（≈90MB，digest）且 `SHA256SUMS` 含安装器行；如失败如实记录并修复-前进。
- **deb full 仍未做**（`make-deb.py` 仅 slim 形态；需完整 Linux 包树/私有 LLVM 与 sysroot；下一步评估 release linux-full 附带 full deb 或 waiver）。

## 5. 待修/验收更新

- `docs/l7/acceptance-18.8.md`：#1/#3/#16 文案更新（安装器 full、full 载荷/干净 PATH/零残留已实测；**干净 Windows VM 双击/免 UAC/升级仍未验**）；§0.3 增 Inno full 段；§3 ③ 改为“Inno → 已修（286）；deb 仍 slim”；#15 增安装器 89.5MB（<800MB）。
- 待修：280 发现 ③ 拆分为“Inno 已修（286）/deb 仍 slim”；§18.8 条更新；轮次 286 = 144/160（窗口 14/30）；待修专项 ㉕；最近更新 23。

## 6. 仍待修（下一轮起）

- **deb full**（D53：带私有 LLVM/sysroot；或书面 waiver）；rpm（无 rpmbuild/Fedora）；WiX（可选）；
- §18.8 平台/宿主类：干净 Windows VM 双击/免 UAC/升级、Debian/Ubuntu `dpkg -i`、Windows arm64、Android（可选）、网络隔离、target 包 §18.4b、干净 Linux full 端到端；
- DAP：CFI/多帧、pause、跨平台/裸机、词法块隐藏、move 状态不显示（观察用边界）、已知调试信息限制、`jmp` 链；
- `lanc test` 设计门（`String`/聚合断言 OQ-22；断言宏/参数化/跨文件 fixture）；
- Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i64 as char`）；
- 性能 GAP-13、签名（D48 1.0 不做）、UEFI；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03（R18 进行中）/07/25、§18.4b。
