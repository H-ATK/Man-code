# C+3 候选验证 runbook/证据计划（verify-release；2026-12-23；E3 `f989ef49`；10 项；待 release/资产）

> 状态：**C+3 资产尚未就绪**（等 `workflow_dispatch` ref=`candidate-c3`/head `f989ef49` → 9 项 + post-process 第 10 项 `install.sh` + 10 项 sums/provenance + 归档 `candidate-c3-f989ef49`）。本文件是执行清单/命令与已完成的工具就绪证据，**不是 C+3 结果**。C+2 保持冻结缺陷候选（含旧 install.sh；`DEFECT 2`）；C+3 非 release-ready/未发布；F-04 带限制关闭；F-03/F-02 OPEN；P0 不 waiver；L2。
> 触发/依据：D114（`docs/l9.5/candidate-c3-decision-2026-12-23.md`；`d3dd07c2`+`969f12cd`）；Lead 18:1x 授权 verify 建 `candidate-c3`/E3、审 10 项/clean VM；repair/用户触发 release/上传/归档；independent P11。
> E3：`f989ef4981c007161710019178c614fc8569a9bc23242f5c8710467f6d3ea77d`（candidate-c3；base E2 `be292d70` + repair-485 `28cecbb6`；16 文件；无 crates/.github/Cargo/dist/windows/package.ps1/B5；install.sh=`38645def…`）；源 `3258dd67`；已 push `origin/candidate-c3`。

## 1. 已完成（工具就绪；非 C+3 结果）

- **10 项工具干跑**（`verify-c3-10th-asset-tool-dryrun-2026-12-23.json`）：C+2 归档 6 二进制 + E3 `install.sh`（`38645def…`）+ 10 项 sums（`SHA256SUMS`/`SHA256SUMS-linux` 各加 install.sh 行）→ `install-verify-artifacts.ps1 -Strict -AuditLinuxInternals -ExpectCommit be292d70`：**verdict OK / findings 0 / exit 0** → **Strict/audit-packages 无需为第 10 项文本资产改代码**（正式 C+3 仍报 `-ExpectCommit f989ef49` + 真实 10 项）。
- **10 项一致集检查器**：`scripts/verify-c3-10-consistency.py`（只读；sums/provenance/archive/disk 交叉；provenance assets 含 sums + install.sh）；自测 C+2 归档 `--items 9` → **PASS 12/0**。
- **E3 分支 smokes**（verify 独立重跑，WSL；`c3-worktree`）：install-smoke **57 PASS/ALL PASS**、upgrade-smoke **70 PASS/ALL PASS**（`verify-c3-smoke-{install,upgrade}-2026-12-23.txt`）。
- **交付 hash 确认**：`28cecbb6:dist/linux/install.sh` = `38645def…` = verify 复测快照；FI-FIND 19/19 对应交付版本（`verify-fi-fix-retest-2026-12-23.*`）。
- **clean VM C+3 脚本就绪**（未跑；等 C+3 tar+交付 install.sh）：离线 Ubuntu 24.04.5 clean VM；`C+3 tar + 交付 install.sh`；19 项主链（A fresh / B 损坏 incoming 拒绝+旧安装完整+有效 C+2↔C+3 升级回滚 / C fresh 损坏无半装 / D 真 220MB ENOSPC 无半装 + 旧安装器半装基线 + `--uninstall` 拒绝/`--uninstall --force`/`--clean-partial` / E corrupt manifest/非 root/`--modify-path`/零残留）；**D4 改进**：user-keep 文件在 loop 写满**前**放置（闭环 C+2 复测该限制）；记录 C+3 tar sha256 与 install.sh sha256、tar manifest.commit（应=`f989ef49`）、tar 内 installer 条目数（应 0）。

## 2. 资产到位后执行（verify；只读审计 + clean VM）

1. **下载 10 项交付**（仅认 `workflow_dispatch` ref=`candidate-c3`/head `f989ef49`；**不用** push main@`28cecbb6` 的 dev-latest 中间态/9 项中间态）到 `Man大文件\candidate-c3-f989ef49`（归档）与干净审计目录。
2. **一致集**：`python scripts/verify-c3-10-consistency.py --dir <archive> --expect-commit f989ef49 --expect-install-sha 38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1 --json docs/l9.5/verify-c3-10-consistency-2026-12-23.json`。
3. **Strict**：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 -ArtifactsDir <audit dir> -Strict -AuditLinuxInternals -ExpectCommit f989ef49 -Json docs\l9.5\verify-c3-strict-2026-12-23.json`（期望 verdict OK/findings 0；unlisted 仅 provenance）。
4. **audit-packages**（WSL/Linux python）：`python3 dist/linux/audit-packages.py --tar <tar> --deb <deb> --rpm <rpm> --sums <SHA256SUMS-linux> --expect-commit f989ef49 --json docs/l9.5/verify-c3-audit-packages-2026-12-23.json`（期望 verdict OK/findings 0；tar/deb manifest commit=E3、llvm 23.1.7、files=15、n_sbom_files=14）。
5. **WSL rpm**：`wsl -u root -e bash scripts/verify-linux-rpm-wsl.sh /mnt/c/.../candidate-c3-f989ef49/man-lang-0.1.0-1.x86_64.rpm f989ef49 --out /mnt/c/.../verify-c3-rpm-wsl-raw-2026-12-23.txt`（期望 23 PASS/0 FAIL/0 SKIP；非 clean OS）。
6. **clean-SDK**：`powershell -File scripts\verify-clean-sdk-link-smoke.ps1 -FullZip <C+3 full zip> -ExpectCommit f989ef49 -InventoryOnly -RequireAll28 -Json docs\l9.5\verify-c3-clean-sdk-inventory-2026-12-23.json`；可选 `-RunHello -RequireAll28 -RequireCleanSdk`（宿主 env 代理）；`dist/windows/clean-sdk-link-smoke.ps1 -WithInstaller -RequireAll28 -ExpectCommit f989ef49`（宿主 env 代理；C+2 为 56 PASS/0 FAIL）。
7. **clean VM**（第 1 节脚本）：用 **C+3 tar + 交付 `install.sh` 资产**（不用工作树）；记录两 hash；19 项 + C+3 fresh/upgrade/rollback/uninstall/ENOSPC/零残留；raw 保留；写 `verify-c3-clean-vm-2026-12-23.{md,json}`（或 `verify-fi-fix-retest` C+3 交付版）。
8. **readiness/29FI/证据**：C+3 readiness（C+2 基线 33 checks + C+3 delta；REL-08/REL-09 = C+3 修复+复测+P11 待定；C+2 保留 DEFECT 2；不写 release-ready）；29 FI 16/11/2/0（E01/E02 主线/H3；Windows Lead/用户；C03 已收）；P5/证据索引/待修/F-04 记录注记；**交 independent P11**。
9. **Windows clean VM FI 批次**：Lead/用户（verify 复核 raw）；**E01/E02**：主线/H3 22:00；**H3**：Lead 后台、verify 不启动。

## 3. 红线

- 不改 C/C+1/C+2 归档；不改 C+2（E2）；不静默换构建路径（若 GHA 不可用→D114 备选本地重打须显式告知 P11/Lead）；不写 29/29、F-04 全过、C+2/C+3 release-ready、已发布；P0 不 waiver；L2；VM≠真机；旧 installer `bd6cdfae…`；install.sh 与 tar 分离（10 项须同时取）。
