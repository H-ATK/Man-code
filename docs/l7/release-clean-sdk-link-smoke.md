# clean-SDK link smoke（F-04 `uuid.lib` 回归 / IR-27 缓解；2026-12-23，修复 482）

> 新增：`dist/windows/clean-sdk-link-smoke.ps1`（修复 482）。目的：在**有系统 Visual Studio/Windows SDK 的开发机/CI 上**也能检出「full 包缺少 bundled SDK release lib（如 `Uuid.Lib`）→ 用户程序链接失败」——也就是 F-04 clean Win11 暴露的缺陷（IR-26/IR-27）。
> 相关：`docs/l6/repair-482-f04-uuid-lib-packaging-fix-2026-12-23.md`、`docs/l7/release-candidate-assets-2026-12-22.md` §8、`docs/l9.5/f04-windows-clean-vm-lead-2026-12-23.md`。

## 1. 为什么需要它

- GHA runner / 开发机自带 VS + Windows SDK；`lanc` 的 clang/lld-link 在 Windows 上会从系统发现默认 SDK 路径 → 即使 full 包缺 `Uuid.Lib` 也能链接，**clean-PATH 测试/CI 审计都检不出**（IR-27）。
- `dist/package.ps1` 旧过滤 `-notmatch 'd\.lib$'`（大小写不敏感）误排 28 个 SDK release lib（`Uuid.Lib`、`dxguid.lib`、`dsound.lib`…）→ clean Win11 上 `lanc build hello`：`lld-link: error: could not open 'uuid.lib'`。
- 本 smoke 通过**隐藏系统 SDK**（环境变量）把链接条件还原为 clean Win11，并断言 bundle 完整性；配合 `package.ps1` 的 full 必需库守卫（构建期 throw）形成两道防线。

## 2. 用法

```powershell
# 默认取最新 dist\out\*-full.zip；只测 full 包 + clean-SDK 链接
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\clean-sdk-link-smoke.ps1 [-ExpectCommit <short>] [-Json <out.json>]

# 同时验证 Inno 安装器：安装→安装树 clean-SDK 链接→卸载零残留（PATH 经测试键隔离）
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\clean-sdk-link-smoke.ps1 `
    -FullZip <full.zip> -Installer <ManLang-Setup-*.exe> -WithInstaller -ExpectCommit <short> -Json <out.json>

# 可调：-MinUmLibs 440（SDK 版本不同可调）；-KeepTemp 保留临时目录
```

退出码 0 = ALL PASS；1 = 失败；`-Json` 输出逐项结果（`man-clean-sdk-link-smoke/v1`）。

## 3. 做什么

1. 解压 full 包（`-FullZip`；默认最新 `dist\out\*-full.zip`）。
2. **bundle 断言**：`lib\man\msvc\lib\x64\um` 含 12 个核心 release lib（`uuid.lib, dxguid.lib, dsound.lib, mfuuid.lib, wbemuuid.lib, wcmguid.lib, winscard.lib, hid.lib, gpmuuid.lib, vss_uuid.lib, taskschd.lib, amstrmid.lib`）+ `um` 计数 ≥ `-MinUmLibs`（默认 440；旧缺陷包 426）；`msvc\{libcmt,libvcruntime}`、`ucrt\{ucrt,libucrt}`、`clang\clang_rt.builtins-x86_64`、私有 LLVM 存在。
3. **clean-SDK 环境**：`PATH=C:\Windows\System32;C:\Windows;<pkg>\bin`；清 `MAN_HOME/MAN_LLVM/MAN_COMMIT/LIB/LIBPATH/INCLUDE`；`VCToolsInstallDir/VCINSTALLDIR/VSINSTALLDIR/WindowsSdkDir/WindowsSdkVersion/UniversalCRTSdkDir/UCRTVersion/VCToolsVersion` → 不存在目录；`LIB/INCLUDE` → 不存在路径。只留包内 bundled libs。
4. `lanc --version`（可 `-ExpectCommit`）、`doctor`（须 `0 errors, 0 warnings`）、`lanc new hello` → `lanc build` → `hello.exe` 运行 exit 0；失败时若日志含 `could not open 'uuid.lib'` 明确标注「REPRODUCED F-04 defect」。
5. `-WithInstaller`：静默安装 Inno 到 `%TEMP%\clean-sdk-smoke-*\ManTest`（`/DIR` + `/MERGETASKS=addtopath`；`MAN_INNO_ENV_KEY=Software\ManLangCleanSdk\Environment` 隔离 PATH）→ 对**安装树**重复 bundle + clean-SDK 链接 → 创建用户文件 → 卸载 → 断言 lanc/manifest 删除、仅剩用户文件、PATH 恢复 `C:\Existing`；finally 清理测试键/卸载项/开始菜单/临时目录（真实用户 PATH 不动）。

## 4. 实测（2026-12-23，本机；修复 482）

| 对象 | 结果 |
|---|---|
| **旧 C+1 full**（`Man大文件\candidate-c1-6881e9a3\...full.zip`，sha `cc9a3e62…`） | **FAIL（14/24）**：`uuid.lib`/`dxguid.lib`/`dsound.lib`/`mfuuid.lib`… MISSING；`lanc build hello FAILED (exit=1)`，日志 `lld-link: error: could not open 'uuid.lib'`（`docs/l6/repair-482-clean-sdk-old-c1-fail-2026-12-23.json`） |
| **修复 full**（重建；sha `c4582a3d…`） | **ALL PASS**：bundle 12 核心 libs + um=454；clean-SDK `--version`=commit E+LLVM 23.1.7、`doctor` 0/0、new/build/hello run 0 |
| **修复 Inno**（重建；sha `727173d5…`）+ `-WithInstaller` | **ALL PASS（54 检查）**：安装/安装树 clean-SDK/卸载仅剩用户文件/PATH 恢复；`docs/l6/repair-482-clean-sdk-fixed-pass-2026-12-23.json` |

> 旧包失败、修复包通过 = 回归可检出（F2P）。本 smoke 是 **clean Win11 的代理**；最终 F-04 仍需 Lead/verify 在 clean Win11 上实跑 full/Inno `lanc build hello`（见 `docs/l6/repair-482-*` §5）。

## 5. 边界

- 依赖包内 SDK 版本（`um` 计数/部分 lib 名随 SDK 版本变化；本机 10.0.26100.0：um=454；CI runner 若 SDK 不同可调 `-MinUmLibs` 与核心列表）。
- `-WithInstaller` 会写 `HKCU:\Software\ManLangCleanSdk\Environment`（测试键）并在结束时删除；不改真实用户 PATH；安装默认到 temp 前缀（`/DIR`）；需要本机 Inno Setup 6 已安装（仅编译 Inno 时需要；smoke 自身只运行已有安装器）。
- 不替代 clean VM（F-04）；不验证升级/回滚/持久 clean Windows/Inno 内部；portable（slim，无内置 libs）不在本 smoke 范围。

## 6. 追加（修复 483）：`-RequireAll28`（28 个 release lib 全断言）

- 新增开关 `-RequireAll28`：默认只断言 12 个核心 release lib + `um`≥440（跨 SDK 版本安全）；加 `-RequireAll28` 则断言旧过滤误排的 **28 个 release lib 全在**（缺失会列出）。C+2 审计/CI 建议：
  `powershell -File dist\windows\clean-sdk-link-smoke.ps1 -FullZip <C+2 full.zip> -Installer <C+2 Inno> -WithInstaller -RequireAll28 -ExpectCommit <C+2> -Json <out>`
- 实测（2026-12-23）：修复 full（`c4582a3d…`）`-RequireAll28` → **ALL PASS**（`all 28 previously-excluded release libs present`）；旧 C+1 full（`cc9a3e62…`）→ **FAIL 15**（`28/28 … MISSING`）。
- 逐项复核（JSON `docs/l6/repair-483-f04-28-release-libs-2026-12-23.json`）：旧 C+1 full `um`=426、28 个 0 在；修复 full `um`=454、28/28；修复 Inno 安装树 `um`=454、28/28 + `Uuid.Lib`。
- 说明：本机 full zip 由 PS5.1 `Compress-Archive` 产出 → 条目 `\`（C+1/C+2 CI zip 为 `/`）；`Expand-Archive`/Inno/smoke 均按解压后目录工作，兼容两种分隔符。
