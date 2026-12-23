# 修复 482（新窗口 480–519 第 3 轮 / 项目 482）：F-04 clean Win11 `uuid.lib` 打包缺陷修复 + clean-SDK link smoke（IR-26/IR-27；2026-12-23）

> 修复 AI 新窗口（480–519）第 3 轮；项目 **482**；goal 轮次（新 goal，用户 2026-12-23 11:38 重开 40 轮）。
> 来源：**F-04/F-03/F-02 Windows 打包缺陷**（Lead 11:41 派单；IR-26 [P1]、IR-27 [P2]）：`dist/package.ps1` 的 SDK lib 过滤 `-notmatch 'd\.lib$'` 大小写不敏感误排 **28 个 release lib**（`Uuid.Lib`、`dxguid.lib`…）→ full/Inno 缺 `uuid.lib` → clean Win11 `lanc build hello`：`lld-link: error: could not open 'uuid.lib'`。
> 范围：只改 `dist/package.ps1`（SDK lib 过滤 + full 必需库守卫）、新增 `dist/windows/clean-sdk-link-smoke.ps1`、文档/证据；**不碰 C=`b1d569b8`/C+1 E=`6881e9a3` 归档、不碰 `dist/out`、不碰 crates/CI/主线 WIP**；不静默改候选（C+2 由 Lead 定）。

## 1. 根因（实测枚举）

- `dist/package.ps1`（旧第 246 行）：`Get-ChildItem $src -File -Filter '*.lib' | Where-Object { $_.Name -notmatch 'd\.lib$' }`。
- 本机 SDK 10.0.26100.0：`ucrt\x64` 8 个 lib → 排除 2 个（`ucrtd.lib`、`libucrtd.lib`，**真 debug**，符合意图）；`um\x64` **454** 个 lib → **误排 28 个 release import lib**（无一 debug）：`ADSIid.Lib, amstrmid.lib, d3dcsxd.lib, dmprocessxmlfiltered.lib, dsound.lib, dxguid.lib, fileextd.lib, FrameDyd.Lib, gpmuuid.lib, hid.lib, mbnapi_uuid.lib, mfuuid.lib, muiload.lib, PhotoAcquireUID.lib, Svcguid.Lib, t2embed.lib, taskschd.lib, TranscodeImageUID.lib, Uuid.Lib, vds_uuid.lib, vss_uuid.lib, wbemuuid.lib, wcmguid.lib, WiaGuid.Lib, winscard.lib, wmcodecdspuuid.lib, wsbapp_uuid.Lib, wuguid.lib`。
- MSVC 目录不经过该过滤（只固定复制 `libcmt.lib`/`libvcruntime.lib`/`oldnames.lib`）→ 缺陷仅在 SDK `um`/`ucrt` 过滤。
- 结果：full/Inno 打包 426 um libs（缺 `Uuid.Lib` 等 28 个）；clean Win11（无 VS/SDK）链接用户程序时 `uuid.lib` 找不到；GHA runner 有系统 SDK 掩盖（IR-27）。

## 2. 修（`dist/package.ps1`）

1. **显式 debug 清单**：`$debugOnly = @('ucrtd.lib','libucrtd.lib')`；`Where-Object { $debugOnly -notcontains $_.Name }` → `um` **全量复制**（454），`ucrt` 仅排除 2 个 debug；注释记录 F-04 缺陷与 28 lib 原因。
2. **full 必需库守卫**（回归断言）：`$Full` 且 `$sysrootBundled` 时检查 `msvc\libcmt.lib`、`msvc\libvcruntime.lib`、`ucrt\ucrt.lib`、`ucrt\libucrt.lib`、`um\Uuid.Lib`、`clang\clang_rt.builtins-x86_64.lib`，缺失即 `throw "full package is missing required bundled libs: … (SDK/MSVC lib filter regression?)"` → 以后过滤回归会在构建期失败。
3. 无其它行为变化（筛选只影响 `ucrt`/`um` 两个 SDK 目录；`msvc`/`clang` 块不动）。

## 3. 重建（本机；post-C+1 修复验证构建；非候选）

- 取 C+1 归档 full 内 `bin\lanc.exe`（`--version` = `lanc 0.1.0 (commit 6881e9a3d0b5be7d5e9daeed5185c2c8c0a4bbf12a7972fc89382479b09c3482)` + LLVM 23.1.7）置于 `target\release\lanc.exe`。
- `dist\package.ps1 -Full -SkipBuild -KeepStage -LlvmBin C:\Users\20823\llvm\bin -Commit 6881e9a3… -OutDir C:\tmp\f04-fix-out`：
  - bundled MSVC/UCRT/SDK libs：**464 files / 157.1 MB**（旧逻辑 436 files）；stage：**477 files**（um **454**、ucrt 6、**Uuid.Lib=1**；旧 449/426/6/0）。
  - full zip：**153,576,935 B；sha256 `c4582a3d84f985041dec3bbc0e71b371600f552dfb0784d651bbafc974f042b3`**（旧逻辑本地重建 149,973,096 B / `f85fe073…`；C+1 归档 full 146.3MB / `cc9a3e62…`）。
  - Inno（`ISCC /DAppVersion=0.1.0 /O C:\tmp\f04-fix-out dist\windows\inno.iss`，165s；**`/O` 覆盖输出目录，`dist/out` 未动**）：**91,177,324 B；sha256 `727173d5788e92a17083515e0eeb1663619e9f868605fef172713539a213075e`**。
  - `dist/out`（旧 `0c7224aa` pre-audit 本地集）保持原样；C/C+1 归档未动；`dist/stage` 为修复后的 full stage（477，本地忽略目录）。

## 4. clean-SDK link smoke（IR-27 缓解；新增 `dist/windows/clean-sdk-link-smoke.ps1`）

- 模拟 clean Win11 链接条件（在本机有系统 VS/SDK 时也能检出）：`PATH=C:\Windows\System32;C:\Windows;<pkg>\bin`；清 `MAN_HOME/MAN_LLVM/MAN_COMMIT/LIB/LIBPATH/INCLUDE`；把 `VCToolsInstallDir/VCINSTALLDIR/VSINSTALLDIR/WindowsSdkDir/WindowsSdkVersion/UniversalCRTSdkDir/UCRTVersion/VCToolsVersion` 指向不存在目录；`LIB`/`INCLUDE` 指不存在路径 → clang/lld-link 只剩包内 `lib\man\msvc\lib\x64\{msvc,ucrt,um,clang}`。
- 检查：包内 12 个核心 SDK release lib（`uuid.lib, dxguid.lib, dsound.lib, mfuuid.lib, wbemuuid.lib, wcmguid.lib, winscard.lib, hid.lib, gpmuuid.lib, vss_uuid.lib, taskschd.lib, amstrmid.lib`）+ `um` 计数 ≥440 + 必需库/私有 LLVM；clean-SDK 下 `lanc --version`（含 `-ExpectCommit`）、`doctor` 0/0、`lanc new hello`/`build`/`hello.exe` 运行；`-WithInstaller` 时静默安装 Inno（PATH 经 `MAN_INNO_ENV_KEY` 隔离测试键）→ 安装树同样 clean-SDK 链接 + 卸载零残留/PATH 恢复；`-Json` 出结果。
- **F2P（旧 C+1 full，`candidate-c1-6881e9a3\...full.zip`，sha `cc9a3e62…`）**：`clean-sdk-link-smoke -ExpectCommit 6881e9a3` → **FAIL（14/24）**：`full bundle: uuid.lib MISSING`、`dxguid.lib/dsound.lib/mfuuid.lib… MISSING`、`lanc build hello FAILED (exit=1) [REPRODUCED F-04 defect: lld-link could not open uuid.lib]`（`docs/l6/repair-482-clean-sdk-old-c1-fail-2026-12-23.json`；本机直接复现同样 `lld-link: error: could not open 'uuid.lib': no such file or directory`）。
- **修复包（full + Inno）**：`-WithInstaller` → **ALL PASS（54 检查；verdict PASS）**（`docs/l6/repair-482-clean-sdk-fixed-pass-2026-12-23.json`）：full bundle 12 核心 libs + um=454；clean-SDK：`--version`=commit E+LLVM 23.1.7、`doctor` 0/0、new/build/hello 运行 exit 0；安装器静默安装 OK；安装树 bundle/clean-SDK 同 PASS；卸载 exit 0、仅剩用户文件、PATH 恢复 `C:\Existing`；无测试残留（临时键/开始菜单/卸载项已清）。
- 新提取修复 full 的包审计：`install-verify-artifacts.ps1 -PackageDir <fresh> -ExpectCommit 6881e9a3 -Strict` → **exit 0、findings=[]**（`docs/l6/repair-482-f04-fix-package-audit-2026-12-23.json`）。

## 5. 交付物 / 供 Lead·verify clean Win11 复测

- 本机重建资产（**post-C+1 修复验证构建**；非 C/C+1/C+2 候选；manifest commit=E 与 lanc commit E 一致，package.ps1 为 post-E 修复）：`C:\Users\20823\Desktop\Man大文件\f04-fix-482\`：`man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`（153,576,935B / `c4582a3d…`）、`ManLang-Setup-0.1.0-x64.exe`（91,177,324B / `727173d5…`）、`SHA256SUMS`、`clean-sdk-link-smoke-{fixed,old-c1-fail}.json`、`package-audit-fixed.json`、`REBUILD-INFO.md`。
- **clean Win11 full/Inno `lanc build hello` 复测**：需 Lead/verify 在 Hyper-V Win11 VM 用上述（或 C+2 正式重建）资产执行；**修复 AI 未在 clean Win11 实跑**（不在本机环境/管理员权限）；本机 clean-SDK smoke 为代理验证。
- **C+2**：由 Lead 定（建议 C+2 = C+1 + 本 `dist/package.ps1` 修复 + 新 smoke；重打 full/Inno/9 项/Strict/审计/provenance/归档；C/C+1 归档保持）。修复 AI 不静默改候选、不自行开 C+2。

## 6. 验证汇总 / 边界（如实）

| 验证 | 结果 |
|---|---|
| 旧 C+1 full × clean-SDK smoke | **FAIL 14**（uuid.lib 等缺失；build hello `could not open 'uuid.lib'`） |
| 修复 full × clean-SDK smoke | **ALL PASS**（build hello/run 0；doctor 0/0） |
| 修复 full 包审计（fresh extract，-Strict，ExpectCommit E） | exit 0、findings=[] |
| 修复 Inno × 安装/clean-SDK build/卸载 | **ALL PASS**（54 检查；卸载仅剩用户文件；PATH 恢复） |
| `package.ps1` 必需库守卫 | 已加（full 缺 Uuid.Lib 等会构建期 throw；本轮未触发、由修复包实测满足） |

- 边界：本机 SDK 版本 10.0.26100.0（CI runner SDK 版本可能不同 → smoke 的 `-MinUmLibs`/核心列表可在 CI 调整；`um` 实际数量随 SDK 版本变化）；本机 clean-SDK 为**环境变量隐藏系统 SDK** 的代理（真实 clean Win11 需 Lead/verify）；重建用 C+1 lanc（E），**非 C+2**；未改 crates/CI/workflow；portable 无内置 libs（slim，不受影响）；升级/回滚/持久 clean Windows/Inno 内部待补；**Gate-L 未过、无发布、1.0 未完成**。

## 7. 待修清单同步

- **F-04/F-03/F-02 Windows 打包缺陷**：修复侧完成（482：根因/修复/守卫/clean-SDK smoke/F2P/重建 full+Inno/审计/交付）；**剩**：Lead 定 C+2 → 重打 9 项/Strict/审计/provenance/归档 → **clean Win11 full+Inno 复测**（Lead/verify）→ independent P8/verify 复审 → F-04/F-03 收口；升级/回滚/持久 clean Windows/Inno 内部待补。
- **IR-27**：clean-SDK link smoke/断言已落（脚本+构建期守卫）；待 independent 复核。

## 8. 主线 / 锁 / 清理

- 本轮在主线 B5-R23 门中期间只读准备/构建（未跑 cargo/check、未改共享文件、未提交）；提交等门后锁空闲（D91）；只 add 自己文件；不碰主线 WIP（`crates/l-borrow/src/check.rs` 等）。
- 临时：`C:\tmp\f04-*`、`clean-sdk-*` 日志在提交后清理；`Man大文件\f04-fix-482` 保留供复测；`Man大文件\candidate-C*`/`candidate-c1*` 未动；`dist/out` 未动；测试 HKCU 键/安装目录/开始菜单已清（实测 PATH 无 Man 条目）。
