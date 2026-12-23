# 候选 C+3 证据 E3（2026-12-23；base C+2 E2=`be292d70` + repair-485 `28cecbb6`；无 B5）

> 角色：并行 AI-2 `verify-release`（task-14）按 **Lead D114**（`docs/l9.5/candidate-c3-decision-2026-12-23.md`；`d3dd07c2` + 分工 `969f12cd`）建 `candidate-c3` 分支与 E3 身份/证据。**状态：E3 已提交；C+3 资产待构建/审计/clean VM 复测/independent P11；C+3 未 release-ready、未发布。** C+2 保持冻结 E2（含旧 `install.sh`，缺陷/证据候选保留）；C/C+1/C+2 归档不静默改；**B5 不入 C+3**；F-04 带限制关闭；F-03/F-02 OPEN；P0 不 waiver；L2。

## 1. 身份/范围（E3）

- **C+3 = C+2 E2 `be292d70` + repair-485 `28cecbb6`**：
  - base：**E2=`be292d707f52b8bc54568d8424d517691de4a24ac1e49927df1992e77d01c250`**（C+2 证据；源/打包 F2b=`dee27428`；base C+1 E=`6881e9a3`）。
  - delta：**repair-485 `28cecbb626ccc232eb134366a12add4f03ba74e970d556860a5070e2dc806350`**（FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32 修复；post-C+2，不改 C/C+1/C+2）。
- **范围（仅）**：`dist/linux/install.sh`（**sha256 `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**，33,373 B；= verify 复测/交付 hash）、`dist/linux/install-smoke.sh`（`5989103a…`）、`dist/linux/install-upgrade-smoke.sh`（`f2cae6d7…`）、`docs/l6/repair-485-*`、`docs/l6/repair-index-480-519.md`、`docs/l7/{acceptance-18.8,release-candidate-assets-2026-12-22,release-fault-injection-smoke-linux}.md`、`规划清单/Man语言-待修清单.md`（repair-485 版）。
- **无 `crates/`、`Cargo.*`、`.github/workflows`、check.ps1、B5/新功能**（`git diff` E2→E3 仅上述文件；`install.sh` 只改 dist/linux）；**B5-R24/R25+ 不入**。
- **C+2 保留**：E2 冻结、归档 `Man大文件\candidate-c2-be292d70` 不删/不改；C+2 含旧 `install.sh`（`bd6cdfae…`）→ 不可 release-ready/发布阻断。
- **E3 身份**：`candidate-c3` 分支当前 HEAD（E3 = release head）；C+3 资产由 E3 构建（tar manifest.commit=E3）；C+2 保留。

## 2. 计数/门（E3 口径；不重写数字）

- **base E2 gate attempt2**：**1749 passed / 0 failed / 6 ignored**（tests **1753** / ignored 6 / cargo_passed 1747 / explicit_ignored_reruns 2；attempt1 1 test flake `no_alloc_rejects_indirect_calls` 单跑过）；`docs/l9.5/candidate-c2-gate-2026-12-23.md`、`docs/l9.5/evidence-counts.json`（源 F2b=`dee27428`）。
- **C+3 无 core/crates 变更** → 计数沿用 C+2 E2（**1749/0/6；tests 1753/ignored 6**）；**未重跑全量门**（E3 仅 dist/linux/install.sh + smokes/docs）；E3 提交不改 `evidence-counts.json` 数字，只加 `c3_note`/`base_candidate` 注记；C+3 资产/CI 运行与 provenance 在构建后记录（archive/`release-provenance.json`）。
- **repair-485 WSL smokes**（repair；`docs/l6/repair-485-fi-find-01-02-tests-2026-12-23.json`）：57/70 ALL PASS；**verify 在 `c3-worktree` 独立重跑**（2026-12-23 18:17 UTC；`verify-c3-smoke-install-2026-12-23.txt` / `verify-c3-smoke-upgrade-2026-12-23.txt`）：**install-smoke 57 PASS ALL PASS；upgrade-smoke 70 PASS ALL PASS**（WSL Ubuntu 24.04；非 clean VM）。
- **FI-FIND 19/19**（clean VM；`verify-fi-fix-retest-2026-12-23.*`；`6f169526`）：在 C+2 tar + **交付 `install.sh` 38645def…** 上 19/19 PASS（P10/repair 双确认 hash）；**C+3 tar + 交付 install.sh 的 clean VM 复测在资产构建后做**（记录 C+3 tar sha256 与 install.sh sha256）。

## 3. C+3 资产（10 项；9→10；D114）

- **资产集 = 原 9 项 + `install.sh`（第 10 项）**：
  `man-lang-0.1.0-linux-x86_64-full.tar.gz`、`man-lang_0.1.0_amd64.deb`、`man-lang-0.1.0-1.x86_64.rpm`、`man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip`、`man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip`、`ManLang-Setup-0.1.0-x64.exe`、`SHA256SUMS`、`SHA256SUMS-linux`、`release-provenance.json`、**`install.sh`（`38645def…`；hash 必须与交付/复测一致；变则重冻结+重跑）**。
- **路径**：GHA `release.yml` 出 9 项（**不改 release.yml/CI**）→ repair/Lead **post-process**：`gh release upload dev-latest install.sh`（第 10 项）→ 重建 **10 项 `SHA256SUMS`/`SHA256SUMS-linux`** → 重生成/替换 **`release-provenance.json`（10 assets；`dist/provenance.ps1 -Strict`；sums_ok=true）** → 归档 `Man大文件\candidate-c3-<E3>`（10 项 + ARCHIVE-SHA256/README/日志）。
- **tar 不改**（不内嵌 installer）；clean VM 必须用 **C+3 tar + 交付 `install.sh` 资产**（非工作树）；若 GHA 不可用：D114 备选“本地重打 9 项 + 第 10 项 + 归档”，**须显式告知 P11/Lead，不静默换**。
- **归档/provenance 生成后**，由 verify 复核 10 项一致集（sums=provenance=archive）、Strict `-ExpectCommit E3`、audit-packages、clean-SDK、WSL rpm、clean VM；**P11 交 independent**。

## 4. 验收/证据链（待做 → 记录）

1. E3 推送 → Lead/repair 触发 `candidate-c3` release（9 项）→ post-process 第 10 项/sums/provenance/归档。
2. verify：下载 **C+3 交付 10 项**（非工作树/GHA 9 项中间态）→ 10 项一致集/`SHA256SUMS`/provenance/ARCHIVE-SHA256 → **Strict `-ExpectCommit E3`**、`audit-packages --expect-commit E3`、clean-SDK（`-RequireAll28`）、WSL rpm → 记录结果。
3. verify clean VM：**C+3 tar（记录 sha256）+ 交付 `install.sh`（记录 sha256）**；离线 Ubuntu 24.04.5 clean VM（TCG）；安装/doctor/new/check/升级/回滚/卸载 + **FI-FIND-01/02 19/19 主链**（损坏载荷拒绝/不静默损坏/旧安装完整/`--uninstall --force`/`--clean-partial`/真 220MB ENOSPC 无半装/零残留）；写 `verify-fi-fix-retest` C+3 交付版或 `verify-c3-*`；**不写 29/29、F-04 全过、C+2/C+3 release-ready、发布；P0 不 waiver；L2**。
4. readiness/29 FI/证据回填（C+3 待资产/审计/复测后；C+2 DEFECT 2 保持）；**independent P11**（10 项/installer 资产/provenance/clean VM 交付 hash/C+2 保留/无 B5/IR-31/32/残余限制）；Lead 冻结/决定/用户。

## 5. 限制/如实

- E3 时 C+3 资产**尚未构建**；本文件不宣称资产/审计/clean VM C+3 已做；**C+2 仍发布阻断**；C+3 未 release-ready。
- 复测残余：rollback 恢复树损坏负例仅 repair fixtures；D4 用户文件保留在 ENOSPC 下未在 clean VM 验证（fixture E 覆盖）；QEMU/VM 非真机；旧 installer `bd6cdfae…`；install.sh 与 tar 分离（用户须同时取 10 项；漏取风险为交付面/文档验收项）。
- **不写**：C+3 release-ready/已发布/IR-31/32 已闭合/F-04 全过/29/29；P0 不 waiver；L2。
