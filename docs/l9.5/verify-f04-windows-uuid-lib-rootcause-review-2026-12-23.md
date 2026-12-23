# F-04 Windows clean VM 缺陷 `uuid.lib` 根因 / CI 未捕获复核（只读；verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 2026-12-23 11:3x 通报：clean Win11 LTSC Eval build 26100（Hyper-V Gen1 `Man-F04-Win11-BIOS`；本地管理员 man；离线 Ethernet disabled；C+1 E=`6881e9a3` 资产 hash 与归档一致）中 **full 与 Inno `lanc build hello` 均失败 `lld-link: error: could not open 'uuid.lib'`**；根因初判 `dist/package.ps1` 的 SDK lib 过滤器 `-notmatch 'd\.lib$'` 大小写不敏感误排 `Uuid.Lib`；CI clean-PATH 未捕获（推断 runner 仍带 VS/SDK LIB）。**要求：只读复核根因/CI 未捕获推断；不修代码（修复 AI 修 → 重打 → clean Win11 复测 → C+2 由 Lead 定）；不写 C+1 release-ready/F-04 通过；C+1 E 不静默改；C 归档/C+1 归档不动。**
> Lead 证据：`docs/l9.5/f04-windows-clean-vm-lead-2026-12-23.md`；`Man大文件\f04-windows\f04-win-tests.log`。本复核仅只读：`dist/package.ps1`、`dist/windows/inno-smoke.ps1`、`.github/workflows/{ci,release}.yml`、C+1/C full zip（`Man大文件\candidate-c1-6881e9a3` / `candidate-C-b1d569b8`）、本机 Windows SDK；未改任何代码/资产/CI。
> **11:4x P8 更新（independent `6d4ad299`）**：**IR-26 [P1]**（C/C+1 full/Inno 缺 uuid.lib + **28 个 d.lib 结尾 release lib** 被 `dist/package.ps1 -notmatch 'd\.lib$'` 误排；F-04 Windows 未通过；C+1 非 release-ready）；**IR-27 [P2]**（clean-PATH/CI 未检出；建议 clean-SDK link smoke 清 LIB/LIBPATH/VS + SDK release libs 完整性断言）；**IR-08/F-03 重开 OPEN**；**F-04 OPEN**；**F-01 保持 closed（元数据独立）**；**C+1 E 保留缺陷候选**；**C+2 计划 = C+1 + `package.ps1` 修复（无 B5/crates/CI；Lead 定）**。本复核独立确认 28 个（见 §5）；clean-SDK link smoke 已备 `scripts/verify-clean-sdk-link-smoke.ps1`（C+1/C inventory=FAIL；C+2 应 PASS）。

## 1. 结论（复核意见）

1. **根因确认（高置信）**：`dist/package.ps1` L238–251 对 SDK `ucrt` 与 `um` 两个目录统一套用 `Where-Object { $_.Name -notmatch 'd\.lib$' }`。PowerShell `-notmatch` **大小写不敏感** → 所有以 `d.lib` 结尾的**合法 SDK 导入库**被误当 debug 库排除。本机 SDK **10.0.26100.0** `um\x64` 共 **454** 个 lib，其中匹配 `d\.lib$` 的 **28** 个（含 `Uuid.Lib`/`uuid.lib`、`dxguid.lib`、`mfuuid.lib`、`ADSIid.Lib`、`amstrmid.lib`、`dsound.lib`、`fileextd.lib`、`FrameDyd.Lib`、`gpmuuid.lib`、`hid.lib`、`mbnapi_uuid.lib` 等；`Uuid.Lib` 存在=True）。
2. **产物实证**：C+1 full zip 与 C full zip 均：**libs=436**（`um` **426** + `ucrt` 6 + `msvc` 3 + `clang` 1）；**`uuid` lib 数=0**；`um` 426 = 454 − 28 → **恰好缺上述 28 个 `d.lib` 结尾库**（含 `uuid.lib`）。C+1 与 C 同一缺陷（`dist/package.ps1` 不在 repair 481 的 `dist/linux` 10 文件内；C/C+1 相同）。portable（slim）本就不带 SDK libs（预期；Lead 见 doctor 3 errors）。
3. **Inno 受影响**：Inno 由同一 full stage payload 构建（`package.ps1 -Full`），故同样缺 `uuid.lib`；与 Lead 实测 full+Inno 均失败一致。
4. **CI 未捕获推断 → 确认，且机制更具体**：
   - **CI `test (windows-latest)`**：`ci.yml` L230 `Portable package (Windows)` 仅 `./dist/package.ps1` 打包；L237 `Smoke (Windows)` 用的是 **workspace `target\debug\lanc.exe` + 系统 `clang`/lld**，**根本不使用打包后的 full zip**；runner 自带 VS/SDK，链接从系统 SDK 取 `uuid.lib`，故不触发。
   - **release `windows-full`**：虽解包 full zip 并跑 `lanc build hello`（step 10）与 `inno-smoke.ps1 -Full`（step 9），但该 job 在 **`windows-latest` runner** 上运行：只把 `PATH` 置为 `C:\Windows\System32;C:\Windows` 并移除 `MAN_LLVM`/`MAN_HOME`；**未隔离 VS/SDK 安装**（`LIB`/`INCLUDE` 等 env 未清除；bundled clang 在 Windows 上会经注册表/vswhere 自动发现已装 VS/SDK 并加入默认 `/LIBPATH`）→ `uuid.lib` 由 runner 系统 SDK 补齐，测试通过（C+1 release step 9/10 = success）。**"clean PATH" ≠ clean machine/clean VS-SDK**。
   - **无包内必需库断言**：打包/CI 未断言 full zip 必须含 `uuid.lib` 等 SDK 导入库；`doctor` 只查 LLVM/CRT 存在（不查 SDK lib 清单）。
   - 结论：**Lead 推断成立**（runner 仍带 VS/SDK）；补充：CI Windows smoke 甚至不走 full zip；release clean-PATH 也未屏蔽 VS/SDK 发现。**clean Win11（无 VS/SDK）才暴露**；属真实产品打包缺陷（非环境/非 C+1 独有、C 同样受影响）。
5. **影响/状态**：F-04 Windows 未通过；**F-03/F-04 保持 OPEN**；**C+1 E 受影响、不能当 release-ready**；**F-01 元数据结论不受影响（已签核 CLOSED_BY_REVIEW：C 历史无 SBOM/Inno 内部未读/self-consistency）**；修复 `package.ps1`→重打 full/Inno→clean Win11 复测→**C+2（Lead 定）**→9 项/Strict/审计/verify/independent；**C+1 E 不静默改；C 归档/C+1 归档不动**；B5 不入 C+1；不写通过。

## 2. 证据（只读）

| 项 | 观测 |
|---|---|
| `dist/package.ps1` L246（C+1 worktree 与 main 相同） | `Get-ChildItem $src -File -Filter '*.lib' \| Where-Object { $_.Name -notmatch 'd\.lib$' }`（`ucrt`、`um` 共用；L241 `@(@('ucrt','ucrt'), @('um','um'))`） |
| 本机 Windows SDK 10.0.26100.0 `um\x64` | libs=**454**；匹配 `d\.lib$` = **28**（含 `Uuid.Lib`；`Uuid.Lib present=True`、`uuid.lib present=True`） |
| C+1 full zip | entries 449；libs 436（um 426/ucrt 6/msvc 3/clang 1）；uuid=**0**；无 `lib/man/msvc/lib/x64/um/{uuid,Uuid}.lib`，亦无 `dxguid.lib`/`mfuuid.lib` 等 28 项 |
| C full zip | entries 449；libs 436；uuid=**0**（同 C+1；C 同缺陷） |
| `dist/package.ps1` msvc/ucrt | msvc 仅显式复制 `libcmt/libvcruntime/oldnames`（L233）；`um` 本无需 debug 过滤；`ucrt` 才可能有 debug 变体（`ucrtd.lib`/`libucrtd.lib` 等） |
| `ci.yml` Windows | L230 Portable package=仅 `./dist/package.ps1`；L237 Smoke=workspace `target\debug\lanc.exe` + `Get-Command clang` → `lanc new/run`（非 full zip；runner VS/SDK） |
| `release.yml` windows-full | step 9 `inno-smoke.ps1 -Full`；step 10 解包 full zip，`PATH=C:\Windows\System32;C:\Windows`，移除 `MAN_LLVM`/`MAN_HOME`，跑 `new/check/build/run hello`；**未清 LIB/INCLUDE/未屏蔽 VS/SDK**；C+1 release 两者 success（被掩盖） |
| Lead clean Win11 实测 | full/Inno `lanc build hello` → `lld-link: error: could not open 'uuid.lib'`；`--version`/doctor/new/--check/Inno 安装卸载零残留/离线等通过；portable doctor 3 errors（slim 预期） |

## 3. 修复/验证建议（供 Lead/修复 AI；verify 不修代码、不写通过）

1. **过滤器**：不要把 `d\.lib$` 过滤套到 SDK `um`（导入库）；只对 `ucrt`（及 msvc 若需要）排除 debug 变体，或改用显式 debug 名单（`libcmtd|libvcruntimed|oldnamesd|ucrtd|libucrtd|...`）；修复后 full zip 应含 `um` 全部 454 libs（至少 `uuid.lib`/`Uuid.Lib`、`dxguid.lib`、`mfuuid.lib`、`kernel32.lib`、`user32.lib`、`advapi32.lib` 等），libs 总数预期 464（454+6+3+1；ucrt 若排除 debug 变体则相应减少）。
2. **打包不变量**：在 `package.ps1`/CI 增加断言：full zip 必须含必需 SDK 导入库清单（至少 `uuid.lib`）+ `um` 计数下限；缺即失败。
3. **真 clean 验收**：release 的 "clean PATH" 须升级为**无 VS/SDK 环境**（clean Windows VM 或屏蔽 VS/SDK 发现并验证 `clang -v` 仅用 bundled 路径；或 CI 用无 VS 的 Windows runner/容器）；把 Lead 的 clean Win11 full/Inno `lanc build hello` 纳入 C+2 验收。另可加负例断言（删/隐藏系统 SDK 时仍能链接）。
4. **C+2 流程**：修复 → 重打 full/Inno（`Uuid.Lib` 包含）→ clean Win11 复测（full/Inno/portable；安装/升级/回滚/卸载/离线；hello build/run）→ C+2 9 项/Strict/审计/verify/independent（Lead 定）；**C+1 E 不改**；C 归档/C+1 归档保留；F-04/F-03 保持 OPEN 直至复核。

## 5. P8 / IR-26 / IR-27 独立确认 + 28-lib 名单 + clean-SDK link smoke 准备（11:4x 更新）

- **独立确认**：independent P8 `6d4ad299` 的 IR-26 与我方复核一致：**28 个 `d.lib` 结尾 release/SDK 导入库**被 `dist/package.ps1` L246 `-notmatch 'd\.lib$'` 误排；F-04 Windows 未通过；C+1 非 release-ready；**IR-27** 指出 clean-PATH/CI 未检出，并建议 clean-SDK link smoke 清 `LIB`/`LIBPATH`/VS + SDK release libs 完整性断言。**F-03/IR-08 重开 OPEN**；**F-01 保持 CLOSED_BY_REVIEW（元数据独立）**；**C+1 E 保留缺陷候选**；**C+2 计划=C+1+`package.ps1` 修复（无 B5/crates/CI）**。
- **28 个被误排库（本机 SDK 10.0.26100.0 `um\x64`；454−28=426，与 C+1/C full zip `um=426` 精确吻合）**：
  `ADSIid.Lib, amstrmid.lib, d3dcsxd.lib, dmprocessxmlfiltered.lib, dsound.lib, dxguid.lib, fileextd.lib, FrameDyd.Lib, gpmuuid.lib, hid.lib, mbnapi_uuid.lib, mfuuid.lib, muiload.lib, PhotoAcquireUID.lib, Svcguid.Lib, t2embed.lib, taskschd.lib, TranscodeImageUID.lib, Uuid.Lib, vds_uuid.lib, vss_uuid.lib, wbemuuid.lib, wcmguid.lib, WiaGuid.Lib, winscard.lib, wmcodecdspuuid.lib, wsbapp_uuid.Lib, wuguid.lib`
  → 不只 `uuid.lib`：`dxguid.lib`/`mfuuid.lib`/`ADSIid.Lib`/`taskschd.lib`/`winscard.lib` 等 COM/GUID/任务计划/智能卡等常见链接库均缺失；影响面超出 hello。
- **clean-SDK link smoke / 完整性断言（已实现，verify 范围，供 C+2/CI；不改 dist/CI 本身）**：**`scripts/verify-clean-sdk-link-smoke.ps1`**
  - `-InventoryOnly`：不解包，断言 full zip SDK lib 清单：必需库（`uuid.lib, dxguid.lib, mfuuid.lib, ADSIid.Lib, amstrmid.lib, dsound.lib, hid.lib, taskschd.lib, kernel32.lib, user32.lib, advapi32.lib, gdi32.lib, shell32.lib, ole32.lib, ws2_32.lib, bcrypt.lib, libcmt.lib, libvcruntime.lib, oldnames.lib, libucrt.lib, ucrt.lib, clang_rt.builtins-x86_64.lib`）+ `um` 计数下限（默认 454）+ manifest commit/kind/llvm。
  - `-RunHello`（clean VM/runner；清 `LIB/INCLUDE/LIBPATH/VCINSTALLDIR/VCToolsInstallDir/WindowsSdkDir/WindowsSdkVerBinPath/UniversalCRTSdkDir`；PATH 仅 System32/Windows；`MAN_LLVM/MAN_HOME` 移除）：`--version`/`doctor`/`new`/`--check`/`build`/`run hello`；`-RequireCleanSdk` 在宿主带 VS/SDK 时 warning（**真正 clean 证明须无 VS/SDK 的 clean Windows VM/runner**）。
  - **实测（本机 11:4x；只读）**：C+1 full zip → `um=426 (min 454) uuid=0`；FAIL：um 426<454；missing required `uuid.lib, dxguid.lib, mfuuid.lib, ADSIid.Lib, amstrmid.lib, dsound.lib, hid.lib, taskschd.lib`（`verify-f04-windows-uuid-lib-c1-inventory-2026-12-23.json`）。C full zip 同样 FAIL（`...-c-inventory...json`）。**C+2 修复后此脚本应 PASS（um=454；uuid≥1；required 0 missing）**，并在 clean Win11 上 `-RunHello -RequireCleanSdk` 通过。
  - **CI/release 建议（IR-27；不在本线写 CI）**：① 打包后立即跑 `-InventoryOnly`（或等价断言写进 `package.ps1`/CI；拦截过滤器误排/SDK lib 缺失）；② release 的 full/Inno "clean PATH" 升级为**清 env + 无 VS/SDK 发现**（clean VM/runner，或脚本输出证明 clang 只搜索 bundled 目录）；③ clean Win11 的 full/Inno `--version`/doctor/new/--check/build/run/安装-升级-回滚-卸载-离线纳入 C+2 验收（Lead/用户）。
- **C+2 复审准备**：修复重打后按 V-481（9 项/Strict/`-AuditLinuxInternals`/audit-packages/WSL rpm/归档/provenance/CI+release 快照）+ 本 review + `verify-clean-sdk-link-smoke.ps1`（inventory + clean Win11 hello）+ clean Win11 full/Inno/portable/升级回滚/离线证据；C+1 E 不移动；C/C+1 归档保留；B5 不入；F-01 元数据 closed 不受影响；F-03/IR-08/F-04 待复核后由 Lead/independent 决定。

## 4. 边界

只读复核；未改 `dist/package.ps1`/CI/资产/归档/C+1/C；未在 Windows runner 实测（推断基于 workflow 文本与包内 inventory；clean Win11 事实引用 Lead 证据）；C+1 不 write-ready；F-01 已签核不受影响；F-04/F-03/F-02/H3/29 FI/P0 OPEN；不写通过；C 与 C+1 分开；B5 不入 C+1。
