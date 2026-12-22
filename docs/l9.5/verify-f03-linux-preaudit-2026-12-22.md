# F-03 Linux 3 资产预审（Lead 代理下载快照；**D107：pre-audit only，非候选一致集/非 clean-VM**）

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead 用系统代理 `127.0.0.1:60721` 后台下载 Linux 3 资产到 `C:\Users\20823\Desktop\Man大文件\f03-linux-0c7224aa`（19:45–19:50 完成），要求用**当前 sums/API**重做 F-03 Linux 预审（不要用 19:39 旧 sums）。**只读预审**；未改资产/CI/核心；未下载 cloud image/Windows ISO；未跑 cargo/构建/安装器；不替 independent 下结论；不写通过。
> **关键发现（与 Lead 同步）**：下载的 Linux 3 资产**不是 C=`0c7224aa`**，而是 **`8a7c77e5`**（release run `51047261667` head=`8a7c77e5`，success，11:35:22Z–11:48:15Z；Linux 11:43Z 更新、Windows full/Inno 11:48Z 更新）；dev-latest 当前 `portable` 仍旧 12-12、无 `release-provenance.json` → **仍非一致集**；**候选 C 未冻结**；`a7ae78bf` 的 release run `51049235290` 仍在跑（11:56Z 更新）→ dev-latest 仍可能变动；**D107 不变；F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN；F-03 未全关；F-04 待**。
> 证据：`verify-f03-linux-preaudit-2026-12-22.json`（audit）、`verify-f03-linux-preaudit-provenance-2026-12-22.json`；当前 sums：`verify-f03-devlatest-2026-12-22-1948-SHA256SUMS-linux.txt`（sha256 `d2e636c6…`）、`...-SHA256SUMS.txt`（`416ca50c…`）；API/runs 快照：`verify-f03-devlatest-release-api-snapshot-2026-12-22.json`、`verify-f03-devlatest-release-runs-snapshot-2026-12-22.json`、`verify-f03-devlatest-ci-runs-snapshot-2026-12-22.json`。

## 1. 下载快照与摘要核对（当前 dev-latest；非旧 sums）

| 资产 | 字节 | SHA256（下载文件 = API digest = SHA256SUMS-linux 行） | dev-latest 更新时间（UTC） |
|---|---|---|---|
| `man-lang-0.1.0-1.x86_64.rpm` | 129,303,741 | `bc9c91964509b3014dd717a266e205e3f75bca089bb20eed93967a8347b3efd9` | 11:43:09Z |
| `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 174,033,158 | `44352886b17938044ff05a3e0010a73fe8eea91197ea15c8b616fb5bef8375f4` | 11:43:10Z |
| `man-lang_0.1.0_amd64.deb` | 172,845,304 | `45fa32cfed2942abe232f053d3e89a22df7675ac425a82198e863150715c8592` | 11:43:12Z |
| `SHA256SUMS-linux`（291B） | — | `d2e636c68e9e5db8fa75c563a08df3d9d32157029abd3f708cec99eb234b0ce5`（= API digest） | 11:43:14Z |

- **旧预期已过时**：19:39 的 `e00d2d6a…`/`1e25dd6d…`/`c3d0e2b1…` 与旧 `SHA256SUMS-linux`（`40c0a7c2…`）对应 CI run 502 / C=`0c7224aa`；dev-latest 在 **19:43/19:48** 被 release run `51047261667`（head `8a7c77e5`）更新覆盖 → 当前下载文件与当前 sums/API 一致（Lead 的 `SHA256SUMS-linux.new` = 本线下载的当前 sums，sha256 `d2e636c6…`；3 行逐行匹配）。
- dev-latest 当前 `SHA256SUMS`（sha256 `416ca50c…`）列：new deb/rpm（上述）+ **full `17c79c2a…`（153,457,029B，11:48:04Z）** + **Inno `b1f9177e…`（89,787,193B，11:48:03Z）** + **portable `baee3aba…`（834,480B，12-12 旧，12:08:37Z）** → 混合（portable 旧 + 无 provenance）。

## 2. 预审结果（只读；当前快照 = `8a7c77e5`）

- **原件 commit 验证**：`tar.gz` 内 `manifest.json` = `{schema:1, product:man-lang, version:0.1.0, commit:"8a7c77e58557ecbb4d4634ca6ba3855c99317f68e6f9078799d5f3402981b0dd", llvm:"23.1.7", host:"linux-x86_64", kind:"portable-tar-full", llvm_bundled:true, ...}`；`deb` 内 `data.tar.gz` 的 `./usr/lib/man-lang/manifest.json` 同为 **commit `8a7c77e5…`、llvm 23.1.7**（`./usr/lib/man-lang/LICENSE`、`./usr/share/man-lang/LICENSE`、`./usr/bin/lanc`、`./usr/lib/man-lang/bin/lanc` 在包内）；**rpm 载荷 manifest 未本地读取**（无 rpm 工具；仅魔数/大小/sums/API 核对；CI job 有 `manifest.commit==GITHUB_SHA` 断言）。
- **干净预审目录**：`C:\Users\20823\Desktop\Man大文件\f03-linux-preaudit-verify`（3 资产硬链接 + 当前 `SHA256SUMS-linux`；不改原下载目录）。
  - `scripts\install-verify-artifacts.ps1 -ArtifactsDir <预审目录> -ExpectCommit 8a7c77e5 -Strict` → **exit 0 / `verdict: OK (self-consistent for stated expect; not a clean-VM/install pass)`；findings 0**（sums 逐行、rpm/ar-deb/gzip 魔数、大小、unlisted；不校验 deb/rpm 内部清单/依赖/SBOM——**Linux SBOM/许可内部项未本地审计**；tar/deb manifest commit 已由本线单独读取核对）。
  - `dist\provenance.ps1 -ArtifactsDir <预审目录> -Commit 8a7c77e5 -Strict` → **exit 0**（assets=4：3 资产 + `SHA256SUMS-linux`；`sums_ok=True`、`unlisted=0`、`commit=8a7c77e5`；`is_release=false`/`is_signed=false`）。
- **预审结论**：下载到的 Linux 3 资产**文件完整、摘要与当前 dev-latest sums/API 一致、tar/deb 内 manifest commit=`8a7c77e5`、预审目录 sums/魔数/provenance 通过**；但：① 这是 **`8a7c77e5` 构建**（非 `0c7224aa`；candidate C 未冻结）；② **dev-latest 仍非一致集**（portable 旧 12-12、无 provenance；Windows full/Inno 与 Linux 同 run=8a7c77e5 但 portable 不在；`a7ae78bf` release 在途可能再改）；③ **pre-audit only**——不构成候选集验收/clean-VM/安装/升级/回滚/离线证据；④ F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN；F-03 未全关；F-04 待。

## 3. 当前 dev-latest 一致性（D107）

| 资产 | 当前 dev-latest | 来源（推/证） | 一致？ |
|---|---|---|---|
| Linux tar/deb/rpm | new（`bc9c9196…`/`44352886…`/`45fa32cf…`） | release run `51047261667` head `8a7c77e5`（tar/deb manifest 直接核对） | 同 run |
| Windows full / Inno | new（`17c79c2a…` 153,457,029B / `b1f9177e…` 89,787,193B） | 同 run 的 windows-full（needs linux-full；11:48Z 上传；时间/同 run 推断，未下载读 manifest） | 同 run（推断） |
| portable | **旧 12-12**（`baee3aba…` 834,480B） | 旧发布；release.yml Windows job 不上传 portable | **否** |
| `release-provenance.json` | **缺** | 未挂接上传（F-05/CI） | **否** |
| `SHA256SUMS` | 混合（含旧 portable） | updated 11:48Z | **否** |
| 另一在途 | `a7ae78bf` release run `51049235290` in_progress（created 11:45:50Z） | 完成后可能再覆盖 dev-latest | 未冻结 |

→ **D107 不合格**：候选 C 必须一致 CI/dev-latest 发布集；当前 dev-latest 不满足；**候选 C 未冻结**（`0c7224aa` 已被 dev-latest 更新覆盖；`8a7c77e5` 为当前快照；`a7ae78bf` 在途）；需 **F-05/CI 挂接 portable+provenance** 一致重发（主线/Lead）；最终一致集确定后需**重新预审**（届时 sums/digests 会再变）。

## 3.1 20:1x 过时声明（IR-19）

- `a7ae78bf` release `51049235290`（success，12:02:16Z）已再次更新 dev-latest：Linux `596f18d0…`/`16d0475a…`/`80432b9d…`、Windows full `c16bbe2a…`、Inno `14a0f63f…`、portable 仍旧 `baee3aba…`、`SHA256SUMS` `77636b27…`、`SHA256SUMS-linux` `3f2891af…`、无 provenance；20:14:48Z dev-latest 又在变动（assets=5；release `51053611357`@`35f94e98` in_progress、`51054349749`@`7f994150` pending）。→ **本文件预审的 `8a7c77e5` 快照已过时**（仅 pre-audit 历史）；**候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`（IR-19）**；候选 C 未冻结；**按 Lead 不重下资产**；最终一致集确定后**重新预审**；**F-05/CI 挂 portable+provenance=头号卡点**；**F-01 保持 OPEN**；**F-04 待**。

## 3.2 20:2x 本地 Windows 候选集污染（与 Linux 预审无关；但影响本地 pre-audit）

- `dist/out`/`Man大文件 dist-out` 20:17–20:19 被 F-02 Inno smoke 夹具替换（0.1.0/0.1.1 2.01MB；真候选 Inno 85.56MB 缺失；SHA256SUMS 旧）→ **本地 F-03 pre-audit 失效**；readiness p11/p12 **REL-02/GL10-S4 DEFECT**（非误报）；`dist/stage` 已恢复（448/0；Strict OK）；详见 `verify-f03-local-preaudit-contamination-2026-12-22.md`、P5 §12、事实索引 §5.10。本文件 Linux 预审（8a7c77e5）仅 pre-audit 历史，不因此改变；候选 C/IR-19 不变；F-01 保持 OPEN；**independent task-18：IR-20 本地 pre-audit 标废；IR-05/IR-15 = FIXED_AWAITING_REVIEW**（接受 API/notice/skip/源码审计；artifact 401 限制；仍非关闭；GAP-25 不整体关闭）。**20:46 恢复**：修复 AI 从 stage 重建真 Inno（85.56MB/`788f5538…` 同 hash）、清夹具、SHA256SUMS 20:46:16 重算；本线 Strict/provenance/stage 复审 **OK**；readiness p13/p14 **EVIDENCE 1/PARTIAL 21/DEFECT 2**（GL11D-06/REL-06）；本地 pre-audit 恢复但**仅 pre-audit**；F-01 仍 OPEN；事件/IR-20 记录保留（见污染 MD §5）。

## 4. 边界

- 本次仅**只读预审** Lead 下载快照；未下载云镜像/Windows ISO；未跑 cargo/构建/安装器/clean VM；未改 CI/核心/dist；未改 Lead 下载目录（仅硬链接到独立预审目录）；未写通过；VM≠真机；WSL 非 clean OS；F-01 保持 FIXED_AWAITING_REVIEW/OPEN；F-03 未全关；F-04 待；候选 C 未冻结；IR 结论归 independent/Lead。
- 关联：`verify-f03-linux-assets-attempt-2026-12-22.md`（旧预期/直连 BLOCKED）、`verify-f03-candidate-audit-2026-12-22.md`、`verify-release-readiness-2026-12-22-p9.json`、`parallel-verify-requests-p5-2026-12-22.md` §9、`verify-evidence-package-index-2026-12-22.md` §5.7。
