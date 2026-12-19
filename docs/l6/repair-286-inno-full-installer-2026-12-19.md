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

## 3b. 发布首跑失败与逐层修复（286b–286d，2026-12-19 15:25–16:09）

> 诚实记录：Inno full 在本地一次通过，但在 GitHub runner 上连续 3 次暴露**环境差异**；每次由 runner 日志定位并修复，未降低断言。

- **首跑 run `50459401938`（`f480ce7`）**：`linux-full` success；`windows-full` 步骤 5/6 success，**步骤 7 `inno-smoke -Full` 失败**；日志（job 155695240960）：ISCC exit 0（89,549,227 B）、静默安装 exit 0、full 载荷 9 项/干净 PATH/卸载断言全部 PASS，唯一失败 `install-manifest.json missing`。
  - 根因 A：`inno.iss` 裸名 `Exec('powershell.exe')`；runner 以 pwsh 7 启动、PATH 不含 `WindowsPowerShell\v1.0`（本机含）→ Exec 找不到 → helper 未运行。
  - 修复（286b，`54e6d48`）：`{sys}\WindowsPowerShell\v1.0\powershell.exe` 绝对路径 + Log + 轮询；`inno-smoke` 加 `/LOG=$T\setup.log`（先建 `$T`）与 setup.log 诊断。
- **二跑 run `50460752386`（`54e6d48`）**：helper 已启动（setup.log: `D61 manifest helper: C:\Windows\system32\WindowsPowerShell\v1.0\powershell.exe ...`）但 **`failed with code 1`**（2.4s）；无 stderr 可见。
  - 修复（286c，`943356c`）：helper 增 try/catch + `manifest-helper.log`；`inno.iss` 经 `cmd /c` 重定向 helper 输出到 `{app}\manifest-helper.log`（`[UninstallDelete]` 清理；修 cmd 引号）；helper 把 8.3 短路径解析为长路径；smoke 失败打印 helper.log 尾部；本地 `-Full` ALL PASS。
- **三跑 run `50462437985`（`943356c`）**：日志显示 **`manifest-helper failed: The term 'Get-FileHash' is not recognized ...`**。
  - 根因 B（环境）：setup 由 pwsh 7 的 `inno-smoke` 启动 → 子进程继承了 **pwsh 7 的 `PSModulePath`**；Windows PowerShell 5.1 里 `Get-FileHash`/`ConvertTo-Json` 等 Utility cmdlet 无法自动加载（本机由 PS 5.1 启动 → 正常）。
  - 修复（286d）：`manifest-helper.ps1` **不再依赖模块自动加载**——SHA256 用 .NET `System.Security.Cryptography.SHA256` 直接流式计算（`FileShare.ReadWrite`）；manifest JSON 用 `StringBuilder` 手工构造（字段与顺序不变，schema 完全一致）；仅保留已证实可用的 `Get-Item`/`Get-ChildItem`/`Join-Path`/`Test-Path` + 8.3→长路径解析 + try/catch/log；本地 `-Full` **ALL PASS**（manifest/哈希/PATH/卸载零残留）。
- **四跑 run `50463589204`（`44d832a`）**：helper 已成功写 manifest（schema/product/install_root/created_root/文件清单/sha256 全 PASS）；仅 **`FAIL: path_entries not recorded`**——helper 把 `PathEntry` 规范化为长路径（`C:\Users\runneradmin\...`），smoke 以短前缀（`C:\Users\RUNNER~1\...`）比较。
  - 修复（286e）：`inno-smoke.ps1` 对 `install_root`/`path_entries`/scratch PATH 同时接受 8.3 短路径与长路径两种写法（`Get-Item` 规范化 + 双向比较）；本地 `-Full` **ALL PASS**。
- **五跑 run `50464379557`（`d61e831`）**：manifest/`install_root`/`path_entries`/full 载荷/干净 PATH `--version`（`commit d61e831…`）/`doctor` 0/0/hello/卸载全部 PASS；仅 **`FAIL: scratch PATH wrong: C:\Existing;C:\Users\RUNNER~1\...\ManTest\bin`**——scratch PATH 内容本身正确，但 Inno 写入的是 **8.3 短路径**，smoke 的 `$expBin` 仅含长路径。
  - 修复（286f）：`$expBin` 追加短前缀 `$prefix\bin`（短/长均可命中）；本地 `-Full` **ALL PASS**。
- 286f 推送后 release 结果见轮次报告与待修回填（最终以 CI 实跑为准）。

## 4. 发布流程实跑结果（2026-12-19 16:32 确认）

- **最终 run `50465216369`（`1ca78ba`）**：`windows-full` + `linux-full` **双 success**（08:26:48→08:31:24Z / 08:26:53→08:29:17Z）。
- **dev-latest 资产（16:33 查询）**：
  | 资产 | 大小 | 时间 | digest |
  |---|---|---|---|
  | `ManLang-Setup-0.1.0-x64.exe`（**Inno full**） | **89,563,185 B** | 08:31:14Z | `0cfd86c9121111e1f…` |
  | `*-windows-msvc-full.zip` | 153,100,098 B | 08:31:15Z | `54e6ef24a677d5aca…` |
  | `*-linux-x86_64-full.tar.gz` | 173,715,617 B | 08:29:13Z | `58c5868e3976ab4f4…` |
  | `*-windows-msvc-portable.zip` | 834,480 B | 12-12 | `baee3aba…` |
  | `man-lang_0.1.0_amd64.deb` | 857,242 B | 12-12 | `ce80dae4…` |
  | `SHA256SUMS` | **419 B / 4 行** | 08:31:19Z | `9a78d0b2…` |
  | `SHA256SUMS-linux` | 106 B / 1 行 | 08:29:14Z | `63e6a1b7…` |
- `SHA256SUMS` 4 行 = deb + full zip + portable + **`ManLang-Setup-0.1.0-x64.exe`**，逐行与资产 digest 一致（✓）；`SHA256SUMS-linux` = Linux full（✓）。
- 修复过程 run 记录：`50459401938`（f480ce7）fail → `50460752386`（54e6d48）fail → `50462437985`（943356c）fail → `50463589204`（44d832a）fail → `50464379557`（d61e831）fail → **`50465216369`（1ca78ba）success**。期间 `windows-full` 的 package/Inno 安装/上传步骤均未改断言；仅修环境差异（PATH、PSModulePath、8.3 短路径、smoke 比较）。
- 附注：R20 收口 `875c445` 的 release `50464547636` 也因同一 helper 问题失败（当时修复尚未落地）；`1ca78ba` 之后含 `dist/**` 的提交会用已修复脚本。**后续 run `50465837716`（R21 收口 `55393dd`，含 286f）亦 success**：dev-latest 刷新为 R21 构建（`ManLang-Setup-0.1.0-x64.exe` **89,569,891 B**、windows full 153,101,142 B、linux full 173,718,020 B、`SHA256SUMS` 419 B/4 行）→ 修复在主线收口触发下同样通过。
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
