# 修复 488（新窗口 485–524 / 项目 488）：C+3 release 触发/第 10 项上传 请求（需 token；D114）——2026-12-23

> **更新（18:5x，D115）**：E3 `f989ef49` CI 红 → **E3 作废**；C+3 候选/release head = **E4**（E3 + 仅 checks.rs test-only 夹具；verify push 且 CI 绿后）。**触发 release 前必须确认 candidate-c3 head=E4、不得用 E3**；其余步骤同上（`-Commit <E4>`，归档 `candidate-c3-<E4>`）。详见 `docs/l6/repair-489-e4-update-2026-12-23.md`。

> 修复 AI 新窗口（485–524）第 4 轮；项目 **488**；goal 轮次 2/40。
> 状态：**C+3 未构建/未冻结/未发布**；E3=`f989ef49`（`candidate-c3` 分支）与工具均已就绪；**唯一阻塞 = release 触发 + dev-latest 第 10 项上传需要 GitHub token**（修复侧环境**无 `gh` CLI、无 `GH_TOKEN`**；`workflow_dispatch` 不能匿名触发）。
> 口径：不写 release-ready/发布；C+2 仍缺陷候选；不改 C/C+1/C+2 归档；不静默换构建路径。

## 1. 当前状态（已确认）

- **E3**：`origin/candidate-c3` = **`f989ef49`**（`C+3 证据 E3——base E2 be292d70 + repair-485 28cecbb6；10 项（9+install.sh）`；前驱 `3258dd67` C+3 源；diff vs E2 仅 repair-485 delta + C+3 证据/docs；无 crates/CI/B5）。
- **交付 installer**：`dist/linux/install.sh` sha256 **`38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**（33,373B；`28cecbb6`；verify clean VM 19/19 复测快照同 hash；verify `66659c02` 交付确认）。
- **工具就绪**：`dist/c3_postprocess.ps1`（486/487 已提交；干跑 PASS：SHA256SUMS 6 行→audit Strict findings=0→provenance assets=9/sums_ok/unlisted=0→归档 10 项+ARCHIVE-SHA256+README）；verify `verify-c3-10th-asset-tool-dryrun-2026-12-23.json`（OK）与 `verify-c3-runbook-2026-12-23.md`。
- **release run 现状**：`run 541`（`28cecbb6`, push main）success、`542`（`b7ed0596`, push main）success、`543`（`fa51d4a8`, push main）queued/in progress — **均为 main 推送触发，不是 C+3**（非 E3、非 10 项）；它们会移动 dev-latest（rolling）。**尚无 `candidate-c3` 的 workflow_dispatch run**。

## 2. 需要 token 持有者（Lead/用户）执行

> `release.yml` 已确认 `on: workflow_dispatch: {}`（+ push main）；`candidate-c3` 分支 = E3 `f989ef49`。

1. **等 `run 543`（main）结束**（避免与 C+3 上传互踩 dev-latest）。
2. **触发 C+3 release**（workflow_dispatch，ref=`candidate-c3`；head 必须 `f989ef49`）：
   - `gh workflow run release.yml --ref candidate-c3`（或 API `POST /repos/H-ATK/Man-code/actions/workflows/release.yml/dispatches` `{"ref":"candidate-c3"}`）；记录 **run id**；等 success（GHA 上传 **9 项**到 dev-latest：full/portable/Inno/tar/deb/rpm/SHA256SUMS/SHA256SUMS-linux；Windows zip manifest commit 应为 `f989ef49`）。
3. **下载 9 资产**到临时目录（~600MB；`gh release download dev-latest --dir <c3-assets>` 或 curl；须为 run head=`f989ef49` 的 9 项，勿混入 main run 的中间态）。
4. **post-process + 归档**（本地；无需 token；修复侧可执行，若把目录/run id 给 repair）：
   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File dist\c3_postprocess.ps1 `
       -ArtifactsDir <c3-assets> -InstallSh dist\linux\install.sh `
       -Commit f989ef4981c007161710019178c614fc8569a9bc23242f5c8710467f6d3ea77d `
       -RunId <C+3 run id> -ArchiveDir "C:\Users\20823\Desktop\Man大文件\candidate-c3-f989ef49"
   ```
   期望：`install.sh sha256 matches expected`；`SHA256SUMS` 6 行；audit `-Strict -ExpectCommit f989ef49` findings=0；provenance assets=9/sums_ok/unlisted=0/commit=f989ef49/run=<C+3 run>；归档 10 项 + `ARCHIVE-SHA256.json` + `ARCHIVE-README.md` + audit 附件；`C+3 POST-PROCESS PASS`。
5. **上传第 10 项/新 sums/provenance 到 dev-latest**（token）：
   ```
   gh release upload dev-latest <c3-assets>\install.sh <c3-assets>\SHA256SUMS <c3-assets>\release-provenance.json --clobber
   ```
   然后核对 dev-latest：10 项（含 install.sh `38645def…`）、`SHA256SUMS` 6 行、provenance assets=9/run=<C+3 run>；**或**直接以归档 `candidate-c3-f989ef49` 为交付面（verify 以 10 项归档下载→audit）。
6. **verify**：下载 10 项（交付面）→ `install-verify-artifacts -Strict -AuditLinuxInternals -ExpectCommit f989ef49`/audit-packages/clean-SDK/WSL rpm → **clean VM：C+3 tar + 交付 `install.sh`**（记录两 hash）→ FI-FIND-01/02 19/19 主链 + C+3 fresh/升级/回滚/卸载/零残留 → 证据 `verify-c3-*`/readiness → **independent P11** → Lead 冻结。

## 3. 若 release 路径持续阻塞（D114 备选）

- 按 D114：「退回“本地重打+归档”须另行告知 P11（显式声明，不静默换）」——**需 Lead/用户明确授权**；修复侧可执行本地重打（本地构建 9 项 + install.sh → 10 项/audit/provenance/归档，provenance 无真实 CI run id/run_url，需在证据/P11 显式标注、不得冒充 GHA run；且须确认 E3 构建环境/身份可选）。**未获授权前不执行**。
- 若不做本地重打：C+3 停在「E3+工具就绪、等 release 触发/token」；C+2 保持缺陷候选/非 release-ready；不写 C+3 通过/发布。

## 4. 边界/待修

- **修复侧可做已尽**（FI-FIND-01/02 已修+clean VM 19/19；C+3 post-process 工具就绪+干跑 PASS；488 为 token 请求）。待：**Lead/用户 token 触发 candidate-c3 release** → 第 10 项/sums/provenance/归档 → verify clean VM → independent P11 → Lead 冻结。
- 其他（F-02 余项/IR-29/临时目录/§18.8/H3/29FI）按 owner/verify/环境；**Gate-L 未过、无发布、1.0 未完成**。
