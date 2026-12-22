# 待修专项第 465 轮（修复 AI 新窗口 463–502 第 3 轮）：F-05 provenance 生成器 + F-06 候选资产审计步骤（2026-12-22）

> 修复 AI 新窗口（463–502）第 3 轮；项目 **465**；goal 轮次头 3/40。
> 来源：待修 **F-05 发布 provenance 工件**（随 dev-latest 归档 commit/run id/LLVM 版本/资产 digest/SHA256 校验；来源可复核，不写发布完成）与 **F-06 候选资产审计步骤**（候选 commit 上运行 `install-verify-artifacts.ps1 -ExpectCommit -Strict` 并存档；不合格不进入 VM/发布）。
> 范围：新增 `dist/provenance.ps1`、`docs/l7/release-candidate-audit.md`；**不碰语言核心/CI workflow/主线 WIP**；CI 挂接（`release.yml`）属 Lead/verify-release（在 F-05 余项与证据中如实标注）。

## 1. F-05：`dist/provenance.ps1`（release-provenance.json 生成器）

- 输入：`-ArtifactsDir <dir>`（默认 `dist\out`）、`-Commit`（默认 `git rev-parse HEAD`）、`-RunId/-Ref/-Workflow`（默认 `GITHUB_RUN_ID`/`GITHUB_REF_NAME`/`GITHUB_WORKFLOW`）、`-AuditJson`（可选，纳入本次审计 JSON 的 path/bytes/sha256/findings/verdict）、`-Out`（默认 `<dir>\release-provenance.json`）、`-Strict`。
- 输出 `man-release-provenance/v1`：`commit{full,short,source}`、`ci{run_id,run_url,ref,workflow,server,repository}`、`llvm{version,note}`（有 `manifest.json` 时取之，否则 unknown）、`assets[{name,bytes,sha256}]`、`sha256sums[{file,sha256,bytes,entries[{name,expected,actual,present,match}],mismatches,missing,ok}]`、`sums_ok`、`unlisted_in_sums`、`audit`、`manifest`（version/commit/llvm/kind/host + `manifest_commit_matches`）、`limits[]`；**固定 `is_signed=false`、`is_release=false`** 与边界说明（provenance ≠ 签名 ≠ 发布；不证明 build-from-commit）。
- 行为：枚举资产（排除输出自身）、逐文件 SHA256、解析 `SHA256SUMS`/`SHA256SUMS-linux` 逐行校验（mismatch/missing/未列）、`-Strict` 在 sums 缺失或不匹配时 exit 2；输出 UTF-8 无 BOM JSON。PowerShell 5.1 兼容、ASCII-only（同 `dist/sbom.ps1`/`package.ps1` 约定）。

## 2. F-06：`docs/l7/release-candidate-audit.md`（候选资产审计步骤）

- 4 步 SOP：前置（候选 commit、F-03 重建资产、非门中、归档目录）→ 2.1 `install-verify-artifacts.ps1 -ArtifactsDir <dir> -ExpectCommit <C> -Strict -Json <归档>\install-verify-artifacts.json` → 2.2 `dist\provenance.ps1 ... -AuditJson <上述 JSON> -Out <归档>\release-provenance.json -Strict` → 2.3 归档（审计 JSON + provenance + run id/commit/清单；大二进制/SBOM 不入库）→ 2.4 决策表（**任何 `-Strict` finding/commit 不符/旧产物 → 不合格，禁止进入 VM/发布**；通过仅表示可进入 F-04，仍非发布）。
- 边界：只读自洽、不证明构建来源、不是签名/发布、不宣称 1.0 完成；环境类仍 `ENV_BLOCKED`；明确当前**尚未在候选 commit 执行**（F-03 未做）。

## 3. 验证（本机实测；`powershell` 5.1）

- **good（合成资产：a.txt/b.bin + 正确 SHA256SUMS）**：`exit 0`；`sums_ok=true`、`assets=3`（含 SHA256SUMS）、`unlisted=[]`、`entries match=true`、`commit.short=abcdef12`、`ci.run_id=123456`、`is_release=false`、`is_signed=false`、`limits` 4 条；JSON 可被 `json.load` 解析。
- **bad（篡改 a.txt 的 sums）**：`sums_ok=false`、`mismatches=['a.txt']`、`ok=false`；`-Strict` → **exit 2**（严格门生效）。
- **真实 `dist/out`（旧产物，非候选）**：`exit 0`（非 Strict）；`assets=5`、`sums_ok=false`（`man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`、`portable.zip` 与 `SHA256SUMS` 不符）、`unlisted_in_sums=['ManLang-Setup-0.1.0-x64.exe']`（Inno 未列入）、`manifest=None` → `llvm=unknown`；与 F-03/F-01 记录一致（**旧产物不可作候选证据**）。
- 未执行：候选 commit 上真实重建资产后的 2.1/2.2（需 F-03）；CI `release.yml` 挂接（需 Lead/verify-release；见 §4）。
- 静态：脚本 ASCII-only、UTF-8 输出无 BOM；runbook 无“已发布/可用/真机全验/1.0 完成”正向断言（仅否定/边界）；不手写当前测试数/诊断码。

## 4. 待修清单同步

- **删除 F-06**（审计步骤 + runbook 已落并给出可执行命令/决策表/归档要求）。
- **F-05 保留为余项**（不虚报完成）：生成器 `dist/provenance.ps1` + 步骤已落并实测；**剩：`release.yml` 在 dev-latest 发布时生成并上传 `release-provenance.json`**（CI 改动属 Lead/verify-release；修复 AI 不碰 workflow）。
- 其余 F-02/F-03/F-04、DAP flake、临时目录、§18.8、DAP 长期不动。

## 5. 主线 / 发布 / 计数（2026-12-22 18:5x）

- 主线 B4-R5 进行中；B4-R4 收口 `d78d3c94`；`72b245ad` 记录 F-01 已提交待 verify/independent 复评；**Gate-L 未过、无发布、1.0 未完成**。
- dev-latest：`afd2f32f` 成功（09:55:40Z）；`0ad68c9d`（F-01）release in_progress；portable 旧资产待 F-03。
- 计数：本轮不改测试数；以 `manifest` 为准。锁：本轮无竞争（取锁→提交→释放；仅释放自己 owner 的锁）。
