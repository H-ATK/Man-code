# C+2 候选复审计划（verify-release 准备；待 Lead 定 C+2/修复 482 提交后执行；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。触发：Lead 11:3x–11:4x：F-04 Windows clean Win11 发现 **IR-26 [P1]**（C/C+1 full/Inno 缺 `uuid.lib` + 28 个 `d.lib` 结尾 SDK lib 被 `dist/package.ps1 -notmatch 'd\.lib$'` 误排）与 **IR-27 [P2]**（clean-PATH/CI 未检出）；**F-03/IR-08 重开 OPEN**；**F-04 OPEN**；**C+1 非 release-ready**（E=6881e9a3 保留缺陷候选、不移动）；**C+2 计划 = C+1 + `package.ps1` 修复（无 B5/crates/CI；Lead 定）**；修复 AI 已领修（repair 482；WIP 只读预审见 P5/消息：um 全保留 454 + ucrt debug 2；预期 full libs=464）。
> 本文件为**复审准备/清单**，不代表 C+2 存在或通过；所有状态以实际 C+2 提交/构建/证据为准；**不写 C+1 release-ready/F-04 通过**；C+1 E 不移动；C/C+1 归档保留；B5 不入 C+2。

## 1. C+2 身份/范围核对（只读；进入审计前）

- **预期**：C+2 = C+1（E=`6881e9a3`；源 F=`1f0e715c`；base C=`b1d569b8`）+ `dist/package.ps1` 修复（repair 482）；**无 B5/crates/CI**；`dist/linux` 与 C+1 相同（除非 Lead 另定）；manifest/EV/counts/docs 更新；**候选/发布标识与源 commit 以 Lead 最终口径为准**（沿用「源/打包 commit 与发布标识分离」约定则按 C+1 口径核对）。
- **diff 核对**：`C+1..C+2` 预期仅 `dist/package.ps1`（+ manifest/EV/counts/docs，Lead 定）；`crates/`、`Cargo.toml/lock`、`.github/`、`scripts/check.ps1` = 0 差异；B5 代表 commit 非 C+2 祖先；`dist/linux` C+1=C+2；C 归档/C+1 归档不动；C 与 C+1 与 C+2 分开、不回填。
- **修复检查（只读）**：`package.ps1`：`$debugOnly` 不含 um 合法库；`um` 全部 454 复制（含 `Uuid.Lib`/`dxguid.lib`/`mfuuid.lib`/`ADSIid.Lib`/`taskschd.lib`/`winscard.lib` 等 28 项）；ucrt debug 变体处理；requiredLibs/计数 guard；`$isWindowsHost` 生效；无 B5/无关改动。

## 1.1 fix-482 预验证（已提交 `f56194ea`；**非候选**；read-only 观察 12:0x）

- **repair 482 提交 `f56194ea`**（fix(dist)；距 C+1 后）：`dist/package.ps1` 修（debugOnly=`ucrtd.lib/libucrtd.lib`；um 全量 454；requiredLibs 守卫 6 项；`$isWindowsHost` ✓）；新增 `dist/windows/clean-sdk-link-smoke.ps1`（修复方自备 clean-SDK smoke；F2P 旧 C+1 full FAIL 14/24）与 repair-482 证据/文档/待修；**重建（post-C+1 验证构建；lanc=E=6881e9a3；非候选；未改 C/C+1）**：bundled libs 464 files/157.1MB；stage 477（um 454/ucrt 6/uuid 1）；full `153,576,935B` sha256 `c4582a3d84f985041dec3bbc0e71b371600f552dfb0784d651bbafc974f042b3`；Inno `91,177,324B`；`-PackageDir -Strict -ExpectCommit 6881e9a3` findings=[]；`Man大文件\f04-fix-482\`。
- **verify 独立 inventory 预验证**（`scripts/verify-clean-sdk-link-smoke.ps1 -InventoryOnly`；`verify-f04-windows-uuid-lib-fix482-inventory-2026-12-23.json`）：**fix-482 重建 full zip → PASS**：entries 477；libs 464；**um 454**；ucrt 6；msvc 3；clang 1；**uuid=9**（Uuid.Lib/mfuuid/gpmuuid/...）；required 0 missing；manifest kind=portable-zip-full/commit=E/llvm=23.1.7/crt=bundled。当前 C+1/C full → FAIL（um 426<454；missing 8 项）保持不变（对照）。
- **注意（C+2 审计项）**：① 重建 full 的 manifest.commit 仍=E（lanc=E；非候选）——**C+2 必须用 C+2 标识重打**；② zip 条目分隔符：Python 读原始均为 `/`，但 .NET/PowerShell 读修复重建 zip 的 `FullName` 返回 `\`（C+1 发布 zip 为 `/`）→ 已把 inventory 脚本归一化；C+2 审计需确认 manifest/doctor/解包行为一致（Windows 解包无影响；如 C+2 release zip 由 runner 生成通常为 `/`）；③ 修复 WIP 未加 `ucrtd.osmode*`（debug osmode 仍含，旧 zip 同；非阻断）与更多 required（如 dxguid/mfuuid/kernel32；建议，非阻断）；④ **clean Win11 实测仍必需**（修复方未在 clean Win11 实跑；本机 clean-SDK 为 env 代理）；⑤ C+2 组成/分支/标识由 Lead 定（若含 `dist/windows/clean-sdk-link-smoke.ps1` + docs/evidence，diff 范围按 Lead 定核对；仍须无 B5/crates/CI）。
- **C+2 复审前不写通过**；F-04/F-03/IR-08/IR-26/IR-27 保持 OPEN 直至 clean Win11 + V-481 + independent P8 复核。

## 1.2 verify clean-SDK smoke（本线；12:5x 已备并预验；env 代理；非 clean Win11）

- `scripts/verify-clean-sdk-link-smoke.ps1` 已增强：`-RequireAll28`（28 个 d.lib 结尾 release lib 逐项断言）+ `<b>um≥454 / required 0 missing / uuid≥1</b>`；`-RunHello` 将 `LIB/INCLUDE/LIBPATH/VC*/WindowsSdk*/UniversalCRTSdk*` 置为不存在目录 `C:\__no_sdk__`、PATH 仅 System32/Windows、移除 MAN_LLVM/MAN_HOME（与 repair-482 clean-sdk smoke 同法；**env 代理**；真 clean 证明仍以 clean Win11 为准，`-RequireCleanSdk` 会 warning）。
- **预验（fix-482 重建 full `c4582a3d…`，非候选）**：`-InventoryOnly -RequireAll28` → **PASS**（um=454、libs=464、uuid=9、28/28、required 0 missing）；`-RunHello -RequireAll28` → **PASS**（hello build+run；`verify-f04-windows-clean-sdk-fix482-2026-12-23.json`）。
- **F2P（C+1 full `cc9a3e62…`）**：`-InventoryOnly -RequireAll28` → **FAIL**（um 426<454；required 8 missing；28/28 missing；`verify-f04-windows-clean-sdk-c1-fail-2026-12-23.json`）；`-RunHello -RequireAll28` → **FAIL**（`clang 失败`；uuid.lib 缺失）。
- **C+2 待做**：C+2 full zip 到归档后跑 `-InventoryOnly -RequireAll28`（应 PASS：um=454/libs=464/uuid≥1/28/28）、`-RunHello -RequireAll28`（host env 代理；clean Win11 由 Lead 做 `-RunHello -RequireCleanSdk`/full+Inno hello）；Inno 内部/安装树由 clean Win11 与 repair smoke `-RequireAll28` 覆盖。
- 证据保存：`verify-f04-windows-clean-sdk-fix482-2026-12-23.json`、`verify-f04-windows-clean-sdk-c1-fail-2026-12-23.json`。

## 2. C+2 发布/归档后审计（与 C+1 V-481 同口径 + Windows 修复项）

1. **release**：candidate-c2 分支 @C+2 release（workflow_dispatch；FIFO；`completed/success`；jobs linux-full + windows-full）；release/run/CI 快照；provenance commit=标识、sums_ok、audit findings=0、is_signed/is_release=false。
2. **归档**：`Man大文件\candidate-c2-<id>`（9 项 + ARCHIVE-SHA256/README + 日志）；sha=provenance=sums；C/C+1 归档不动。
3. **V-481 全 9 项**：`install-verify-artifacts -Strict -AuditLinuxInternals -ExpectCommit <C+2 id>`；`audit-packages.py`（tar/deb；rpm limitation→WSL）；WSL `verify-linux-rpm-wsl.sh <rpm> <C+2 id>`（无 allow；23 PASS 级）；Windows zip 内部（manifest commit/kind；SBOM；LICENSE）；Inno 内部未读限制如实；C+1 Linux SBOM 修复保持。
4. **Windows uuid 修复（核心新增；IR-26）**：
   - `scripts/verify-clean-sdk-link-smoke.ps1 -InventoryOnly -MinUmLibs 454`（**应 PASS**：um=454；libs=464；uuid≥1；required 0 missing；manifest commit/kind/llvm 正确）；与 C+1/C FAIL 记录对比（`verify-f04-windows-uuid-lib-{c1,c}-inventory-2026-12-23.json`）。
   - full zip 清单核对：`um` 454（含 28 个 d.lib 结尾库 + Uuid.Lib）；ucrt/msvc/clang 计数；`uuid.lib` 存在；无过滤器回归。
   - Inno 由同 payload 构建 → 内部含 `uuid.lib`（无法直接读内部时以 stage/manifest/构建日志+clean Win11 实测为准）。
   - **clean Win11 复测（Lead/用户；证据引用+复审）**：full/Inno `lanc build hello` → 成功（不再 `could not open 'uuid.lib'`）；`--version`=C+2+LLVM 23.1.7；doctor 0/0；new/--check/build/run；Inno 静默安装/卸载/零残留；portable slim 预期（doctor 3 errors/slim）；离线；升级/回滚（如做）；证据文件（Lead）+ 我方复审。
   - **CI/clean-PATH（IR-27）**：C+2 CI/release 是否加 inventory 断言/clean-SDK smoke（Lead/主线定；不在本线写 CI）；若仅 runner clean-PATH，需注明仍非无 VS/SDK 证明，以 clean Win11 为准。
5. **counts/manifest/EV/readiness**：C+2 counts 实测（不抄 C/C+1/B5）；manifest 源约定；EV（candidate/source；ok/stale/missing/drift；tree-equiv 仍在则注）；readiness 后审：**REL-02 视 clean Win11/修复结果**（若 Windows full/Inno hello 通过 + 9 项/审计通过 → REL-02 可回 EVIDENCE_PRESENT；F-04/F-03/IR-08/IR-26/IR-27 由 Lead/independent 复核）；F-01 保持 CLOSED_BY_REVIEW（元数据）；不写通过。
6. **独立复核**：交 independent P8/后续增量；verify 不自行关闭 F-03/F-04/IR-26/IR-27。

## 3. 停止/上报条件

- C+2 未提交/未重打前：**不启动** C+2 审计；C+1 状态保持「缺陷候选/非 release-ready」；C+1 clean Linux VM（59/0）与 Fedora（C；28/0）证据有效但不改变 F-04/F-03 OPEN。
- 若 clean Win11 仍失败或 inventory 未过 → 立即报 Lead（附 zip inventory/命令输出），不写通过。
- 边界：只读审计 + 归档/证据提交 main（只 add 本线）；不改 dist/CI/核心；C+1/E/C/C+1 归档不移动；B5 不入 C+2；无管理员/UAC/提权；WSL 非 clean OS；VM 标 VM；不写 C+1 release-ready/F-04 通过。
