# 修复 495（repair task-35）：Man 图标接入准备（D153 彼岸花种子；Windows 安装器/快捷方式/打包；C+3 不动；2026-12-24）

> **角色/来源**：用户 12:1x“开始干活”；D153 图标定稿（彼岸花种子，`assets/brand/man-icon/man-icon.ico`）；Lead 派 task-35 做**下一次构建的图标接入准备**（不重打/不改 C+3 E4 `9b504a93`/归档；不发布；release.yml 停用；不碰主线 core/WIP、status/HANDOFF/19/AGENTS；只写 dist 打包/安装器配置 + docs/l6 证据）。**C+4/新候选由 Lead 定；本提交只做源码接线 + 本地 TEMP 证据，不宣称 C+3/C+4 就绪/发布/1.0。**
> 关联：`docs/l7/release-fault-injection-smoke-inno.md`（Inno smoke/图标断言）、`assets/brand/man-icon/README.md`（接入状态）、`docs/l9.5/parallel-verify-requests-repair-495-icon-2026-12-24.md`（verify/independent/Lead 请求）、`dist/windows/inno.iss`、`dist/package.ps1`、`dist/windows/inno-smoke.ps1`、`dist/windows/inno-upgrade-smoke.ps1`；证据 JSON/PNG：`docs/l6/repair-495-icon-inno-evidence-2026-12-24.{json,png}`。

## 1. 只读检查：接入前没有图标接线（缺口清单）

| 位置 | 现状（接入前） |
|---|---|
| `dist/windows/inno.iss` | **无** `SetupIconFile`；**无** `UninstallDisplayIcon`；`[Icons]` 3 条（Start Menu Docs/Uninstall、Desktop Docs）均**无** `IconFilename`；`[Files]` 不装 `.ico`；无 `man.ico` |
| `dist/package.ps1` | stage 仅 `bin\lanc.exe`、README、mans.toml、LICENSE、mans.lock、full 载荷、manifest/SBOM；**不复制任何图标**（manifest/SBOM/zip 均无 `.ico`） |
| `dist/windows/inno-smoke.ps1` | 只断言 D61/文件/Start Menu/PATH/卸载项；**无图标/快捷方式 IconLocation/显示图标断言** |
| `dist/windows/inno-upgrade-smoke.ps1` | 夹具 stage 无 `.ico`；**无图标断言** |
| `dist/windows/install.ps1`（便携安装器） | 无快捷方式/图标逻辑；manifest 驱动复制（若 manifest 列 `man.ico` 会安装） |
| `dist/windows/clean-sdk-link-smoke.ps1` | `-WithInstaller` 安装后跑 doctor/D16；**无图标断言**；不编译 iss |
| `lanc.exe` | **无嵌入图标**：`llvm-readobj --sections target\debug\lanc.exe` 仅 `.text/.rdata/.data/.pdata/.reloc`；`--coff-resources` → `Resources []`；`crates/lanc/` 无 `build.rs`、无 winresource/embed-resource 引用 → **需 Rust/cargo 资源改动（列请求给主线，本轮不改）** |
| 旧产物（本地 `dist/out`/`dist/stage`，非 C+3） | `dist/stage` 无 `man.ico`；旧 `ManLang-Setup-0.1.0-x64.exe`（`788f5538…`）的关联图标 bitmap sha `2024f80a…` ≠ man `e5f0438c…`（默认 Inno 图标）→ F2P 对照 |

## 2. 接入（仅 `dist/package.ps1` + `dist/windows/*`；不动 `crates/**`/CI/`release.yml`/C+3/归档/资产）

| 文件 | 改动 |
|---|---|
| `dist/package.ps1` | stage 新增 `man.ico`：从规范资产 `assets\brand\man-icon\man-icon.ico` 复制为 `<stage>\man.ico`（缺失/哈希不符即 throw，fail-closed）；因 manifest 由 stage 枚举，`man.ico` 自动进 `manifest.files`、SBOM 文件表、full/portable zip；doctor D16 覆盖。头部注释更新 |
| `dist/windows/inno.iss` | ① `SetupIconFile={#IconFile}`（默认 `..\..\assets\brand\man-icon\man-icon.ico`）→ 安装器/卸载器 exe 图标；② `UninstallDisplayIcon={app}\man.ico` → Apps & Features/卸载项显示图标；③ `[Files]` 新增 `Source: "{#StageDir}\man.ico"; DestDir: "{app}"`（**必需**，无 `skipifsourcedoesntexist`：缺图标即编译失败）；④ `[Icons]` 3 条全部 `IconFilename: "{app}\man.ico"`（Start Menu Docs、Start Menu Uninstall、Desktop Docs）；⑤ `[InstallDelete]` 增 `{app}\man.ico`（升级/回滚清旧图标）；⑥ 新增可覆盖定义 `StageDir`（默认 `..\stage`）与 `IconFile`，配合 ISCC `/DStageDir=<abs>` `/O<abs>` 可在 TEMP 布局编译（不碰真实 `dist\stage`/`dist\out`）；⑦ 头部注释（ASCII-only 保持） |
| `dist/windows/inno-smoke.ps1` | 新增 `-StageDir/-OutDir/-EvidenceDir` 可选参数（默认行为不变；TEMP 布局时编译真实 iss 到 TEMP out，不触碰真实 stage/out）；新增 D153 图标断言：stage `man.ico` == 规范资产；安装后 `{app}\man.ico` 哈希 == 规范；install-manifest 列 `man.ico` 且 sha 对；Start Menu Docs/Uninstall `.lnk` 的 `IconLocation` == `{app}\man.ico,0`；Setup exe / `unins000.exe` / 安装的 `man.ico` 关联 32×32 图标位图哈希一致；HKCU 卸载项 `DisplayIcon` → man.ico；卸载后 `man.ico` 移除；`-Full` 列表加 `man.ico`；`finally` 增失败残留清理（仅指向本测试 TEMP 的卸载项/新建 Start Menu 组）；`-EvidenceDir` 写 `icon-evidence.json` + 3 张 32×32 PNG |
| `dist/windows/inno-upgrade-smoke.ps1` | 夹具 stage（A=0.1.0/B=0.1.1）含规范 `man.ico` 并入 manifest；TEMP 布局镜像 `$T\assets\brand\man-icon\man-icon.ico`（使 `SetupIconFile` 相对路径解析）；安装/升级/回滚/损坏卸载器恢复后断言 `man.ico` 哈希、install-manifest 条目、Start Menu Uninstall `.lnk` IconLocation；卸载后 `man.ico` 移除；真实 `dist\out` 安装器 hash 守卫保留 |
| `dist/windows/install.ps1`、`clean-sdk-link-smoke.ps1` | **无需改**：安装器按 manifest 复制（真实包含 `man.ico`）；clean-SDK smoke 的 doctor/D16 逻辑在 manifest 与安装树一致时通过（无固定文件数断言）；下一构建 `-WithInstaller` 用新安装器即可 |
| 文档（本次同批） | 本文件 + 证据 JSON/PNG；`docs/l7/release-fault-injection-smoke-inno.md` 加图标断言节；`assets/brand/man-icon/README.md` 接入状态更新；`docs/l6/repair-index-480-519.md` 495 行；`docs/l9.5/parallel-verify-requests-repair-495-icon-2026-12-24.md` |

**落点/映射**：规范图标（唯一源）= `assets/brand/man-icon/man-icon.ico`（70,332B；sha256 `7b72b2282ad85a7a892fb6094382adbdc003e17e3aa0bd58a114cedf8e43709a`）；stage/包根/安装树 = `man.ico`；安装器编译时直接读规范资产（不复制第二份 ico 入库，避免漂移）；zip/full/portable 与 Inno 安装树均带 `man.ico`；快捷方式用 `{app}\man.ico`（因 `lanc.exe` 暂未嵌入图标）。**旧 D129 图标未使用**（archive 保留）。

## 3. 本地 TEMP 验证（不发布；不覆盖 C+3/归档；未触碰真实 `dist\out`/`dist\stage`）

环境：Inno Setup 6.7.3（`%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe`）；Windows PowerShell 5.1；TEMP 根 `%TEMP%\repair495`；C+3/E4 `9b504a93` 归档未动；`dist/out` 旧 Inno sha `788f5538…` 运行前后不变；`dist/stage` 477 文件不变；测试开始/结束 Start Menu `Man Language` 组不存在、HKCU 无 `Man Language*` 卸载项（无残留）。

| 运行 | 结果 |
|---|---|
| **`inno-smoke.ps1 -StageDir <TEMP stage> -OutDir <TEMP out> -EvidenceDir <TEMP evidence>`**（slim fixture stage；真实 `inno.iss`；ISCC `/DStageDir`+`/O`） | **ALL PASS**；ISCC 6.7.3 compile 1.328s → `ManLang-Setup-0.1.0-x64.exe` 2,251,975B（TEMP）；关键断言：stage man.ico 哈希=规范；安装 `{app}\man.ico` sha=`7b72b228…`；install-manifest 列 `man.ico`；Start Menu Docs/Uninstall `IconLocation`=`<prefix>\man.ico,0`；**Setup exe 图标 bitmap sha=`e5f0438c24756f1bee2b6ad2a87aa0b71a1c4c16c7d76171834eb669ef686d54` = `man.ico` 32×32**；**unins000.exe 同 `e5f0438c…`**；HKCU `DisplayIcon=<prefix>\man.ico`；卸载：exit0、`man.ico`/文件/根/Start Menu/卸载项/PATH 全清、真实 PATH 未动；证据 `repair-495-icon-inno-evidence-2026-12-24.json` + `*-icon.png` |
| **`inno-upgrade-smoke.ps1`**（TEMP 布局；两夹具安装器 A/B；图标断言） | **ALL PASS**；A(0.1.0)/B(0.1.1) 编译成功；装 A→升级 B→回滚 A→损坏卸载器恢复→卸载：`man.ico` canonical 哈希/install-manifest 条目/Uninstall 快捷方式 `IconLocation` 全程正确；卸载 `man.ico` 移除、residue=仅用户文件；真实 `dist\out` 安装器 hash 不变（`788f5538…`） |
| **`package.ps1` 隔离假仓测试**（`%TEMP%\repair495\pkgtest`；`-SkipBuild -KeepStage -Commit deadbeef495`；`target\release\lanc.exe`=本地真实 lanc；不写真实 dist） | rc0；stage 文件 = `LICENSE, man.ico, manifest.json, mans.lock, mans.toml, README.md, sbom.spdx.json`；manifest 列 `man.ico`（70,332B / `7b72b228…`）；SBOM 6 files 含 `SPDXRef-File-man.ico`；portable zip 8 entries 含 `man.ico`；**真实 `lanc.exe doctor` D16 `[ok] 便携包完整（校验 7 个文件）`**（其它 doctor 项 3 errors 因假仓无 LLVM/非发布布局，与 D16 无关） |
| **F2P：旧 `HEAD` `package.ps1` 同假仓** | rc0；stage **无 `man.ico`**；manifest/SBOM 均无 `man.ico` |
| **F2P：旧产物图标** | 旧 `dist/out/ManLang-Setup-0.1.0-x64.exe` 关联图标 `2024f80a…` ≠ man `e5f0438c…`；`dist/stage` 无 `man.ico` |

**证据文件**：`docs/l6/repair-495-icon-inno-evidence-2026-12-24.json`（inno-smoke `-EvidenceDir` 产物：canonical/installed/manifest/setup/unins/bitmap 哈希、shortcut IconLocation、DisplayIcon、result=ALL PASS）；`repair-495-icon-setup-icon.png` / `-unins-icon.png` / `-man-ico.png`（各 32×32、2,164B、三者字节相同）；`inno-upgrade-smoke` 与 `package.ps1` 假仓输出见上（日志在 `%TEMP%\repair495`，不入库）。

**验证边界（如实）**：① 用 **slim fixture stage** + 真实 `inno.iss` 编译/安装/卸载，**非真实 full 载荷/C+4 安装器**；真实 full 安装器（含 LLVM/CRT/man.ico）与 clean Win11 双击/免 UAC/视觉渲染由**下一次构建 + F-04/FI 窗口**验证（图标资源/`IconLocation` 已程序化读回，不是 GUI 截图验证）；② 桌面 Docs 快捷方式 `IconFilename` 已配置但默认任务 `desktopicon` 未选（smoke 不创建桌面快捷方式，避免写入真实桌面）→ 仅静态配置，未做安装态断言；③ `lanc.exe` 图标未嵌入（见 §4）；④ `inno-smoke` 默认（无参数）仍按仓库布局编译到真实 `dist\out`、读真实 `dist\stage`（历史行为；本次未跑默认模式，避免覆盖本地旧产物；C+4 构建时由 CI/Lead 跑 `-Full`）；⑤ 非 clean VM/GUI 视觉；不证明发布/C+4 就绪。

## 4. 仍缺 / 需 Lead 或主线动作

1. **`lanc.exe` 资源图标（Rust 改动，请求主线；本轮不改）**：现有 `lanc.exe` PE 无资源段（无 `.rsrc`）/无图标；如需 exe 自身在 Explorer/任务栏显示 Man 图标，需在 `crates/lanc` 加 Windows 资源（`build.rs` + `winresource`/`embed-resource` + `.ico`/`.rc`，或等价链接资源）；由主线在合适轮次做（不进本轮 WIP）。完成前：安装器/卸载器 exe、Start Menu/Docs/Uninstall 快捷方式、Apps & Features 均用 `{app}\man.ico`（已实现）；`{app}\bin\lanc.exe` 仍为默认图标；未新增 CLI 应用快捷方式（保持既有 Docs/Uninstall 设计）。
2. **下一次构建（C+4/新候选；Lead 定）**：C+3 E4 `9b504a93` 冻结不重打；新构建用本源码后：`package.ps1` 会 stage `man.ico`（manifest/SBOM/zip/D16），`ISCC` 产出带图标的安装器（`SetupIconFile`、快捷方式、卸载器/DisplayIcon），`inno-smoke -Full` 会断言图标 + D16（`man.ico` 列入 manifest）；随后 `install-verify-artifacts -Strict`（zip/manifest/SBOM 自动含 man.ico；无额外配置）、clean Win11/安装验收（视觉可选手工）、归档/审计。
3. **打包文档/状态**：本文件 + `docs/l7/release-fault-injection-smoke-inno.md` + `assets/brand/man-icon/README.md` 已更新；**未改** `HANDOFF.md`/`status/manifest.json`/`设计文档/19`/`AGENTS.md`/`docs/l7/acceptance-18.8.md`（归 Lead；建议 Lead 在 C+4 后同步：D153 接入状态、acceptance §0.4 复核、待修/清单）。
4. **verify/independent**：见 `docs/l9.5/parallel-verify-requests-repair-495-icon-2026-12-24.md`（下次构建后 clean VM 视觉/图标核对、runbook 增图标检查、C+3 仍无图标不得回填、B04 P1 另行）。
5. **未做（后续/其他范围）**：Linux tar/deb/rpm 图标、编辑器/Pure/系统 UI 图标（D113/各仓，未到各自阶段）；安装器向导品牌图（WizardImageFile/小图）未改（D153 仅要求图标）；`setup.e32` 向导位图仍默认（如需品牌化另列）；`lanc.exe` 图标见 1。

## 5. 证据文件与提交

- 证据：`docs/l6/repair-495-icon-integration-2026-12-24.md`（本文件）、`repair-495-icon-inno-evidence-2026-12-24.json`、`repair-495-icon-{setup,unins,man-ico}-icon.png`；`docs/l6/repair-index-480-519.md` 495 行；`docs/l7/release-fault-injection-smoke-inno.md`；`assets/brand/man-icon/README.md`。
- 提交：fix commit = `dist/package.ps1` + `dist/windows/{inno.iss,inno-smoke.ps1,inno-upgrade-smoke.ps1}`；docs commit = 本证据 + 文档/索引/请求；均为 post-C+3 源改动（**C+3 E4 `9b504a93`/归档未动；不重打/不发布**）；push 后报 commit hash。
