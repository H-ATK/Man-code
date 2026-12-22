# 待修专项第 468 轮（修复 AI 新窗口 463–502 第 6 轮）：F-02 第二片 —— Inno 升级/降级/回滚：`[InstallDelete]` 清理旧载荷 + `inno-upgrade-smoke.ps1`（2026-12-22）

> 修复 AI 新窗口（463–502）第 6 轮；项目 **468**；goal 轮次头 6/40。
> 来源：待修 **F-02（余项）**：Inno 升级/降级/回滚 smoke（首期 MISSING `REL-04`；FI-B02/B03/B10/D04）。
> 范围：`dist/windows/inno.iss`（新增 `[InstallDelete]`）、新增 `dist/windows/inno-upgrade-smoke.ps1`、新增 `docs/l7/release-fault-injection-smoke-inno.md`；**不碰语言核心/CI/主线 WIP**；真实 stage 备份/还原（finally）。

## 1. 发现的问题（旧 `inno.iss`；旧代码实测）

- Inno 原地升级**不运行旧版卸载器**；`inno.iss` 无升级清理 → **旧版独有文件残留**：升级 A→B 后 `targets/A-only.txt` 残留；回滚 B→A 后 `targets/B-only.txt` 残留。
- 残留被 `[Code]` 的 `manifest-helper.ps1`（安装后扫描 `{app}` 写 `install-manifest.json`）计入产品文件 → **混合版本 + manifest 污染**（FI-B02/B03/B10 的「旧载荷清理/不混合版本」缺口）。
- 旧代码实测（旧 iss × 新 smoke）：`exit 1`，4 个 FAIL：`after upgrade: stale targets/A-only.txt left behind`、`after upgrade: install-manifest still lists stale targets/A-only.txt`、`after rollback: stale targets/B-only.txt left behind`、`after rollback: install-manifest still lists stale targets/B-only.txt`。

## 2. 修（`dist/windows/inno.iss`：新增 `[InstallDelete]`）

- 安装/升级/回滚开始（`[Files]` 前）清理**产品托管载荷与包根文件**：
  - `filesandordirs`：`{app}\bin`、`{app}\targets`、`{app}\lib\man`；`dirifempty`：`{app}\lib`；
  - `files`：`README.md`、`mans.toml`、`mans.lock`、`LICENSE`、`manifest.json`、`sbom.spdx.json`、`manifest-helper.ps1`、`install-manifest.json`（均由 `[Files]`/`[Code]` 重建）。
- **不动用户文件**（`{app}` 下未知文件保留）、不动 PATH/开始菜单/卸载项（既有逻辑）；其它不变。

## 3. 新 smoke：`dist/windows/inno-upgrade-smoke.ps1`

- 用 `inno.iss` + 夹具 stage A(0.1.0)/B(0.1.1)（`MZ` lanc、嵌套 `lib/man/llvm/bin/fake-llvm.txt`、`targets/A-only.txt`/`targets/B-only.txt`）ISCC 编译两个安装器（真实 `dist\stage` 备份、finally 还原；`-InnoIss` 可换 iss 做旧代码对照）；隔离 prefix + `MAN_INNO_ENV_KEY` 测试 PATH 键。
- 流程：装 A → 升级 A→B（`-Force` 语义由 Inno 覆盖）→ 回滚 B→A → 卸载；断言版本/文件/嵌套载荷/旧文件清理/install-manifest 无 stale 且嵌套 hash 当前/PATH 恰一次/卸载项显示版本/用户文件与外部工程保留/卸载后 residue=0 产品文件（仅用户文件保留）/PATH 精确恢复/真实用户 PATH 未动。

## 4. 验证（本机 ISCC 6.7.3；`powershell` 5.1；`C:\tmp` 隔离）

| 运行 | 结果 |
|---|---|
| 新 `inno.iss` × `inno-upgrade-smoke.ps1` | **ALL PASS**（两安装器编译成功；升级/回滚清理、manifest 无 stale、卸载零残留、数据保留、PATH 恢复全 PASS） |
| 新 `inno.iss` × 既有 `inno-smoke.ps1`（slim；正常装/卸） | **ALL PASS**（回归不破坏既有 D61 验收） |
| **旧 `inno.iss`（`HEAD`）× 新 upgrade smoke** | **FAILED（exit 1）**：升级/回滚残留 + manifest 列 stale（4 FAIL，见 §1）→ 真实修复证据 |

> 边界：夹具安装器非真实 full 载荷；`inno-smoke -Full`（真实 static-CRT lanc + LLVM stage）未重跑；clean VM 未跑；真实候选重建/审计属 F-03/F-06。本地 `dist/out`：smoke 用夹具建过 0.1.1 安装器（已删）；0.1.0 被随后 `inno-smoke` 用当前（旧）stage 重建为 slim 安装器——`dist/out` 仍非候选资产（F-03）。

## 5. 待修清单同步

- **F-02 保留余项**：D61/Windows 安装器片 + Inno 升级/回滚片已落；**剩**：断电/中断/磁盘不足/权限/只读目录、卸载器损坏、`install-manifest.json` 损坏、离线、Linux deb/rpm/tar 升级/降级/回滚、clean VM（F-04/环境）。
- F-03/F-04/F-05 余项、临时目录、§18.8、DAP 长期不动。

## 6. 主线 / 发布 / 计数（2026-12-22 18:1x）

- 主线 B4-R5 进行中（以 HANDOFF/台账为准）；**Gate-L 未过、无发布、1.0 未完成**。
- 计数：本轮只改发布线 Inno 脚本/夹具/文档 → 测试数不变（以 `manifest` 为准）。
- 锁：smoke 只写 `%TEMP%` + HKCU 测试键（自清理）；提交按 owner 校验取/放；未触碰主线/并行 WIP。
