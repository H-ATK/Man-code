# 修复 483（新窗口 480–519 第 4 轮 / 项目 483）：F-04 28 个 release lib 逐项复核（zip + Inno 安装树）+ `-RequireAll28` 断言（2026-12-23）

> 修复 AI 新窗口（480–519）第 4 轮；项目 **483**；goal 轮次 1/40。
> 来源：Lead 11:41 派单要求「重打 full/Inno 后确认 `uuid.lib` 等 28 个 release libs 在 zip/安装内」（HANDOFF「待修复 AI」行）；修复 482 已修 `package.ps1` 并重建。
> 范围：只做复核 + 给 `clean-sdk-link-smoke.ps1` 增 `-RequireAll28` 开关 + 证据/待修/索引/验收；**不改产品/crates/CI；不碰 C/C+1 归档与 `dist/out`**。

## 1. 交接要求（Lead）

- 「`package.ps1` 复制全部 SDK release libs（或显式 debug 清单；不得用宽泛 `d\.lib$`）；补 clean-SDK link smoke（清 `LIB`/`LIBPATH`/VS 环境）+ full/Inno SDK release libs 完整性断言（IR-27）；重打 full/Inno 后**确认 `uuid.lib` 等 28 个 release libs 在 zip/安装内**；clean Win11 复测」（`HANDOFF.md` 11:41 节）。
- 修复 482 已交：`package.ps1` 显式 debug 清单（仅 `ucrtd.lib`/`libucrtd.lib`）+ full 必需库守卫；`clean-sdk-link-smoke.ps1`；重建 full/Inno（`Man大文件\f04-fix-482\`）。本轮补**28 个逐项确认** + 可复用的 28 项断言。

## 2. 28 个 release lib 逐项复核（实测）

- 期望清单（旧过滤 `-notmatch 'd\.lib$'` 在 SDK 10.0.26100.0 `um\x64` 误排的 28 个；见 `docs/l6/repair-482-*`）：`ADSIid.Lib, amstrmid.lib, d3dcsxd.lib, dmprocessxmlfiltered.lib, dsound.lib, dxguid.lib, fileextd.lib, FrameDyd.Lib, gpmuuid.lib, hid.lib, mbnapi_uuid.lib, mfuuid.lib, muiload.lib, PhotoAcquireUID.lib, Svcguid.Lib, t2embed.lib, taskschd.lib, TranscodeImageUID.lib, Uuid.Lib, vds_uuid.lib, vss_uuid.lib, wbemuuid.lib, wcmguid.lib, WiaGuid.Lib, winscard.lib, wmcodecdspuuid.lib, wsbapp_uuid.Lib, wuguid.lib`。
- **旧 C+1 full**（`Man大文件\candidate-c1-6881e9a3\...full.zip`，sha `cc9a3e62…`）：`um` 条目 **426**；28 个中**存在 0、缺 28**（全缺）。
- **修复 full**（`Man大文件\f04-fix-482\...full.zip`，sha `c4582a3d…`）：`um` 条目 **454**；28 个中**存在 28、缺 0**。
- **修复 Inno 安装树**（`Man大文件\f04-fix-482\ManLang-Setup-0.1.0-x64.exe`；静默安装 `/DIR=<temp>` + `MAN_INNO_ENV_KEY=Software\ManLangRepair483\Environment` 隔离 PATH）：安装 exit 0；`um` 条目 **454**；28 个中**存在 28、缺 0**；`Uuid.Lib` 在；卸载 exit 0、前缀移除、无残留。
- JSON：`docs/l6/repair-483-f04-28-release-libs-2026-12-23.json`。

## 3. `clean-sdk-link-smoke.ps1`：新增 `-RequireAll28`（IR-27 断言可复用）

- 默认仍只断言 12 个核心 release lib + `um`≥440（跨 SDK 版本安全）；`-RequireAll28` 时额外断言上述 **28/28 全在**（失败会列缺失项）。
- 实测：修复 full × `-RequireAll28` → **ALL PASS**（`all 28 previously-excluded release libs present`）；旧 C+1 full × `-RequireAll28` → **FAIL 15**（`28/28 previously-excluded release libs MISSING: …`）。C+2 审计/CI 可直接用：
  `powershell -File dist\windows\clean-sdk-link-smoke.ps1 -FullZip <C+2 full.zip> -Installer <C+2 Inno> -WithInstaller -RequireAll28 -ExpectCommit <C+2> -Json <out>`

## 4. 说明（如实）

- 本机 full zip 由 PS 5.1 `Compress-Archive` 生成 → 条目分隔符为 `\`（C+1 CI zip 为 `/`）；`Expand-Archive`、Inno、`clean-sdk-link-smoke.ps1` 均按解压后目录工作，不受影响；**C+2 由 CI（pwsh 7）重建**将与此前一致用 `/`。本轮 zip 条目统计对两种分隔符兼容（`[\\/]`）。
- 重建资产仍为 **post-C+1 验证构建**（lanc=E=`6881e9a3`；`package.ps1`=`f56194ea`；manifest commit=E；**非候选**）；C=`b1d569b8`/C+1 E 归档、`dist/out` 未动；**C+2 由 Lead 定**。
- **clean Win11 full+Inno `lanc build hello` 复测**仍由 Lead/verify 执行（修复 AI 未在 clean Win11 实跑）；本机 clean-SDK smoke（系统 SDK 隐藏）为代理。
- **Gate-L 未过、无发布、1.0 未完成**；F-04/F-03/F-02 保持 OPEN；IR-26/IR-27 待 verify/independent 复核。

## 5. 待修 / 下一轮

- 待修 defect 项追加「483 复核 28/28」；**修复侧可做已尽**：剩 C+2（Lead）→ clean Win11 复测（Lead/verify）→ 9 项/Strict/审计/provenance/归档 → independent P8/verify；升级/回滚/持久 clean Windows/Inno 内部待补。
- 若 Lead/verify 无新增修复派单（如 C+2 重建问题、clean Win11 新缺陷），修复侧无待修 → 按用户指示停止并清空后续轮次。
