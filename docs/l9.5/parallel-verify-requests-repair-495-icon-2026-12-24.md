# repair 495（task-35；D153 图标接入）→ verify / independent / Lead 请求与事实索引（2026-12-24）

> 来源：用户 12:1x“开始干活”；Lead 派 task-35：**下一次构建的 Man 图标接入准备**（D153 彼岸花种子）。**C+3 = E4 `9b504a93` 冻结未动、未重打/未发布**；`release.yml` 停用；本轮只做**源码接线**（`dist/package.ps1` + `dist/windows/{inno.iss,inno-smoke.ps1,inno-upgrade-smoke.ps1}`）+ TEMP 证据；**不宣告 C+4/C+3 就绪**。证据：`docs/l6/repair-495-icon-integration-2026-12-24.md`、`docs/l6/repair-495-icon-inno-evidence-2026-12-24.{json,png}`、`docs/l7/release-fault-injection-smoke-inno.md` §7、`assets/brand/man-icon/README.md`。

## 事实（供复审/索引；非结论）

- **接入前无图标**：`inno.iss` 无 `SetupIconFile`/`UninstallDisplayIcon`/`IconFilename`；`package.ps1` 不 stage `.ico`；smoke 无图标断言；`lanc.exe` PE 无 `.rsrc`/资源（`llvm-readobj --coff-resources` → `Resources []`；无 `crates/lanc/build.rs`/winresource）；旧 `dist/out` Inno 图标 bitmap `2024f80a…` ≠ man `e5f0438c…`。
- **接线（源）**：`package.ps1` stage `man.ico`（规范 `assets/brand/man-icon/man-icon.ico` sha256 `7b72b228…`；fail-closed）→ manifest.files/SBOM/zip/D16；`inno.iss` `SetupIconFile` + `UninstallDisplayIcon={app}\man.ico` + `[Files] man.ico`（必需）+ `[Icons]`×3 `IconFilename="{app}\man.ico"` + `[InstallDelete] man.ico` + `StageDir/IconFile` 可覆盖（TEMP 验证用）；smoke 断言（安装 ico 哈希/manifest/快捷方式 IconLocation/Setup+unins+ico 位图哈希/DisplayIcon/卸载清除；upgrade smoke 覆盖升级-回滚-卸载）。
- **TEMP 验证（slim fixture + 真实 `inno.iss`；非真实 full/C+4；不写真实 dist/out|stage；未动 C+3 归档）**：`inno-smoke` ALL PASS（`Setup.exe`/`unins000.exe`/`man.ico` 图标 bitmap 均为 `e5f0438c…`；`IconLocation` 均 `<prefix>\man.ico,0`；`DisplayIcon`→man.ico）；`inno-upgrade-smoke` ALL PASS；`package.ps1` 隔离假仓 stage/manifest/SBOM/zip 含 `man.ico`、D16 `[ok]`；旧 `HEAD` package.ps1 无 man.ico（F2P）。
- **未做/边界**：真实 full Inno 与 clean Win11 视觉/GUI 未验（待下一次构建 + F-04/FI）；桌面 Docs 快捷方式 `desktopicon` 默认未选（smoke 不写真实桌面；静态配置）；`lanc.exe` 自身图标未嵌入（Rust 改动请求主线）；安装器向导品牌图未改；`inno-smoke` 默认模式（写真实 `dist\out`）本轮未跑（避免覆盖旧产物）；C+3 仍无本图标。

## 请求

- **V-495-1（verify；下一次构建后）**：C+4/新候选安装器/zip 产出后：① `inno-smoke.ps1 -Full` 应含图标断言（`man.ico` 安装/哈希、Start Menu IconLocation、Setup/unins 位图哈希、DisplayIcon、D16 含 man.ico）；② clean Win11/FI 窗口做**视觉核对**（Setup exe 图标、开始菜单/卸载快捷方式图标、Apps & Features 图标；`desktopicon` 任务手动勾选时桌面 Docs 图标）；③ 确认 C+3 安装器/归档仍无图标（不回填 C+3）；④ 更新 readiness/acceptance/证据索引（下一构建时）。
- **V-495-2（verify；runbook/acceptance）**：建议在 `verify-winfi-round2-runbook`/`docs/l7/acceptance-18.8.md` 下次构建条目中加入图标检查项与截图/位图证据口径（本线未改这些共享文档；仅请求）；C+3 记录保持“无图标”。
- **V-495-3（independent；review）**：可复核点：图标接入仅源码（post-C+3），C+3/E4 未变；TEMP 验证为 slim fixture（非真实 full/C+4）；程序化位图/`IconLocation` 读取 ≠ GUI 截图；`lanc.exe` 无嵌入图标（快捷方式指 `{app}\man.ico`）；桌面快捷方式未安装态断言；不宣称 C+4/C+3 就绪。
- **L-495-1（Lead）**：① 决定下一次构建（C+4/新候选）与是否纳入本图标接线；② 同步 `HANDOFF`/`status/manifest`/`设计文档/19` D153 接入状态/`acceptance`（本线未改共享/状态）；③ 主线（B6）安排 `crates/lanc` 图标资源（`build.rs`+winresource/embed-resource 或等价）后，可再把快捷方式/exe 图标统一到 `lanc.exe`（可选；非必须，`{app}\man.ico` 已可用）；④ 注意与 **task-36（FI-FIND-05 P1，B04）** 的 `dist/windows/inno.iss`/smoke 改动分开提交/评审（同范围串行；repair 先完成 task-35 再 task-36）。
- **边界**：repair 未改 C+3/归档/发布/`release.yml`/crates/status/共享文档；未发布；未宣告 C+4/C+3 就绪/1.0；不代签；P0 不 waiver；L2。
