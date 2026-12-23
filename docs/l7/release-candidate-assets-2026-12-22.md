# 候选发布资产集（F-03；2026-12-22；**不是发布声明**）

> 口径：**Gate-L 未过、无已发布版本、1.0 未完成**。本页记录在**候选 commit** 上重建/校验的候选资产集与结果；**不是发布、不是签名（D48）、不证明 clean-VM/真机安装**。clean VM/安装/升级回滚实跑仍属 F-04（未跑不写通过）。
> 关联：`docs/l6/repair-469-f03-candidate-assets-rebuild-2026-12-22.md`（本轮证据）、`docs/l7/release-candidate-audit.md`（F-06 SOP）、`docs/l7/release-fault-injection-smoke-{d61,inno}.md`（F-02）、`docs/l9.5/release-checklist-2026-12-22.md`（R-03/R-06/R-12）、`docs/l9.5/evidence-regeneration-plan-2026-12-22.md`（EV-ARTIFACTS）。

## 1. 候选标识

> **D107 口径（2026-12-22 19:50，Lead；`设计文档/19` §4.30）**：**候选 C = 一套一致的 CI/dev-latest 发布集**（同 C 的 Windows full/portable/Inno + Linux tar/deb/rpm + `SHA256SUMS` + `release-provenance.json`）；**本地重建 Windows 4 资产 + stage 仅作 pre-audit**，不得与 CI Linux 集混合成候选；dev-latest 当前 portable 旧 12-12、provenance 缺 → **当前不合格**（需 F-05/CI 挂接 portable+provenance 后重发一致集）；`0c7224aa` 之后 crates/dist/ci 已漂移（`8a7c77e5` 等 crates、`e6456fa6` dist、`ci.yml`）→ 新候选 C 需 Lead 冻结后重发。**本页 §1–§2 的 `0c7224aa` 本地重建结果 = pre-audit（Strict findings=0），不是候选资产集。**

- **候选 commit C = `0c7224aa3618085e933c881c4608ae00812c53102a775d0180f9d4aca8420c51`**（短 `0c7224aa`）。
  - 该 commit 含 F-01（MITNC 许可/SBOM 元数据）、F-07（发布说明）、F-05/F-06（provenance/审计步骤）、DAP flake 修复、F-02 两片（D61 安装器 fail-fast/Inno 升级清理）。
  - 与当前 `main`（`c8f525e5`）在 `crates/**`、`Cargo.toml`、`Cargo.lock`、`targets/**`、`dist/**` 上**无差异**（`git log 0c7224aa..HEAD -- crates Cargo.toml Cargo.lock targets dist` 为空）→ 本地重建输入与 C 一致；树内其它 WIP（`.github/ci.yml`、`scripts/verify-*`、docs）不是构建输入。
  - 候选冻结时点由 Lead/用户定；若冻结为别的 commit，按 §4 步骤在新 C 上重建（manifest/`--version` 会绑定新 C）。
- **CI 参照**：release workflow run **502**（id `51032470153`）head=`0c7224aa`，success，2026-12-22 10:19:47–10:36:31 UTC；其 Linux 资产（tar.gz/deb/rpm）与 Windows full/Inno 已发 dev-latest（10:31/10:36 UTC）。

## 2. 候选资产集（`dist/out`，2026-12-22 19:2x 本机重建；旧 12-12/12-13 资产已替换）

| 资产 | 来源 | 字节 | SHA256 | 备注 |
|---|---|---|---|---|
| `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` | **本机按 C 重建**（`package.ps1 -Commit C`，release build） | 1,772,132 | `a377b477…dc89b1` | 旧 12-13 0.9MB（旧 commit）已被替换；slim（不含 LLVM；`--version` 仍显示 commit C） |
| `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | **本机按 C 重建**（`package.ps1 -Full -SkipBuild -LlvmBin C:\Users\20823\llvm\bin -KeepStage -Commit C`） | 149,973,531 | `c0c73c49…5d3dd9` | 旧 12-12 142MB（旧 commit）已替换；捆绑 LLVM 23.1.7（6 文件 280.6MB）+ MSVC/UCRT/SDK（436 文件 142.5MB）；SBOM 447 文件 |
| `ManLang-Setup-0.1.0-x64.exe` | **本机按 C 重建**（ISCC 6.7.3 编译 `inno.iss`，stage=full） | ~85.6MB | `788f5538…`（见 `SHA256SUMS`） | 旧 2MB slim（18:16）已替换；full 自包含安装器 |
| `SHA256SUMS` | 本机按上三资产重算 | — | — | 3 行（full/portable/Inno；**含 Inno**；旧 `SHA256SUMS` 12-19 已替换） |
| Linux `*-full.tar.gz` / `.deb` / `.rpm` | **CI run 502（head=C）→ dev-latest**；**未下载到本地** | 166MB / 164.8MB / 123.4MB | 见 `SHA256SUMS-linux`：`1e25dd6d…` / `c3d0e2b1…` / `e00d2d6a…` | 见 §3；待本地下载/WSL 重建后并入全量 Strict |

- 审计证据：`docs/l6/repair-469-f03-candidate-audit-2026-12-22.json`（`-Strict`，**findings=[]**，`verdict=OK (self-consistent for stated expect; not a clean-VM/install pass)`；`expected_license_spdx=LicenseRef-MITNC-1.0`；`expect_commit=0c7224aa`；`sums_ok=true`；`unlisted_local=[]`；两个 zip 的 manifest commit 均= C、`LICENSE`=MITNC、SBOM=`LicenseRef-MITNC-1.0`）。
- Provenance 工件：`docs/l6/repair-469-f03-candidate-provenance-2026-12-22.json`（`man-release-provenance/v1`；`is_release=false`、`is_signed=false`；assets 4、sums_ok true、`unlisted_in_sums=[]`、`audit.findings=0`、sha256 `4e179a9b…`；**仅覆盖本地 Windows 子集**，Linux 不在内）。
- 二进制/安装实跑（**本机，非 clean VM**）：
  - full zip 解压 + 干净 PATH/`MAN_LLVM`/`MAN_HOME` 清空：`lanc --version` = `lanc 0.1.0 (commit 0c7224aa3618…0c51)` + `LLVM 23.1.7`；`doctor` = `0 errors, 0 warnings`。
  - portable zip 解压：`--version` commit=C（slim 无内置 LLVM，`LLVM 未找到` 属预期）。
  - 候选 `ManLang-Setup-0.1.0-x64.exe` 静默安装到临时 prefix（`MAN_INNO_ENV_KEY` 隔离 PATH 键）：exit 0（23.1s）、`bin/lanc.exe`+`lib/man/llvm/bin/clang.exe`+`install-manifest.json`（version 0.1.0、450 文件）就位、PATH 恰一次、卸载项 `Man Language 0.1.0`；干净 PATH `--version`=commit C+LLVM 23.1.7、`doctor` 0/0；卸载 exit 0、**residue=0**、PATH 精确恢复、真实用户 PATH 未动。

## 3. 未完成 / 边界（如实）

1. **Linux 资产未在本地（D107）**：CI run 502（head=C）产物在 dev-latest；`SHA256SUMS-linux` 与 GitHub API 资产 `digest` 逐行一致（rpm/tar/deb 均 OK）；CI job 内有 `manifest.commit == GITHUB_SHA` 断言。本机下载过慢（直连约 2.8MB/min/流；本机代理 `127.0.0.1:60721` 实测约 66KB/s → 455MB ≈ 2h），**本轮放弃且不重复下载**；Lead 已起后台经 Windows 代理下载 C 资产到 `Man大文件\f03-linux-0c7224aa` 供**预审**（19:45 起）。本地全量 Strict 以 Lead 下载完成/一致重发集为准（F-03 余项）。
2. **dev-latest 仍非候选状态（D107 不合格）**：`release.yml` 的 Windows job **不上传 portable** → dev-latest 的 portable 仍是 **12-12 旧文件**（digest `baee3aba…`，旧 commit/旧许可），而 `SHA256SUMS` 把它列为当前行；`release-provenance.json` 也尚未挂接上传（F-05 余项）；且 dev-latest 的 full/Inno 与本地重建 hash/size 不同（同一 C 本地/CI 构建不同，不能混合成候选）。修复需 CI 改动（`release.yml` 构建/上传 portable + provenance）→ **Lead/verify-release**（修复 AI 未改 workflow）；新候选 C 冻结后重发一致集。
3. **未做**：clean Windows VM / Fedora-RHEL / 干净 Linux VM / WSL clean / 离线 / 升级-降级-回滚实跑（F-04；`ENV_BLOCKED`/待实跑）；PE/Inno 签名（D48 不签）；`deb/rpm` 内部文件清单与依赖（审计器不做；CI 有 `dpkg-deb -c`/`rpm -qpl` 断言）；真机/物理 UEFI/NPU/arm64。
4. 本资产集**不是发布**；候选 C 的冻结、证据重生成（R-03/R-06）、独立评审（R-09/L2）、Lead/用户签核仍未完成；**Gate-L 未过、无发布、1.0 未完成**。

## 4. 复现步骤（在新候选 C 上重建）

```powershell
# 0) 环境：cargo 1.100.1、LLVM 23.1.7 bin（-LlvmBin）、ISCC 6.7.3、VS/UCRT/SDK libs 可用
$C = '<full 40-char candidate sha>'
# 1) portable（release build + slim zip）
powershell -NoProfile -ExecutionPolicy Bypass -File dist\package.ps1 -Commit $C -OutDir dist\out -KeepStage
# 2) full（复用 release lanc；捆绑 LLVM+MSVC；full zip + stage）
powershell -NoProfile -ExecutionPolicy Bypass -File dist\package.ps1 -Full -SkipBuild -KeepStage -LlvmBin <llvm bin> -Commit $C -OutDir dist\out
# 3) Inno full installer（stage 为 full）
& "<ISCC.exe>" /DAppVersion=0.1.0 dist\windows\inno.iss
# 4) 重算 Windows SHA256SUMS（full/portable/Inno；Inno 必须在列）
# 5) Strict 审计 + provenance + 文件/安装验证
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 -ArtifactsDir dist\out -ExpectCommit $C -Strict -Json <audit.json>
powershell -NoProfile -ExecutionPolicy Bypass -File dist\provenance.ps1 -ArtifactsDir dist\out -Commit $C -AuditJson <audit.json> -Out <provenance.json> -Strict
```
Linux 资产：GitHub Actions `release.yml`（ubuntu-latest）在 C 上构建 `tar.gz/deb/rpm`（见 workflow）；本地 WSL 重建需先装 Rust 1.100.1 + LLVM 23.1.7/clang/lld/rpmbuild（当前 WSL 未装）。

## 5. 第 473 轮：Linux 预审（Lead 下载集 = run 503/`8a7c77e5`）与 `install.sh` 修复

- **Lead 下载集来源校正**：`Man大文件\f03-linux-0c7224aa`（19:49–19:50）digest = tar `44352886…` / deb `45fa32cf…` / rpm `bc9c9196…` → **run 503（head `8a7c77e5`，success 11:48:15Z）** 的 Linux 产物；**不是 `0c7224aa`**（run 502：`1e25dd6d…`/`c3d0e2b1…`/`e00d2d6a…`）。下载窗口内 dev-latest 已 503→**run 506（head `a7ae78bf`，12:02Z）**：Linux `16d0475a…`/`80432b9d…`/`596f18d0…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 仍 `baee3aba…` 旧 → **仍非一致集**。rolling dev-latest 是移动靶；Lead 集仅作 `8a7c77e5` 预审、**不得当候选**。
- **Linux 本机 Strict 预审**：Lead 集 3 资产 + 重算 `SHA256SUMS-linux` → `install-verify-artifacts -Strict` **exit 0、findings=[]、sums_ok=true（3 行）**；JSON `docs/l6/repair-473-f03-linux-preaudit-2026-12-22.json`（无 zip → 无 commit 断言；`expect_commit` 不适用）。
- **WSL 实装发现并修复 `dist/linux/install.sh`**：full `lib/` 载荷漏装（→ 系统 LLVM 21.1.8 / doctor 1e1w）+ `mans.lock`/`man-env.sh` 漏装（→ D16 1e）；修后 run-503 tar：`--version`=commit `8a7c77e5`+LLVM 23.1.7、`doctor` 0/0、hello 通过、卸载仅留用户文件；`install-smoke.sh` 夹具 ALL PASS。详见 `docs/l7/release-fault-injection-smoke-linux.md`。
- **候选状态（D107）**：仍**未冻结**；当前 dev-latest（run 506/`a7ae78bf`）非一致集（portable 旧、provenance 缺）；independent 记 C 需 `> a7ae78bf` 且含 `f32dc2ca` 等；候选 = 重发的一致 CI 集。

## 6. 第 476 轮：Inno 夹具污染 `dist/out` 事故与恢复（如实）

- **事故（20:17–20:22）**：`inno-upgrade-smoke.ps1` 旧实现把夹具安装器编译到 `dist/out`（输出 `..\out` 相对其真实 `inno.iss` 位置）→ **覆盖了真实候选 `ManLang-Setup-0.1.0-x64.exe`（85.56MB/`788f5538…`）为 2.01MB 夹具**，并留下 `ManLang-Setup-0.1.1-x64.exe` 夹具；`SHA256SUMS` 仍列旧 `788f5538…` → **本地 pre-audit 失效**（Lead/verify 20:36 发现：`88c78972`/HANDOFF；F-01 保持）。
- **恢复（20:44–20:47）**：删夹具 `ManLang-Setup-0.1.1-x64.exe`；从已恢复 full stage（448 文件，`0c7224aa`）**重新 ISCC 编译** Inno（122s）→ `ManLang-Setup-0.1.0-x64.exe` **85.56MB、sha256 `788f55381eedf986…` 与事故前完全一致**（构建确定性）；full `c0c73c49…`（143.03MB）/portable `a377b477…`（1.69MB）未受影响；重算 `SHA256SUMS` 3 行。
- **复审**：`install-verify-artifacts.ps1 -ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` → **exit 0、findings=[]**（`docs/l6/repair-476-f03-candidate-audit-restored-2026-12-22.json`）；`dist/provenance.ps1 … -AuditJson <restored audit> -Strict` → **exit 0、assets=4、sums_ok=true、audit findings=0**（`docs/l6/repair-476-f03-candidate-provenance-restored-2026-12-22.json`）。
- **守卫**：`inno-upgrade-smoke.ps1` 已改 **TEMP 布局**（475；永不触碰真实 `dist\stage`/`dist\out`）+ 本轮加断言「真实 `dist\out\ManLang-Setup-0.1.0-x64.exe` hash 运行前后不变」（实测 unchanged、smoke **ALL PASS**）；`install-upgrade-smoke.ps1` 一直用 `%TEMP%`；`inno-smoke.ps1`/`package.ps1` 是**真实构建**脚本（按设计写 `dist/out`、读 `dist/stage`），不在夹具之列。
- **状态**：本地 pre-audit 已恢复有效（仍只是 **pre-audit**；候选=一致 CI/dev-latest 集，D107，见 §1/§5）；F-01 保持 `FIXED_AWAITING_REVIEW`，待 verify 复审；F-05/CI 请求见 `docs/l7/release-ci-hook-request-2026-12-22.md`。

## 7. 第 480 轮（新窗口 480–519 第 1 轮）：一致 CI/dev-latest 集（run 51068716346 @ `b1d569b8`）独立复核

- **F-05 已由主线接入**（`a2443e97`：portable + 审计 + provenance；采纳 476 请求 `docs/l7/release-ci-hook-request-2026-12-22.md`）；release **run 51068716346（head `b1d569b8`）成功**，dev-latest 现为 **9 资产一致集**：full `71f1f384a3f5`（146.35MB）、**portable `cb3280e84675`（1.75MB，新；旧 `baee3aba` 已被替换）**、Inno `94a8c4802c83`（85.63MB）、tar `802addbf63ab`、deb `9eeb81ae32eb`、rpm `e4415cf14978`、`SHA256SUMS` `15f87f0db245`（5 行，含 portable 新行、不含 provenance）、`SHA256SUMS-linux` `15cb9514d919`（3 行）、**`release-provenance.json` `3ed9c0e042d8`（6.06KB）**。
- **本机独立复核**（下载小件；大件不重下）：provenance：`commit=b1d569b8545131db…`、`ci.run_id=51068716346`、`run_url` 正确、`sums_ok=true`、`unlisted_in_sums=[]`、`audit.findings=0`、`is_release=false`、`is_signed=false`；`SHA256SUMS`/页面 HTML/provenance 三方 digest 交叉一致；run 页面 `success`；**portable 包**：`-PackageDir -Strict -ExpectCommit b1d569b8` → **findings=[]**；`manifest.commit=b1d569b8…`、`LICENSE` MITNC-1.0、`sbom.spdx.json` SPDX-2.3（LicenseRef-MITNC-1.0）、slim（无内置 LLVM）；portable lanc（+系统 LLVM 23.1.7）：`--version`=commit `b1d569b8…`+LLVM 23.1.7、`doctor` **0 errors/0 warnings**、`lanc new hello`/`build`/run **exit 0**。
- **候选 C 条件**：`f32dc2ca`、`a7ae78bf`、`0c7224aa`、`a2443e97` 均为 `b1d569b8` 祖先（满足「C > `a7ae78bf` 且含 `f32dc2ca`」必要条件的当前一致集 head）；**C 冻结由 Lead/verify/independent 决定**；F-04 clean VM 用该集；F-01 待复评。
- **边界**：full/Inno/tar/deb/rpm 本机未重下（digest 三方一致 + CI 内 `install-verify-artifacts -Strict` findings=0 已记入 provenance + 476 本机全量 strict）；F-04 clean VM/离线/arm64/真机未做；**Gate-L 未过、无发布、1.0 未完成**；provenance 非签名非发布。
- 证据：`docs/l6/repair-480-f05-consistent-set-verification-2026-12-22.md`。

## 8. 第 481 轮（post-C；**不是 C 的一部分**）：Linux tar/deb/rpm 补 SBOM/许可一致性（F-01/IR-22；C+1 候选修复）

- **C 保持冻结 = `b1d569b8`；本页 §7 的 C 9 项/归档 `Man大文件\candidate-C-b1d569b8` 未改**。C 的 Linux tar/deb 有 `LICENSE`（MITNC-1.0）但**无 `sbom.spdx.json`**（verify F-03 在 C 全量审计、independent P6 IR-22 记录）；Windows full/portable 有 SBOM/LICENSE。→ **C 自身不满足“Linux 包内 SBOM”**；IR-22/F-01/F-03 保持 OPEN；Lead 选选项①：在 **C+1** 补 Linux SBOM。
- **post-C 修复（repair task-20；仅 `dist/linux/*` + 文档；不动 C/归档/B5/crates/CI/release.yml）**：`package-full.sh` 生成 `sbom.spdx.json` 并回填 `manifest.files`；`make-deb.py`/`make-rpm.py` fail-closed 校验 stage 并把 SBOM+LICENSE 落到 `/usr/lib/man-lang/` 与 `/usr/share/man-lang/`（tar 包根）；新增 `dist/linux/make-sbom.py`、`package_meta.py`、`audit-packages.py`（IR-22/F-06：tar/deb/rpm 内部只读审计）；Linux install smoke 夹具更新。格式与 Windows `dist/sbom.ps1` 逐字段一致（`LicenseRef-MITNC-1.0`、`host/commit/llvm`、files=manifest−sbom、DESCRIBES+CONTAINS）。详见 `docs/l7/release-linux-sbom-2026-12-22.md`、`docs/l6/repair-481-linux-sbom-2026-12-22.md`。
- **本地验证（TEMP；合成 commit/夹具，非真实 full 包）**：新 tar/deb 审计 0 findings；旧 `HEAD` builder 产出丢 sbom 被审计检出 6 findings；旧 C 归档 tar/deb 只读审计检出 sbom 缺失；篡改/缺 sbom/旧 MIT LICENSE 均被 builder fail-closed 拒绝；3 个 install smoke ALL PASS；`dist/out`/`dist/stage` 未触碰。**真实 full 构建/rpm 构建/D16 真跑待 C+1 release。**
- **C+1 建议（Lead 明早定；repair 未建分支/未改 C/未发布）**：纯 C+1 = 从 C=cherry-pick 仅 `dist/linux/*` 修复 commit（`git diff b1d569b8..F^ -- dist` 空 → 应无冲突），用分支 + `workflow_dispatch` 重发 release（避免把 B5 带入；直接 push F 到 main 会在 post-C/B5 HEAD 触发 rolling release，**不是纯 C+1**）；若 C+1 可含 B5 则按 Lead 决定重审范围。C+1 重建后：9 项一致集 + `install-verify-artifacts -Strict` + `dist/linux/audit-packages.py --tar/--deb/--rpm/--sums --expect-commit <C+1>` + verify/independent 复审 IR-22/F-03/F-01 + F-04/F-02 另计；EV/readiness 在 C+1 重生成。
- **状态**：**C+1 未宣告/未构建**；C 仍为 F-04 载体与归档；F-01/F-03 保持 OPEN；IR-22 待 C+1 证据 + independent 复评；Gate-L 未过、无发布、1.0 未完成。

## 8. 第 482 轮：C+1 Windows 打包缺陷（`uuid.lib`）修复（IR-26/IR-27；C+2 由 Lead 定）

- **缺陷**：C+1（E=`6881e9a3`）full/Inno 的 `dist/package.ps1` SDK lib 过滤 `-notmatch 'd\.lib$'` 大小写不敏感误排 **28 个 release lib**（`Uuid.Lib`、`dxguid.lib`、`dsound.lib`…）→ clean Win11 `lanc build hello`：`lld-link: error: could not open 'uuid.lib'`（Lead F-04 clean Win11；IR-26 [P1]；IR-27 [P2]：CI/clean-PATH 被系统 SDK 掩盖）。
- **修复（482）**：`package.ps1` 显式 debug 清单（仅 `ucrtd.lib`/`libucrtd.lib`）→ `um` 全量 454；full 必需库守卫；新增 `dist/windows/clean-sdk-link-smoke.ps1`（clean-SDK link + bundle 断言 + 安装/卸载；旧 C+1 full FAIL 14 / 修复包 ALL PASS 54）。
- **重建（post-C+1 验证构建；lanc=E；非候选）**：stage 477（um 454/uuid 1）；full `c4582a3d…` 153,576,935B；Inno `727173d5…` 91,177,324B；`-PackageDir -Strict -ExpectCommit 6881e9a3` findings=[]；交付 `Man大文件\f04-fix-482\`；C/C+1 归档、`dist/out` 未动。
- **候选口径**：**C=`b1d569b8`/C+1 E=`6881e9a3` 冻结不变**；C+1 不作为 release-ready（IR-26）；**C+2 = C+1 + 本 `package.ps1` 修复（+smoke）由 Lead 定**（重打 9 项/Strict/审计/provenance/归档 → clean Win11 full+Inno 复测 → independent P8/verify）；修复 AI 不静默改候选；证据 `docs/l6/repair-482-*`。

## 9. 第 485 轮：C+2 `install.sh` FI-FIND-01/02 缺陷修复（post-C+2；C+3 由 Lead/用户定）

- **缺陷（C+2 E2=`be292d70` 含旧 `dist/linux/install.sh`）**：升级/回滚不校验 payload（0 字节 `bin/lanc` 包 `--force` rc0 → 静默损坏安装；`FI-FIND-01` P0/IR-31）；fresh ENOSPC 留半装且 `--uninstall`/`--force` 拒绝（`FI-FIND-02` P1/IR-32）；C+2 **不可 release-ready**。
- **修复（485；post-C+2；不改 C/C+1/C+2 归档/候选）**：`install.sh` payload 前置校验（manifest files path/bytes/sha256 + 含 bin/lanc）+ 复制后校验/`--version` 自检 + 回滚恢复树校验/备份保留 + fresh 失败清理 + `--uninstall --force`/`--clean-partial` 半装强制清理；smokes 扩展（57/70 检查 ALL PASS；旧代码对照 15F/13F）；真实 C+2 tar WSL 22 PASS/0 FAIL（含 0B lanc 拒绝且旧安装完整、`ulimit -f`≈ENOSPC 清理）。
- **候选口径**：C=`b1d569b8`/C+1 E=`6881e9a3`/C+2 E=`be292d70` 冻结不变；**C+3 = C+2 + 新 `dist/linux/install.sh`（+smokes/docs）由 Lead/用户定**；重打 Linux 3 项/deb/rpm + 9 项/Strict/审计/provenance/归档 → verify clean VM 复测（真 ENOSPC/FI-D01/B08）→ independent/Lead 复核 IR-31/IR-32 → P11；证据 `docs/l6/repair-485-*`。

## 10. 第 491 轮：C+3/E4 本地重打归档 `candidate-c3-9b504a93`（D116/D117；2026-12-23）

- **前提**：E4 CI run `51314533415` success 全绿（E3 `f989ef49` 作废；E4=`9b504a93`=E3+仅 checks.rs test-only 夹具）。
- **归档**：`Man大文件\candidate-c3-9b504a93`（**10 项**：full zip 153,577,381B / portable 1,772,127B / Inno 91,195,647B / Linux tar 174,092,736B / deb 172,912,320B / rpm 129,349,747B / **install.sh 33,373B `38645def…`（第 10 项）** / SHA256SUMS 6 行 / SHA256SUMS-linux 4 行 / release-provenance.json（local_build=true、run_id=local、assets=9、items_total=10）；+ ARCHIVE-SHA256/README/LOCAL-BUILD/日志）。
- **方式**：**D116 本地重打**（无 gh/token；非 GHA 构建；未上传 dev-latest；`release_run=local`；local-build 声明；E4 树固定、无 E5）；audit `-Strict -ExpectCommit 9b504a93` findings=0；WSL E4 tar+交付 install.sh smoke（doctor 0/0、0B lanc `--force` 拒绝、hello、零残留）。
- **状态**：**C+3 未冻结/未发布**；待 verify clean VM（E4 tar+归档 install.sh；FI 19/19 主链）+ readiness/E4 gate → independent P11（D116/D117/IR-34/IR-31/32）→ Lead 冻结；C/C+1/C+2 保留；C+2 不可 release-ready；Gate-L 未过、1.0 未完成、无发布。证据 `docs/l6/repair-491-c3-e4-local-rebuild-2026-12-23.{md,json}`。
