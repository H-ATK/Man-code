# IR-36 复核：C+2 归档/audit/F-02 fixtures 还原后复跑 + 更正声明 + A01/A02 重跑 + IR-37 更正（verify；2026-12-23 20:0x–20:2x）

> 角色：并行 AI-2 `verify-release`（task-14）。依据 Lead IR-36 根因/还原（`docs/l9.5/ir36-c2-archive-restore-2026-12-23.md`；D118；19 §4.41）与 P11（`b831db43`；IR-36 P1/IR-37 P2）。**C+3 不变**（E4 `9b504a93`；10 项/clean VM 19/19 结论不变；C+3 未冻结/未 release-ready/未发布；冻结待 IR-37/P12；发布由用户）；**C+2 保留缺陷候选（DEFECT 2 保留）+ IR-36 注**；F-02/F-03 OPEN；P0 不 waiver；L2。
> 证据：本文件 + `verify-ir36-c2-archive-recheck-2026-12-23.json` + `verify-ir36-a01a02-rerun-2026-12-23.txt` + `verify-ir36-c2-strict-2026-12-23.json` + `verify-ir36-a01-strict-2026-12-23.json` + `verify-ir36-a02-strict-2026-12-23.json`。

## 1. 事件与根因（Lead 定位；verify 复核输入）

- **现象（P11 IR-36 P1）**：`candidate-c2-be292d70\SHA256SUMS` 与 `candidate-c2-be292d70-audit\SHA256SUMS` 在 18:23:25 变成 **592B/6 行**（多加 `install.sh 38645def…`；C+2 无 install.sh），与 C+2 `ARCHIVE-SHA256`/provenance 记录的 514B/5 行 `88ff6f05…` 冲突。
- **根因（Lead `fsutil hardlink list`）**：C+2 归档/audit `SHA256SUMS`、`C:\tmp\c3sim2\SHA256SUMS`、`fi-2026-12-23\a\a01\SHA256SUMS`、`fi-2026-12-23\a\a02\SHA256SUMS` 为**同一 NTFS 硬链接**；**repair-487 干跑**（`C:\tmp\c3sim2`）在 **18:23:25** 原地写 6 行 sums → 经硬链同时改了 C+2 归档/audit 与 F-02 fixtures a01/a02。verify 18:20:40 干跑用 temp 副本（非写入源）。
- **还原（Lead 20:07）**：以原 5 行 CRLF/UTF-8 无 BOM 逐字节还原 C+2 归档/audit + fi a01/a02（**514B；sha `88ff6f05c64beabaa59eca75444d534a35eca5759686d94e308824f1aa537029`**），原子替换**打断硬链接**；删除 `C:\tmp\c3sim2`、`c3sim-archive`；592B 证据存 `Man大文件\ir36-incident-2026-12-23\`。

## 2. verify 复核（只读；20:0x–20:2x 实测）

| 检查 | 实测 | 判定 |
|---|---|---|
| C+2 归档 `SHA256SUMS` | **514B / 88ff6f05…** / mtime 20:07:36；5 行（deb/rpm/full/portable/Inno） | 已还原 |
| C+2 audit `SHA256SUMS` | **514B / 88ff6f05…**；audit 目录 9 文件（无 install.sh） | 已还原 |
| `fsutil hardlink list`（归档/audit/a01/a02 的 `SHA256SUMS`） | 各**仅自身路径**（4 个文件互不硬链） | 硬链已断 |
| `C:\tmp\c3sim2`、`C:\tmp\c3sim-archive` | **均不存在**（已删） | 清理确认 |
| C+2 `ARCHIVE-SHA256` vs 实际 9 文件 | **9/9 匹配，bad=0**（逐 sha256/bytes） | 一致 |
| C+2 `SHA256SUMS` 5 行 / `SHA256SUMS-linux` 3 行 | 逐行 sha 匹配 **5/5、3/3** | 一致 |
| C+2 `release-provenance.json` | `sums_ok=true`、`unlisted_in_sums=[]`、commit=`be292d70`、assets=8、is_signed/is_release=false | 一致 |
| C+2 Strict（audit 目录；`-Strict -AuditLinuxInternals -ExpectCommit be292d70`） | **exit 0 / verdict OK / findings 0**（unlisted 仅 provenance；rpm 本机限制 note）→ `verify-ir36-c2-strict-2026-12-23.json` | 通过 |
| F-02 fixtures a01/a02 `SHA256SUMS` | **514B / 88ff6f05…** / mtime 20:07:36；`SHA256SUMS-linux` = `0a6015ac…`（=C+2 归档） | 已还原 |
| a01/a02 其他资产/文件 | 未变（a01 仍为篡改 rpm、a02 仍为截断 deb/tar 夹具；`SHA256SUMS-linux` 291B 与 C+2 一致） | 符合夹具语义 |
| 事件证据目录 | `Man大文件\ir36-incident-2026-12-23\`：`candidate-c2-be292d70-SHA256SUMS.altered-592B`（592B）+ `c3sim-archive-592B\SHA256SUMS`/`SHA256SUMS-linux` | 存证在 |

## 3. F-02 A01/A02 fixture 复跑（**复制到 temp，无硬链**；原 fixtures 只读未写）

- 副本：`%TEMP%\f04-vm\ir36\a01copy`、`a02copy`（`Copy-Item` 全量复制；**非硬链接**）；fixtures 原目录未写；副本检查后删除。
- **A01（篡改 rpm 1 字节；a01 副本）**：`sha256sum -c SHA256SUMS` → **`man-lang-0.1.0-1.x86_64.rpm: FAILED`（rc1）**；Strict `-ExpectCommit be292d70` → **exit 2 / findings 3**：`sums-mismatch`（SHA256SUMS rpm、SHA256SUMS-linux rpm）+ `linux-internals-findings`（audit-packages exit 2/findings 1）；WSL `rpm -K` → `DIGESTS NOT OK` → 检测成立（与 16:2x 原 A01 结论一致）。
- **A02（deb/tar 截断为前 8MB；a02 副本）**：`sha256sum -c SHA256SUMS` → **`man-lang_0.1.0_amd64.deb: FAILED`（rc1）**；Strict → **exit 2 / findings 4**：`sums-mismatch`（SHA256SUMS deb；SHA256SUMS-linux tar、deb）+ `linux-internals-audit-error`（audit-packages 无可读 JSON，exit=-1）；WSL `dpkg-deb -x` → **rc2**（`archive ... is truncated or corrupt, expected more data than available (172850022 > 8388608)`）；`tar -tzf` → **rc2** → 检测成立（与 16:2x 原 A02 结论一致）。
- raw：`verify-ir36-a01a02-rerun-2026-12-23.txt`；严格审计 JSON：`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`。
- 说明：原 A-group 执行（16:2x）在 `fi-2026-12-23\a`（硬链接资产目录）进行；当时尚未发生 18:23 污染；A01/A02 的**检测结论**不变；本轮以副本复跑确认在**还原后的 sums** 下 A01/A02 仍按预期被拒。

## 4. 更正声明（“C+2 归档未动/未改”）

- **更正**：verify 此前在 `verify-fi-fix-retest-2026-12-23.*`、`verify-c03-runtime-capture-2026-12-23.*`、`verify-f02-late-stage-interruption-2026-12-23.*`、`verify-fi-a-group-2026-12-23.md`、`candidate-c3-e4-gate-2026-12-23.*`、`verify-c3-full-audit-2026-12-23.*`、`verify-c3-clean-vm-2026-12-23.*`、`verify-release-readiness-2026-12-23-{c2,c3}.*`、`verify-29fi-execution-plan-2026-12-23.*`、P5/fact index 中“**C/C+1/C+2 归档未改 / C+2 归档未动 / 归档未被修改**”等声明，**在 18:23:25–20:07:36 区间不实**：C+2 归档与 audit 的 `SHA256SUMS`（及 fixtures a01/a02 `SHA256SUMS`）被 repair-487 干跑经 NTFS 硬链改为 592B/6 行；C+2 其余 9 文件（tar `b5d58f0d…`、deb `a1bf8ec8…`、rpm `d57859f5…`、full `2bf9c95a…`、portable `a40e4a18…`、Inno `faef1cec…`、`SHA256SUMS-linux` `0a6015ac…`、`release-provenance.json` `9dd0bf98…`）经 C+2 ARCHIVE-SHA256 **9/9 复核未变**；C+1、C 未受影响；**C+3 归档/clean VM/P11 独立性不受影响**。
- **verify 的角色**：verify 未写 C+2 归档/fixtures；18:20:40 干跑用 temp 副本；但“未显式修改”不足以保证未变——**声明须以 hash/时间校验为据**（D118 规则）。
- **现状（已修复）**：C+2 归档/audit/fixtures `SHA256SUMS` 已还原（514B/88ff；mtime 20:07:36；硬链已断）；C+2 `ARCHIVE-SHA256` 9/9 bad=0；Strict OK/0；sums 5/5、3/3；provenance 一致（本文件 §2）。**C+2 归档/fixtures 后续只读**；verify 后续写入只在自己范围/显式 `-ArtifactsDir`；临时 sim 必须**复制**、**不得硬链**真实归档/fixtures。
- **更正范围**：上述声明中凡指“C+2 归档未动”者，均以本文件为准；“C+3 归档不受影响/未改”仍成立（C+3 归档 `candidate-c3-9b504a93` 独立校验 10/10/ARCHIVE/sums/provenance 通过，未引用 C+2 的 `SHA256SUMS`）。

## 5. IR-37 更正（verify 证据元数据；与 §4 同批）

- `verify-c3-clean-vm-2026-12-23.json`：`candidate`/`trigger` 原写 `E4=f989ef49`（E3）→ 更正为 **E4 `9b504a93`**；加 `metadata_correction_IR37`（记录原值/更正值/时间/说明；`result`/`verdict`/tar/installer 原即 E4，未改）；md 标题/正文同步。
- `verify-release-readiness-2026-12-23-c3.json`：`c3_progress` 原写 E3/`f989ef49` → 更新为 **E4 `9b504a93`/local 重打/已核**；保留 `legacy_E3_history` 说明；`verify-release-readiness-2026-12-23-c2.json` 的 `c3_progress` 同步更新（历史块标 E3→E4）；md 同步。
- `verify-c3-runbook-2026-12-23.md`：顶部加**现行状态（E4）**与**E3 作废**声明；文中 E3/`f989ef49`/`candidate-c3-f989ef49` 步骤/路径标作废，对应 E4 `9b504a93`/`candidate-c3-9b504a93`；历史原文保留可追溯。
- `candidate-c3-e4-gate`/`verify-c3-full-audit`/P5/fact index/29FI：补 IR-36 事件/还原、P11 结果（IR-31/32/33/34 CLOSED_BY_REVIEW；IR-36 还原已复核待 P12；IR-37 已更正；IR-35 OPEN）、C+2 保留 DEFECT 2 + IR-36 注、C+3 4/24/0/4/1/0 不变、C+3 未冻结/未发布。

## 6. 状态/待办

- **C+2**：归档完整性已恢复并复核；**缺陷候选保留（C+2 readiness DEFECT 2 不变）+ IR-36 注**；归档/fixtures 后续只读。
- **C+3 不受影响（复核）**：IR-36 还原/复核后重跑 C+3 归档 10 项一致集 → **PASS 14/0**（`verify-ir36-c3-unaffected-2026-12-23.json`；C+3 独立于 C+2 `SHA256SUMS`）。
- **C+3**：P11 结论不变（交付/10 项/clean VM/FI 闭合成立）；**未冻结/未 release-ready/未发布**；冻结待 IR-37/P12（Lead/用户）；发布由用户。C+3 readiness 计数 **4/24/0/4/1/0 不变**（REL-08/09 PARTIAL；P11 已给闭合意见；IR-36/37 注记）。
- **independent P12**：复核 IR-36 还原/复核、IR-37 更正、IR-35、C+2 保留、C+3 不变；verify 已提交证据（`verify-ir36-c2-archive-recheck-2026-12-23.*` 等）供 P12。
- **其余**：IR-35 OPEN（C+3 Windows clean VM FI 批次 Lead/用户；musl/Rocky 限定）；H3 22:00；F-02/F-03 OPEN；F-04 不变；P0 不 waiver；L2；不写全过/发布/29-29。
