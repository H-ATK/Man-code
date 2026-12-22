# F-05/dev-latest 9 资产一致集独立审计（**OK**；run 51068716346 / head b1d569b8；2026-12-22 22:2x；verify-release）

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead：F-05 验证目标改为 **release run 51068716346（head b1d569b8，含 a2443e97 F-05 hook）**；候选 C 目标相应 **b1d569b8**（待 run 绿+一致+独立核后由 Lead 冻结）；**只在一致集稳定后**用代理下载 portable+provenance+sums+按需大资产 → `install-verify-artifacts -Strict` findings=0、portable manifest=C/LICENSE/SBOM、provenance commit/run/sums_ok/audit 0/is_signed=false/is_release=false；**F-05/IR-21 是否可关由 independent/Lead；F-01 保持 OPEN；不改 CI/核心/dist；不写通过**。
> 本文件：**22:2x 只读独立审计**（经代理 `127.0.0.1:60721` 下载到 `Man大文件\f05-devlatest-b1d569b8`，**不入库**；审计目录硬链接 `Man大文件\f05-devlatest-audit-b1d569b8`；**未改 dist/CI/核心**；未跑安装器/cargo）。证据：`verify-f05-devlatest-audit-b1d569b8-2026-12-22.json`、`verify-f05-devlatest-strict-b1d569b8-2026-12-22.json`、`verify-f05-devlatest-provenance-regen-b1d569b8-2026-12-22.json`、`verify-f05-devlatest-b1d569b8-SHA256SUMS{,-linux}.txt`、API 快照（run/jobs/dev-latest/check-runs）。
> 前置：`verify-f05-devlatest-audit-blocked-2026-12-22.*`（21:25：511 cancelled/510 in_progress/dev-latest 8 资产非一致 → blocked；**本次 51068716346 成功后解除**）。

## 1. run / 资产一致性（API + 下载 + sums + provenance 交叉）

- **run `51068716346`（head `b1d569b8`）**：completed/**success**（13:24:24Z–13:39:59Z）；jobs：linux-full (ubuntu) success（13:29:46–13:35:42Z）、windows-full (windows) success（13:35:45–13:39:58Z）；windows-full 步骤 5–12 全 success：Build+package full → **Build portable** → **Re-stage full** → Inno Setup → FULL Inno acceptance → clean-PATH sanity → Upload → **Audit dev-latest set + generate/upload release-provenance.json**；check-runs（b1d569b8）：6 项全 success（含 release linux-full/windows-full 与 ci test jobs）。
- **dev-latest 9 资产**（API 22:22 快照；updated 13:39:53Z；全部同 run/commit `b1d569b8`；**下载文件 SHA256 = API digest 逐项一致**）：

| 资产 | 字节 | SHA256（API=下载=sums/provenance） | API updated (UTC) |
|---|---|---|---|
| `man-lang-0.1.0-1.x86_64.rpm` | 129,310,021 | `e4415cf149784aad61b1d51985406ee539e66cdd518a21d5dfed0c0044395570` | 13:35:30Z |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,031,668 | `802addbf63ab2b546c37c0415c432bb6ec214d0d6aa12503aa0e1e46812ce6f5` | 13:35:37Z |
| `man-lang_0.1.0_amd64.deb` | 172,845,354 | `9eeb81ae32eb8f2641f6eb06295a4a5c1c74faf9ffcc8a2608847b8ca415e970` | 13:35:31Z |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 153,457,027 | `71f1f384a3f57c84136a961aa988b96a479e99a8141e682f23caeeb2b213f8bf` | 13:39:40Z |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | **1,839,485** | **`cb3280e846754e7b4b6acce6f76defcfe920cada530f5dbe6158208db870cbae`**（旧 `baee3aba…` 834,480 已替换） | 13:39:35Z |
| `ManLang-Setup-0.1.0-x64.exe` | 89,787,847 | `94a8c4802c83422a0600a7144f410e656295229a3ee8ce92e04df7da7b13fe99` | 13:39:40Z |
| `SHA256SUMS` | 514 | `15f87f0db24550850e3084844b933ede1f79b3c9cbda9ac45356905ecdeaf58c` | 13:39:43Z |
| `SHA256SUMS-linux` | 291 | `15cb9514d919532c39243b21de4f75ffab9315ecca43f8501a9df2633186a396` | 13:35:39Z |
| `release-provenance.json` | 6,205 | `3ed9c0e042d87cabafd9fcbd1c17f97a36035e31942ccf59ef8cf1ef0eb906ae` | 13:39:53Z |

- **sums**：`SHA256SUMS` **5 行**（deb/rpm/full/portable 新/Inno；**不含 provenance**；`SHA256SUMS-linux` 3 行 rpm/tar/deb）；逐行 = API digest = 下载文件 hash；**provenance 的 `sha256sums[].entries` 与两 sums 逐行一致**（`ok=true`；`mismatches=[]`/`missing=[]`；`unlisted_in_sums=0`）；provenance 存档 `docs/l9.5/f05-dev-latest-provenance-b1d569b8-2026-12-22.json` 与 dev-latest 下载件 **字节一致**（sha256 `3ed9c0e0…`）。

## 2. 原件 commit / LICENSE / SBOM（下载核对）

- **portable zip**（1,839,485B；entries 7：LICENSE/manifest.json/mans.lock/mans.toml/README.md/sbom.spdx.json/bin/lanc.exe）：`manifest.commit=b1d569b8545131db…`、`version=0.1.0`、`kind=portable-zip`、`host=x86_64-pc-windows-msvc`、`llvm=unknown`（slim 无 LLVM，预期）；`LICENSE` **MITNC-1.0 + NO CLAUDE**；`sbom.spdx.json` **LicenseRef-MITNC-1.0**（无旧 MIT-only）。
- **full zip**：strict 审计通过（`manifest.commit=b1d569b8`；LICENSE/SBOM=MITNC；forbidden 0；manifest files 448）；**tar** 内 `manifest.json` commit=`b1d569b8…`、llvm 23.1.7、host linux-x86_64；**deb** 内 `./usr/lib/man-lang/manifest.json` commit=`b1d569b8…`、llvm 23.1.7。
- **rpm**：仅魔数/sums/API/provenance（无 rpm 工具，载荷未本地读；CI job 断言）；**Inno**：内部未本地读（CI step 9 FULL Inno acceptance + step 10 clean-PATH sanity 均 success；provenance digest/CI run 绑定）→ 限制见 §5。

## 3. Provenance 字段核对（dev-latest 下载件 = 存档）

- `schema=man-release-provenance/v1`；`generated_at=2026-12-22T13:39:52Z`；**`commit.full=b1d569b8545131db…`（short b1d569b8，source GITHUB_SHA）**；**`ci.run_id=51068716346`**（run_url `.../actions/runs/51068716346`；ref main；workflow release；repo H-ATK/Man-code）；**`is_signed=false`、`is_release=false`**；**`sums_ok=true`**；`unlisted_in_sums=[]`；assets=8（6 载荷 + 2 sums；不含 provenance 自身）；`audit.findings=0`、`audit.verdict=OK (self-consistent for stated expect; not a clean-VM/install pass)`、`audit.expect_commit=b1d569b8`、`audit.mode=artifacts`（audit JSON 7,927B，sha256 `a96b23ed…`）；`llvm` 字段为空（"no manifest.json in artifacts dir; LLVM version unknown here"——provenance 生成器口径，非错误）；`limits` 声明 self-consistency only/非签名/非发布/候选需重建审计。
- **regen 佐证**：本线对审计目录（8 资产+两 sums）跑 `dist/provenance.ps1 -Commit b1d569b8 -RunId 51068716346 -Strict` → **exit 0**（assets=8、sums_ok=True、unlisted=0）；与 CI provenance 的 commit/run/sums 交叉一致（audit sha/generated_at 因重新生成而不同，属预期）。

## 4. 严格审计（F-05 核心）

- 干净审计目录（**8 资产 + 2 sums；不含 provenance**；硬链接）`install-verify-artifacts -ArtifactsDir <auditdir> -ExpectCommit b1d569b8 -Strict` → **exit 0 / `verdict: OK (self-consistent for stated expect; not a clean-VM/install pass)`；findings=0**（`verify-f05-devlatest-strict-b1d569b8-2026-12-22.json`）。
- **结论**：**dev-latest 9 资产一致**（同 run/commit b1d569b8；full/portable 新/Inno/Linux3/两 sums/provenance）；portable 新 digest `cb3280e8…` 且 manifest=C/LICENSE=MITNC/SBOM=LicenseRef-MITNC-1.0；provenance commit/run/sums_ok/audit findings=0/is_signed=false/is_release=false 全部符合；**F-05 端到端验证在 verify 侧独立复核通过（证据就绪）**。

## 5. 限制 / 未做（如实）

- 本审计 = **self-consistency** 只读复核；**不证明** clean-VM/安装/升级/回滚/离线（**F-04 未执行**；Windows 交互 VM ISO/许可、glibc cloud image、WSL Rust 未成）；**不证明**发布/1.0。
- **Inno 内部**（unins/安装载荷）与 **rpm 载荷** 未本地读（CI step 9/10 acceptance + CI 断言 + provenance digest 为间接证据；Inno 兼容性/卸载器损坏等见 F-02 修复证据）；full zip 的 manifest/LICENSE/SBOM 由 strict 审计校验；tar/deb manifest 已读。
- provenance **非签名**（D48）、**非发布声明**（is_signed/is_release=false）；dev-latest 仍滚动预发布；**候选 C 目标 b1d569b8，未冻结**（待 Lead/independent 按 IR-19/IR-21 冻结；含 a2443e97 F-05 hook）；**F-05/IR-21 是否可关由 independent/Lead**；**F-01 保持 OPEN**（F-03 余项/F-04/independent）；**IR-05/IR-15 = FIXED_AWAITING_REVIEW**（待 C 绑定 + 独立签核；artifact 401 限制 Lead 接受）；**GAP-25 不整体关闭**。
- 未下载 cloud image/Windows ISO；未重下旧资产；未改 CI/核心/dist；未跑 cargo/构建/安装器/全量门；不写通过；VM≠真机；WSL 非 clean OS。

## 6. 产物/关联

- 下载目录（不入库）：`Man大文件\f05-devlatest-b1d569b8`（9 文件，全部 SHA256 与 API/sums/provenance 一致）；审计目录：`Man大文件\f05-devlatest-audit-b1d569b8`（8 资产+两 sums）。
- 证据：`verify-f05-devlatest-audit-b1d569b8-2026-12-22.{md,json}`；`verify-f05-devlatest-strict-b1d569b8-2026-12-22.json`；`verify-f05-devlatest-provenance-regen-b1d569b8-2026-12-22.json`；`verify-f05-devlatest-b1d569b8-SHA256SUMS{,-linux}.txt`；API 快照 `verify-f05-release-run-51068716346-snapshot-2026-12-22.json`、`...-jobs-snapshot...json`、`verify-f05-devlatest-api-snapshot-2026-12-22-2222.json`、`verify-f05-checkruns-b1d569b8-snapshot-2026-12-22.json`。
- 关联：`docs/l9.5/f05-release-hook-2026-12-22.md`（主线 R10 回填）、`docs/l9.5/f05-dev-latest-provenance-b1d569b8-2026-12-22.json`、`docs/l7/release-ci-hook-request-2026-12-22.md`、`docs/l7/release-candidate-audit.md`（F-06 SOP）、`docs/l9.5/verify-f05-devlatest-audit-blocked-2026-12-22.md`（已解除）。
