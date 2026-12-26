# D180 便携 zip `install.ps1` 独立 verify（task-89；repair task-88 `0a999265` + 基线更正 `58256df1`）：独立复跑 **157/0、旧 F2P 58/99、install-smoke 25/0、install-snapshot 19/0、独立手工 5/5**；D180 行为/范围/证据/清理核对；**GAP-35 仍 OPEN**；不写已支持/已验收/已关闭 — 2026-12-26 19:0x

> 角色：verify-release（task-89；只写 `docs/l9.5/verify-install-d180-portable-*`；不改 dist/repair 证据；不抢门/锁；不代签/不发布/P0 不 waiver/L2）。对象：repair task-88 对 Windows 便携 zip `dist/windows/install.ps1` 的 D180「先卸载旧版→校验旧版本清空→再安装新版」改造 + 改写 `install-upgrade-smoke.ps1`。基线 `0cc293a6`（B8-R22 回填；parent of `0a999265`）；`58256df1` 为 repair 基线/证据更正。
> **结论（限定）**：本机 TEMP fixture 范围内，D180 代码与测试按 repair 报告独立复现通过（新代码 157/0；旧代码对照 58/99 预期 F2P；回归 25/0 + 19/0；独立手工 5/5）。**GAP-35 仍 OPEN**：仅本机 fixture；**非 clean VM（clean-env ENV_BLOCKED）**；**真实 portable zip 仍旧构建（12-22，未重打）**；**编辑器 Gate-E 未验**；停进程/硬杀/断电/磁盘满（仅注入式拷贝失败）/4h/4j OS 级未覆盖；**不写“已支持/已验收/已关闭”**；verify 不代签。

## 1. 范围与证据核对

- **`0a999265`（10 文件）**：`dist/windows/install.ps1`（+109/-14 行；D180 流程）、`dist/windows/install-upgrade-smoke.ps1`（改写）+ 8 个 repair 证据/报告文件；`58256df1`（2 文件）仅修 repair 报告/old-code summary 基线。
- **无** `crates/`、`.github/`、`scripts/`、`Cargo*`、B8/C+4/C+5/C+3/C+2/候选/其他源码改动（`0cc293a6..58256df1` 过滤为空）；`dist` 仅两脚本变更（当前工作区无 dist 改动；仅既有未跟踪 `dist/linux/__pycache__`）。
- **旧 `install.ps1` 不变**：git oid `13cd563da36e50905ddd714ff388c91e2b7b2a20058e167f06733ef64b2da3b5`（内容 sha256 `7a24b9f7…`；21,833 B）；`0b2b508c`=`0cc293a6`；自 `b1d569b8` 起 0 行变化；当前 blob `e6d728b0…`。
- **真实包未改**：`dist/out` portable zip 1.7MB / full zip 143MB / Setup.exe 85.6MB 均 **12-22**（D180 前）；12-26 无新 zip。
- repair 报告旧 blob 的 `13cd563d…` 为 **git 对象 id**（SHA-256 仓库），非内容 sha256 `7a24b9f7…`；两者指同一旧文件（已核）。repair 证据在 `verify-install-update-d180-portable-*`；本 verify 用 `verify-install-d180-portable-*`，未覆盖 repair 证据。

## 2. 独立复跑（自跑；日志在 `docs/l9.5/verify-install-d180-portable-2026-12-26/`）

| 测试 | 命令（本机 TEMP fixture；无 clean VM） | 结果 | 日志 |
|---|---|---|---|
| 新代码 D180 upgrade smoke | `powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install-upgrade-smoke.ps1 -EvidenceDir docs\l9.5\verify-install-d180-portable-2026-12-26\evidence` | **157 PASS / 0 FAIL（ALL PASS；rc0）** | `new-code.log.txt`、`evidence/summary.json`、`evidence/installer-invocations.log.txt` |
| 旧代码 F2P 对照 | `... -InstallSrc C:\tmp\old-install-d180-baseline.ps1`（旧 blob 精确提取） | **58 PASS / 99 FAIL（预期 F2P；rc1）**；旧默认拒绝更新、无 `-Update`、无 D180 标记/顺序、旧卸载残留不中止 | `old-code-contrast.log.txt` |
| 回归 `install-smoke.ps1` | `... -File dist\windows\install-smoke.ps1` | **25 PASS / 0 FAIL（rc0）** | `install-smoke.log.txt` |
| 额外回归 `install-snapshot.ps1` | `... -File dist\windows\install-snapshot.ps1` | **19 PASS / 0 FAIL（rc0）** | `install-snapshot.log.txt` |
| **独立手工 fixture**（自建 A/B 9.9.8/9.9.9、自建 root/scratch PATH 键；非 repair smoke） | 见 `independent-manual-summary.txt` | **5/5 场景通过** | `independent-manual.log.txt`、`independent-manual-summary.txt` |

- 手工独立场景：①装 A（`-ModifyPath`）+ 用户文件 + 外部工程；②**默认更新 A→B**（不传 `-Force`/`-ModifyPath`）：rc0，version=9.9.9，`manifest_count=1`，A-only 清、B-only 在，用户文件/工程保留，PATH 恰一次；③`-Update` fresh：rc1、无 manifest；④无 manifest 既有安装：rc1、不删 `bin\lanc`、无 manifest；⑤`-Uninstall`：rc0，manifest/lanc/noteB 清，用户文件/工程保留，PATH 条目移除；清理：HKCU scratch 不存在、TEMP base 已删。
- 计数与 repair 报告一致（157/0、25/0、19/0、58/99）；本次为独立重跑（自建证据目录/日志），非引用 repair 日志。

## 3. D180 行为核对（代码 + smoke 断言 + 独立手工）

1. **校验 incoming → 备份旧 → 旧 manifest 卸载 → 校验旧清空（manifest/bin/lanc/旧列文件/旧 PATH）→ 装新**：`install.ps1` 288–348 预检先于一切旧安装改动；350–452 备份/卸载/`Test-OldInstallCleared`/装新；标记计数：`backed up previous install`=7、`uninstalling the old version first`=7、`old install uninstalled and verified cleared`=6、`old install was not fully removed`=2、`previous install restored`=3；smoke `D180 marker/order`：backup/old_cleared/preserved/report/clear_before_report/report_before_installed。
2. **默认 / `-Update` / `-Force`**：默认已有合法旧版即更新；`-Update` 显式更新；`-Force` 同 D180 流（fresh 仍为普通安装）；`-Update` fresh 拒绝且无残留；smoke 覆盖默认更新、`-Update` 降级、`-Force`、默认降级。
3. **旧卸载失败/残留 → 恢复旧 + 中止**：smoke 4h（旧清单文件为非空目录）→ abort + 恢复 A、无 B；回滚恢复文件+旧 manifest+旧 PATH；`previous install restored`=3。
4. **新装失败回滚 + 清本次新增 PATH**：smoke 4i（旧卸载后 mid-copy 失败）→ 回滚 A；4j（旧无 PATH + 失败 `-ModifyPath` 更新）→ 不泄漏 PATH；回滚路径含删除本次新文件/新目录、恢复旧文件/PATH。
5. **`-ModifyPath` 跨更新保留**：未显式传时旧 manifest 用户 PATH 条目重建并写入新 manifest（`preserved previous -ModifyPath`=4；smoke PATH once/new manifest record）；显式 `-ModifyPath` 记录当前 bin；手工 A→B PATH 恰一次。
6. **无 manifest / 损坏拒绝**：smoke 4f（无 manifest 既有→拒绝、A 不动/无 B；`-Update` fresh 拒绝）、4g（损坏 manifest：卸载+更新拒绝、A 完整）；手工无 manifest：rc1、lanc 保留、无 manifest。
7. **用户文件/工程保留**：smoke update/downgrade 保留；手工用户文件+外部工程跨更新与卸载保留。
8. **单 manifest**：smoke 更新后单 manifest、A-only 不再列出、B-only 装入；手工 `manifest_count=1`。
9. **`-Uninstall` 不变**：`install.ps1` 264–275 卸载块未改（D180 diff 仅注释/旧错误行）；`install-smoke` 25/0（legacy 拒绝/手工指引）、`install-snapshot` 19/0；手工卸载通过。
10. **预检 fail-closed**：损坏/缺文件/非法 manifest/逃逸路径/非 PE → A 不动（smoke 各 8 检查）；旧代码对照 F2P 证明新 smoke 非只回归旧行为。
11. **清理**：repair smoke 与本次手工后 scratch HKCU 键不存在、无 `man-upgrade-backup-*`/indep 目录残留；未见本次运行孤儿进程（TEMP 中旧 `d61-inno-d180-*`/`is-*-uninstall.tmp` 非本次创建）。

## 4. 边界 / 未验证（GAP-35 仍 OPEN）

- **仅本机 TEMP fixtures**；**非 clean VM**（clean-env `ENV_BLOCKED`）；**真实 portable/full zip/Setup 未重打**（12-22 旧构建；D180 未进候选/发布）；**编辑器 Gate-E 未验**。
- 停进程/单实例锁未实现/未测；**硬杀/断电不自动回滚**（备份保留；F-02 既有边界）；磁盘满仅以注入式 mid-copy 失败覆盖；4h/4j 为 fixture 故障注入，非 OS 级崩溃/断电；4h 用「旧清单文件为非空目录」模拟残留/卸载失败。
- 无 manifest 残余不自动清理（拒绝 + 手工；是否加显式 force-clean/B04 自动清理待 Lead/verify 决策）；`-Update`/`-Force` 在无旧版时的语义（`-Update` 报错；`-Force` fresh 安装）已核对；`-ModifyPath` 仅在未显式传时保留旧选择。
- Inno/tar/deb/rpm 不在本 task 复核（task-62/81 证据；out of scope）；文档/残项矩阵同步待 Lead/docs；**不写已支持/已验收/已关闭**；不发布/P0 不 waiver/L2。
- 未改 dist 代码/repair 证据；未抢门/锁；未代签；未预判 v45/v46（B8 R22 已收口属 P32，不入本 task）。

## 5. 证据 / 待办

- 证据：`docs/l9.5/verify-install-d180-portable-2026-12-26.{md,json}` + `verify-install-d180-portable-2026-12-26/`（new-code/old-code-contrast/install-smoke/install-snapshot/independent-manual 日志与 summary、evidence/summary.json、与 installer-invocations.log）；raw `Man大文件\install-d180-portable-verify-2026-12-26\`（日志副本+SHA256SUMS）。
- 待办：Lead/docs 同步 GAP-35 残项矩阵（G4 便携 zip → 代码+本机 fixture 已验，真实 zip/clean VM 未验）与 14/19/15/manual 等；真实 portable 包 + 干净 Windows VM 验收；无 manifest 残余策略；编辑器 Gate-E/停进程/硬杀（另行）；**GAP-35 保持 OPEN**。
