# 29 例 FI — A 组（制品完整性/供应链，7 例；只读/副本篡改）执行结果（C+2 冻结 E2=`be292d70`；verify-release；2026-12-23）

> 角色：并行 AI-2 `verify-release`（task-14）。Lead 恢复指示（2026-12-23 16:15）：29 例 FI 执行计划 + 先跑可执行项；不默认 waiver、P0 不 waiver；与 F-02 断电/磁盘满配合；**不写通过**。本文件：A 组 7 例在**隔离副本目录/只读扫描**执行（不触碰候选归档；不改 dist/CI/核心）；**C+2 归档未动**（`Man大文件\candidate-c2-be292d70`）；工作副本 `Man大文件\fi-2026-12-23\a`。证据：`verify-fi-a-group-2026-12-23.json` + `wsl-checks.txt`；计划：`verify-29fi-execution-plan-2026-12-23.{md,json}`。
> **边界**：本组为只读/副本篡改 + 审计工具/解析器拒绝；不等价 clean-VM 安装级验证（安装级见 `verify-fi-linux-vm-2026-12-23.*` 与既有 C+2 clean VM/clean Win11 证据）；**A 组通过 ≠ 29 例通过**。

## 1. 结果总览（7/7 按预期检出/通过）

| ID | 注入（副本/只读） | 预期 | 实际 | 判定 |
|---|---|---|---|---|
| FI-A01 | 复制 C+2 rpm 副本，偏移 1,000,000 翻转 1 字节；隔离目录 7 资产硬链接 + 篡改 rpm + 原始两 sums | SHA256SUMS 校验失败；审计拒绝；不静默安装 | `sums-mismatch` ×2（SHA256SUMS / SHA256SUMS-linux）+ `-Strict` **exit 2 / findings 2**；原/篡改 sha 记录 | **PASS（检测）** |
| FI-A02 | deb/tar 各截断为前 8MB（副本）；隔离目录 | 解包/安装失败；SHA 校验失败；不半装 | `sums-mismatch` ×3 + `-Strict` exit 2；`dpkg-deb -x` **exit 2**（`archive is truncated or corrupt`）；`tar -tzf` **exit 2**（`unexpected end of file`）；`dpkg-deb -I` 仅读 control 成功（预期；数据解包失败） | **PASS（检测）** |
| FI-A03 | 隔离目录：篡改 `SHA256SUMS` 中 portable 行 hash 为 `0…0`；其余原始 | 校验失败；`-Strict` 非 0 | `sums-mismatch`（portable）+ `-Strict` **exit 2 / findings 1** | **PASS（检测）** |
| FI-A04 | 用 C+1 旧候选 9 项（E=6881e9a3）冒充 C+2/E2：`-ExpectCommit be292d70`；`audit-packages.py --expect-commit be292d70` | commit-mismatch；不得作 clean-VM/发布证据 | `-Strict` **exit 2 / findings 2**（full+portable `commit-mismatch: 6881e9a3 != be292d70`）；`audit-packages.py` **exit 2 / findings 1**（tar commit-mismatch） | **PASS（检测）** |
| FI-A05 | C+2 基线 tar/deb 审计；注入：C+2 tar 副本解包→`sbom.spdx.json` 许可 `LicenseRef-MITNC-1.0`→`MIT`→重打包→`audit-packages.py --expect-commit be292d70` | C+2 一致 0 findings；注入副本被检出 | 基线 **OK / findings 0**；注入副本 **exit 2 / findings 18**（`file-size-mismatch`/`file-hash-mismatch` sbom、`sbom-package-licenseConcluded/Declared: expected LicenseRef-MITNC-1.0, got MIT`、`sbom-file-license` 多项） | **PASS（检测）** |
| FI-A06 | 扫描 C+2 tar/full zip/portable zip 条目名：`.git`/`crates/`/`Cargo.*`/`editor`/UI库/`Pure`/`android`/`jni` 等 | 禁用内容 0 | tar **487** 条目、full zip **477**、portable **7**；禁用命中 **0/0/0** | **PASS（0 命中）** |
| FI-A07 | 流程检查：候选资产先 `-Strict` 审计再进 clean VM/验收；旧 C+1 不作候选 | 先审计 OK 再进 VM；记录 commit/run/digest | C+2 归档下载 13:01:06 → Strict/audit 13:0x → verify clean VM 13:2x / Lead clean Win11 13:04；C+2 归档 README/ARCHIVE-SHA256/Strict JSON 留存；旧 C+1 仅作 FI-A04/对照 | **PASS（流程证据）** |

- **A 组未发现工具 fail-open**：篡改/截断/错误 sums/旧 commit/SBOM 许可篡改/禁用内容均被拒绝或 0 命中；**C+2 候选资产审计基线一致**（FI-A05 基线 0 findings；与 `verify-f03-candidate-c2-*` 一致）。
- **注意**：A 组执行在 `Man大文件\fi-2026-12-23\a`（副本/硬链接目录；篡改副本只在工作目录）；**归档 `candidate-c2-be292d70` 未被修改（IR-36 更正：A 组 16:2x 执行时未改；但 18:23:25–20:07:36 期间 C+2 归档/audit 与 fixtures a01/a02 的 `SHA256SUMS` 被 repair-487 干跑经 NTFS 硬链改动；verify 未写；Lead 20:07 还原 514B/5 行 `88ff6f05…` 并打断硬链；C+2 其余文件未变；详见 `verify-ir36-c2-archive-recheck-2026-12-23.*`）**（A 组脚本未写归档；候选归档 SHA 在此之前已审计）。
- 首次 WSL 内联命令因中文路径编码失败（`Man大文件` 被转义）→ 改用 UTF-8 脚本文件重跑；原始记录保留在 `wsl-checks.txt`（`DPKG_X_RC=2`/`TAR_TZF_RC=2`/`AP_A04_RC=2`/`AP_A05_RC=2`）；首轮经管道把 audit-packages exit 记 0 的问题已在 JSON 中更正为真实 exit 2。

## 2. 仍待（不默认 waiver；不写通过）

- A 组只证明**检测/拒绝/扫描**；**安装级**故障注入（中断/回滚/磁盘满/Inno 损坏/Windows 注入）见 `verify-29fi-execution-plan-2026-12-23.md` 与 `verify-fi-linux-vm-2026-12-23.md`。
- P0 相关：**FI-A04（静默错值）**检测通过；**E01/E02 候选 commit 重生成/H3 仍归主线（P0 不 waiver）**。
- F-02 余项（硬断电/磁盘满/Inno 完整/arm64/Inno 内部）另见 FI Linux VM / Lead Windows 证据；**F-04 带限制关闭待 independent/Lead 落库；F-03 保持 OPEN；C+2 非 release-ready/未发布**。

---

## IR-36 复核 + A01/A02 副本复跑（2026-12-23 20:1x；verify）

- **还原复核**：C+2 归档/audit/fixtures a01/a02 `SHA256SUMS`=514B/`88ff6f05…`（mtime 20:07:36）；`fsutil hardlink list` 各仅自身；C+2 `ARCHIVE-SHA256` 9/9 bad=0；Strict OK/0；sums 5/5、3/3；provenance 一致；`C:\tmp\c3sim2`/`c3sim-archive` 已删。
- **A01/A02 复跑（复制到 temp、无硬链；原 fixtures 只读）**：A01 副本 `sha256sum -c` → rpm FAILED（rc1）；Strict **exit 2 / findings 3**（SHA256SUMS rpm、SHA256SUMS-linux rpm、linux-internals-findings）；`rpm -K` DIGESTS NOT OK。A02 副本 `sha256sum -c` → deb FAILED（rc1）；Strict **exit 2 / findings 4**（SHA256SUMS deb；SHA256SUMS-linux tar、deb；linux-internals-audit-error）；`dpkg-deb -x` rc2（truncated or corrupt）；`tar -tzf` rc2。→ **检测结论与 16:2x 原 A01/A02 一致；还原后的 sums 下仍按预期拒绝**。
- 证据：`verify-ir36-c2-archive-recheck-2026-12-23.{md,json}`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`、`verify-ir36-c2-strict-2026-12-23.json`。
- **更正**：本文件原“归档未被修改”仅指 A 组 16:2x 执行期间；18:23–20:07 区间 C+2 归档/audit/fixtures `SHA256SUMS` 曾被硬链干跑改动（非 verify），20:07 已还原+复核；C+2 归档/fixtures 后续只读；C+3 不受影响；P11/P12 见 `verify-ir36-c2-archive-recheck`。
