# F-05 接入：`release.yml` portable + 审计 + provenance（B4-R10，2026-12-22 晚）

> 性质：**发布线/CI 轮**（非 P0；用户 2026-12-22 晚指示：“下一次 release 中优先接入 F-05（release.yml：portable + provenance）；这是冻结候选 C 的最后一块大卡点”）。实现依据：`docs/l7/release-ci-hook-request-2026-12-22.md`（修复 AI 476；请求 §1.1–1.3 精确 diff）；`dist/provenance.ps1`（F-05 生成器）；`scripts/install-verify-artifacts.ps1 -Strict`。
> 改动：仅 `.github/workflows/release.yml`（+64 行 / 1 文件）；**无 crates/scripts/Cargo 改动**；Windows 测试 1749 不变；未跑全量门（仅 workflow；无代码/门脚本改动）。口径不变：**Gate-L 未过、无发布、1.0 未完成**；provenance ≠ 签名（D48）≠ 发布声明（`is_signed=false`/`is_release=false`）；候选 C 未冻结 → 本次为 **pre-audit** 资产集。

## 1. 改动（commit `a2443e97`；均在 `windows-full` job）

1. **portable + 重 stage full**（插在 `Build + package Windows full` 之后、`Inno Setup` 之前）：
   - `Build portable zip (same commit; slim, no LLVM)`：`./dist/package.ps1 -SkipBuild -OutDir dist/out -Commit $env:GITHUB_SHA`（复用上一步刚构建的 release lanc；非 `-Full` → slim portable zip `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip`）。
   - `Re-stage full payload for Inno (same commit; reuses release lanc)`：`./dist/package.ps1 -Full -SkipBuild -KeepStage -LlvmBin $env:LLVM_BIN -OutDir dist/out -Commit $env:GITHUB_SHA`（portable 步会把 `dist/stage` 改写为 slim 并在 zip 后删除；重 stage full 供 Inno/inno-smoke；`dist/out` 中 portable zip 不被清除）。
2. **上传步骤**（`Upload Windows full to dev-latest (+ merged SHA256SUMS)`）：
   - 发现 `$portable = Get-ChildItem dist/out -Filter '*-portable.zip' | Select-Object -First 1`（缺失即 throw——不静默）；`$paths = @($zip.FullName, $portable.FullName)`（+ setup）。
   - dev-latest 资产汇总排除 `release-provenance`：`if ($a.name -match 'SHA256SUMS|linux|release-provenance') { continue }`（provenance 自引用不进 SHA256SUMS）。
   - `$map[$portable.Name] = (Get-FileHash $portable.FullName -Algorithm SHA256).Hash.ToLower()` → 重建的 `SHA256SUMS` 自动含 portable 新行（以及 full/deb/rpm/Inno）。
3. **新增末步** `Audit dev-latest set + generate/upload release-provenance.json (F-05/F-06)`：
   - `gh release download dev-latest --dir $dir` → 移除旧 `release-provenance.json` → `scripts/install-verify-artifacts.ps1 -ArtifactsDir $dir -ExpectCommit $GITHUB_SHA -Strict -Json $audit`（失败即 throw）→ `dist/provenance.ps1 -ArtifactsDir $dir -Commit $GITHUB_SHA -RunId -Ref -Workflow -AuditJson $audit -Out $prov -Strict` → `gh release upload dev-latest $prov --clobber`；打印 provenance 与资产列表。
- 头部注释补 F-05/F-03 说明；`yaml.safe_load` 通过；`windows-full` 步骤顺序：LLVM → Build+package full → **Build portable** → **Re-stage full** → Inno Setup → FULL Inno acceptance → clean-PATH sanity → Upload（含 portable / 排除 provenance）→ **Audit + provenance**。

## 2. 验证

### 2.1 本机可做
- YAML 解析 OK；步骤顺序确认；脚本参数核对：`package.ps1` `-SkipBuild/-Full/-KeepStage/-LlvmBin/-OutDir/-Commit` 均存在（L22-34），`-SkipBuild` 复用 `target\release\lanc.exe`（首次 `-Full` 已以 `MAN_COMMIT=GITHUB_SHA` + `+crt-static` 构建）；非 `-Full` 只写 portable zip（同名覆盖），full 重 stage 写 `*-full.zip`（不同名，portable 保留）；`inno-smoke.ps1 -Full` 需要 full `dist/stage`（重 stage `-KeepStage` 满足）并产出 `dist/out/ManLang-Setup-0.1.0-x64.exe`；`provenance.ps1` 参数 `-ArtifactsDir/-Commit/-RunId/-Ref/-Workflow/-Out/-AuditJson/-Strict` 均存在；`install-verify-artifacts.ps1` `-ArtifactsDir/-ExpectCommit/-Strict/-Json` 存在。
- **未在本机跑 release 全链**（需 Linux job + 2GB LLVM + Inno + dev-latest 写权限）：由 GitHub Actions release run 验证（见 §2.2）。

### 2.2 release run 实跑（端到端；串行 `concurrency: release-dev-latest`）
| run | head | 说明 | 结果 |
|---|---|---|---|
| #51067213893 | `934c502a`（修复 AI 476；**不含 F-05**） | 我的 push 前 7 秒由修复 AI 的 `dist/**` 改动触发；先占并发组 | 进行中（抢占；完成后 dev-latest 为 934c502a 集，pre-F-05） |
| #51067275135 | `a2443e97`（**F-05**） | 我的 F-05 提交触发；因并发组已有 pending/新 push 被**取消** | **cancelled**（`cancel-in-progress: false` 下 pending 运行会被后续新 run 替换） |
| #51068716346 | `b1d569b8`（修复 AI 477；**含 F-05**，descendant of a2443e97） | 新 push 触发的 release run；F-05 验证实际落在此 run | **（待回填）** |

- 预期验收（沿用请求 §3）：run 全 success；`Build portable zip` / `Re-stage full` / `Audit … provenance` 三步 success；dev-latest：portable zip 新 digest（≠ 旧 `baee3aba…`）、`release-provenance.json` 出现、`SHA256SUMS` 含 portable 新行；重新下载全套 `install-verify-artifacts -Strict -ExpectCommit <run head>` → findings=0；provenance `commit=<run head>`、`ci.run_id=<run id>`、`is_signed=false`、`is_release=false`。
- **结果回填**：（待回填）。

## 3. 事故/边界（如实）
- **提交误带独立评审已 staged 文件**：`a2443e97` 除 `release.yml` 外还含 5 个 `docs/l9.5/independent-review-*`（P5 复评等，独立评审 AI 已 `git add` 的 WIP）；我 `git add` 后只看了 `--stat` 未逐行核对 staged 清单即 commit（教训：commit 前必须 `git diff --cached --name-only` 逐项确认）。这些是独立评审的完整 P5 文档；Lead/independent 已确认验收（`3b779ee8`：P5 随 `a2443e97` 入库、same=True；IR-20 CLOSED）→ 未造成内容损坏，但流程上应避免。按 Git 规则**不重写历史**。
- **F-05 验证被并发取消**：release 并发组 `cancel-in-progress: false` 下 pending run 会被新 push 替换；F-05 的验证依赖「一个 head 含 F-05 的 release run」而非固定 run id；其他 AI 持续 push 会延长/替换队列（Lead 已在 `d8d21460` 记录 blocked 口径）。若 #51068716346 也被取消/失败：看新 run 或等队列稳定；不写“F-05 已关闭”直到有 head 含 F-05 的 release run success + 审计/provenance 证据。
- **不宣称**：不宣称候选 C 冻结/发布/1.0；provenance 非签名；dev-latest 仍滚动预发布；F-05 关闭待 release run 绿 + verify/independent 复评；F-03 一致集/候选 C 由 Lead 决定。
- 并行/修复 AI WIP 未动（除上述已 staged P5 文件随提交入库，已获验收）；本轮未改 crates/scripts/Cargo。
