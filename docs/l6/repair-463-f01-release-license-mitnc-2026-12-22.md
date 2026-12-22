# 待修专项第 463 轮（修复 AI 新窗口 463–502 第 1 轮）：F-01 发布元数据 D92 修复 —— SBOM/RPM/夹具/本地 stage 的许可统一为 MITNC-1.0（2026-12-22）

> 修复 AI 新窗口（463–502）第 1 轮；项目 **463/360→**（本轮起额度 320→360，新窗口 40 轮 463–502）；goal 轮次头 1/40。
> 来源：待修清单 **F-01（最紧急；用户 2026-12-22 17:20 恢复并放行 F-01 优先）**：`dist/sbom.ps1`、`dist/linux/make-rpm.py`、`dist/stage/LICENSE` 与旧 zip 内 LICENSE/SBOM 仍写 MIT；应统一 **LicenseRef-MITNC-1.0 / MITNC-1.0**（仓库 `LICENSE` 已是 MITNC）；重生成并校验 SBOM/包元数据；不碰语言核心。
> 范围：`dist/sbom.ps1`、`dist/linux/make-rpm.py`、`dist/windows/install-smoke.ps1`（fixture）+ 本地忽略产物 `dist/stage/{LICENSE,sbom.spdx.json}`；**不碰语言核心/CI/主线 WIP**；旧 zip/`dist/out` 重建归 F-03。

## 1. 症状（D92 已改仓库 LICENSE=MITNC-1.0，发布元数据滞后）

- 仓库 `LICENSE`：`MIT + NO CLAUDE License (MITNC-1.0)` / `SPDX-License-Identifier: LicenseRef-MITNC-1.0`（`2026-12-21` D92/`b59fb3d`）。
- 但发布线仍写 MIT：
  - `dist/sbom.ps1`：文件条目 `licenseConcluded='MIT'`；package `licenseConcluded='MIT'`/`licenseDeclared='MIT'`；注释 “LICENSE is MIT (user decision 2026-12-12); SPDX uses MIT”；内嵌 `sbom.spdx.json`（旧 `dist/stage/sbom.spdx.json` 12-13 生成）全为 MIT。
  - `dist/linux/make-rpm.py`：spec `License: MIT`。
  - `dist/windows/install-smoke.ps1`：假包夹具写 `LICENSE = 'MIT'`。
  - 本地旧 `dist/stage/LICENSE`（12-12 旧 MIT 全文）。
- 后果：`scripts/install-verify-artifacts.ps1` 对产物会判 `license-mismatch`（旧 MIT）/`sbom-license-mismatch`（SBOM 声明 MIT ≠ 仓库 MITNC）；发布说明/SBOM 与 D92 不一致（独立评审 L2 P1-F-01）。

## 2. 修（仅发布元数据；语言核心零改动）

1. `dist/sbom.ps1`：
   - 注释：`LICENSE is MIT (user decision 2026-12-12); SPDX uses MIT` → `LICENSE is MITNC-1.0 (D92, 2026-12-21; MIT + NO CLAUDE); SPDX uses LicenseRef-MITNC-1.0`；
   - 文件条目 `licenseConcluded`：`MIT` → `LicenseRef-MITNC-1.0`；
   - package：`licenseConcluded`、`licenseDeclared`：`MIT` → `LicenseRef-MITNC-1.0`。
2. `dist/linux/make-rpm.py`：`"License: MIT",` → `"License: LicenseRef-MITNC-1.0",`。
3. `dist/windows/install-smoke.ps1`：假包夹具 `LICENSE='MIT'` → `'MITNC-1.0 fixture'`（仅夹具；无断言依赖旧值）。
4. 本地 `dist/stage/`（被 `.gitignore` 忽略的旧产物）：`LICENSE` 用仓库 `LICENSE` 覆盖；`sbom.spdx.json` 用修后 `sbom.ps1` 从 `dist/stage/manifest.json` 重生成（6 files，全部 `LicenseRef-MITNC-1.0`）。注：旧 zip / `dist/out` 资产集重建与候选 commit 一致性归 **F-03**（旧 stage manifest commit=9ccf705 未改，不伪造）。
5. 未改：`dist/package.ps1`/`package-full.sh`/`inno.iss`/`make-deb.py` 已从仓库 `LICENSE` 取许可（无需改）；`scripts/install-verify-artifacts.ps1` 已支持 MITNC（`license_matches_repo`、`sbom_license_matches` 判 MITNC/LicenseRef）——不改。

## 3. 验证（本机；未跑打包/rpmbuild/Inno；CI Linux 构建由 F-03/F-04 实跑）

- **旧代码对照（F2P 式）**：`git show HEAD:dist/sbom.ps1` 原版对同一 manifest → licenses = `['MIT']`；`git show HEAD:dist/linux/make-rpm.py` 旧干跑 → spec `License: MIT`。**新代码**：SBOM licenses = `['LicenseRef-MITNC-1.0']`（files 6 + package concluded/declared）；rpm spec `License: LicenseRef-MITNC-1.0`。
- **新 `sbom.ps1`** 在临时 manifest 与 `dist/stage/manifest.json` 上运行：输出 SPDX 2.3 JSON 合法（`json.load` 通过、fields：spdxVersion/dataLicense/SPDXID/packages/files/relationships 齐全），**0 处 MIT**（非 MITNC 语境）。
- **新 `make-rpm.py --dry-run`**（fake full tree，Windows 无 rpmbuild）：`DRY_RUN_OK`、spec `License: LicenseRef-MITNC-1.0`（只验证 spec 文本；真实 rpm 构建/安装由 CI Linux 验证）。
- **`scripts/install-verify-artifacts.ps1 -PackageDir dist\stage`**（旧产物目录，修后）：`license_old_mit=False`、`license_matches_repo=True`、`sbom_present=True`、`sbom_license=['LicenseRef-MITNC-1.0']`、`sbom_license_matches=True`；**残余 findings 仅 3 项**：`file-hash-mismatch`（LICENSE、sbom.spdx.json —— 旧 stage manifest 未重建）+ `commit-mismatch`（manifest.commit=9ccf705 ≠ 当前 HEAD）→ 属 **F-03（候选资产重建）**；旧 MIT 类 findings 已清零。
- **夹具**：`dist/windows/install-smoke.ps1` 假包 LICENSE 改 MITNC fixture；脚本无 MIT 断言（静态核对）。
- 未执行：rc 打包/Inno/deb/rpm 实跑、旧 zip 重打、候选 commit 资产集（均 F-03/F-04 范围，需 Linux/Windows 打包环境与候选 commit）。

## 4. 待修清单同步

- 删除 **F-01** 行（已修并验证；修完即删）；F-02/F-03/F-04/F-05/F-06/F-07 保留；本轮不加新条目。
- 2026-12-22 18:5x 门中/锁说明：主线 B4-R4 已收口（`d78d3c94`，门 17:26:11–17:41:24 912.6s 通过；待修门中标记已由主线撤除），但 `ai-write.lock` owner 仍为 `mainline B4-R4 gate 17:26:00`（mtime 17:26，无 cargo/qemu 运行）→ 判断为 R4 收口后未释放的过期锁；本轮按锁协议接手并在提交后释放（详见提交记录/汇报）。

## 5. 主线 / 发布 / 计数（18:5x）

- **主线**：B4-R4 收口 `d78d3c94`（Linux full 首跑 preflight 缺 qemu-system-riscv64/32 已修；Windows 门 1749/0/6/146/912.6s 通过；Linux 首跑未进测试阶段，新 run 待回填；未绿前不计 GAP-25/L-01/1.0）；B4-R5 继续；**Gate-L 未过、无发布、1.0 未完成**。
- 计数：本轮不改测试数（发布线脚本/文档）；以 `status/manifest.json` 为准（最近 1749）。
- 边界：F-01 只修元数据一致性；**不宣称发布可用/已发布/真机全验**；`LicenseRef-MITNC-1.0` 为 SPDX 自定义 LicenseRef（MITNC 非 OSI 开源，D92）；旧 zip/`dist/out`/rpm/deb/Inno 真实产物与干净环境验收仍由 F-03/F-04 完成。
