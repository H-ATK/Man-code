# F-04 带限制关闭记录（用户签核；independent P9 `8c4550f3` 确认；状态=CLOSED_WITH_LIMITATIONS）

> **状态：F-04 = `CLOSED_WITH_LIMITATIONS`（用户 2026-12-23 16:1x 签核；independent P9 `8c4550f3` 确认记录/证据/限制一致；非“全过/全关”，非独立全过签核）。F-03 保持 OPEN。** 本记录**不写 F-04“全过/全关”**；它是**带限制关闭**：已做证据列明、未做/ENV_BLOCKED/限制逐项列明；外部门/最终复核由 independent 完成。**Gate-L NOT PASSED；1.0 未完成；无发布；C+2 冻结 E2 非 release-ready；P0 不 waiver；L2。**

## 1. 关闭口径（用户签核）

F-04 clean 环境/安装/升级回滚验证，按以下限制关闭：
1. **物理/真机、物理 air-gap**：ENV_BLOCKED；未做（无硬件/环境），不宣称；
2. **arm64 clean VM**：未做（GHA arm test 仅有，非 clean VM）；不宣称；
3. **Inno 内部**：未直接读（black-box 安装/卸载/安装树证据）；限制保留；
4. **硬断电/磁盘满**：F-02 余项；**2026-12-23 Linux FI 子集已做（早期强杀/220MB 磁盘满/只读；含 FI-FIND-01/02 gaps；Windows/物理/安装后期仍限制/未做）**；不宣称全覆盖；
5. **clean Win11 同一 VM、无 checkpoint**：非全新重装；限制；
6. **RHEL/Rocky 9 不支持**：glibc 2.34 真实不兼容（lanc 需 GLIBC_2.39；bundled LLVM/libstdc++ 需 2.38/2.36）；**RHEL/Rocky 10+（glibc 2.39+）支持**（Rocky 10.3 33/0/1 PASS）；用户已接受并文档化（D108/D109）；
7. **C 历史无 SBOM** 保留（不回填）；Inno 内部未读、审计 self-consistency 限制保留；**F-01 已 closed（元数据）**。

## 2. 已做证据（支撑带限制关闭）

- **C+2 clean Win11 正式**（`docs/l9.5/f04-windows-clean-vm-c2-2026-12-23.md`；raw `f04-win-c2test.log`）：full/Inno `--version`=E2+LLVM 23.1.7、doctor 0/0、`lanc build hello` exit0 + hello 运行 exit0、Inno 安装/卸载 exit0 零残留、离线；portable 无 LLVM 预期限制。
- **C+2 Windows 持久重启/真实包升级回滚**（`f04-windows-clean-vm-c2-persist-upgrade-2026-12-23.md`）：重启后仍 E2/doctor 0/0/build hello、卸载零残留；fix-482（E）↔C+2（E2）A→B→A commit E→E2→E、doctor 0/0、build/hello、外部数据保留、零残留（同版本 0.1.0；版本号升级/回滚由 F-02 fixtures 覆盖）。
- **C+2 clean Linux VM**（verify `24cfcc93`；`verify-f04-candidate-c2-clean-vm-2026-12-23.*`）：**59 PASS/0 FAIL/2 NOTE**（Ubuntu 24.04.5、C+2 E2、离线；tar/deb、C+1→C+2→回滚 C+1、SBOM 两路径、零残留；run1 48/11 为脚本 bug 如实留证；rpm 由 WSL/Rocky 覆盖；hello TCG NOTE）。
- **Fedora 43 clean VM（C 资产）**：28/0（原生 rpm/tar；C 无 SBOM 限制）；RHEL/Rocky：**Rocky 10.3 33/0/1 PASS（RHEL 10 等效）**；Rocky 9.9 不支持（真实 glibc 边界；`c67acac3`）。
- **C+2 审计/P8**：release `51250121568` success；9 项归档；Strict/audit-packages 0；WSL rpm 23 PASS；clean-SDK inventory `-RequireAll28` PASS；repair smoke C+2 full+Inno 56/0；clean Win11 复核；P8 `dcc6f47f`（IR-26/27/25 closed）；verify `33c65cbb`（EV p14；readiness c2 4/21/1/4/1/0）；E2 CI `51249876607` success；C+2 release/9 项/归档 `candidate-c2-be292d70`。
- **C 历史证据**：C clean Linux VM 41P/12F（0 产品缺陷，env/tool）；C 无 SBOM；C+1 缺陷候选（uuid.lib）；均保留为缺陷/历史证据。

> **当前状态补丁（2026-12-24 07:3x；D143/IR-40 修复）**：**F-04 = CLOSED_WITH_LIMITATIONS 不变（非全过/非全关）**。H3 8h 已完成并双复核（**E02 EXECUTED_VERIFY；IR-24 CLOSED_BY_REVIEW；29FI 23/6/0/0**；非 29/29；余 B01/B02/B03/B04/D01/E03）；**F-03/F-02 仍 OPEN**；F-04 限制不变（真机/arm64/物理/UEFI/air-gap 仍 ENV_BLOCKED；Inno 内部等）。下文 2026-12-23 的“H3 未启动/29FI 16/11/2/0/E01/E02 NEEDS_MAINLINE”等为历史快照；当前以 D140–D143/19/verify 24 为准。

## 3. 仍 OPEN（不随 F-04 关闭）

- **F-03 保持 OPEN**：待 F-02 余项（断电/磁盘满/clean Windows/arm64/Inno 完整等）；**H3 已完成并双复核（E02 EXECUTED；IR-24 CLOSED；29FI 23/6/0/0）**；**29 FI 23/6/0/0（非 29/29；余 B01/B02/B03/B04/D01/E03；C03 限定 PASS；E01/E02 EXECUTED）**；FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32 已 P11 CLOSED_BY_REVIEW；P0（IR-01/02/03）、IR-29/33、IR-22/F-06、independent/Lead 签核；不写“F-03 全关”。
- **F-02 余项**：硬断电/磁盘满/arm64/Inno 完整等；RHEL/Rocky 9 边界已文档化。
- **H3-overnight**：IR-24 **已完成并双复核（2026-12-24 06:02:11；H3 SOAK PASSED；5639/5639/0；8h+3.08s；verify `1d880b94` + independent P15 `904c38c7`/P16 `712f0d79`）→ CLOSED_BY_REVIEW；F-04 不变**；证据归档 `Man大文件\h3-2026-12-23\`；限制：单次 8h/C+2 E2/并发非静默/200-deep 预期/启动失败/非 clean VM。
- **29 FI（D143 当前）**：**23 EXECUTED / 6 PARTIAL / 0 / 0（非 29/29；余 B01/B02/B03/B04/D01/E03；E01/E02 EXECUTED；C03 17:51 限定 PASS、非绝对零外连；Windows/物理/arm64 待）**；不默认 waiver、P0 不 waiver。
- **FI-FIND-01/02 修复复测（verify 6f169526，18:1x）**：repair-485 工作树快照（`sha256 38645def…`）clean VM **19/19 PASS**（损坏 payload 拒绝/旧安装保持/无半装/ENOSPC 自动清理/--clean-partial/回滚/零残留）；**repair-485 已提交 `28cecbb6`；install.sh 交付/复测 hash=38645def 一致；Lead 定 C+3（D114：C+2+485；install.sh 第 10 个资产 9→10；无 B5）；C+2 仍含旧 install.sh 不可 release-ready；C+3 待重打/复测/P11；F-02/F-03 不关闭**。
- **P0/GAP-25/GL-11/1.0 其余线**；**Gate-L NOT PASSED；1.0 未完成；无发布**。

## 4. 限制/不宣称

- 不写 F-04 全过/全关；不写 clean arm VM/物理/Secure Boot 实机/硬断电/磁盘满/Inno 内部通过；不写“所有 Linux/Windows/硬件通过”；RHEL 9 明确不支持；C+2 非 release-ready、未发布、未签名（is_signed=false）。
- **independent P9 复核（`8c4550f3`；2026-12-23）**：F-04 带限制关闭记录与证据/限制逐项一致；IR-06 → `CLOSED_WITH_LIMITATIONS (user signoff)`；**F-03 保持 OPEN（IR-08 FIXED_AWAITING_REVIEW）**；新增 IR-29（D16/F-02 口径）、IR-30（RHEL/Rocky 9/glibc 文档）；P0 不 waiver；不宣告 Gate-L/1.0/发布；L2。

## 5. 2026-12-23 后补：29 FI（verify `b680d0de`）与 FI-FIND-01/02（历史快照；当前见 §3/29FI 23/6）

- **29 FI 结果**：EXECUTED_VERIFY **15** / PARTIAL **11** / NEEDS_MAINLINE **2**（E01/E02，P0）/ NEEDS_DRILL **1**（C03）；A 组 7/7；Linux clean VM 子集；**FI-B07 Rocky 10 dnf PASS（SELinux Enforcing、AVC=0）**；**不是 29/29 通过**；Windows clean VM/物理/arm64/真实断电等仍待 Lead/用户/环境；P0 不 waiver。
- **2 个真实 gap（交 repair/independent 定级；F-02/F-03；非本线改 dist；不默认 waiver）**：
  - **FI-FIND-01（D01）**：`install.sh` 升级/回滚不校验 payload；旧包 `bin/lanc` 截 0 字节仍 `--force` rc0；`lanc --version` 无输出 rc0、doctor rc0 无输出 → 静默损坏安装；有效包 `--force` 恢复；tar 级损坏已捕获。**independent P10 定稿 P0/IR-31；repair-485 `28cecbb6`；clean VM 19/19 PASS；交付 hash=38645def；C+3 第 10 资产；P11 待**；建议 install.sh 复制后自检/升级前校验；修复 owner=repair/待修。
  - **FI-FIND-02（B08；P10 定稿 P1/IR-32；repair-485 `28cecbb6`；19/19 PASS；C+3；P11 待）**：Linux fresh 安装 220MB 磁盘满→ENOSPC rc1 明确，但**留半装**（无 manifest）；`--uninstall`/`--force` 均拒绝（"Refusing to guess..."）；恢复=手工 rm -rf；建议 fresh 失败清理/事务化；F-02；修复 owner=repair/待修。
- **C+3/E4 构建与验证（19:2x–19:5x；D116/D117；`27d0d355`）**：E4=`9b504a93`（E3 作废；CI 51314533415 success）；repair-491 本地重打归档 `Man大文件\candidate-c3-9b504a93`（10 项；E4 tar `dc6e629c…` 174,092,736B；install.sh `38645def…` 33,373B；local-build provenance run_id=local；非 GHA/未上 dev-latest；tar commit=E4/不含 installer）；verify 独立：10 项一致集 PASS 14/0、Strict/audit-packages OK/0、WSL rpm 23/0/0、clean-SDK PASS、**clean VM 19/19**（E4 tar+交付 installer；D4 user-keep 闭环；ENOSPC/clean-partial/升级回滚/零残留）；readiness c3 **4/24/0/4/1/0（DEFECT 0；C+2 保留 DEFECT 2）**；**P11 待 independent；C+3 未冻结/未 release-ready/未发布；C+2 保留；F-03/F-02 OPEN；F-04 不变**。
- **P11（`b831db43`）**：**FI-FIND-01 P0/IR-31 → CLOSED_BY_REVIEW；FI-FIND-02 P1/IR-32 → CLOSED_BY_REVIEW**（残余限制逐项：rollback 负例仅 fixtures、VM、本地重打、install.sh+tar 分离、F-02/F-03 OPEN、IR-36/37；非全过/非 waiver）；IR-33/IR-34 → CLOSED_BY_REVIEW；**IR-36 P1（C+2 归档/audit SHA256SUMS 被硬链干跑污染）→ Lead 已还原解链（514B/88ff6f05；ARCHIVE 9/9 bad=0；fixtures 恢复）；IR-37 P2（verify E3 元数据残留）/IR-35 P2（本地重打边界：Windows C+3 资产未 clean Win11、Rocky/RHEL/Fedora 未复测）OPEN；IR-28/24/29 OPEN**；P11 计数 37 发现：CLOSED_BY_REVIEW 19 + CLOSED_WITH_LIMITATIONS 1 + FIXED 4 + PARTIAL 4 + OPEN 9（P0 3：IR-01/02/03；P1 1：IR-36；P2 5：IR-24/28/29/35/37）；**F-03/F-02 仍 OPEN；F-04 不变；C+3 未冻结/未 release-ready/未发布；C+2 保留（已还原）；verify 复核/P12 待；H3 22:00；Windows FI 待；P0 不 waiver；L2**。
- **P12（`7cb9debe`）与 C+3 冻结（D119）**：IR-36/IR-37 → CLOSED_BY_REVIEW；IR-35 OPEN；计数 37/CLOSED_BY_REVIEW 21+1/4/4/OPEN 7（P0 3、P2 4）；**C+3 已冻结为候选**（E4 9b504a93；归档 candidate-c3-9b504a93；非 release-ready/未发布；发布由用户；当前不建议发布）；C+2 保留；B5 不入；**Windows clean Win11 FI（Lead）**：C+3 full/portable/Inno 复测、C+2↔C+3 升级/回滚、B05/D03/B08/B09/D04 PASS（限定）、B01/B02/B03/E03 PARTIAL、D01/B04 未跑；同一 VM/在线未抓包；IR-35 仍 OPEN；F-04 不变；F-03/F-02 OPEN；H3 22:00；P0 不 waiver；L2。
- **P13（`f8811bdb`）/verify `c0979857`**：C+3 冻结核实；Windows FI 审阅；**IR-38 [P2] OPEN**（D03：损坏已装 manifest→doctor 0/0 未告警；卸载安全；Linux fail-closed；诊断缺口，不阻断）；IR-35 OPEN；29FI **22/7/0/0**（非 29/29）；P13 计数 38/CLOSED_BY_REVIEW 21+1/4/4/OPEN 8（P0 3、P2 5：IR-24/28/29/35/38）；**用户已接受 C+3 冻结**；非 release-ready/未发布；发布由用户、当前不建议；F-04 不变；F-03/F-02 OPEN；H3 22:00；P0 不 waiver；L2。
- **F-04 记录更新**：§1.4 由“未做”改为“Linux 子集已做（含 2 gaps）；Windows/物理/后期未做”；**F-04 带限制关闭不变（P10 定稿 `59b643d5` 不变；IR-33 残余仅本记录状态行）**；**F-03 保持 OPEN**（F-02 余项/FI-FIND-01/02/H3/29 FI/P0/IR-22/29/33）。
- **readiness c2**（verify 17:56）：**EVIDENCE 4/PARTIAL 22/MISSING 0/ENV 4/BLOCKED 1/DEFECT 2（REL-08 FI-FIND-01 P0/IR-31、REL-09 FI-FIND-02 P1/IR-32）**；REL-07 PARTIAL；IR-33 reflected；release_gate_ready=false；C+2 冻结 E2 非 release-ready/未发布。
- **C+2/C+3（P10 草案）**：**C+2 含 install.sh 缺陷（FI-FIND-01 P0/FI-FIND-02 P1）→ 不可 release-ready/发布阻断；修复→clean VM 复测→C+3 待 Lead/用户定→verify/independent P11；P0 不 waiver；C+2 E2 保留为缺陷/证据候选，不静默改。**
