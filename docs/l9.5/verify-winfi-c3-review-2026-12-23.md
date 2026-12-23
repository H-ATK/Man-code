# Windows clean Win11 FI / C+3 资产复测——verify 复核与 29FI/readiness 归并（2026-12-23 20:2x）

> 角色：并行 AI-2 `verify-release`（task-14）。**输入（Lead；`61876013`）**：`docs/l9.5/winfi-c3-windows-2026-12-23.md`、`winfi-c3-windows-result-2026-12-23.json`、`winfi-c3-windows-extra-result-2026-12-23.json`、`winfi-c3-windows-2026-12-23.log.txt`、`winfi-c3-windows-extra-2026-12-23.log.txt`；raw `C:\ManVM\winfi-c3*`（ps1/json/log）；C+3 归档 `Man大文件\candidate-c3-9b504a93`（E4 `9b504a93`）；C+2 Inno 基线。**P12 `7cb9debe`**；**D119 `61876013`**（C+3 冻结为候选）；IR-36/37 CLOSED_BY_REVIEW；**IR-35 仍 OPEN**。
> **verify 动作**：只读复核 Lead raw（result/extra JSON 逐项核对 + 日志/脚本），不重跑 Win11（无 PS Direct/VM 控制权）；归并 29FI（+5 EXECUTED_VERIFY → **22/7/0/0**）与 readiness c3（**计数 4/24/0/4/1/0 不变**）；不改 C+3 归档；**不写 29/29、F-04 全过、F-03/F-02 关闭、C+3 release-ready/发布**；P0 不 waiver；L2。
> 证据：本文件 + `verify-winfi-c3-review-2026-12-23.json`；Lead 证据（见上）；`verify-29fi-execution-plan-2026-12-23.{md,json}`、`verify-release-readiness-2026-12-23-c3.{md,json}` 已更新。

## 1. 环境/输入（Lead；verify 复核 raw）

- **VM**：`Man-F04-Win11-BIOS`；guest raw `whoami=desktop-a0rk64t\\man`（非管理员用户态）、OS=`Microsoft Windows 11 Enterprise LTSC Evaluation`、build=`26100`；**同一 VM 先清理 baseline（非全新快照）**；`net_after=[Ethernet Up]`（**在线、未抓包**）；baseline/final 均 clean（prefix=false、无 Man PATH/StartMenu/Uninstall）。
- **资产**：C+3 E4 full/portable/Inno；C+2 Inno（升级/回滚基线）；`install.sh`/sums/provenance 复制（Windows 不使用 install.sh 安装）。日志：20:16:46 开始 → 20:20:52 result → extra 20:21–20:22。
- **verify 复核方式**：读 `winfi-c3-windows-result-2026-12-23.json`（47KB；BOM/UTF-8）与 `winfi-c3-windows-extra-result-2026-12-23.json`（7.7KB）逐项抽取 exit/version/doctor/snapshot；与 Lead 文档表逐项比对；日志时间线/复制资产名核对；`C:\ManVM\winfi-c3.ps1`/`winfi-c3-extra.ps1` 存在。

## 2. 复核结果（raw 与 Lead 声明一致；限定照录）

| 项 | raw 实测（verify 复核） | 与 Lead 一致 | 判定/限定 |
|---|---|---|---|
| C+3 full | `full_version.exit=0`：`lanc 0.1.0 (commit 9b504a93…E4)` + `LLVM 23.1.7` + `host x86_64-pc-windows-msvc`；`full_doctor.exit=0`（0/0）；`full_new/check/build.exit=0`；`full_hello_exit=0`、`full_hello_exe=true` | ✓ | **PASS（C+3 full；E4）** |
| C+3 portable | `portable_version.exit=0`：E4 + `LLVM 未找到`；`portable_doctor.exit=1`（slim 预期错误） | ✓ | **PASS（slim 预期）** |
| C+3 Inno | silent 用户态安装 exit0；`inno_check.exit=0`；安装后 E4/doctor 0/0/hello exit0 | ✓ | **PASS** |
| C+2→C+3 Inno 升级 | `inno_c2_fresh.exit=0`（C+2 `be292d70`）；`inno_c3_over_c2.exit=0` → version **E4**、doctor 0/0；StartMenu/Uninstall 正常 | ✓ | **PASS（同版本载荷 C+2→C+3）** |
| C+3→C+2 回滚→C+3 | `inno_c2_over_c3.exit=0` → version **C+2**、doctor 0/0；`inno_c3_over_c2b.exit=0` → version **E4**、doctor 0/0 | ✓ | **PASS（同版本载荷回滚/再升级）** |
| B05 卸载/PATH/重装 | `b05_uninstall.uninstall_exit=0`、`prefix_after=false`、`residue=[]`；`b05_reinstall.exit=0`（E4/doctor 0/0）；`b05_after` clean；extra `install` 后 `user_path_man` 含 `…\Programs\Man\bin`、`corrupt_uninstall`/`clean_uninstall` exit0、`user_path_man=[]`、residue=[] | ✓ | **PASS（限定）**：未逐字节核 PATH 顺序/注册表全部子键 |
| B08 阻塞 | `b08_blocked_install.exit=4`、`prefix_is_file=true`、`prefix_lanc=false`、residue=`["Man"]`（=blocker 文件）；`b08_after_clean` clean | ✓ | **PASS（有限）**：**文件占位 prefix，非真磁盘满/ACL/只读注入**；Linux C+3 真 ENOSPC 由 clean VM 覆盖 |
| B09 卸载器缺失 | `b09_unins_missing=true`；`b09_reinstall.exit=0`（E4/doctor 0/0）；`b09_unins_restored=true`；`b09_uninstall.uninstall_exit=0`、`prefix_after=false`、`residue=[]` | ✓ | **PASS（缺失→重装修复；损坏 uninstaller 未注入）** |
| D01 Windows 回滚失败 | **未跑**（仅正常 C+2↔C+3；无旧资产缺失/损坏/不兼容注入） | ✓ | **PARTIAL（Windows 回滚失败路径未注入）** |
| B04 Windows 中断 | **未跑**（Linux 早期 + 后期硬中断（限定）已有；无 Windows 中断/快照恢复） | ✓ | **PARTIAL** |
| D03 manifest 损坏 | `d03_manifest_corrupt_version.exit=0`、`d03_manifest_corrupt_doctor.exit=0`（**未告警/未检出**）；`d03_restored=true`；extra `corrupt_uninstall.exit=0`、`prefix_after=false`、`residue=[]`、`user_path_man=[]`、StartMenu/Uninstall 恢复 | ✓ | **PASS（安全卸载）+ IR-38 [P2] OPEN**（P13：损坏 manifest 后 version/doctor 未告警/未检出；非 P0/P1；Linux/C+3 clean VM 复现待） |
| D04 PATH/菜单/卸载项 | extra/result：安装加 HKCU `user_path_man`、StartMenu/Uninstall；升级/回滚后 `startmenu`/`uninstall_reg` 无重复；卸载清 PATH/菜单/注册项（`user_path_man=[]`、`unins=false`）；final clean | ✓ | **PASS（限定）**：未逐字节核 PATH 顺序/全部注册表子键 |
| E03 缺件 | `e03_missing_llvm_version.exit=0`（`LLVM 未找到`）；`e03_missing_llvm_doctor.exit=1`（4 errors，可行动）；portable slim doctor 3 errors；**DLL/CRT/入口注入未做** | ✓ | **PARTIAL**（full 缺 LLVM + slim 已验；DLL/CRT/入口损坏未注入） |
| B01 双击/UAC | silent 非管理员用户态 exit0（无需提权）；**交互双击/UAC 提示未自动化** | ✓ | **PARTIAL** |
| B02/B03 版本夹具 | 仅 **同版本** C+2↔C+3；**0.1.0↔0.1.1 夹具未构建/未跑** | ✓ | **PARTIAL** |
| B10 外部数据 | 本轮未复跑；既有 F-04 clean Win11/C+2 证据 | ✓ | **EXECUTED 维持（非本轮通过；不重复计）** |

- **raw 一致性**：Lead 声明的结果与 raw JSON/日志一致；无夸大（Lead 文档已如实列限定；verify 复核未发现矛盾）。`C:\ManVM\winfi-c3*` 与 docs 副本存在（47KB/7.7KB/日志）。
- **verify 未重跑 Win11**：无 PS Direct/VM 控制权；结论基于 Lead raw + 独立抽取核对；独立 P13 可审 raw。

## 3. 29 FI 归并（22 EXECUTED_VERIFY / 7 PARTIAL / 0 / 0；**不写 29/29**）

| FI | 归并 | 依据/余项 |
|---|---|---|
| B05 | **EXECUTED_VERIFY**（原 PARTIAL） | C+3 clean Win11 卸载零残留/PATH/菜单/Uninstall/重装；Linux 既有；限：未逐字节 PATH 顺序/注册表全部子键 |
| B08 | **EXECUTED_VERIFY**（原 PARTIAL） | Windows 文件占位 prefix→Inno exit4 无半装；Linux C+3 真 ENOSPC 无半装；限：Windows 非真磁盘满/ACL/只读 |
| B09 | **EXECUTED_VERIFY**（原 PARTIAL） | Windows 缺失 uninstaller→重装修复/零残留；Linux 既有；限：损坏 uninstaller 未注入 |
| D03 | **EXECUTED_VERIFY**（原 PARTIAL） | Windows 损坏 manifest→安全卸载（rc0/零残留）+ 观察（version/doctor 不告警）；Linux 拒绝+恢复；限：未告警（观察） |
| D04 | **EXECUTED_VERIFY**（原 PARTIAL） | Windows 安装/升级/回滚/卸载 PATH/菜单/Uninstall 无重复；Linux 标记；限：未逐字节核 PATH 顺序/全部注册表子键 |
| B01 | PARTIAL | silent 非管理员 PASS；交互双击/UAC 提示未自动化 |
| B02 | PARTIAL | 同版本 C+2→C+3 PASS；0.1.0↔0.1.1 夹具未跑 |
| B03 | PARTIAL | 同版本 C+3→C+2 回滚 PASS；0.1.0↔0.1.1 夹具未跑 |
| B04 | PARTIAL | Linux 早期+后期（限定）；Windows 中断/快照恢复未跑 |
| D01 | PARTIAL | Linux 旧 tar 截断/备份冲突/自动回滚；Windows 回滚失败路径未注入 |
| E03 | PARTIAL | full 缺 LLVM/slim 已验；DLL/CRT/入口损坏未注入 |
| E02 | PARTIAL | H3 8h 22:00 待（其余 B5-R25 已重生成） |
| 其余 17 | 维持 EXECUTED_VERIFY | 不变（A01/A02 另有 IR-36 副本复跑；E01 EXECUTED） |

- **计数**：**22 EXECUTED_VERIFY / 7 PARTIAL / NEEDS_MAINLINE 0 / NEEDS_DRILL 0 / NOT_RUN 0**（29 例）；**不写 29/29**；P0 不 waiver（B01/B03/B04/D01/E03 仍 PARTIAL；E02 PARTIAL；IR-01/02/03/24 等 OPEN）；F-02/F-03 不因此关闭；F-04 不变。
- **Windows 批次归并**：B01/B02/B03/B05/B08/B09/D03/D04/E03（+ C+3 full/portable/Inno、C+2↔C+3 升级/回滚证据）；D01/B04 未跑；B10 未复跑；版本夹具/交互 UAC/Windows 注入余项列明。

## 4. IR-35 / D119 / P12（verify 复核）

- **IR-38 [P2] OPEN（P13 `f8811bdb` 新判定；Linux 复现已做）**：D03 损坏 `install-manifest.json` 后 Windows `--version`/`doctor` 仍 rc0 且 0 errors/0 warnings（未告警/未检出）；Inno 卸载安全；属诊断/完整性检出缺口（非 P0/P1）；**Linux/C+3 clean VM 复现（`verify-ir38-linux-d03-repro-2026-12-23.*`）**：`--version`/`doctor` 同样不告警（跨平台确认）；plain `--uninstall`/C+2 `--force`/E4 `--force` 重装均 **fail-closed rc1**（`refusing to guess or delete anything`；提示手工删除路径；无静默删除/半删）；恢复需手工清理或恢复 manifest；Windows Inno 卸载安全；**IR-38 仍 OPEN**（建议 doctor 告警/诊断码+可行动恢复+文档差异；不阻断 C+3 冻结/FI 闭合）；C+3 冻结携带项补 IR-38。
- **IR-35 仍 OPEN**（Lead/P12/P13；verify 同意）：本次 Windows clean Win11 **部分补齐** C+3 Windows 资产（full/portable/Inno + 升级/回滚 + B05/B08/B09/D03/D04/E03 部分），但**非 GHA/本地重打、同机构建、Linux musl 交叉+C+2 LLVM、C+3 Rocky/RHEL/Fedora 未复测、clean-SDK env 代理、full zip 反斜杠、本轮非全新快照/在线未抓包、版本夹具/D01/B04/E03 注入未做** → 边界未闭合；**不因本批关闭 IR-35**；F-04/F-03 不因此关闭。
- **D119（`61876013`）**：**C+3 已冻结为候选**（E4 `9b504a93`；归档 `candidate-c3-9b504a93`；D116 本地重打/`run_id=local`/未上 dev-latest/无签名）；**非 release-ready/未发布；发布由用户决定；当前不建议发布**；C+2 保留缺陷候选（DEFECT 2；归档/fixtures 只读）；F-04 不变；F-03/F-02 OPEN；P0 不 waiver；L2。
- **P12 `7cb9debe`**：IR-36/IR-37 **CLOSED_BY_REVIEW**；IR-35 OPEN；C+3 冻结建议（候选、携带 IR-35 边界/D116 声明）；C+3 未受 IR-36 影响；P11 FI 闭合仍成立。
- **readiness c3**：计数 **4/24/0/4/1/0 不变**（REL-07 PARTIAL：Windows 批次已并入，余 H3/E02、B01/B02/B03/B04/D01/E03、IR-35、物理/arm64/真实断电、Windows 注入）；`release_gate_ready=false`；C+2 readiness **DEFECT 2 保留 + IR-36 注**。

## 5. 限制（如实；P13/发布决策须携带）

- 本批为 **Lead/用户**执行；verify 仅只读复核 raw；未重跑 Win11；无 PS Direct/VM 控制权。
- **非全新快照**（同一 VM 清理 baseline）；**在线（Ethernet Up；未禁网/未抓包）**；B10 未复跑；交互双击/UAC 未自动化；0.1.0↔0.1.1 夹具未跑；D01/B04 未跑；DLL/CRT/入口注入未做；真磁盘满/ACL 未注入（文件占位）；损坏 uninstaller 未注入；PATH 顺序/全部注册表子键未逐字节核；D03 损坏 manifest 未告警（观察/限制）。
- **C+3 本地重打**（D116；非 GHA/无签名/未上 dev-latest）；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK RunHello env 代理；VM/QEMU TCG 非物理。
- 不写 29/29、F-04 全过、F-03/F-02 关闭、C+2/C+3 release-ready、已发布、Gate-L 通过、1.0 完成；P0 不 waiver；L2。

---

## P13 复核（`f8811bdb`；2026-12-23 20:4x）

- P13：**C+3 候选冻结（D119）核实成立**（ARCHIVE 10/10、C+2 9/9）；**Windows clean Win11 FI 审阅通过（限定）**；**D03 未告警 → IR-38 [P2] OPEN**；**IR-35 保持 OPEN**；P11 FI 闭合/C+3 冻结不变；29FI 归并待 verify（**已做：22/7/0/0**；`verify-29fi-execution-plan`）；housekeeping（manifest/F-04/HANDOFF）交 Lead。
- 本文件已补 IR-38/P13；verify 下一步：Linux/C+3 clean VM 复现 D03（损坏 install-manifest → version/doctor/--uninstall/升级），供 IR-38 闭环/诊断决定；不写全过/发布；P0 不 waiver；L2。

---

## D121 用户发布冻结（2026-12-23）

- 整个 Man 语言设计彻底完成前**不发布**（不发正式/pre-release/候选包；不上传 C+3 到 dev-latest/GitHub Releases；不对外宣告可用）；**C+3 仅内部冻结候选**；dev-latest 仅内部开发产物（是否停更待确认）；**不因发布冻结停止收口**（IR-35/IR-38/H3/E02/F-02/F-03 等继续）；发布解除需完成+用户同意；P0 不 waiver；L2。
- **D124（最终口径；承 D121–D123）**：只停 GitHub Release（不建/不更新 dev-latest/pre-release/正式/Release Assets）；其他 GitHub 正常上传（源码/提交/CI/Actions artifacts）；内部测试包仅本地；C+3 内部冻结候选；dev-latest=R27 历史不新增、不删/不私有化；正式发布待全清单+全测试+用户同意；收口继续；P0 不 waiver；L2。
