# 独立评审 P12：IR-36 还原/闭环复核、IR-37 更正、IR-35 边界与 C+3 冻结建议（2026-12-23 20:1x–20:4x）

> 角色：独立评审 AI `independent-review`（task-6，L2 只读审计）。触发：Lead 20:0x “请启动 P12（IR-36 还原/闭环 + P11 后续）”。依据：P11（`b831db43`；IR-35/36/37）、D118（`273f1498`；19 §4.41）、`docs/l9.5/ir36-c2-archive-restore-2026-12-23.md`、verify `verify-ir36-*`（20:10–20:12；提交 `bfae16b8`）、`docs/十期/P11`（`a21a04f7`）、C+2/C+3/C+1/C 归档、`C:\Users\20823\Desktop\Man大文件\fi-2026-12-23`、`ir36-incident-2026-12-23`。
> **结论（P12 定稿；不代签/不写 C+3 release-ready/发布/全过；P0 不 waiver；L2）**：
> - **IR-36 [P1] → `CLOSED_BY_REVIEW`**：C+2 归档/audit + F-02 fixtures a01/a02 已逐字节还原（514B/5 行 CRLF `88ff6f05…`，mtime 20:07:36）；**硬链接已断**（4 文件 `fsutil hardlink list` 仅自身）；`C:\tmp\c3sim2`、`c3sim-archive` 已删；592B 证据存 `Man大文件\ir36-incident-2026-12-23\`；**C+2 `ARCHIVE-SHA256` 9/9 bad=0**、provenance `sums_ok=true`、sums 5/5、linux 3/3；C+2 Strict OK/0；C+2 其他 9 文件/C+1/C 未变；F-02 fixtures 语义正确（a01=篡改 rpm 1 字节；a02=deb/tar 截断 8MB）且 verify 在**副本（无硬链）**复跑 A01/A02 检测成立；来源/时间/规则/声明更正已核（D118 + verify recheck §4 + runbook 只读规则）；**C+2 完整性已恢复并复核；C+2 保留缺陷候选（DEFECT 2）**。
> - **IR-37 [P2] → `CLOSED_BY_REVIEW`**：clean-vm JSON `candidate/trigger` 已更正为 E4 `9b504a93` 并留 `metadata_correction_IR37`（原值保留）；readiness c3 `c3_progress` E4/local；c2 `c3_progress` 同步；runbook 标现行 E4/E3 作废/历史保留；`result/verdict/tar/installer` 未改；gate/full-audit/P5/29FI 已补 IR-36/P11 注。
> - **IR-35 [P2] 保持 OPEN**（本地重打边界：非 GHA/同机构建；Linux musl 交叉+C+2 LLVM；C+3 Windows 资产未 clean Win11；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK env 代理）——边界未变；F-04/F-03 不因此关闭；Windows FI 批次待 Lead/用户。
> - **P11 FI 闭合仍成立**：C+3 归档独立复算 **10/10 bad=0**、C+3 SHA256SUMS 6/4、tar `dc6e629c`、clean VM 19/19 **不受 IR-36 事件影响**（C+3 未引用 C+2 `SHA256SUMS`；verify `verify-ir36-c3-unaffected` 10-consistency PASS）；**IR-31/IR-32 保持 CLOSED_BY_REVIEW**；F-02/F-03 仍 OPEN；F-04 不变。
> - **C+3 冻结建议**：P12 **建议 Lead/用户可冻结 C+3 为候选**（候选冻结，非 release-ready/非发布；发布由用户）；冻结应携带 IR-35 边界/残余限制；**IR-36/IR-37 已闭环**；C+3 仍非 release-ready（F-03/F-02/P0/29FI/H3/Windows FI/IR-35 等 OPEN）；不写 Gate-L/1.0/发布。
> - **计数（v12，37 发现）**：`CLOSED_BY_REVIEW` **21**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 7**（P0 3：IR-01/02/03；P2 4：IR-24/28/29/35）。**Gate-L NOT PASSED；1.0 未完成；C+3 未冻结/非 release-ready/未发布；无发布；P0 不 waiver；L2**。

## 1. 触发/输入/独立动作

- **输入**：Lead IR-36 根因/还原（`ir36-c2-archive-restore-2026-12-23.md`；D118 `273f1498`；19 §4.41）；verify `verify-ir36-c2-archive-recheck-2026-12-23.{md,json}`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c3-unaffected-2026-12-23.json`、`verify-c3-clean-vm-2026-12-23.{md,json}`（20:12 更新）、`verify-release-readiness-2026-12-23-{c2,c3}.json`（20:12 更新）、`verify-c3-runbook-2026-12-23.md`（20:12 更新）、`verify-c3-full-audit`/`candidate-c3-e4-gate`（20:12 更新）。
- **独立动作（只读）**：C+2/C+2-audit/fixtures 4 处 `SHA256SUMS` 逐字节 hash/大小/行数/mtime；`ARCHIVE-SHA256` 9 文件复算；provenance 记录比对；`fsutil hardlink list` 4 文件；`C:\tmp\c3sim2`/`c3sim-archive` 存在性；证据目录/副本 hash；fixtures 内容与 `sha256sum` 语义；`verify-ir36-*` JSON/raw 交叉读；C+3 归档 10/10；readiness c2/c3；IR-37 更正字段；临时 fixture 副本清理；C+2 readiness IR-36 注记。
- **边界**：未写 C+2/C+3/C+1/C 归档/被审对象/清单；未跑 cargo/check/QEMU/构建/安装器；未抢/未释锁；仅写 `docs/l9.5/independent-review-*`。本 P12 复核以实测/hash/文档为准；verify 20:1x 复核/更正已提交 **`bfae16b8`**（P12 复核确认）；Lead manifest/F-04/HANDOFF 回填见 §7 housekeeping。

## 2. IR-36 闭环复核（P12 独立核）

### 2.1 还原/一致性（独立实测）
- 4 处 live `SHA256SUMS`：C+2 归档、C+2 audit、`fi-2026-12-23\a\a01`、`fi-2026-12-23\a\a02` → 均 **514B / 5 行 / `sha256 88ff6f05c64beaba…` / mtime 20:07:36**；内容为 deb/rpm/full/portable/Inno 五行（CRLF，无 install.sh）。
- C+2 `ARCHIVE-SHA256`：**9/9 匹配、bad=0**；`SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3（`0a6015ac…`/291B）；C+2 `release-provenance.json`：`sums_ok=true`、`sha256sums` 记录 `88ff6f05…/514B`、`assets=8`、commit=`be292d70`；与现文件一致。
- C+2 其他 9 个归档文件（6 包、`SHA256SUMS-linux`、provenance、`ARCHIVE-SHA256`、README）mtime 13:00–13:06、未变；C+2 audit 目录仍 9 文件（无 install.sh）；**C+1 归档 9/9 通过；C 归档未变**。
- **C+2 缺陷/证据候选** 仍保留：C+2 readiness **4/22/0/4/1/2 → DEFECT 2 不变**（含 IR-36 注记/历史块）；C+2 非 release-ready；旧 install.sh `bd6cdfae…` 仅基线。

### 2.2 解链/清理/存证
- `fsutil hardlink list`：C+2 归档、C+2 audit、fi a01、fi a02 四文件**各仅自身路径**（互不硬链）；**解链成立**。
- `C:\tmp\c3sim2`、`C:\tmp\c3sim-archive`：**均不存在**（已删）；`%TEMP%\f04-vm\ir36\a01copy`/`a02copy` 副本已删。
- 证据目录 `Man大文件\ir36-incident-2026-12-23\`：`candidate-c2-be292d70-SHA256SUMS.altered-592B`（592B，sha `24cae21e…`）+ `c3sim-archive-592B\{SHA256SUMS(592B/24cae21e), SHA256SUMS-linux(291B/0a6015ac)}` → 事故态可追溯。

### 2.3 来源/根因（Lead 实查 + verify 复核 + P12 核）
- 根因：**NTFS 硬链接**——C+2 归档/audit 的 `SHA256SUMS`、`C:\tmp\c3sim2\SHA256SUMS`、`fi-2026-12-23\a\a01`/`a02\SHA256SUMS` 为同一文件；**repair-487 干跑**（`sim=c3sim2`；`c3_postprocess.ps1` `WriteAllLines`）**18:23:25** 原地写 6 行（`install.sh 38645def` + C+2 五包）→ 经硬链同改 C+2 归档/audit 与 F-02 fixtures a01/a02；**verify 18:20:40 干跑用 temp 副本，非写入源**。
- 区间：18:23:25–20:07:36；P11 只列 C+2 归档/audit（Lead 补出 fixtures a01/a02）；**P11 范围说明**：P11 受 verify 当时“C+2 归档/audit”报告范围所限，未列 fixtures；P12 补全范围为 C+2 归档+audit+F-02 fixtures a01/a02；不影响 P11 对 C+3（独立）与 IR-36 的发现成立。
- 结论：**来源明确；非 verify 写入；非 C+3 依赖**。

### 2.4 F-02 fixtures 语义与复跑
- fixtures 内容：a01 = **篡改 rpm 1 字节**；a02 = **deb/tar 截断为 8MB**（其余包正常）；属 F-02 故障注入夹具（故意与 `SHA256SUMS` 不符）；fixtures 资产/其他文件未变，仅 `SHA256SUMS` 曾被误改、已还原。
- verify 复跑（**Copy-Item 到 temp，无硬链；原 fixtures 只读未写；副本已删**）：A01 → `sha256sum -c` rpm FAILED、Strict exit 2/findings 3（sums-mismatch + linux-internals）、WSL `rpm -K` DIGESTS NOT OK；A02 → `sha256sum -c` deb FAILED、Strict exit 2/findings 4、`dpkg-deb -x` rc2（expected 172850022 > 8388608）、`tar -tzf` rc2 → **检测成立，与 16:2x 原 A 组结论一致**。
- P12 复核：a01/a02 `SHA256SUMS`=`88ff6f05…`；`SHA256SUMS-linux`=`0a6015ac…`；a01/a02 其余资产 mtime/大小与旧一致；**fixtures 恢复且语义保持**；F-02 仍 OPEN（余项/H3/29FI/P0/Windows FI/签核）。

### 2.5 更正/防再发/声明
- **更正**：verify 在 `verify-ir36-c2-archive-recheck §4` 明确列出此前所有“C/C+1/C+2 归档未改 / C+2 归档未动 / 归档未被修改”声明**在 18:23:25–20:07:36 区间不实**（C+2 归档/audit + fixtures a01/a02 `SHA256SUMS` 被硬链干跑改；C+2 其他/C+1/C 未变；**C+3 不受影响**）；D118/19 §4.41、Lead 文档（`a21a04f7` 等）、manifest（`ir36` restored/待 verify/P12）、F-04、runbook 均已按此更正；历史文档保留 + 以 recheck/D118 为准；语义：“C+2 保留（已还原，不写全程未动）”。
- **防再发（D118 + runbook 只读规则）**：①干跑/临时 sim 不得与真实归档/fixtures 硬链（必须独立复制，`Copy-Item`；不 `HardLink`）；②写工具只写显式 `-ArtifactsDir/-ArchiveDir`；③任何“归档未动”声明须有 hash/时间校验证据（不能凭未显式修改）；④C+2 归档/fixtures 后续**只读**；⑤verify/repair 干跑与真实目录隔离。
- **P12 核**：规则已写入 D118/19 §4.41/runbook/verify recheck；C+2/fixtures 之后只读；本次 verify 复跑用副本、原 fixtures 未写——**防再发措施落地**（残余：repair-487 工具/流程层面建议后续在 `c3_postprocess.ps1`/干跑脚本加路径守卫，非本轮阻断；不新增 IR，记 P13 建议）。

### 2.6 IR-36 闭环判定
**`CLOSED_BY_REVIEW`（P1）**：还原（4 文件）+ 解链（fsutil 仅自身）+ 清理（temp 删）+ 存证（592B）+ 来源（硬链/干跑/时间）+ fixtures（恢复/复跑/语义）+ 声明更正（verify recheck/D118/Lead/docs）+ 防再发（D118/runbook 只读/副本规则）+ C+2 ARCHIVE 9/9/provenance/sums/Strict + C+2 缺陷候选保留（DEFECT 2）**全部核过**；C+2 完整性恢复为“已复核”，但**C+2 仍非 release-ready（含旧 install.sh 缺陷；保留缺陷候选）**；C+1/C 未变；C+3 不受影响。残余：事故已发生（证据保留）；干跑工具路径守卫建议（P13 建议）；fixtures 只读；F-02/F-03 OPEN。

## 3. IR-37 更正复核（P12 独立核）

- **clean-vm JSON**：`candidate`/`trigger` 已改为 E4 `9b504a93`（E3 `f989ef49` 作废）；`metadata_correction_IR37` 保留原值（E4=f989ef49）/更正后值/时间/说明；`result`（19/19；A2 install E4 9b504a93）、`verdict`、tar `dc6e629c`、installer `38645def` 未变。
- **readiness c3**：`c3_progress` 已更新为 E4 `9b504a93`/local 重打/已核/P11 b831db43/IR-36 已还原+verify 复核/IR-37 已更正/IR-35 OPEN/C+3 未冻结未发布；无 E3 期“待 dispatch”残留；`c2` readiness `c3_progress` 同步（历史块保留）；`c2` counts 仍 4/22/0/4/1/2；`c3` counts 仍 4/24/0/4/1/0（+IR-36 note）。
- **runbook**：顶部现行状态（E4 9b504a93；E3 作废；P11 已复核；C+3 未冻结/未发布）+ 历史更正（原 E3 计划/路径/命令均作废，对应 E4/`candidate-c3-9b504a93`）+ 只读/不硬链规则；历史原文保留可追溯。
- **gate/full-audit/P5/29FI/c2,c3 readiness**：已补 IR-36 事件/还原/P11 结果/IR-37/IR-35 注；C+3 结论不变（10 项/clean VM 19/19）；C+2 DEFECT 2 + IR-36 注。
- **判定**：**`CLOSED_BY_REVIEW`（P2）**：E3 期元数据残留已更正/标注、历史保留、实际 E4 证据未变；残余：verify 20:1x 更正文档在 P12 读取时为其 WIP（commit 待落库；见 §7）；verify 后续应提交并保持“更正块+历史”并存；非产品缺陷。

## 4. IR-35 边界复核（P2，保持 OPEN）

- 无新增证据改变边界：C+3 六包仍为 D116 本地重打（非 GHA/同机构建；`run_id=local`；未上 dev-latest；无 GHA release）；Linux `lanc` musl 静态交叉 + LLVM 工具取自 C+2 捆绑；Windows 资产（full `5ef6190c`/477 entries 反斜杠、portable `7b9c0059`、Inno `fb79f43c`）**未 clean Win11 复测**（C+2 clean Win11 证据不直接转移；C+3 仅 clean-SDK inventory+RunHello env 代理 + inno-smoke）；C+3 Rocky/RHEL/Fedora 未复测（F-04 的 C+2 glibc 证据不直接转移）；clean VM 仅 Ubuntu 24.04.5。
- **保持 OPEN**（非阻断 P11 FI 闭合/IR-36 闭环；F-04 带限制关闭/F-03 OPEN 不变）；**Windows clean VM FI 批次待 Lead/用户**；C+3 冻结/发布前应明示边界或补测；闭环条件同 P11（clean Win11 C+3 或 Lead/用户书面替代/接受 + C+3 Rocky/RHEL/Fedora 复测或限定 + 反斜杠/归一化记录 + F-04/F-03 同步）。
- P12 附注：C+3 若按候选冻结，**建议冻结文档显式携带 IR-35 边界与 D116 本地重打声明**（非 GHA、无签名、未发布、非 release-ready、Windows/Rocky 未复测、clean-SDK env 代理），避免读者把 C+3 当 release-ready/全验证面。

## 5. P11 FI 闭合是否仍成立 / C+3 是否受 IR-36 影响

- **C+3 不受影响**：candidate-c3 归档独立复算 **10/10 bad=0**；`SHA256SUMS` 6 行、`SHA256SUMS-linux` 4 行；tar `dc6e629c` commit=E4/无 installer；install.sh `38645def`；clean VM 19/19（E4 tar+交付 installer）结论未变；C+3 归档未引用 C+2 `SHA256SUMS`；verify `verify-ir36-c3-unaffected-2026-12-23.json`：10 项一致集 **pass=true**（items=10、sums 6/4、union 7、installer sha 等）；fixtures a01/a02 与 C+2 归档的 `SHA256SUMS` 均独立于 C+3。
- **P11 FI 闭合意见保持**：**FI-FIND-01（P0/IR-31）CLOSED_BY_REVIEW；FI-FIND-02（P1/IR-32）CLOSED_BY_REVIEW**（残余限制同 P11；F-02/F-03 仍 OPEN；F-04 不变；非全过/非 waiver）；C+2 保留缺陷候选（DEFECT 2；完整性已恢复并复核）；C+3 未冻结/非 release-ready/未发布。
- **一句话**：IR-36 污染的是 C+2 归档/audit + F-02 fixtures 的 `SHA256SUMS`（已还原/解链/复核），**不是 C+3 交付面**；P11 对 C+3 的 10 项/clean VM/FI 结论不变。

## 6. C+3 冻结建议（P12；Lead/用户决定）

- **建议**：**可冻结 C+3 为候选**（`candidate-c3`=`9b504a93`；C+3=E4；本地重打归档 `candidate-c3-9b504a93`）。理由：①E4 范围/CI（51314533415 success）/install.sh hash/10 项一致/clean VM 19/19/审计证据在 P11+P12 已核；②FI-FIND-01/02 闭合意见成立（残余限制逐项）；③IR-36（C+2 归档/fixtures 污染）已还原/解链/复核并闭环；IR-37 已更正；④C+2 完整性恢复（保留缺陷候选 DEFECT 2）；C+1/C 未变；C+3 归档未被污染（10/10 独立复算）；⑤B5 不入；dev-latest=B5 非 C+3；无 GHA release。
- **冻结时须携带（不得省略）**：C+3 **非 release-ready/未发布**；D116 本地重打（非 GHA、`run_id=local`、无签名、未上 dev-latest）；**IR-35 边界**（Linux musl 交叉+C+2 LLVM；Windows 资产未 clean Win11；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK env 代理）；F-03/F-02/F-04 状态（F-04 带限制关闭不变；F-03/F-02 OPEN）；P0 不 waiver；29 FI 17/12/0/0（E02/H3、Windows FI、物理/arm64/真实断电）；H3 22:00；C+2 缺陷候选（DEFECT 2）；无 release；Gate-L NOT PASSED；1.0 未完成；L2。
- **冻结前 housekeeping（建议）**：verify 提交 20:1x IR-36/37 更正文档；Lead 同步 manifest（IR-36/37 closed、C+3 候选冻结状态、IR-35 open、readiness c3 REL-08/09 更新、29FI/H3、HANDOFF 当前态）与 F-04 L43–L45 残余“P11 待”措辞；C+2/fixtures 只读；发布由用户决定（不在 P12 授权范围）。

## 7. 计数与总判定（P12 / v12）

- **37 发现**：`CLOSED_BY_REVIEW` **21**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED_AWAITING_REVIEW` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 7**（**P0 3**：IR-01/02/03；**P2 4**：IR-24/28/29/35；**P1 0**）。
- **P0**：IR-31 已 CLOSED_BY_REVIEW（P0 关闭 1）；**Gate-L P0/IR-01/02/03、29 FI/P0-loss 余项（E02/H3、Windows FI、物理/arm64/真实断电）仍 OPEN；P0 不 waiver**。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；无发布；C+3 未冻结/非 release-ready/未发布（冻结建议见 §6；发布由用户）；C+2 保留缺陷候选（完整性已恢复并复核；DEFECT 2）；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS 不变；P0 不 waiver；L2**。
- **Housekeeping 注（非新 IR）**：verify 20:1x 更正/复核已于 **`bfae16b8`** 提交并 push（P12 复核确认；HEAD=`bfae16b8`）；但 P12 读取时 `manifest.verify_commit` 仍 `6f169526`、`c3.status=built_verified_p11_pending`、`ir36.status=restored_pending_verify_p12`；F-04 L44 仍“P11 待”；HANDOFF 仍以 17:35 期为主（需 Lead 同步）；建议 Lead 在冻结前回填 manifest/F-04/HANDOFF/readiness 注记；不影响 P12 对 IR-36/37/FI 的判定（以证据实际内容/hash/commit 为准）。

## 8. 残余限制（P12 更新；承 P11）

- **IR-36 事故**：曾发生硬链干跑污染（已还原/解链/存证/复核）；C+2 归档/fixtures 后续只读；干跑工具路径守卫为后续建议；历史文档“C+2 未动”声明作废（以 verify recheck/D118 为准）；C+2 readiness DEFECT 2 保留。
- **IR-35**：本地重打非 GHA/同机构建；Linux musl 交叉+C+2 LLVM；Windows 资产未 clean Win11；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK RunHello env 代理；full zip 反斜杠；VM/QEMU；clean VM Ubuntu only。
- **P11 已列**：rollback 恢复树损坏负例仅 fixtures；220MB loop ENOSPC；旧 installer 基线；install.sh+tar 分离；E3 作废；IR-28 flake（E4 本地 run1）；F-02/F-03/F-04；H3 未跑；29 FI 17/12/0/0；Windows FI；物理/arm64/真实断电；P0/IR-01/02/03；签核/L2/L3。
- **注**：F-02 fixtures a01/a02 为故意错包夹具（a01 篡改 rpm、a02 截断 deb/tar）；`sha256sum -c` 报 FAILED 是预期；不得将 fixtures 的“sums 不符”当缺陷复现（原 F-02 缺陷证据在 verify A 组/fixtures 历史）。

## 9. 证据索引

- **IR-36/37 事件/还原**：`docs/l9.5/ir36-c2-archive-restore-2026-12-23.md`；D118 `273f1498`；19 §4.41；`Man大文件\ir36-incident-2026-12-23\`；`C:\Users\20823\Desktop\Man大文件\fi-2026-12-23\a\{a01,a02}`；C+2/C+2-audit 归档。
- **verify 复核**：`docs/l9.5/verify-ir36-c2-archive-recheck-2026-12-23.{md,json}`、`verify-ir36-c2-strict-2026-12-23.json`、`verify-ir36-a01-strict-2026-12-23.json`、`verify-ir36-a02-strict-2026-12-23.json`、`verify-ir36-a01a02-rerun-2026-12-23.txt`、`verify-ir36-c3-unaffected-2026-12-23.json`；`verify-c3-clean-vm-2026-12-23.{md,json}`（20:12 更正+metadata_correction_IR37）；`verify-release-readiness-2026-12-23-{c2,c3}.{md,json}`（20:12）；`verify-c3-runbook-2026-12-23.md`（20:12 现行 E4）；`verify-c3-full-audit`/`candidate-c3-e4-gate`（20:12 增 IR-36/37/P11 注）。
- **P11/P12**：`independent-review-p11-c3-e4-2026-12-23.md`、本报告、状态 v12、矩阵 P12、候选 C §15、复评 §20；`docs/十期/P11`（`a21a04f7`）；verify `bfae16b8`（IR-36/37 复核/更正提交）。
- **独立复算（摘要）**：4×SHA256SUMS=514B/88ff6f05/5 行/mtime 20:07:36；C+2 ARCHIVE 9/9 bad=0；provenance sums_ok/88ff6f05/514；fsutil 4 文件仅自身；c3sim2/c3sim-archive 不存在；证据 592B（24cae21e）；a01/a02 fixtures 语义与 verify 副本复跑；C+3 ARCHIVE 10/10 bad=0；clean-vm JSON 更正字段；c3/c2 readiness 4/24/0/4/1/0 与 4/22/0/4/1/2；`verify-ir36-c3-unaffected` pass=true；verify 20:1x WIP 清单。

## 10. 签署与限制

- 本意见为独立评审 L2 只读复核：确认 IR-36 还原/解链/来源/规则/声明/fixtures/ARCHIVE 与 IR-37 更正已闭环；IR-35 保持 OPEN；P11 FI 闭合意见不变；**建议 C+3 可作候选冻结（非 release-ready/非发布；发布由用户）**；**不代签** Lead/用户冻结/发布、不宣告 29/29、F-04 全过、F-03/F-02 关闭、C+2/C+3 release-ready、Gate-L 通过、1.0 完成；P0 不 waiver；L2。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/归档/清单/共享；未运行 cargo/check/QEMU/构建；未抢/未释锁。
