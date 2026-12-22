# 待修专项第 469 轮（修复 AI 新窗口 463–502 第 7 轮）：F-03 候选发布资产集重建 + Strict 审计 + provenance（2026-12-22）

> 修复 AI 新窗口（463–502）第 7 轮；项目 **469**；goal 轮次头 8/40（18:50 用户恢复后首轮）。
> 来源：待修 **F-03 候选发布资产集重建**（`dist/out` full/portable 与 `SHA256SUMS` 不一致、Inno 未列、zip manifest commit 旧；候选 commit 上重建并逐项校验；`install-verify-artifacts.ps1` 可复用）。用户 18:50 恢复后指定「F-03 优先」。
> 范围：重建本机 `dist/out` 候选 Windows 资产（portable/full/Inno）+ `SHA256SUMS`；审计/ provenance 证据 JSON 入库 `docs/l6`；文档 `docs/l7/release-candidate-assets-2026-12-22.md`；**不碰语言核心/CI workflow/主线 WIP**。

## 1. 候选标识与输入

- **候选 C = `0c7224aa3618085e933c881c4608ae00812c53102a775d0180f9d4aca8420c51`**（短 `0c7224aa`；release workflow run **502** id `51032470153` head=C，success，10:19:47–10:36:31 UTC；含 F-01/F-07/F-05/F-06/DAP/F-02 两片）。
- `crates/**`、`Cargo.toml`、`Cargo.lock`、`targets/**`、`dist/**` 在 `C..HEAD` 无差异（`git log` 为空；树内 WIP 仅 `.github/ci.yml`、`scripts/verify-*`、docs，不是构建输入）→ 本机重建输入 == C。
- 环境：cargo 1.100.1；LLVM 23.1.7（`C:\Users\20823\llvm\bin`）；ISCC 6.7.3（`%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe`）；VS/UCRT/SDK libs 可用；无主线门/锁。

## 2. 重建（清掉旧 12-12/12-13 资产）

| 资产 | 旧状态 | 新状态（C） |
|---|---|---|
| portable zip | 0.9MB 12-13（旧 commit，旧许可） | **本机重建**：1,772,132 B，sha256 `a377b477…dc89b1`；`--version` commit C（slim 无内置 LLVM） |
| full zip | 142.1MB 12-12（旧 commit） | **本机重建**（`package.ps1 -Full -SkipBuild -KeepStage -LlvmBin … -Commit C`）：149,973,531 B，sha256 `c0c73c49…5d3dd9`；捆绑 LLVM 23.1.7（6 文件 280.6MB）+ MSVC/UCRT/SDK（436 文件 142.5MB）；SBOM 447 文件 |
| Inno setup | 2MB slim（18:16 本地 smoke 产物） | **本机重建**（ISCC full，139.1s）：85.6MB，sha256 `788f5538…`；full 自包含 |
| `SHA256SUMS` | 12-19 旧（与资产不符、无 Inno） | **重算 3 行**（full/portable/Inno；Inno 在列） |
| Linux tar/deb/rpm | 旧 deb 0.8MB 12-12；rpm 缺 | **CI run 502（head=C）产物在 dev-latest**（tar 166MB/deb 164.8MB/rpm 123.4MB）；**本地未下载**（见 §4） |

## 3. 校验

- **`scripts\install-verify-artifacts.ps1 -ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict -Json docs\l6\repair-469-f03-candidate-audit-2026-12-22.json`** → **exit 0**；`findings=[]`；`verdict=OK (self-consistent for stated expect; not a clean-VM/install pass)`；`expected_license_spdx=LicenseRef-MITNC-1.0`；`sums_ok=true`；`unlisted_local=[]`；两 zip `manifest.commit`=C 全 40 位、`LICENSE` 文本 MITNC、SBOM `LicenseRef-MITNC-1.0`。
- **Provenance**（F-05 生成器）：`dist\provenance.ps1 -ArtifactsDir dist\out -Commit C -AuditJson <audit> -Out docs\l6\repair-469-f03-candidate-provenance-2026-12-22.json -Strict` → `sums_ok=true`、assets=4、`unlisted_in_sums=[]`、`audit.findings=0`、`is_release=false`、`is_signed=false`；仅覆盖本地 Windows 子集（Linux 不在内，如实）。
- **二进制实跑（本机；干净 PATH/清 `MAN_LLVM`/`MAN_HOME`）**：full zip 解压 → `--version` = `lanc 0.1.0 (commit 0c7224aa…0c51)` + `LLVM 23.1.7`；`doctor` = `0 errors, 0 warnings`。portable → `--version` commit C（无内置 LLVM，预期）。
- **候选 Inno 实跑（本机临时 prefix + `MAN_INNO_ENV_KEY` 隔离 PATH 键；非 clean VM）**：静默安装 exit 0（23.1s）；`bin/lanc.exe`、`lib/man/llvm/bin/clang.exe`、`install-manifest.json`（version 0.1.0、450 文件、created_root=true）就位；PATH 恰一次；卸载项 `Man Language 0.1.0`；干净 PATH `--version`=commit C+LLVM 23.1.7、`doctor` 0/0；卸载 exit 0、**residue=0**、PATH 精确恢复 `C:\Existing`、真实用户 PATH 未动。
- **Linux 资产（未下载）**：dev-latest `SHA256SUMS-linux` 三行与 GitHub API 资产 `digest` 逐行一致（rpm `e00d2d6a…`、tar `1e25dd6d…`、deb `c3d0e2b1…`）；CI run 502 head=C 且 job 内断言 `manifest.commit==GITHUB_SHA`/`--version`/doctor/hello/安装卸载；**本地未解包核对**。
- **F2P 对照（如实）**：旧 `dist/out` 的旧资产（portable 12-13、full 12-12、deb 12-12、无 rpm、SHA256SUMS 12-19 无 Inno）即 F-03 所述不一致状态；本轮已用 C 重建替换（旧文件不再保留，未另跑旧集合审计；旧许可/旧 commit 问题由 F-01 证据与 dev-latest 旧 portable digest `baee3aba…` 佐证）。

## 4. 余项（F-03 保留；不虚报完成）

1. **Linux 资产本地化**：CI run 502 的 tar/deb/rpm 在 dev-latest；本机下载约 2.8MB/min/流（455MB → 约 40+ 分钟，超本轮），**未下载/未并入本地全量 Strict**；待下载到本地或 WSL 重建（WSL Ubuntu 当前缺 rust/LLVM/rpmbuild）后把 6 资产+两个 sums 放入 `-ArtifactsDir` 复跑 Strict。
2. **dev-latest 同步**：`release.yml` Windows job 不上传 portable → dev-latest portable 仍 12-12 旧（`baee3aba…`，旧 commit/旧许可），且 `release-provenance.json` 未挂接上传；需 CI 改动（Lead/verify-release；修复 AI 不碰 workflow）。已在 F-05 余项补记。
3. F-04 clean VM/离线/升级回滚实跑未做（`ENV_BLOCKED`/待实跑）；候选 C 冻结与证据重生成/独立评审由 Lead/verify/independent 定。

## 5. 待修清单同步

- **F-03 保留为余项**（Windows 集已重建+Strict+provenance+实跑；剩 Linux 本地化 + dev-latest 同步）。
- **F-05 余项**补：dev-latest portable 旧 + provenance 上传（`release.yml` 改动→Lead/verify）。
- F-02 余项/F-04/临时目录/§18.8/DAP 长期不动。

## 6. 主线 / 计数 / 锁

- 主线 B4-R6 进行中（Linux full 第 2–4 跑 `cargo test --workspace` exit 101 定位；以台账为准）；**Gate-L 未过、无发布、1.0 未完成**。
- 计数：本轮发布线重建/文档，不改代码/测试 → 测试数不变（以 `manifest` 为准）。
- 锁：构建/审计期间无主线门/锁（无 cargo/qemu 占门；我的 cargo release 构建 ~3 分钟、ISCC 139s）；提交按 owner 校验取/放；未触碰主线/并行 WIP。
- 本地清理：`C:\tmp\f03-*` 构建临时已删（`f03-verify`/`f03-out`/`f03-ci` 留用后删）；`dist/out` 保留候选 Windows 集（ignored）；`dist/stage` 为 full stage（ignored）。
