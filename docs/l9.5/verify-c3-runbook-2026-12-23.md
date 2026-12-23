# C+3 / E4 验证 runbook（现行；E4 `9b504a93`；**E3 `f989ef49` 作废**）——2026-12-23 20:2x 更新（IR-37）

> **现行状态（2026-12-23 20:2x；verify）**：C+3/E4 的 10 项交付面、审计与 clean VM 已**完成**，P11 `b831db43` 已复核；**C+3 未冻结/未 release-ready/未发布**（冻结待 IR-37/P12；发布由用户）；C+2 保留缺陷候选（DEFECT 2）+ IR-36 注；F-02/F-03 OPEN；F-04 不变；P0 不 waiver；L2。
> **历史更正（IR-37）**：本 runbook 原为 E3 `f989ef49` 计划（`66659c02` 等历史提交可追溯）。**E3 CI 红（`install_sh_installs_and_uninstalls`）→ 作废**（D115: E4=E3+仅 `crates/lanc/tests/checks.rs` test-only 夹具；D117: E4 head 固定、不新增 E5）。**文中所有 E3/`f989ef49`/`candidate-c3-f989ef49` 的步骤、路径、命令均作废**；对应现行 = **E4 `9b504a93` / 归档 `candidate-c3-9b504a93`**。E3 资产/CI 红/未交资产不用于任何交付/P11。
> 证据：`candidate-c3-e4-gate-2026-12-23.{md,json}`、`verify-c3-full-audit-2026-12-23.{md,json}`、`verify-c3-clean-vm-2026-12-23.{md,json,raw,run.sh}`、`verify-release-readiness-2026-12-23-c3.{md,json}`、`verify-ir36-c2-archive-recheck-2026-12-23.*`、`verify-c3-{10-consistency,strict,audit-packages,rpm-wsl-raw,clean-sdk-inventory,clean-sdk-runhello}-*`；归档 `Man大文件\candidate-c3-9b504a93`；P11 `docs/l9.5/independent-review-p11-c3-e4-2026-12-23.md`；IR-36 `docs/l9.5/ir36-c2-archive-restore-2026-12-23.md`。

## 1. 现行身份/交付（E4）

- **E4**：`9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`（`candidate-c3`；父 E3 `f989ef49` 作废）；E3→E4 仅 `crates/lanc/tests/checks.rs` +82/−11 test-only；E2→E4 17 文件；无 B5 产品/其他 crates/CI；install.sh `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`（33,373B；未变）。
- **E4 CI**：run `51314533415` = completed/success（`ci`；`candidate-c3`；P11 经 API 独立确认）。
- **交付**：**D116 本地重打**归档 `Man大文件\candidate-c3-9b504a93`（10 项 = 6 包 + `install.sh` 第 10 项 + `SHA256SUMS` 6 行 + `SHA256SUMS-linux` 4 行 + local-build `release-provenance.json`；`run_id=local`、`run_url=""`、`is_signed/is_release=false`、assets=9/items_total=10、**未上传 dev-latest**）；tar `dc6e629c…`（manifest.commit=E4；**不含 install.sh**）。
- **审计/clean VM**：一致集 PASS 14/0；Strict `-ExpectCommit 9b504a93` OK/0；audit-packages OK/0；WSL rpm 23/0/0；clean-SDK inventory PASS（477/464/454/uuid9/28-28）+ RunHello（env 代理）PASS；**clean VM 19/19**（E4 tar + 交付 install.sh；离线；D4 user-keep 闭环）。
- **readiness c3**：33 checks；**4/24/0/4/1/0**（EVIDENCE 4 / PARTIAL 24 / ENV 4 / BLOCKED 1 / DEFECT 0；计数按 Lead 口径不变）；REL-08/09 PARTIAL（P11 已 CLOSED_BY_REVIEW；C+3 冻结待 IR-37/P12）；C+2 readiness 保留 DEFECT 2 + IR-36 注。

## 2. 复核命令（只读；现行 E4；不得硬链真实归档/fixtures）

> 归档/fixtures **只读**；临时目录必须**复制**（不得 `New-Item -ItemType HardLink` 到 `Man大文件` 真实归档/fixtures）；写工具只写显式 `-ArtifactsDir` 或输出到 docs/临时目录。

```powershell
# 10 项一致集（只读）
python scripts\verify-c3-10-consistency.py --dir "C:\Users\20823\Desktop\Man大文件\candidate-c3-9b504a93" `
  --expect-commit 9b504a93 --expect-install-sha 38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1 --items 10
# Strict（干净 10 项目录；输出到 docs，不写归档）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-verify-artifacts.ps1 `
  -ArtifactsDir "C:\Users\20823\Desktop\Man大文件\candidate-c3-9b504a93-audit" -Strict -AuditLinuxInternals -ExpectCommit 9b504a93 `
  -Json docs\l9.5\recheck-c3-strict.json
# clean-SDK inventory / RunHello（完整 40 位 hash；env 代理）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-clean-sdk-link-smoke.ps1 `
  -FullZip "C:\Users\20823\Desktop\Man大文件\candidate-c3-9b504a93\man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip" `
  -ExpectCommit 9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2 -InventoryOnly -RequireAll28
```
- WSL rpm：`wsl -u root -e bash scripts/verify-linux-rpm-wsl.sh /mnt/c/Users/20823/Desktop/Man大文件/candidate-c3-9b504a93/man-lang-0.1.0-1.x86_64.rpm 9b504a93 --out <docs/raw.txt>`。
- clean VM 脚本：`docs/l9.5/verify-c3-clean-vm-2026-12-23-run.sh`（E4 tar + 交付 install.sh；离线；D4 user-keep 在 ENOSPC 前放置；19 项 → `verify-c3-clean-vm-2026-12-23.{md,json,raw}`）。
- **C+2 归档/fixtures 复核（IR-36）**：只读 hash/`fsutil hardlink list`/Strict（`-ExpectCommit be292d70`）→ `verify-ir36-c2-archive-recheck-2026-12-23.*`；**不得写/改/硬链**；C+2 保留 DEFECT 2 + IR-36 注。

## 3. 不做/红线

- 不用 E3 `f989ef49`/`candidate-c3-f989ef49`/E3 CI 红/未交资产；不用 main push runs（含 B5）或 GHA 9 项中间态冒充 C+3；不写 dev-latest=C+3；不冒充 GHA（`run_id=local` 明示）。
- 不写 29/29、F-04 全过、F-03 关闭、C+2/C+3 release-ready、已发布、IR-31/32/33/34 已闭合但无可核证据；P0 不 waiver；L2。
- 不改 C/C+1/C+2/C+3 归档/fixtures、不改核心/CI/共享；C+2 归档/fixtures 后续只读；临时 sim 禁硬链。
- **C+3 冻结/发布**：由 Lead/用户决定（P11 意见：交付/10 项/clean VM/FI 闭合成立；IR-36 还原+IR-37 更正已由 verify 复核；待 P12；发布由用户）；**C+3 当前未冻结/未 release-ready/未发布**。
- **待**：independent P12；Windows clean VM FI（Lead/用户；IR-35）；H3 22:00；F-02/F-03；IR-35/36/37 闭环（P12）；C+2 保留。

## 4. 历史（E3 计划；作废，仅供追溯）

- 原 E3 计划（`verify-c3-runbook` 初版；E3 `f989ef49`；`candidate-c3-f989ef49`；等待 `workflow_dispatch` 等）已由 D115/D117 取代；E3 CI 红（`install_sh_installs_and_uninstalls` 旧夹具 `manifest.files:[]` 被 repair-485 install.sh 拒绝）→ **作废**。原步骤/命令不再执行；历史见 git（`66659c02` 等）与 `candidate-c3-decision-2026-12-23.md §5–§7`。
