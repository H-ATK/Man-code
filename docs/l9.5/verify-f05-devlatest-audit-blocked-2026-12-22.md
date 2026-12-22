# F-05/dev-latest 一致集审计：**BLOCKED**（release 511 取消；dev-latest 在变动/非一致；等待下一次 release run）— verify-release

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead：等 **release run 511（`51067275135`，head `a2443e97`）绿且 dev-latest 稳定**后做 F-05 审计（9 资产一致；portable+provenance/sums 核对；`install-verify-artifacts -Strict` findings=0）；**若 run 511 失败/资产仍非一致，立即写清 blocked，不重下/不猜；512 等**；F-05/IR-21 关闭由 independent/Lead；不改 CI/核心；不写通过。
> 本文件：**按 Lead 规则写清 BLOCKED**（21:25 只读 API 核对；**未下载任何资产**）。证据：`verify-f05-release-runs-snapshot-2026-12-22-2125.json`、`verify-f05-devlatest-api-snapshot-2026-12-22-2125.json`；审计工具已备：`scripts/verify-f05-devlatest-audit.ps1`（未执行）。

## 1. 事实（21:25；公开 API；无 gh/token）

- **release run 511 `51067275135`（head `a2443e97`）→ `cancelled`**（updated 2026-12-22T13:24:25Z）；**不是 success** → 按 Lead 规则 **BLOCKED**、不重下/不猜。
- **release run 510 `51067213893`（head `934c502a`）仍 `in_progress`**（updated 13:24:42Z），**正在写 dev-latest**：Linux 3 资产 13:24:20–34Z 更新（rpm `f6748987…` 129,310,466B；tar `0846ba43…` 174,042,431B；deb `2f08d0eb…` 172,845,370B；`SHA256SUMS-linux` `2bcef941…` 291B）；**Windows full/Inno 仍旧（12:42Z，`efd802de…`/`835beff2…`）**；**portable 仍旧 12-12（`baee3aba…` 834,480B）**；**无 `release-provenance.json`**；dev-latest 仍 8 资产、**跨 run 混合/在变动**。
- **新 release run `51068716346`（head `b1d569b8`）`pending`**（created 13:24:25Z；b1d569b8 = 修复 AI 477，含 a2443e97 F-05 hook）→ **下一次 F-05 验证目标**；等 510 完成后再跑。
- 结论：**dev-latest 当前非一致集（portable 旧/无 provenance/跨 run）；F-05/IR-21 未验证；候选 C 未冻结；F-01 OPEN**。**本线未下载资产（portable/provenance/大资产均未下）；未猜证；未改 CI/核心/dist**。

## 2. 下一步（当下一 release run 绿且 dev-latest 稳定为 9 资产）

- 运行 `scripts/verify-f05-devlatest-audit.ps1 -Commit <run head> -RunId <run id> -Download -OutJson docs\l9.5\verify-f05-devlatest-audit-<date>.json`（经本地代理 `127.0.0.1:60721`；下载到 `Man大文件\f05-devlatest-<commit>`，不入库）：
  1. 9 资产齐/同 commit：full/portable（新）/Inno/Linux3/`SHA256SUMS`/`SHA256SUMS-linux`/`release-provenance.json`；API digest ↔ sums 逐行；portable updated_at 非 12-12；
  2. portable zip manifest commit=run head、LICENSE=MITNC-1.0、SBOM=LicenseRef-MITNC-1.0；provenance：commit/run/sums_ok/audit findings=0/is_signed=false/is_release=false；
  3. 干净审计目录（8 资产+两 sums；**不含 provenance**）`install-verify-artifacts -ArtifactsDir <dir> -ExpectCommit <head> -Strict` → **findings=0**；
  4. 只读复核 + 证据入库；F-05/IR-21 是否可关：**independent/Lead**；候选 C 冻结：Lead/independent；F-04 待环境。
- 若下一次 run 仍失败/取消或 dev-latest 仍非 9 资产一致 → 继续写 blocked、不下载，等 510/后续 run。

## 2.1 后续（已解除；22:2x）

- **run `51068716346`（head `b1d569b8`，F-05）completed/success**（13:24:24Z–13:39:59Z；linux-full + windows-full jobs success；windows 步骤 5–12 全 success，含 portable/re-stage/Inno acceptance/audit+provenance）；**dev-latest 9 资产一致**（portable 新 `cb3280e8…` 1,839,485B；`release-provenance.json` 6,205B；`SHA256SUMS` 5 行含 portable 不含 provenance；`SHA256SUMS-linux` 3 行）；本线已下载全部 9 文件并完成独立审计 → **见 `verify-f05-devlatest-audit-b1d569b8-2026-12-22.md`**（strict audit findings=0；provenance 字段符合；portable/tar/deb manifest=b1d569b8）。本 blocked 文件保留为 21:25 历史（511 cancelled/510 在跑/8 资产非一致）。

## 3. 边界

- 未下载资产（portable/provenance/sums/大资产）；未跑 cargo/构建/安装器；未改 CI/核心/dist/共享/他线 WIP；不替 independent/Lead 关 F-05/IR-21；不写通过；候选 C 未冻结；VM≠真机；F-01 保持 OPEN；GAP-25 不整体关闭。
- 关联：`docs/l7/release-ci-hook-request-2026-12-22.md`（F-05 hook 请求/验收）、`docs/l6/repair-477-*`、`docs/l6/repair-476-*`、`a2443e97`（release.yml 改动）、`d58a8356`/`3b779ee8`（Lead 状态）；`parallel-verify-requests-p5-2026-12-22.md` §14；`verify-evidence-package-index-2026-12-22.md` §5.11。
