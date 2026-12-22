# 待修专项证据索引（修复 AI · 新窗口 463–502；2026-12-22 起）

> 本文件是**新窗口 463–502** 的逐轮导航索引（修复 AI）；上一窗口 423–462 索引见 `docs/l6/repair-index-423-462.md`。
> 权威状态以 `规划清单/Man语言-待修清单.md`（精简版：修复 AI 范围/当前待修）与 `docs/l7/acceptance-18.8.md` §0.4 为准；本轮为 F-01 优先的发布线修复。
> 规则：`AGENTS.md`；当前：`HANDOFF.md`；决策：`设计文档/19`（D91/D92/D103）。

## 逐轮索引

| 轮 | 证据文件 | 内容 |
|---|---|---|
| 463 | [`repair-463-f01-release-license-mitnc-2026-12-22.md`](repair-463-f01-release-license-mitnc-2026-12-22.md) | **F-01 发布元数据 D92 修复**：`dist/sbom.ps1`、`dist/linux/make-rpm.py`、`dist/windows/install-smoke.ps1` 夹具、本地 `dist/stage/{LICENSE,sbom.spdx.json}` 的许可统一为 **`LicenseRef-MITNC-1.0`**；旧代码对照 MIT→新 MITNC；`install-verify-artifacts.ps1` 旧 MIT findings 清零（残余仅旧 stage 的 hash/commit mismatch→F-03）；删 F-01 行；不碰核心/CI |
| 464 | [`repair-464-f07-release-notes-2026-12-22.md`](repair-464-f07-release-notes-2026-12-22.md) | **F-07 发布说明重写**：`docs/l7/release-notes-1.0.md` 旧 12-12 草案（MIT/1.0 冻结/L8-L9 列 1.x/slim-only/935 测试）→ 2026-12-22 草案（非发布公告）：MITNC-1.0/D48 不签名/Gate-L 未过无发布/1.0 未完成/Linux full 观察期/ENV_BLOCKED/L2 NOT PASSED/真实负载 6 项+`shifts` waiver/候选资产不自洽→F-03/回滚未演练/不写“已发布、可用、真机全验、1.0 完成”；删 F-07 行；只改文档 |
| 465 | [`repair-465-f05-f06-provenance-audit-2026-12-22.md`](repair-465-f05-f06-provenance-audit-2026-12-22.md) | **F-05 provenance 生成器 + F-06 候选审计步骤**：`dist/provenance.ps1`（commit/run id/ref/LLVM/assets/SHA256SUMS 逐行校验/audit digest/`is_signed=false`/`is_release=false`；`-Strict` sums 坏→exit 2）+ `docs/l7/release-candidate-audit.md`（4 步 SOP + 决策表：任何 finding→不合格不进 VM/发布）；实测 good/bad/dist-out 旧产物（sums_ok=false、Inno unlisted）；删 F-06；F-05 留余项（release.yml 挂接→Lead/verify） |
| 466 | [`repair-466-dap-recv-timeout-flake-2026-12-22.md`](repair-466-dap-recv-timeout-flake-2026-12-22.md) | **DAP 测试偶发超时 flake**：`tests/dap.rs` harness `recv_timeout(20s)`→默认 **60s** + `MAN_DAP_RECV_TIMEOUT_SECS` 覆盖 + 失败消息带秒数（适配器无 20s 等待→非产品死锁）；全量 dap 107/107（29.1s）；env=1 实证消息显示 1s；16 路并行旧 20s/新 60 均 16/16（本机未复现门满载 flake，如实）；删待修该行；`dap` 107 不变 |
| 467 | [`repair-467-f02-d61-upgrade-rollback-integrity-2026-12-22.md`](repair-467-f02-d61-upgrade-rollback-integrity-2026-12-22.md) | **F-02 第一片（D61 Windows 安装器）**：`install.ps1` 包完整性 fail-closed（manifest/product/version/sha256/PE MZ/路径逃逸；失败不动既有安装）+ manifest 驱动复制（修 `mans.lock`/`lib/man/llvm/**` 漏装）；新 `install-upgrade-smoke.ps1`（升级/降级/回滚/数据保持/6 故障注入/卸载恢复/幂等）；新安装器 ALL PASS（upgrade/install-smoke/install-snapshot），**旧安装器对照 FAILED**（坏包被接受覆盖旧版+漏装）；`docs/l7/release-fault-injection-smoke-d61.md`；F-02 留余项（Inno/离线/Linux/中断/权限/clean VM） |
| 468 | [`repair-468-f02-inno-upgrade-rollback-2026-12-22.md`](repair-468-f02-inno-upgrade-rollback-2026-12-22.md) | **F-02 第二片（Inno 升级/降级/回滚）**：旧 `inno.iss` 无升级清理→升级/回滚残留旧载荷 + install-manifest 列 stale（旧实测 4 FAIL）；修：`[InstallDelete]` 清 `bin`/`targets`/`lib\man`+包根文件（不动用户文件/PATH）；新 `inno-upgrade-smoke.ps1`（夹具 A/B 两安装器；装→升级→回滚→卸载+残留/manifest/PATH/数据断言）；新 iss ALL PASS（upgrade smoke + 既有 inno-smoke 回归）；旧 iss FAILED；`docs/l7/release-fault-injection-smoke-inno.md`；F-02 留余项（断电/权限/离线/Linux/卸载器损坏/clean VM） |
| 469 | [`repair-469-f03-candidate-assets-rebuild-2026-12-22.md`](repair-469-f03-candidate-assets-rebuild-2026-12-22.md) | **F-03 候选资产集（C=`0c7224aa`）**：本机重建 portable/full/Inno + 重算 `SHA256SUMS`（含 Inno，替旧 12-12/12-13 资产）；`install-verify-artifacts -Strict` **findings=0**（commit/license/SBOM/sums）；full `--version`=commit C+LLVM 23.1.7、`doctor` 0/0；候选 Inno 本机静默装/clean-PATH doctor/卸载 **residue=0**；provenance 生成；`docs/l7/release-candidate-assets-2026-12-22.md`；**余项**：Linux 资产本地化（CI 同 C、digest 已核，未下载）+ dev-latest portable/provenance 同步（CI→Lead/verify） |
| 470 | [`repair-470-f02-corrupt-install-manifest-2026-12-22.md`](repair-470-f02-corrupt-install-manifest-2026-12-22.md) | **F-02 余项：install-manifest 损坏 fail-closed + 部分旧安装卸载**：旧 `install.ps1` 裸 `ConvertFrom-Json` 错误 → 新增 `Read-InstalledManifest`/`Test-InstalledManifestShape` + 明确 `Fail`（不删文件/manifest；升级删旧前中止）；smoke 4g（`-Uninstall`/`-Force` 损坏 manifest 均 fail 且 A 原样）+ 步骤 5 部分安装卸载；新安装器 ALL PASS（upgrade/install-smoke/install-snapshot），旧安装器对照 FAILED；**如实**：`-Force` 仍先删旧再复制（复制期故障事务回滚未做）；F-03 Linux 下载本轮超时放弃（余项保持） |
| 471 | [`repair-471-f02-transactional-upgrade-2026-12-22.md`](repair-471-f02-transactional-upgrade-2026-12-22.md) | **F-02 余项：D61 升级事务化（备份→失败回滚）**：旧 `-Force` 先删旧再复制→复制期故障毁旧安装（旧实测 A 变混合/不可回滚）；修：先备份旧 manifest+文件→卸载/复制/写 manifest→异常回滚（删新文件/目录+恢复旧文件/manifest+PATH；回滚失败保留备份）；smoke **4h** 真实冲突故障注入（`z-conflict.txt` 目录）→ `previous install restored`+A 原样；新安装器 ALL PASS（upgrade/install-smoke/install-snapshot），旧安装器对照 FAILED；余项：硬断电/强杀、磁盘不足回滚路径、Inno 卸载器损坏、离线、Linux、clean VM |
| 472 | [`repair-472-temp-hygiene-2026-12-22.md`](repair-472-temp-hygiene-2026-12-22.md) | **临时目录卫生 + F-03 按 D107 校正**：`%TEMP%` 865 匹配项→三轮清扫 **840 项/≈834.8MB**（597/829.7MB >24h + 41/2.5MB >1h 门残留目录 + 202/2.6MB >24h 旧日志），余 32 当日项；新增 **`scripts/temp-hygiene.ps1`**（模式+年龄+活跃构建守卫+`-WhatIf`/`-Json`；守卫实测 REFUSE exit 2；`remaining` Test-Path 修正）；**F-03**：按 D107 本地重建=pre-audit（非候选），候选=一致 CI/dev-latest 集（当前不合格：portable 旧 12-12/provenance 缺/C 漂移）；Linux 下载实测直连 2.8MB/min、代理 66KB/s → 放弃，Lead 后台下载预审；待修两项改余项 |
| 473 | [`repair-473-f03-linux-preaudit-install-fix-2026-12-22.md`](repair-473-f03-linux-preaudit-install-fix-2026-12-22.md) | **F-03 Linux 预审 + Linux install.sh 修复**：Lead 下载集=run 503/`8a7c77e5`（非 `0c7224aa`；dev-latest 已 503→506/`a7ae78bf` 仍非一致集）；Lead 集 Linux Strict findings=0（3 行 sums）；WSL 实装发现 `install.sh` 漏 `lib/`（→系统 LLVM 21.1.8/1e1w）与 `mans.lock`/`man-env.sh`（→D16 1e）→ 修后 run-503 tar：commit `8a7c77e5`+LLVM 23.1.7、doctor 0/0、hello、卸载仅留用户文件；`install-smoke.sh` 夹具 ALL PASS；`docs/l7/release-fault-injection-smoke-linux.md`；余项：C 冻结+一致重发、Linux 多版本升级回滚/deb/rpm/clean VM |
| 474 | [`repair-474-linux-upgrade-transactional-2026-12-22.md`](repair-474-linux-upgrade-transactional-2026-12-22.md) | **F-02 Linux 升级事务化**：旧 `install.sh` 损坏 manifest 静默删/升级无回滚（旧实测 A 被毁）；修：manifest 形状校验 + `--force` 备份→EXIT trap 回滚（`previous install restored`）；新 `install-upgrade-smoke.sh`（装 A→升级→回滚→损坏拒绝→`newdir` 冲突故障→A 原样→卸载）；新 ALL PASS、旧对照 FAILED、install-smoke 回归 PASS；真实 run-503 tar `--force` 重装（备份 16 文件）/doctor 0/0/卸载仅留用户文件；D16 额外文件备注；余项：deb/rpm、断电/磁盘不足、离线/clean VM |
| 475 | [`repair-475-linux-deb-inno-uninstaller-2026-12-22.md`](repair-475-linux-deb-inno-uninstaller-2026-12-22.md) | **F-02：Linux deb 无 root 生命周期 + Inno 卸载器损坏/恢复 + Inno smoke 布局加固**：deb（真 run-503 0.1.0 + 本地 0.1.1 夹具）装→升→回滚→`dpkg -r` 全过（lanc `8a7c77e5`+LLVM 23.1.7、doctor 0/0、用户文件保留）；rpm 环境阻塞（WSL 无 rpm/无 sudo；CI 有断言）；Inno `unins000.exe` 损坏→卸载失败、**重装覆盖恢复→卸载 residue=0**（smoke 4i）；旧脚本移动真实 `dist\stage` 遇并发占用损坏（448 缺 441）→ 已从 full zip 恢复 448/0 + `-PackageDir -Strict` findings=0；脚本改 TEMP 布局不碰真实 stage；余项：rpm、断电/磁盘不足、离线/clean VM |
| 476 | [`repair-476-ci-hook-proposal-temp-2026-12-22.md`](repair-476-ci-hook-proposal-temp-2026-12-22.md) | **F-05/F-03 CI 挂接请求 + Inno 夹具污染恢复 + 临时复扫**：`docs/l7/release-ci-hook-request-2026-12-22.md`（`release.yml` 3 处可粘贴：portable 构建/上传 + 重新 stage full；sums 排除 provenance；下载全套→Strict 审计→provenance→上传；验收清单；owner 主线/Lead、未改 workflow）；仿真（混 commit 仅测串联）audit findings=0 + provenance assets=8/sums_ok/run_url/is_signed=false；**事故**：旧 Inno smoke 夹具覆盖真实 `dist/out` Inno（`788f5538`→2.01MB 夹具）→ 已恢复（ISCC 重建 `788f5538` 一致、full/portable 未变、审计 findings=0、provenance 重生成；TEMP 布局 + 真实资产 hash 守卫）；temp 复扫 14 项/0.5MB；rpm 本地未验（CI 有断言） |
| 477 | [`repair-477-d61-dir-residue-hardkill-2026-12-22.md`](repair-477-d61-dir-residue-hardkill-2026-12-22.md) | **F-02：D61 空中间目录残留修复 + 硬杀/手工恢复探针**：`Ensure-Dir` 只记叶子→卸载残留 `lib`/`lib\man`/`lib\man\llvm`/`sub`；修：记录全部新建目录组件（浅→深），卸载仅剩用户文件；新 ALL PASS（新断言）、旧对照 FAILED（residue 列表）、install-smoke/install-snapshot 回归 PASS；硬杀（TerminateProcess）无自动回滚→备份目录保留→手工恢复 A hash 全对+卸载仅剩用户文件；temp 复扫 60 项/3.1MB；余项：磁盘不足/只读回滚、rpm、离线/clean VM/arm64 |
| 478 | [`repair-478-d61-readonly-rollback-failure-2026-12-22.md`](repair-478-d61-readonly-rollback-failure-2026-12-22.md) | **F-02：只读/权限失败与回滚失败路径探针**：`icacls deny W` → `-Force` 升级 exit1（backed up 8 files→`Access to the path bin is denied`→rollback 亦被拒→`AUTOMATIC RESTORE FAILED; Previous files kept at <backup>`）；失败后无产品文件/用户文件在/PATH 无悬空/备份保留；修权限后手恢复 hash 全对、卸载仅剩用户文件；如实：自动回滚在仍不可写时必败（保留备份+手工）；磁盘真满未实测；temp 复查 targets=0（余 10 日志）；F-05 仍待主线/Lead |
| 479 | [`repair-479-d61-hardkill-matrix-2026-12-22.md`](repair-479-d61-hardkill-matrix-2026-12-22.md) | **F-02：D61 硬杀时间点矩阵**（5 采样）：700/1300ms 旧 A 完好（preflight）；2300ms 备份+旧卸载中（A 文件完好、**PATH bin 已移除**、备份在）；2600ms A 完好+备份；5000ms B 完成（备份已清）；用户文件始终保留；硬杀无自动回滚、备份手工恢复；恢复指引见 d61 §3f；temp 复查 targets=0；余项：磁盘真满/断电、rpm、离线、clean VM/arm64 |
















