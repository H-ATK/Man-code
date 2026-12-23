# IR-36 事件与 C+2 归档/fixtures 还原（2026-12-23 20:xx；Lead；P11 后处理）

> **状态**：IR-36 根因已定位、受影响文件已还原/解链；**C+2 归档完整性已恢复（ARCHIVE bad=0）**；IR-36 待 verify 复核 + independent **P12** 复核闭环；IR-37/35 仍 OPEN；**C+3 未冻结/未 release-ready/未发布**；C+2 保留缺陷候选；F-04 不变；F-03/F-02 仍 OPEN；P0 不 waiver；L2。

## 1. P11 发现

- independent P11（`b831db43`）**IR-36 [P1] OPEN**：`candidate-c2-be292d70\SHA256SUMS` 与 `candidate-c2-be292d70-audit\SHA256SUMS` 为 **592B/6 行、mtime 18:23:25**（多加 `install.sh 38645def…`；C+2 无 install.sh）；`C+2 ARCHIVE-SHA256` 记录原 **514B/5 行、sha `88ff6f05…`** → bad=1；provenance 仍记旧 hash/`sums_ok=true`；“C+2 归档未动”声明不实。C+2 其余 9 文件、C+1/C 未变。

## 2. 根因（Lead 定位，`fsutil hardlink list`）

- `candidate-c2-be292d70\SHA256SUMS`、`candidate-c2-be292d70-audit\SHA256SUMS`、`C:\tmp\c3sim2\SHA256SUMS`、**`fi-2026-12-23\a\a01\SHA256SUMS`、`fi-2026-12-23\a\a02\SHA256SUMS`** 是**同一 NTFS 文件的硬链接**（同一 File ID）。
- **repair-487 干跑**（`sim_artifacts_dir=C:\tmp\c3sim2`；`dist/c3_postprocess.ps1` 的 `Write-Sums` 用 `[IO.File]::WriteAllLines`）在 **18:23:25** 原地写 6 行 `SHA256SUMS` → 通过硬链接同时改了 C+2 归档、C+2 audit、**F-02 fixtures a01/a02**；`C:\tmp\c3sim-archive\SHA256SUMS` 是 592 的独立副本。
- verify 的 18:20:40 干跑用的是 temp 副本（不是 C+2 归档），非本次写入源；**根因是干跑 sim 目录与真实归档/fixtures 的硬链接隔离缺失**（`c3_postprocess.ps1` 在 `-ArtifactsDir` 原地写本身正确；sim 输入不应硬链真实归档）。
- 影响范围：**C+2 归档 + C+2 audit + F-02 fixtures a01/a02 的 `SHA256SUMS`**；C+2 其余 9 文件、C+1/C 未受影响；**C+3 归档/clean VM/P11 独立性不受影响**（C+3 SHA256SUMS 6/4 行独立；P11 FI 闭合意见基于 C+3 证据不变）。

## 3. 还原/解链（Lead，20:xx）

- 以原 5 行 CRLF、UTF-8、无 BOM 内容（**514B；sha `88ff6f05c64beabaa59eca75444d534a35eca5759686d94e308824f1aa537029`**）逐字节还原 **C+2 归档、C+2 audit、fi a01、fi a02**；并用“写新文件+原子替换目录项”方式**打断硬链接**（`fsutil hardlink list` 现均只有自身）。
- 保留证据（`Man大文件\ir36-incident-2026-12-23\`）：`candidate-c2-be292d70-SHA256SUMS.altered-592B`（原 592B/18:23:25）与 `c3sim-archive-592B\SHA256SUMS`（干跑归档副本 592B）；**删除** `C:\tmp\c3sim2`、`C:\tmp\c3sim-archive` 临时目录（避免再次通过硬链改归档；592 证据已归档）。
- 验证：C+2 `ARCHIVE-SHA256` **9/9，bad=0**；C+2 audit/归档 `SHA256SUMS=514B/88ff6f05…`；provenance 旧 hash 重新一致、`sums_ok=true`；fi a01/a02 恢复 514B/88ff；C+2 其余文件未变；C+1/C 未变。

## 4. 更正与流程

- **更正**：verify `verify-c3-full-audit`、repair-493/494、Lead 交接中“**C+2 归档未动**”在 18:23–20:xx 区间**不实**（SHA256SUMS 及 fixtures 被硬链干跑改动）；现修复后归档完整性恢复，仍需 verify 复跑 C+2 归档/audit/fixtures 检查并更正声明。
- **规则**：
  1. 干跑/临时 sim **不得**与 `Man大文件` 真实归档/fixtures 共享硬链接；临时目录必须独立复制（或只读 expose）；
  2. `c3_postprocess.ps1` 等写工具只在明确的 `-ArtifactsDir`/`-ArchiveDir` 写；干跑后校验真实归档/fixtures `ARCHIVE-SHA256`/hardlink 列表；
  3. 任何“归档未动”声明必须有校验证据（hash/时间），不能只凭未显式修改；
  4. C+2 归档/fixtures 后续只读；F-02 fixtures 复跑由 verify 确认。
- **待办**：verify 复跑 C+2 归档/audit/fixtures + 更正证据声明（IR-36）；verify 更正 IR-37 E3 期元数据；independent **P12** 复核 IR-36 闭环/IR-37/IR-35；C+3 冻结待 IR-37/P12（发布由用户决定）；F-02/F-03 仍 OPEN；F-04 不变；H3 22:00；Windows FI 待；P0 不 waiver；L2；无 release。
