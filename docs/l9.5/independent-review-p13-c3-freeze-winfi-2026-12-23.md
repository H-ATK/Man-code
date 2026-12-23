# 独立评审 P13：C+3 候选冻结（D119）复核、Windows clean Win11 FI 审阅与 IR-35/IR-38（2026-12-23 20:2x–20:4x）

> 角色：独立评审 AI `independent-review`（task-6，L2 只读审计）。触发：Lead 20:2x “P13 按需：可核 Windows FI raw/IR-35 边界/C+3 冻结携带项/是否有新观察（D03 未告警是否记限制/新 IR 由你判）”。依据：D119（`61876013`；19 §4.42；`candidate-c3-freeze-2026-12-23.md`；`winfi-c3-windows-2026-12-23.{md,log.txt}`；`winfi-c3-windows-result-2026-12-23.json`；`winfi-c3-windows-extra-result-2026-12-23.json`）、P11/P12、D114–D118、C+2/C+3 归档、H3/29FI。
> **结论（P13 定稿；不代签/不写 C+3 release-ready/发布/全过；P0 不 waiver；L2）**：
> - **C+3 候选冻结（D119）核实成立**：C+3=E4 `9b504a93`；归档 `candidate-c3-9b504a93`（10 项；P13 复核 **ARCHIVE 10/10 bad=0**；C+2 9/9 bad=0）；D116 本地重打/`run_id=local`/非 GHA/未上 dev-latest/无签名；**非 release-ready、未发布；发布由用户决定；当前不建议发布**；C+2 保留（DEFECT 2；归档/fixtures 只读）；B5 不入；携带 **IR-35 OPEN**、F-03/F-02 OPEN、H3/29FI/P0 等未收口项；**P13 建议把新增 IR-38 补入冻结携带项**。
> - **Windows clean Win11 FI 审阅通过（限定）**：C+3 full/portable/Inno 在 Win11 LTSC 26100 清理态 PASS；C+2↔C+3 同版本载荷升级/回滚 PASS；B05/D03（安全卸载）/B08（占位阻塞）/B09（缺失修复）/D04 PASS（限定）；B01/B02/B03/E03 PARTIAL；D01/B04 未跑；同一 VM/非全新快照/在线未抓包；**不改变 P11 FI 闭合与 C+3 冻结，也不关闭 F-04/F-03/F-02**；**verify 归并 29FI/readiness 待做**。
> - **新 IR-38 [P2] OPEN（D03 观察；P13 判为新发现而非仅限制）**：Windows D03 中破坏已装 `install-manifest.json` 后，**`lanc --version`/`doctor` 均 rc0、无告警/未检出**（doctor 报 0 errors/0 warnings，D16 仍 `[ok] 便携包完整（校验 476 个文件）`）；Inno 卸载仍 exit0/零残留/PATH/菜单/注册项恢复；Linux install.sh 对损坏 manifest fail-closed（E1/repair-485）。属**诊断/完整性检出缺口**（非数据丢失、非 P0/P1）；需 verify 在 Linux/C+3 同场景确认并决定期望（doctor 告警/错误+修复指引，或文档化限制）+测试；**不阻断 C+3 冻结/FI 闭合，但应列入冻结携带项与 P13 后续**。
> - **IR-35 [P2] 保持 OPEN**：Windows FI 补齐 C+3 Windows 新 hash 证据（full/portable/Inno、升级/回滚、B05/D03/B08/B09/D04、部分 B01/B02/B03/E03）；**仍缺**：C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM 构建差异、clean-SDK env 代理、B02/B03 版本夹具（0.1.0↔0.1.1）、B04 中断、D01 Windows 回滚失败、E03 DLL/CRT/入口注入、B01 交互 UAC、全新快照/离线抓包；F-04/F-03 不因此关闭。
> - **计数（v13，38 发现）**：`CLOSED_BY_REVIEW` **21**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P2 5**：IR-24/28/29/35/**38**；P1 0）。
> - **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 已冻结为候选但非 release-ready、未发布；无发布；P0 不 waiver；L2**。H3 今晚 22:00（20:2x 未启动）；29 FI 17/12/0/0（Windows FI 本批待 verify 归并；非 29/29）；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS 不变。

## 1. 触发/输入/独立动作

- **输入**：D119 `61876013`（19 §4.42；`candidate-c3-freeze-2026-12-23.md`；`winfi-c3-windows-2026-12-23.{md,log.txt}`；`winfi-c3-windows-result-2026-12-23.json`；`winfi-c3-windows-extra-result-2026-12-23.json`；`winfi-c3-windows-extra-2026-12-23.log.txt`）；C+3/C+2 归档；`status/manifest.json`；F-04；H3 日志/29FI 计划；verify 20:1x 证据。
- **独立动作（只读）**：读 freeze/winfi 文档与两份 result JSON、D03/E03/B05/B08/B09/D04 实际字段、Inno 升级/回滚 version 输出、baseline/final；C+3 `ARCHIVE-SHA256` 10/10、C+2 9/9 复算；C+3 冻结携带项核对（19 §4.42/AGENTS/F-04/manifest）；H3 日志/状态；29FI 计划；锁/进程未动。
- **边界**：未写归档/被审/清单/共享；未跑 cargo/check/QEMU/构建/VM；未抢/未释锁；仅写 `docs/l9.5/independent-review-*`。本 P13 复核 raw/JSON/hash/文档；verify 归并 29FI/readiness 仍待做。

## 2. C+3 候选冻结（D119）复核

| 项 | P13 核验 |
|---|---|
| 冻结对象 | C+3=E4 `9b504a93`（E3 `f989ef49` 作废；E2→E4 17 文件；E3→E4 仅 `crates/lanc/tests/checks.rs` test-only +82/−11；无 B5 产品/其他 crates/CI）；install.sh `38645def…`；tar `dc6e629c…` |
| 载体 | `Man大文件\candidate-c3-9b504a93`（10 项）；**P13 复算 ARCHIVE-SHA256 10/10 bad=0**；C+3 SHA256SUMS 6/4 未变；tar commit=E4、不含 installer |
| 构建/来源声明 | D116 本地重打；`run_id=local`；`run_url=""`；非 GHA；未上 dev-latest（**dev-latest=R27（B5）**，非 C+3；freeze 文档写 R26 为旧值，P13 注）；无签名/release；**不冒充 GHA** |
| 状态 | **已冻结为候选；非 release-ready、未发布；发布由用户决定；当前不建议发布**（freeze doc/19 §4.42/AGENTS F-04）；`manifest.c3.status` 仍 `built_verified_p11_pending`/`c3.next` 旧值（Lead housekeeping 待回填；见 §8） |
| 携带限制 | **IR-35 OPEN**；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS 不变；H3 22:00/E02；29 FI 17/12/0/0；P0 IR-01/02/03；IR-24/28/29；Windows FI 限定；**建议追加 IR-38** |
| 保留/排除 | C+2 保留缺陷候选（DEFECT 2；归档/audit/fixtures 只读；已还原/复核）；C+1/C 保留；**B5 不入 C+3**；E3/CI 红资产未用 |
| P12→D119 闭环 | P12（IR-36/37 CLOSED_BY_REVIEW；IR-35 OPEN；37/21+1/4/4/7；建议可冻结）→ D119 采纳冻结；**P11 FI 闭合与 P12 结论不被 Windows FI 改变** |
| 判定 | **C+3 冻结为候选有效；非 release-ready/未发布；发布由用户；当前不建议发布**；无 29/29、无 F-04 全过、无 Gate-L/1.0 |

## 3. Windows clean Win11 FI 审阅（Lead；`winfi-c3-windows-2026-12-23.*`）

**环境/限定**：`Man-F04-Win11-BIOS`（Win11 Enterprise LTSC Evaluation 26100；非管理员用户 `man`；PS Direct）；**同一 VM、脚本清理 baseline（非全新快照）**；**在线（Ethernet Up）、未抓包**；无交互双击/UAC；无 0.1.1 版本夹具；无 Windows 回滚失败/中断/DLL·CRT·入口注入；B10 未复跑；**不能写 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布**。

| 项 | 结果（P13 核 raw JSON） | 限定 |
|---|---|---|
| C+3 full zip | **PASS**：`--version`=E4 `9b504a93…`+LLVM 23.1.7；`doctor` exit0/0 errors；`new`/`--check`/`build`/`hello.exe` exit0 | 非全新快照 |
| C+3 portable zip | **PASS（slim 预期）**：`--version`=E4；`doctor` exit1（LLVM 未找到；3 errors；slim 预期） | 同上 |
| C+3 Inno | **PASS**：silent `/VERYSILENT` 用户态 exit0；`--version`=E4；`doctor` 0/0；`hello` exit0 | 同上 |
| C+2→C+3 升级 | **PASS（同版本载荷）**：exit0；version E2→E4；doctor 0/0；Start Menu/Uninstall 项正常 | **0.1.0↔0.1.1 版本夹具未做**（B02/B03 PARTIAL） |
| C+3→C+2 回滚 | **PASS（同版本载荷）**：exit0；version E4→E2；doctor 0/0；再 C+2→C+3 exit0/E4/0/0 | 同上；**D01 回滚失败未注入** |
| B01 交互双击/UAC | **PARTIAL**：非管理员用户态 silent per-user 安装 exit0（无需提权）；交互双击/UAC 未自动化 | 不写“已验交互 UAC” |
| B05 卸载零残留/PATH/重装 | **PASS**：uninstall exit0、prefix 不存在、residue=[]、PATH 无 Man、Start Menu 仅默认项、Uninstall 注册项清除；重装/再卸载正常 | — |
| B08 权限/只读/磁盘不足 | **PASS（有限）**：文件占位 `%LOCALAPPDATA%\Programs\Man` → Inno exit4、prefix_lanc=false、仅 blocker；移除后 clean | **非真磁盘满/ACL/只读注入** |
| B09 卸载器缺失 | **PASS（缺失→重装修复）**：重命名 unins000.exe 后重装 → uninstaller 恢复、E4/0/0；卸载 exit0/零残留 | **损坏 uninstaller 未注入** |
| **D03 已装 manifest 损坏** | **PASS（安全卸载）+ 观察**：破坏 `install-manifest.json` → `--version` exit0 正常输出；`doctor` **exit0 / 0 errors 0 warnings**（D16 仍 `[ok] 便携包完整（校验 476 个文件）`）；Inno 卸载 **exit0、prefix_after=false、residue=[]、PATH/Start Menu/注册项恢复**；manifest 恢复后正常 | **观察→IR-38 [P2] OPEN**（见 §4） |
| D04 PATH/菜单/卸载项 | **PASS（限定）**：安装加 HKCU PATH/Start Menu/Uninstall；升级/回滚无重复（Start Menu=1 组、reg=1）；卸载清除 | 未核对注册表全部子键/PATH 顺序逐字节 |
| E03 缺件 | **PARTIAL**：full 移走 `lib\man\llvm` → `--version` rc0 显示“LLVM 未找到”、`doctor` exit1/4 errors（可行动）；portable slim 3 errors | **DLL/CRT/入口损坏未注入** |
| D01 Windows 回滚失败 | **未跑（OPEN）** | Linux 由 verify 覆盖；Windows 失败注入待 |
| B04 Windows 中断 | **未跑** | 本轮未含；Linux 早/后期中断由 verify 覆盖；Windows 中断/快照恢复待 |
| B10 外部数据 | **未复跑** | 既有 F-04 clean Win11/C+2 证据；不写成“本轮通过” |
| clean baseline/final | baseline prefix=false/PATH 无 Man/Start Menu 无 Man/Uninstall 无 Man；final 同 clean | 同一 VM、非全新快照 |

- **审阅结论**：Windows FI 本批**结果与文档/JSON 一致**；C+3 Windows 资产（新 hash）在 Win11 清理态完成核心安装/升级/回滚/卸载/重装与 B05/B08/B09/D03/D04（部分）；**限定的部分如实标注**；不改变 P11 FI 闭合、C+3 冻结；**29 FI 归并由 verify 做（Windows FI 本批 partial；不得写 29/29）**；F-04/F-03/F-02 不关闭。
- **注**：`winfi` 结果中 `b08_blocked_install.residue=["Man"]` 为占位 blocker 文件本身（prefix_lanc=false），`b08_after_clean` 已清除；`b05_after` 的 Start Menu 仅系统默认 `Command Prompt.lnk`（无 Man 项），非残留；`D03` 的 `doctor` D16 `[ok]` 与 manifest 损坏并存是 IR-38 的依据之一（D16 校验的是包内/便携文件集，不是 `install-manifest.json`）。

## 4. 新观察：D03 未告警 → **IR-38 [P2] OPEN**（P13 判定）

- **事实（Windows clean Win11 D03；raw 已核）**：把已安装的 `install-manifest.json` 破坏后：
  - `lanc --version` exit0，正常三行输出（E4/LLVM/host），**无告警**；
  - `lanc doctor` exit0，**0 errors, 0 warnings**；D1/D2/D4–D12/D16 等仍 ok（D16 报“便携包完整（校验 476 个文件）”）；**未提示 install-manifest 损坏**；
  - Inno 卸载 exit0、零残留、PATH/Start Menu/Uninstall 注册项恢复（**安全**；Inno 用自身卸载日志，不依赖该 manifest）；
  - 恢复 manifest 后正常；0.1.0↔0.1.1 未测；Linux C+3 同场景 `doctor`/`--version` 未测。
- **判定**：属**诊断/完整性检出缺口**（不是数据丢失、不是 P0/P1；`--uninstall`/升级在 Linux 侧对损坏 manifest fail-closed（E1/repair-485）；Windows Inno 卸载安全）。**记为 IR-38 [P2] OPEN**（P13 判为新 IR 而非仅限制，便于追踪与测试）；**不阻断 C+3 冻结/FI-31/32 闭合**；应列入 C+3 冻结携带项。
- **建议期望/闭环**：①verify 在 **Linux/C+3 clean VM** 复现（损坏 `install-manifest.json` 后 `--version`/`doctor`/`--uninstall`/升级行为）；②若跨平台一致→决定：**doctor 对损坏 install-manifest 告警/报错（如新诊断码/E-DOCTOR-INSTALL-MANIFEST + 修复指引）**，或**明确文档化为限制**并加回归测试；③检查 D16 语义（为何 manifest 损坏仍报 OK；是否应覆盖 install-manifest）；④`--version` 是否需告警可一并定；⑤manual/acceptance/待修同步；⑥P14/后续复核。**非 release-ready 影响；P0 不 waiver。**

## 5. IR-35 边界更新（保持 OPEN）

- **已补（Windows FI）**：C+3 Windows 新 hash（E4）在 clean Win11 清理态完成 full/portable/Inno、C+2↔C+3 同版本升级/回滚、卸载/重装、B05/B08/B09/D03/D04、部分 E03/B01/B02/B03；Windows 侧核心行为与 C+2 同源证据一致。
- **仍 OPEN（IR-35 不关闭）**：非 GHA/本地重打（同机 Windows+WSL2）；Linux musl 交叉+C+2 LLVM；clean-SDK RunHello env 代理；full zip 反斜杠；**C+3 Rocky/RHEL/Fedora 未复测**；本轮**非全新快照、在线未禁网/未抓包**；B01 交互 UAC、B02/B03 0.1.0↔0.1.1 版本夹具、B04 中断、D01 Windows 回滚失败、E03 DLL/CRT/入口注入未做；B10 未复跑；D04 未核对全部注册表子键/PATH 顺序；B08/B09 为有限注入。
- **影响**：C+3 冻结候选的补充证据（非 release-ready/未发布不变）；F-04/F-03 不因此关闭；**Windows FI 本批 partial → 29FI 归并待 verify**。

## 6. P11 FI 闭合/C+3 冻结是否受影响

- **不变**：FI-FIND-01（P0/IR-31）、FI-FIND-02（P1/IR-32）保持 **CLOSED_BY_REVIEW**（残余限制同 P11；Windows FI 未改变）；C+3 归档 10/10、C+2 9/9 复算通过；C+3 冻结（D119）为候选，**非 release-ready/未发布**；P11/P12 结论不变。
- **新增携带**：C+3 冻结应把 **IR-38** 加入携带限制（P2；D03 观察）；**IR-35** 保持 OPEN；F-03/F-02/F-04/H3/29FI/P0 不变；发布由用户决定（当前不建议发布）。

## 7. 计数与总判定（P13 / v13）

- **38 发现**：`CLOSED_BY_REVIEW` **21**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P2 5**：IR-24/28/29/35/**38**；P1 0）。
- **P0**：IR-31 已 CLOSED_BY_REVIEW（P0 关闭 1）；Gate-L P0（IR-01/02/03）与 29 FI/P0-loss 余项（E02/H3、Windows FI 部分、物理/arm64/真实断电）仍 OPEN；**P0 不 waiver**。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 已冻结为候选但非 release-ready、未发布；无发布；发布由用户决定（当前不建议发布）；P0 不 waiver；L2**。H3 今晚 22:00（20:2x 未启动）；29 FI 17/12/0/0（Windows FI 待 verify 归并；非 29/29）；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS 不变；F-01 closed。

## 8. Housekeeping（非新 IR；建议 Lead/verify 收尾）

- `manifest.c3.status` 仍 `built_verified_p11_pending`、`c3.next` 旧值（未反映 D119 冻结）；`verify_commit` 仍 `6f169526`（未随 `bfae16b8`/D119）；F-04 L44 仍“P11 待”；HANDOFF 正文仍以 17:35 期为主（29 FI 15/11/2/1、E01/E02 待 H3/P11 等旧值；`7c2a912f` 提交信息“H3 22:00 进行中”与实际 22:00 开始、20:2x 未启动不完全一致，正文“已重排今晚 22:00”正确）；freeze 文档写 dev-latest=R26（现 R27，B5）；C+3 冻结携带项建议补 IR-38；verify 待归并 Windows FI→29FI/readiness；F-04/总览/手册可补 D119/IR-38。
- C+2 归档/audit/fixtures 只读；C+3/C+2/C+1/C 归档未变（P13 复算 C+3 10/10、C+2 9/9）。

## 9. 证据索引

- **C+3 冻结**：`61876013`（D119；19 §4.42）；`docs/l9.5/candidate-c3-freeze-2026-12-23.md`；P12 `7cb9debe`；P11 `b831db43`；C+3 归档 `Man大文件\candidate-c3-9b504a93`；`ARCHIVE-SHA256`。
- **Windows FI**：`docs/l9.5/winfi-c3-windows-2026-12-23.{md,log.txt}`；`winfi-c3-windows-result-2026-12-23.json`；`winfi-c3-windows-extra-result-2026-12-23.json`；`winfi-c3-windows-extra-2026-12-23.log.txt`；脚本 `C:\ManVM\winfi-c3.ps1`/`winfi-c3-extra.ps1`（host 临时，可复跑）。
- **H3/29FI**：H3 日志 `C:\ManVM\h3-overnight-c2.log`（queued 17:36；start 22:00；20:2x 未启动）；`docs/l9.5/verify-29fi-execution-plan-2026-12-23.{md,json}`（17/12/0/0；Windows FI 待归并）。
- **P13 独立复算（摘要）**：C+3 ARCHIVE 10/10 bad=0；C+2 ARCHIVE 9/9 bad=0；winfi 结果字段（full E4/doctor0/hello0；portable E4/doctor1；Inno install/upgrade/rollback E2↔E4/doctor0；B05 uninstall exit0/residue[]/PATH 无 Man；B08 exit4/prefix_lanc false；B09 缺失→重装恢复；D03 version/doctor rc0 无告警+Inno uninstall exit0/residue[]；E03 LLVM 缺失 version rc0/doctor rc1）；baseline/final clean；H3 日志；29FI 计划。

## 10. 签署与限制

- 本意见为独立评审 L2 只读复核：确认 C+3 冻结（D119）为候选有效且携带项基本齐全（建议补 IR-38）；Windows clean Win11 FI 结果/限定审阅通过；**D03 未告警记 IR-38 [P2] OPEN**；**IR-35 保持 OPEN**；**P11 FI 闭合与 C+3 冻结不变**；**不代签** Lead/用户发布/验收、不宣告 C+3 release-ready/发布/29/29/F-04 全过/F-03/F-02 关闭/Gate-L/1.0 完成；P0 不 waiver；L2。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/归档/清单/共享；未跑 cargo/check/QEMU/构建/VM；未抢/未释锁。
