# 候选发布资产审计步骤（F-06；2026-12-22；**不是发布声明**）

> 用途：在**候选 commit 的资产集**进入干净环境验收（F-04 / playbook）或发布流程之前，做一次**可复现的只读审计**并存档。
> 口径：**Gate-L 未过、无已发布版本、1.0 未完成**；本步骤只证明“给定资产集在给定候选 commit 下自洽”，**不证明**构建来源（需 CI run id + 日志/attestation）、**不是签名**（D48：1.0 不签名）、**不是发布**。
> 关联：`docs/l9.5/release-checklist-2026-12-22.md`（R-03/R-06/R-12/R-16、REL-02/04/06/07）、`docs/l7/release-notes-1.0.md`、`scripts/install-verify-artifacts.ps1`、`dist/provenance.ps1`、`docs/l9.5/verify-clean-vm-playbook-2026-12-22.md`。

## 0. 结论先写

- **不合格（任何 `-Strict` finding / commit 不符 / 禁用内容 / 缺 SHA256SUMS 校验）→ 不得进入干净 VM 验收、不得当候选证据、不得发布**；修资产（F-03 重建）后**重跑本步骤**。
- 通过本步骤 **≠** 候选合格发布：还须证据重生成（R-03）、干净环境实跑（F-04）、独立评审（R-09）、Lead/用户签核。

## 1. 前置条件（缺一不可）

1. **候选 commit 已知**（`C=<full sha>`；短 8 位 `S=<short>`），且该 commit 已推送、工作树干净（`git status --porcelain` 为空）。
2. **资产集已按候选 commit 重建**（F-03）：`dist/out`（或从 dev-latest 下载的资产目录）里 full/portable zip、Linux full tar.gz、deb、rpm、Inno exe、`SHA256SUMS`、`SHA256SUMS-linux` 齐全；**portable 等旧产物必须重建**。
3. **不在全量门/主线门中**（D91：同一时间只一个全量门；门中只读）。本步骤只读文件 + 写审计 JSON，不跑 cargo、不改资产。
4. 归档目录已建：`<证据根>/release-<S>-<YYYYMMDD-HHMM>/`（如 `docs/l9.5/release-evidence-...` 或 `Man本地文件` 外部归档；**不入库二进制/大 JSON 按团队约定**；本仓库只允许小 JSON 证据）。

## 2. 步骤（按序执行；全部命令只读资产，写 `-Json`/`-Out` 到归档目录）

### 2.1 资产审计（强制；`-Strict`）

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 `
  -ArtifactsDir <资产目录> -ExpectCommit <C> -Strict `
  -Json <归档目录>\install-verify-artifacts.json
```

- 期望：`exit 0`、`findings` 为空、`expected_license_spdx = LicenseRef-MITNC-1.0`、`license_matches_repo=true`、`sbom_license_matches=true`、`commit_matches_expect=true`、`SHA256SUMS`/`SHA256SUMS-linux` 逐行 `ok`、无非预期额外文件/禁用内容。
- 任一 finding → **STOP**：记录 JSON，资产回 F-03/F-01 修；`-Strict` 非 0 即不合格。
- 说明：审计器只读；不运行安装器、不联网、不构建；允许的历史/旧资产差异（如 old stage manifest commit）不算候选证据。
- **限制（IR-22）**：`install-verify-artifacts.ps1` 只读 zip 内部与包目录；**不读 tar.gz/deb/rpm 内部**（仅校验 magic/sums）。Linux 包内部 SBOM/许可/manifest 用 2.1b 补审。

### 2.1b Linux 包内部 SBOM/许可/manifest 审计（IR-22 / F-06 增强；481 起）

> 2026-12-22（repair 481，post-C）：Linux tar/deb/rpm 现含 `sbom.spdx.json` + `LICENSE`（MITNC-1.0）；`dist/linux/audit-packages.py` 只读审计其内部元数据。**C 的 tar/deb 无 SBOM**（旧包会被本步骤判 findings；C 冻结不重建，C+1 起适用）。**不是**构建来源/签名/clean-VM 证据。

```bash
# Linux 宿主（或 WSL/GHA ubuntu）；rpm 内部读取需 rpm2cpio + cpio
python3 dist/linux/audit-packages.py \
  --tar man-lang-0.1.0-linux-x86_64-full.tar.gz \
  --deb man-lang_0.1.0_amd64.deb \
  --rpm man-lang-0.1.0-1.x86_64.rpm \
  --sums SHA256SUMS-linux --expect-commit <C> --json <归档目录>/linux-package-audit.json
# 仅解包树（如 stage-full）：--tree <dir>
```

- 期望：`exit 0`、`findings=[]`；`manifest.commit` 匹配 `--expect-commit`；`LICENSE` 含 MITNC-1.0 标记；SBOM SPDX-2.3、`LicenseRef-MITNC-1.0`、`host/commit/llvm` 与 manifest 一致、`files = manifest.files − sbom`、`DESCRIBES+CONTAINS` 齐全；deb/rpm 兼容拷贝（`/usr/share/man-lang/{sbom.spdx.json,LICENSE}`）与 `/usr/lib/man-lang` 字节一致；`SHA256SUMS-linux` 逐行 OK。
- 限制：`audit-packages.py` 是 **self-consistency** 只读审计；**不证明**构建来源（需 CI run id/日志/provenance），**不是签名/发布**，**不证明 clean-VM 安装**（F-04）。rpm 载荷在无 `rpm2cpio`+`cpio` 的宿主上记为 limitation（非通过）；Inno 内部仍只由 CI acceptance + digest 间接覆盖。`--tree` 模式可在解包后直接审 stage。

### 2.2 Provenance 工件（F-05；必需）

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File dist\provenance.ps1 `
  -ArtifactsDir <资产目录> -Commit <C> -RunId <CI run id> -Ref <ref> -Workflow <workflow> `
  -AuditJson <归档目录>\install-verify-artifacts.json `
  -Out <归档目录>\release-provenance.json -Strict
```

- 期望：`exit 0`、`sums_ok=true`、`assets` 覆盖资产集、`unlisted_in_sums=[]`、`audit.sha256` 指向本次审计 JSON、`is_signed=false`、`is_release=false`。
- `RunId/Ref/Workflow`：CI 里由 `GITHUB_RUN_ID`/`GITHUB_REF_NAME`/`GITHUB_WORKFLOW` 自动取；本地手跑时显式传入（**无 run id 的本地 provenance 不能当 CI 来源证据**）。
- **CI 挂接状态**：`release.yml` 在 dev-latest 发布时生成并上传 `release-provenance.json` 的步骤**待挂接**（CI 改动属 Lead/verify-release；修复 AI 提供生成器与本步骤；见 F-05 待修余项）。
- 注意：`provenance.ps1 -Strict` 只在 SHA256SUMS 缺失/不匹配时非 0；commit/禁用内容/许可等以 2.1 审计为准。

### 2.3 归档（可复核）

归档目录至少含：`install-verify-artifacts.json`、`release-provenance.json`、候选 commit 全/短 sha、CI run id/URL（若有）、资产目录清单（文件名/字节/SHA256 已在 provenance 内）。记录归档路径进 `docs/l7/acceptance-18.8.md`（F-04 回填）与发布记录；**不把大二进制/完整 SBOM 逐份入库**（按 D54）。

### 2.4 决策与放行

| 条件 | 结论 |
|---|---|
| 2.1 `-Strict` exit 0 且 findings=0 且 commit 相符 且 许可/SBOM 一致 且 sums ok | **候选资产自洽，可进入 F-04 干净环境验收**（仍非发布） |
| 任何 finding / commit 不符 / sums mismatch / 旧产物（如 portable 旧、Inno 未列） | **不合格**：回 F-03 重建；不得进入 VM/发布 |
| 候选通过但 F-04/R-03/R-09 未完成 | **仍不得发布**；按 `release-checklist` 补齐 |

## 3. 边界（必须如实写）

- 本步骤**只读**、可复现；**不证明**构建来自候选 commit（需 CI run id + 构建日志/attestation）；**不是签名**、**不是发布**、**不宣称 1.0 完成/可用/真机全验**。
- 干净 Windows VM / Fedora-RHEL / 干净 Linux VM / 离线 / 升级-降级-回滚 仍 `ENV_BLOCKED`（F-04；未跑不写通过）。
- 当前（2026-12-22）：**尚未在候选 commit 上执行本步骤**（候选资产未重建 F-03；本地 `dist/out` 为旧产物——实测 `sums_ok=false`、`unlisted=[ManLang-Setup-0.1.0-x64.exe]`、full/portable 与 `SHA256SUMS` 不符；见 `docs/l6/repair-465-f05-f06-provenance-audit-2026-12-22.md`）。
- 版本历史：2026-12-22 初版（修复 AI，F-06/F-05 同轮）；2026-12-22 晚（repair 481，post-C）加 §2.1b Linux 包内 SBOM/许可/manifest 只读审计（`dist/linux/audit-packages.py`）；C 的 tar/deb 无 SBOM，C+1 待 Lead 明早定。
