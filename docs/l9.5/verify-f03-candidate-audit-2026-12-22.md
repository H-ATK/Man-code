# F-03 候选资产集独立只读审计（verify-release；2026-12-22 19:3x；**不是发布/clean-VM 通过**）

> 角色：并行 AI-2 `verify-release`（task-14 续；Lead：等 F-03 提交/资产稳定后做 `install-verify-artifacts -ExpectCommit -Strict` + provenance + stage 复审）。**只读**；未改 dist/资产/核心/CI；未下载 Linux 资产；未跑 cargo/构建/安装器（安装器实跑为修复 AI 证据，本线未复跑）；不替 independent 下结论；不写发布/通过。
> 修复 AI 提交：**`cbd5d1b1`**（F-03 候选资产集重建，C=`0c7224aa`；证据 `docs/l6/repair-469-*`、`docs/l7/release-candidate-assets-2026-12-22.md`）。本线审计在提交后、资产稳定时执行（HEAD `cbd5d1b1`；`dist/out` 19:30–19:32 重建完成；`dist/stage` 19:29:44）。
> 本线审计产物：`verify-f03-artifacts-2026-12-22.json`、`verify-f03-stage-2026-12-22.json`、`verify-f03-provenance-2026-12-22.json`；readiness `verify-release-readiness-2026-12-22-p7.json`；EV `verify-evidence-regen-plan-2026-12-22-p7.json`。

## 1. 审计结果（本线只读复跑）

| 检查 | 命令（只读） | 结果 |
|---|---|---|
| 候选资产集（`dist/out`） | `scripts\install-verify-artifacts.ps1 -ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict -Json docs\l9.5\verify-f03-artifacts-2026-12-22.json` | **exit 0；`verdict: OK (self-consistent for stated expect; not a clean-VM/install pass)`**；findings 0（commit/license/SBOM/sums 对 C=0c7224aa） |
| 本机 stage 包 | `scripts\install-verify-artifacts.ps1 -PackageDir dist\stage -ExpectCommit 0c7224aa -Strict -Json docs\l9.5\verify-f03-stage-2026-12-22.json` | **exit 0；OK**（stage manifest.commit=C；LICENSE/SBOM=MITNC；file hash 一致） |
| Provenance | `dist\provenance.ps1 -ArtifactsDir dist\out -Commit 0c7224aa -Strict -Out docs\l9.5\verify-f03-provenance-2026-12-22.json` | **exit 0**；`assets=4`、`sums_ok=True`、`unlisted=0`；`is_release=false`、`is_signed=false`（生成器口径） |
| 候选标识 | `docs/l7/release-candidate-assets-2026-12-22.md` | **C=`0c7224aa`**（完整 `0c7224aa3618085e933c881c4608ae00812c53102a775d0180f9d4aca8420c51`）；与本机重建输入一致（C..HEAD 在 `crates/Cargo.toml/Cargo.lock/targets/dist` 无差异） |
| 本地产物（`dist/out`） | 列表 | `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`（143.03MB，19:30:05）、`...-portable.zip`（1.69MB，19:23:14）、`ManLang-Setup-0.1.0-x64.exe`（85.56MB，19:32:34）、`SHA256SUMS`（19:32:37）——**旧 12-12/12-13 资产已替换**；**Linux 3 资产不在本地**（在 dev-latest，CI run 502@C） |
| 修复 AI 证据（本线只读核对） | `docs/l6/repair-469-f03-candidate-audit-2026-12-22.json`、`...provenance...json`、`docs/l7/release-candidate-assets-2026-12-22.md` | findings=0；full 解压干净 PATH `--version`=commit C+LLVM 23.1.7、doctor 0/0；候选 Inno 静默装/卸载 residue=0（**本机临时 prefix，非 clean VM**）；provenance 生成（**未上传 CI**） |

## 2. 本线后置审计/readiness 变化（HEAD `cbd5d1b1`）

- `verify-release-readiness-2026-12-22-p7.json`：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（较 p6：DEFECT 4→2，GL10-S4 DEFECT→PARTIAL、REL-02 DEFECT→PARTIAL；REL-01 EVIDENCE_PRESENT；余 DEFECT = GL11D-06 证据漂移、REL-06 元数据漂移；MISSING = REL-04、REL-07；ENV_BLOCKED = GL11D-01/02/03、REL-05；BLOCKED = GL11D-04）。
  - readiness 已按候选 C 判定：`REL-02` = PARTIAL，gaps：Linux 资产未本地化/未本地全量 Strict；dev-latest portable 仍旧 12-12 + provenance 未挂接上传（F-03/F-05 余项）；**不等于 clean-VM/安装通过（F-04 未验）**。
- `verify-evidence-regen-plan-2026-12-22-p7.json`：14 项 **stale 11 / ok 1 / missing 2 / drift 8**（**EV-ARTIFACTS 转 ok**；其余 stale：conformance/realbench×2/h3×2/h2/elf-repro/linux-audit/counts/manifest/verify-audit；missing：**EV-H3-OVERNIGHT、EV-SBOM-LICENSE**；drift 8 仍为旧报告/commit/manifest）。M-01 未做。

## 3. 余项/未完成（F-03 未全关；F-01/F-04/F-05 状态）

1. **Linux 资产未本地化/未全量 Strict（F-03 余项）**：CI run 502（head=C）的 tar.gz/deb/rpm（166/164.8/123.4MB）在 dev-latest；`SHA256SUMS-linux` 与 API digest 已核（修复证据）；**未下载到本地**（网络慢/未批准下载，本线不下载）→ 本地 6 资产+两 sums 的 `-Strict` 尚未做。
2. **dev-latest 非候选状态**：`release.yml` Windows job 不上传 portable → dev-latest portable 仍 12-12 旧（旧 commit/旧许可）；`release-provenance.json` 未挂接上传（F-05 余项；需 CI 改动，Lead/主线/verify 协作；本线不改 CI）。
3. **F-01**：许可/SBOM 修复（`0ad68c9d`）+ 候选 C 重建资产 Strict OK 已具备；**F-03 重建+Strict 前置在本地 Windows 候选集已满足**；Linux 资产本地 Strict/F-03 余项 + independent/Lead 复评 → **F-01 默认等 F-03 全量/Strict + 复评（Lead/independent 定）；本线不自行关闭**。
4. **F-04**：clean VM 安装/升级/回滚/离线**未执行**（本机无 Windows 交互 VM/ISO、无 glibc cloud image；WSL Ubuntu 26.04 为轻量 VM 且 Rust 工具链未成；GHA clean-runner 日志无 gh/token 不可读）；候选 Windows 资产已就绪，可作为后续 F-04 输入；**未跑不写通过**。
5. **F-05**：生成器/审计步骤已落（`20b3299e`）；候选 C provenance JSON 已生成（`docs/l6/repair-469-*`；本线复跑 `verify-f03-provenance-2026-12-22.json`）；**release.yml 挂接上传未做**（余项）。
6. **F-02**：两片已落（D61/Inno 升级-降级-回滚-故障注入 smoke；本机夹具 ALL PASS）；余项（断电/权限/离线/Linux/卸载器损坏/clean VM）未做；离线 smoke 仍缺（REL-04 MISSING）。
7. **F-06/F-07**：已落（审计 SOP；发布说明重写）。

## 3.1 Linux 3 资产下载尝试（19:4x；Lead 批准；**BLOCKED/超时**）

- 详见 `verify-f03-linux-assets-attempt-2026-12-22.md` + `.json`：GitHub API 匿名可达（HTTP 200；dev-latest release 479127198）；`SHA256SUMS-linux`（291B）已下载并与 **API digest 逐行一致**（rpm `e00d2d6a…`、tar `1e25dd6d…`、deb `c3d0e2b1…`）；大资产吞吐 ~34.6KB/s（2MB/60.6s ≈ 2.08MB/min）→ 总 476MB 约 3.6–3.8h → **按 Lead：超时写 blocked、不阻塞；未下载**；本地 6 资产全量 Strict/provenance 仍未做 → **F-03 余项保持；F-01 保持 FIXED_AWAITING_REVIEW/OPEN**。
- **发现（供 Lead/独立评审核对）**：dev-latest `SHA256SUMS` 列 full `d72e2895…`/Inno `be3812f4…`（CI run 502@C）+ **portable `baee3aba…`（旧 12-12）**；本地 F-03 重建 full `c0c73c49…`/Inno `788f5538…`/portable `a377b477…` —— **同 C 的两个 Windows 构建集合不同**；dev-latest 仍非候选一致集（portable 旧 + provenance 未上传）。候选集口径（本地重建 vs CI-run-502；F-04 用哪套/是否重发 dev-latest）需 Lead/independent 明确。

## 4. 边界

- 本审计为**候选资产自洽性**（commit/license/SBOM/sums/zip 结构/exe 清单/provenance）**只读复核**；**不证明**构建来源、**不证明** clean-VM/安装/升级/回滚/离线通过、**不证明**真机/物理 UEFI/板卡/NPU；**不替代** independent 复评与 Lead 验收；**不是发布**（D48 不签名；`is_release=false`）。
- 未下载 Linux 资产；未跑安装器/Inno（修复 AI 证据）；未跑 cargo/测试/构建/全量门；未改 CI/核心/共享/他线 WIP；未写通过；VM≠真机；WSL 非 clean OS。
- 关联：`docs/l7/release-candidate-assets-2026-12-22.md`、`docs/l7/release-candidate-audit.md`（F-06 SOP）、`docs/l7/release-fault-injection-smoke-{d61,inno}.md`、`verify-release-readiness-2026-12-22-p7.json`、`parallel-verify-requests-p5-2026-12-22.md` §6、`verify-evidence-package-index-2026-12-22.md` §5.4。
