# CI 挂接请求：`release.yml` 构建/上传 portable + 审计 + provenance（F-05/F-03；2026-12-22，**请求文档，未改 workflow**）

> 状态：**请求（request）**——`release.yml` 改动属**主线（owner）+ Lead 评审**（HANDOFF 20:2x：「F-05/候选 C 当前最高优先；owner=主线（release.yml 改动）+ Lead 评审；时点=B4-R7/下一次 release run」）。修复 AI **未改 `.github/workflows/**`**；本文提供**可直接粘贴的步骤** + 本机机制仿真 + 验收清单。
> 口径：**Gate-L 未过、无发布、1.0 未完成**；本节不是发布声明；provenance ≠ 签名（D48）≠ 发布。
> 关联：`docs/l7/release-candidate-assets-2026-12-22.md`（D107）、`docs/l7/release-candidate-audit.md`（F-06）、`dist/provenance.ps1`（F-05 生成器）、`scripts/install-verify-artifacts.ps1`、`docs/l6/repair-476-ci-hook-proposal-temp-2026-12-22.md`（本轮仿真证据）。

## 0. 当前缺口（D107 不合格原因）

- `release.yml` 的 `windows-full` job **只构建/上传 full zip + Inno**（`-Filter '*-full.zip'`、`ManLang-Setup-*.exe`）；**不构建/上传 portable** → dev-latest 的 `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` 仍是 **12-12 旧文件**（digest `baee3aba…`，旧 commit/旧许可），而 `SHA256SUMS` 仍把它列为当前行。
- **无 `release-provenance.json`**：dev-latest 缺 F-05 工件。
- `SHA256SUMS` 重建逻辑（windows-full 上传步骤）按 dev-latest 现有资产（排除名含 `SHA256SUMS|linux`）汇总 → 只要 portable 上传即自动纳入；**但上一轮残留的 `release-provenance.json` 需排除**，否则会被写进 `SHA256SUMS`。

## 1. 建议改动（`release.yml`，均在 `windows-full` job；3 处）

### 1.1 在「Build + package Windows full」之后、「Inno Setup」之前插入两步（portable + 重新 stage full）

```yaml
      - name: Build portable zip (same commit; slim, no LLVM)
        shell: pwsh
        run: |
          $ErrorActionPreference = 'Stop'
          # 复用上一步刚构建的 release lanc（MAN_COMMIT=GITHUB_SHA）；非 -Full：slim stage → portable zip
          ./dist/package.ps1 -SkipBuild -OutDir dist/out -Commit $env:GITHUB_SHA
          if ($LASTEXITCODE -ne 0) { throw "portable package.ps1 failed (exit $LASTEXITCODE)" }
          Get-ChildItem dist/out | Format-Table Name, Length

      - name: Re-stage full payload for Inno (same commit; reuses release lanc)
        shell: pwsh
        run: |
          $ErrorActionPreference = 'Stop'
          # 上一步非 -Full 会改写 dist/stage 为 slim 并在 zip 后删除；Inno 需要 full stage：
          # 重新 -Full -SkipBuild -KeepStage（复用同一 release lanc；full zip 重新生成，~2 分钟）
          ./dist/package.ps1 -Full -SkipBuild -KeepStage -LlvmBin $env:LLVM_BIN -OutDir dist/out -Commit $env:GITHUB_SHA
          if ($LASTEXITCODE -ne 0) { throw "full re-stage package.ps1 failed (exit $LASTEXITCODE)" }
          Get-ChildItem dist/out | Format-Table Name, Length
```

> 说明：`windows-full` 现有「Build + package Windows full」步骤本身会 `cargo build --release` 并注入 `MAN_COMMIT=GITHUB_SHA`；上述两步均 `-SkipBuild` 复用该二进制。portable 与 full/Inno 因此**同一 commit、同一 lanc**。若日后想省一次 full 打包，可给 `package.ps1` 加「同时产 portable+full」选项（非本轮必需）。

### 1.2 上传步骤（现有「Upload Windows full to dev-latest」）纳入 portable，并排除 provenance

```powershell
# 在 $setup 之后加：
$portable = Get-ChildItem dist/out -Filter '*-portable.zip' | Select-Object -First 1
if (-not $portable) { throw 'no *-portable.zip produced' }
Write-Host ("portable zip: {0} ({1} bytes)" -f $portable.Name, $portable.Length)
# $paths 里加 portable：
$paths = @($zip.FullName, $portable.FullName)
if ($setup) { $paths += $setup.FullName }
# dev-latest 资产汇总排除项（避免把上一轮 provenance 写进 SHA256SUMS）：
if ($a.name -match 'SHA256SUMS|linux|release-provenance') { continue }
# $map 里加：
$map[$portable.Name] = (Get-FileHash $portable.FullName -Algorithm SHA256).Hash.ToLower()
```

> 注意：现脚本 `$paths = @($zip.FullName)` 在脚本中间；`$portable` 需在 `$paths` 之前定义。portable 上传后，第 2 步「从 dev-latest 资产 digest 重建 SHA256SUMS」会自动包含 portable 新行（`$rel.assets` 遍历，排除名含 `SHA256SUMS|linux|release-provenance`）。

### 1.3 在「replace SHA256SUMS on dev-latest」之后追加一步：下载全套 → Strict 审计 → provenance → 上传

```yaml
      - name: "Audit dev-latest set + generate/upload release-provenance.json (F-05/F-06)"
        shell: pwsh
        env:
          GH_TOKEN: ${{ github.token }}
        run: |
          $ErrorActionPreference = 'Stop'
          $dir = Join-Path $env:RUNNER_TEMP 'dev-latest-assets'
          if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
          New-Item -ItemType Directory -Path $dir | Out-Null
          & gh release download dev-latest --dir $dir
          if ($LASTEXITCODE -ne 0) { throw "gh release download failed: $LASTEXITCODE" }
          # 上一轮 provenance 不属于本轮资产集：先移除（audit 不深查它，但避免混淆/被 sums 污染）
          Remove-Item (Join-Path $dir 'release-provenance.json') -ErrorAction SilentlyContinue
          $audit = Join-Path $env:RUNNER_TEMP 'install-verify-artifacts.json'
          ./scripts/install-verify-artifacts.ps1 -ArtifactsDir $dir -ExpectCommit $env:GITHUB_SHA -Strict -Json $audit
          if ($LASTEXITCODE -ne 0) { throw "candidate asset audit failed (-Strict): $LASTEXITCODE" }
          $prov = Join-Path $env:RUNNER_TEMP 'release-provenance.json'
          ./dist/provenance.ps1 -ArtifactsDir $dir -Commit $env:GITHUB_SHA -RunId $env:GITHUB_RUN_ID -Ref $env:GITHUB_REF_NAME -Workflow $env:GITHUB_WORKFLOW -AuditJson $audit -Out $prov -Strict
          if ($LASTEXITCODE -ne 0) { throw "provenance generation failed: $LASTEXITCODE" }
          & gh release upload dev-latest $prov --clobber
          if ($LASTEXITCODE -ne 0) { throw "gh release upload (provenance) failed: $LASTEXITCODE" }
          Get-Content $prov
          & gh release view dev-latest --json assets --jq '.assets[].name'
```

- `$env:GITHUB_RUN_ID` / `GITHUB_REF_NAME` / `GITHUB_WORKFLOW` 由 Actions 注入；`provenance.ps1` 也会默认读它们，此处显式传参便于审计。
- `-AuditJson` 把本次审计 JSON 的 sha256/findings/verdict 写入 provenance；`-Strict` 要求 SHA256SUMS/SHA256SUMS-linux 全部匹配。
- provenance 自身**不进 SHA256SUMS**（自引用）；audit 的 `unlisted_local` 只是 note；上传在 sums 重建之后。
- **`release-provenance.json` 不含签名**（`is_signed=false`、`is_release=false`）；不是发布声明。

## 2. 机制仿真（本机；**仅验证脚本串联，不是候选**）

- 仿真目录：本机 0c7224aa Windows 3 资产 + Lead 下载的 run-503（`8a7c77e5`）Linux 3 资产 + 重算的两个 sums（**故意混合 commit，仅测机制**）。
- `install-verify-artifacts.ps1 -ArtifactsDir <sim> -ExpectCommit 0c7224aa -Strict` → **exit 0、findings=[]、sums_ok=true、unlisted=[]**；`provenance.ps1 … -RunId 51032470153 -AuditJson … -Strict` → **exit 0**、`assets=8`、`sums_ok=true`、`audit.findings=0`、`ci.run_id=51032470153`、`run_url` 正确、`is_release=false`/`is_signed=false`。
- **局限（如实）**：`install-verify-artifacts.ps1` 对 zip 深查 `manifest.commit`，对 Linux 资产只查 sums/魔数（不解包 manifest）→ **它不能证明 Linux 与 Windows 同一 commit**；同 commit 由 CI 同一 run（`GITHUB_SHA`、`needs: linux-full`）保证 + 各 job 内断言（Linux job 有 `--version` 含 commit/doctor/hello/deb/rpm 安装卸载）。可选增强：后续在 audit 中解 tar/deb/rpm manifest 校验 commit（F-06 增强，另议）。

## 3. 应用后验收清单（F-05/F-03）

1. 新 release run（`workflow_dispatch` 或 push 触达）：**head = 候选 C**（独立评审意见：C > `a7ae78bf` 且含 `f32dc2ca`）；run 全 success。
2. dev-latest 资产：`full zip`（新 digest）、`portable zip`（**新 digest ≠ `baee3aba…`**）、`ManLang-Setup`、`tar.gz`、`deb`、`rpm`、`SHA256SUMS`（**含 portable 新行**、含 Inno；不含 `release-provenance.json`）、`SHA256SUMS-linux`、`release-provenance.json`。
3. 重新下载全套 → `install-verify-artifacts -ArtifactsDir <dir> -ExpectCommit <C> -Strict` → findings=0；`release-provenance.json`：`commit=C`、`ci.run_id`=该 run、`sums_ok=true`、`audit.findings=0`、`is_release=false`/`is_signed=false`；portable zip 内 `manifest.commit=C`、LICENSE=MITNC、SBOM=LicenseRef-MITNC-1.0。
4. 之后 F-03/F-05 在候选 C 上复评（verify/independent/Lead），F-01 最小关闭条件（D107 同 C 一致集 + F-05 重发 + Linux 3 在最终 C 重审）方可满足；F-04 clean VM/离线/升级回滚用该一致集。
5. 若本次 run 仅作**预审**（C 未冻结），仍如实标「pre-audit，非候选」。

## 4. 边界

- 本文为**请求**：修复 AI 未改 `release.yml`；由主线/Lead 决定是否采用及是否调整步骤顺序。
- portable 为 **slim**（无内置 LLVM；与既有 dev-latest 语义一致）；full 仍为 D53 默认自包含。
- 无签名（D48）；无 provenance 签名/attestation（可后续加）；不宣称发布/1.0。
