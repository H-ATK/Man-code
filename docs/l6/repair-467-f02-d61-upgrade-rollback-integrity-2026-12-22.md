# 待修专项第 467 轮（修复 AI 新窗口 463–502 第 5 轮）：F-02 第一片 —— D61 安装器包完整性 fail-closed + manifest 驱动复制 + 升级/降级/回滚/故障注入 smoke（2026-12-22）

> 修复 AI 新窗口（463–502）第 5 轮；项目 **467**；goal 轮次头 5/40。
> 来源：待修 **F-02 发布/安装 smoke 缺口**（升级/降级/回滚/离线/Inno 升级/P0 故障注入 smoke（首期标 MISSING `REL-04`/`REL-07`）；以脚本/清单+可复现证据补齐；破坏性用例只在隔离环境；先写计划/夹具）。
> 范围：`dist/windows/install.ps1`（D61 安装器加固）、新增 `dist/windows/install-upgrade-smoke.ps1`、夹具更新 `dist/windows/install-smoke.ps1` / `install-snapshot.ps1`、新增 `docs/l7/release-fault-injection-smoke-d61.md`；**不碰语言核心/CI/Inno/Linux 安装器/主线 WIP**。

## 1. 发现的两个真实缺口（旧 `install.ps1`；旧代码实测）

1. **包完整性 fail-open**：旧安装器只检查 `bin\lanc.exe`、`manifest.json` 存在，不解析/不校验 sha256/不校验 PE；且 `-Force` 先删旧安装再复制新包。→ 坏包（hash 不符/非 PE/非法 manifest/缺件/路径逃逸）会被接受并**覆盖掉可用的旧安装**（旧代码实测：坏包 exit 0、既有 v9.9.8 被换成 v9.9.7、README/lanc 被替换）→ 「无法启动/无法回滚」风险。
2. **硬编码复制清单漏装**：只复制 `bin\lanc.exe` + README/mans.toml/manifest/LICENSE/sbom（+targets）；**manifest 列出的 `mans.lock`、`lib/man/llvm/**`（full 自包含载荷）、MSVC sysroot、嵌套文件全部漏装** → full 便携包经 D61 安装器安装后缺 LLVM/与 manifest 不一致（旧代码实测：4 个 manifest 列出文件缺失）。

## 2. 修（`dist/windows/install.ps1`）

- **preflight（fail-closed；在触碰既有安装前）**：manifest 可解析；`product=='man-lang'`；`version` 非空；`files` 非空；逐项：path 非空、非绝对且不逃逸包目录（`GetFullPath`+前缀校验）、文件存在、`sha256` 64-hex 且与实际一致；`bin/lanc.exe` 必须列出且文件头为 PE `MZ`；任一失败 → exit 1 且**不动既有安装**。
- **manifest 驱动复制**：按校验后的 `files` 逐项复制（含嵌套 `lib/man/...`、`mans.lock` 等）；`manifest.json` 自身最后复制；`targets/` 兜底只补未安装文件（旧布局）。
- 保留 D61 既有行为（install-manifest、`-Force` 清旧清单、`-Uninstall` 只删清单内、PATH 精确增删、重复卸载 no-op、不跟随 reparse point）；把 `$sep`/`installedDest` 抽为共用，避免 `\` 硬编码。
- 夹具同步升级为**合法 manifest 包**（`bin\lanc.exe` 带 `MZ`、`product/version/files+sha256`）：`install-smoke.ps1`、`install-snapshot.ps1`（既有断言不变）。

## 3. 新 smoke：`dist/windows/install-upgrade-smoke.ps1`（隔离 prefix + HKCU  scratch PATH 键）

覆盖：① 新装 A（9.9.8）manifest 版本/全部列出文件 hash/嵌套载荷/PATH 一次；② 升级 A→B（`-Force`）：版本与嵌套载荷替换、A-only 清理、B-only 装入、hash 全对、PATH 不重复、**用户文件（prefix 内）与外部工程保留**；③ 降级/回滚 B→A（`-Force`）：回到 9.9.8、B-only 清、A-only 回、hash 全对、数据保留；④ 故障注入 6 例（载荷篡改/non-PE/非法 manifest/缺件/路径逃逸/既有安装未 `-Force`）均须 exit≠0 且**既有 A 原样**（版本/README/lanc/嵌套载荷/A-only/hash/PATH 全查）；⑤ 回滚后卸载：清单内文件（含嵌套/manifest/install-manifest）删除、用户文件与工程保留、PATH 精确恢复；⑥ 恢复：卸载后重装 A 可用、再卸 PATH 恢复、第三次 `nothing to uninstall`。证据表见 `docs/l7/release-fault-injection-smoke-d61.md`。

## 4. 验证（本机 `powershell` 5.1；`C:\tmp` 隔离；不触碰真实用户 PATH）

| 运行 | 结果 |
|---|---|
| 新安装器 × `install-upgrade-smoke.ps1` | **ALL PASS**（exit 0） |
| 新安装器 × `install-smoke.ps1`（既有 D61 验收；夹具已升级） | **ALL PASS**（exit 0） |
| 新安装器 × `install-snapshot.ps1`（零残留快照） | **ALL PASS**（exit 0） |
| **旧安装器（`HEAD:dist/windows/install.ps1`）× 新 upgrade smoke** | **FAILED（exit 1）**：嵌套载荷/manifest 4 文件缺失；**损坏包被接受（exit 0）→ 既有 v9.9.8 被覆盖为坏包 v9.9.7**；升级/回滚后 B-only/A-only/嵌套载荷均错 |

> 边界（如实）：smoke 用夹具包（非真实 full 载荷）；真实 full 包重建/校验属 F-03；**Inno 安装器走 `inno.iss`（独立实现，本轮未改、其升级/回滚未验）**；Linux deb/rpm/tar、离线、断电/磁盘不足/权限、卸载器/manifest 损坏、clean VM 均未做（见下）。

## 5. 待修清单同步

- **F-02 保留为余项**（不虚报完成）：D61/Windows 安装器片已落（preflight fail-closed + manifest 驱动复制 + 升级/降级/回滚/故障注入 smoke，旧代码对照 FAILED）；**剩**：Inno 升级/降级/回滚、离线、Linux deb/rpm/tar 升级/回滚、断电/磁盘不足/权限/只读目录、卸载器损坏、install-manifest 损坏、clean VM（F-04/环境）。
- F-03/F-04/F-05（CI 挂接余项）、临时目录卫生、§18.8、DAP 长期不动。

## 6. 主线 / 发布 / 计数（2026-12-22 18:1x）

- 主线 B4-R5 进行中（以 HANDOFF/台账为准）；**Gate-L 未过、无发布、1.0 未完成**。
- 计数：本轮只改发布线安装器/测试夹具/文档 → 测试数不变（以 `manifest` 为准；`dap` 107 等不变）。
- 锁：本机 smoke 只写 `%TEMP%` 与 `HKCU:\Software\ManLangD61*` 测试键（自清理）；提交按 owner 校验取/放自己的锁；未触碰主线/并行 WIP。
