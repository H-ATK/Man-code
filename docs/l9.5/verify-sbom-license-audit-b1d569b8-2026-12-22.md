# 候选 C（`b1d569b8`）SBOM / 许可审计（verify-release；EV-SBOM-LICENSE 在 C 的证据；**F-01 保持 OPEN**）

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead 夜间授权（用户：“都允许…解决不了留明早”）：EV 在 C 重生成（含 EV-SBOM-LICENSE）；F-03 在 C 全量；F-01/F-03 不提前关、给关闭建议。本文件：**只读**核对 C 9 项资产的 SBOM/许可元数据（8 项已下载于 `Man大文件\f05-devlatest-b1d569b8`；内部已核对：portable/full zip 读 SBOM+LICENSE、tar/deb 读 LICENSE+manifest；rpm/Inno 内部未读）；不改 CI/核心/dist/evidence；不替 Lead/independent 关 F-01。
> 证据 JSON：`verify-sbom-license-audit-b1d569b8-2026-12-22.json`；关联：`verify-f03-candidate-c-full-audit-2026-12-22.{md,json}`、`verify-f05-devlatest-audit-b1d569b8-2026-12-22.{md,json}`、`verify-evidence-regen-plan-2026-12-22-p9.json`、`HANDOFF.md` §候选 C 冻结。

## 1. 结果（C 资产集）

| 资产/范围 | SBOM | LICENSE | 说明 |
|---|---|---|---|
| Windows **full zip** | `sbom.spdx.json`：**LicenseRef-MITNC-1.0**（MITNC） | **MITNC-1.0**（含 NO CLAUDE；旧 MIT 已无） | strict 审计通过（`manifest.commit=C`；LICENSE/SBOM/forbidden 0） |
| Windows **portable zip** | `sbom.spdx.json`：**LicenseRef-MITNC-1.0**（无旧 MIT-only） | **MITNC-1.0 + NO CLAUDE**（5,245B） | entries 7；`manifest.commit=C`；slim 无 LLVM（预期） |
| Linux **tar.gz** | **包内无 `sbom.spdx.json`** | **`./LICENSE` = MITNC-1.0 + NO CLAUDE**（5,245B） | `manifest.commit=C`、llvm 23.1.7 |
| Linux **deb** | **包内无 `sbom.spdx.json`** | **`usr/lib/man-lang/LICENSE` 与 `usr/share/man-lang/LICENSE` = MITNC-1.0 + NO CLAUDE**（各 5,245B） | `manifest.commit=C`、llvm 23.1.7 |
| Linux **rpm** | 载荷未本地读（无 rpm 工具；CI step 12 `rpm --root install/erase` + payload clean-env doctor/hello success） | 载荷未读；CI/发行元数据未本地复核（F-01 修复含 `make-rpm.py` License: MITNC 记录） | strict 审计仅魔数/sums/API/provenance |
| Windows **Inno exe** | 内部未本地读（CI step 9 FULL Inno acceptance + step 10 clean-PATH success） | 同上 | provenance digest/CI run 绑定 |
| **provenance** | `commit=C`、`run_id=51068716346`、`sums_ok=true`、`audit.findings=0`、`is_signed=false`、`is_release=false` | — | 与仓库存档字节一致；非签名/非发布 |
| **sums** | `SHA256SUMS` 5 行 + `SHA256SUMS-linux` 3 行 = API = 下载 hash = provenance entries | — | provenance 不进 sums（设计） |

- **一致结论**：C 资产集中 **Windows 包 SBOM/License 均统一为 MITNC-1.0**（`LicenseRef-MITNC-1.0`；含 NO CLAUDE）；**Linux tar/deb LICENSE 统一 MITNC-1.0；但 Linux tar/deb 包内无 SBOM**（rpm 载荷未本地读，不能断言其内部 SBOM/许可；CI 断言与 provenance digest 为间接证据）。F-01 修复在 C 资产的**Windows 侧已闭合、Linux 侧许可已闭合但无 SBOM**。
- **F-01 状态**：**保持 `FIXED_AWAITING_REVIEW`/OPEN**；关闭建议（交 Lead/independent）：F-01 最小条件已满足「许可/SBOM 元数据统一 MITNC + C 一致集 + strict findings=0 + provenance」；如 Lead/independent 接受「Linux tar/deb 不内嵌 SBOM（SBOM 以 provenance/Windows zip 为准/或另立余项）」→ 可关 F-01；否则需 Linux 包内 SBOM 作为余项/后续（本线不改 dist 打包）。**不自行关闭。**

## 2. 与 EV-SBOM-LICENSE 的关系

- EV-SBOM-LICENSE（原 MISSING）：在 C 上以本审计为证据 → 绑定 `commit=b1d569b8`；**Windows SBOM/许可=MITNC；LICENSE MITNC（Windows+Linux tar/deb）；Linux tar/deb 无 SBOM、rpm/Inno 内部未读（限制）**。EV 计划更新后该项不再 MISSING（**OK with limitation；不等同 F-01 关闭**）。
- 关联限制（IR-22 审计深度/自洽）：本审计为**只读/自洽**；不证明构建来源（provenance 自述 + CI run 绑定）、不证明 clean VM 安装（F-04）、不证明 rpm/Inno 内部；不签名、非发布。

## 3. 边界

- 只读；未改 CI/核心/dist/evidence/manifest；未重下大资产（沿用 22:2x C 9 项）；未跑安装器/cargo；rpm/Inno 内部未读；Linux tar/deb 无 SBOM（如实）；F-01/F-03/F-05/IR 关闭归 independent/Lead；不写通过；候选 C 固定 b1d569b8；post-C（B5-R1/R2）不混入 C；VM≠真机；WSL 非 clean OS。
