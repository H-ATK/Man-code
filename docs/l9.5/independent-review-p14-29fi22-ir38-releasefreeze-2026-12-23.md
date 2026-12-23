# 独立评审 P14：29FI 22/7/0/0 归并、IR-38 跨平台复现、发布冻结（D121–D126）与 IR-39（2026-12-23 20:3x–21:0x）

> 角色：独立评审 AI `independent-review`（task-6，L2 只读审计）。触发：verify 20:3x 证据交接（`1b3074a7`，承 `c0979857` winfi 归并、`6bbd1ac7` P13/IR-38）+ Lead P13/P14 语境。依据：verify `verify-winfi-c3-review-2026-12-23.*`、`verify-ir38-linux-d03-repro-2026-12-23.{md,json,raw,run.sh}`、`verify-29fi-execution-plan-2026-12-23`（22/7/0/0）、`verify-release-readiness-2026-12-23-c3/c2`、D121–D127、`release.yml`（`56b9f52b`）、GitHub Releases API、C+2/C+3 归档、H3 日志。
> **结论（P14 定稿；不代签/不写 C+3 release-ready/发布/全过；P0 不 waiver；L2）**：
> - **29 FI = 22 EXECUTED / 7 PARTIAL / 0 / 0**（verify 归并 Windows WinFi：B05/B08/B09/D03/D04 → EXECUTED；B01/B02/B03/B04/D01/E03/E02 仍 PARTIAL）；**非 29/29**；A 7/7；C03 限定 PASS；E01 EXECUTED；E02-H3 待 22:00；readiness c3 **4/24/0/4/1/0** 不变；C+2 DEFECT 2 + IR-36 注；IR-35 保持 OPEN。
> - **IR-38 [P2] 保持 OPEN（跨平台确认）**：Linux/C+3 clean VM 损坏已装 `install-manifest.json` → `--version` rc0、`doctor` rc0/0 errors/0 warnings（与 Windows D03 一致，**跨平台确认**）；plain `--uninstall` / C+2 旧 installer `--force` / E4 `--force` 重装均 **fail-closed rc1**（`refusing to guess or delete anything`；无静默删除/半删；state 保持）；恢复需手工删除或恢复 manifest；Windows Inno 卸载安全；**诊断/完整性检出与恢复 UX 缺口**（非 P0/P1）；建议 doctor 告警/诊断码+可行动恢复+文档两平台差异；**不阻断 C+3 冻结/FI 闭合/发布冻结**；P14 不关闭（待 owner 修复/决定+测试）。
> - **发布冻结（D121–D126）**：`release.yml` 已在 `56b9f52b`（20:31:46）停用 GitHub Release 自动发布（移除 push 触发、仅 workflow_dispatch 自检、3 处上传 `if: false`、`contents: read`）——P14 核当前文件成立；R27 dev-latest 资产上传于 20:14–20:20（**停用前**）；**无 C+3 上传**；无停用后新 Release；其他 GitHub 正常；正式发布待 1.0 全清单+全部门+全测试/验收+用户明确同意；C+3 仅内部冻结候选；不发布/不全过。
> - **新 IR-39 [P2] OPEN（发布冻结现状/声明不一致）**：P14 经 GitHub Releases API 核对——**`dev-latest` prerelease 仍存在且公开**（id 479127198；R27 9 资产；updated 2026-12-23T12:20:59Z=20:20:59+08；tag `dev-latest` 仍在；非 C+3）；而 **D126/AGENTS 称“用户删已上传 Releases”**、D124 称“已有 dev-latest=R27 历史不新增、未删/未私有化”——两者不一致；需用户/Lead 确认：删除 dev-latest（Release+tag）或保留历史并更正 D126/AGENTS 措辞；C+3 未上传、release.yml 已停、无停用后新发布成立。**非产品缺陷；P2；不阻断 C+3/FI；建议用户发布决定前处理。**
> - **P11 FI 闭合/C+3 内部冻结不变**：IR-31/IR-32 保持 CLOSED_BY_REVIEW；C+3=E4 `9b504a93` 内部冻结候选（D119/D120）；归档 10/10、C+2 9/9 复算通过；C+2 保留缺陷候选（DEFECT 2；只读）；B5 不入；无 release-ready/发布。
> - **计数（v14，39 发现）**：`CLOSED_BY_REVIEW` **21**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 9**（**P0 3**：IR-01/02/03；**P2 6**：IR-24/28/29/35/**38/39**；P1 0）。
> - **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选；非 release-ready、未发布；发布冻结（仅停 GitHub Release；其他 GitHub 正常；正式发布待 1.0 全清单+全部门+全测试/验收+用户同意）；无发布；P0 不 waiver；L2**。H3 22:00（20:4x 未启动）；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS 不变。

## 1. 输入与方法

- **输入**：verify `1b3074a7`（承 `c0979857` winfi 归并、`6bbd1ac7` P13/IR-38）与 `verify-winfi-c3-review-2026-12-23.*`、`verify-ir38-linux-d03-repro-2026-12-23.*`、`verify-29fi-execution-plan-2026-12-23.*`、`verify-release-readiness-2026-12-23-c3/c2.*`；D119–D127；`release.yml`/`56b9f52b`；GitHub Releases API；C+2/C+3 归档；H3 日志；manifest/F-04/HANDOFF。
- **独立动作（只读）**：读 29FI 表/readiness/winfi review/IR-38 复现 md+raw；`git show` release.yml/`56b9f52b`；GitHub API `releases`；C+2/C+3 sums/ARCHIVE 复算；H3 日志/状态；lock/进程未动。
- **边界**：未写归档/被审/清单/共享；未跑 cargo/check/QEMU/构建/VM；未抢/未释锁；仅写 `docs/l9.5/independent-review-*`。

## 2. 29 FI 归并（22/7/0/0）与 Windows WinFi 复核

- **29FI**：**EXECUTED_VERIFY 22 / PARTIAL 7 / NEEDS_MAINLINE 0 / NEEDS_DRILL 0**；**非 29/29**。Windows WinFi 归并：B05/B08/B09/D03/D04 → EXECUTED；**B01/B02/B03/B04/D01/E03/E02 → PARTIAL**（7）；A 7/7；C03 限定 PASS；E01 EXECUTED；E02-H3 待 22:00。
- **WinFi 复核**（`verify-winfi-c3-review`）：raw 与 Lead 文档逐项一致（P13 已核 raw；verify 独立复核一致）；C+3 full/portable/Inno + C+2↔C+3 同版本载荷升级/回滚 PASS；B05/B08/B09/D03/D04 PASS（限定）；B01/B02/B03/E03 PARTIAL；D01/B04 未跑；B10 维持既有证据（非本轮通过）；同 VM/非全新快照/在线未抓包。
- **7 项 PARTIAL 残余**：E02（H3 22:00）；B01（交互双击/UAC）；B02/B03（0.1.0↔0.1.1 版本夹具）；B04（Windows 中断）；D01（Windows 回滚失败注入）；E03（DLL/CRT/入口注入）。
- **readiness**：c3 **4/24/0/4/1/0**（REL-08/09 PARTIAL；P11 CLOSED_BY_REVIEW 已注；C+2 保留 DEFECT 2 + IR-36 注；R-38/R-35/D119–D126 注）；c2 4/22/0/4/1/2；`gate_l=NOT_PASSED`；`release=NO_RELEASED_VERSION`；`release_gate_ready=false`。
- **判定**：归并正确；**不写 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布**；P0 不 waiver。

## 3. IR-38 Linux/C+3 跨平台复现（P14 复核；保持 OPEN）

- **环境**：clean Ubuntu 24.04.5 VM（QEMU TCG、离线、root）；**E4 tar `dc6e629c…` + 交付 install.sh `38645def…`**；C+2 pkg `b5d58f0d…` + 旧 installer `bd6cdfae…` 作升级/回滚对照。
- **结果（P14 核 md/raw）**：
  - A 有效 E4 fresh：`A_INSTALL_RC=0`（payload validation 15 files）；version=E4+LLVM 23.1.7；doctor rc0/0/0；manifest 原 sha `88fe631a…`/2847B。
  - B **损坏已装 `install-manifest.json`**（32B 截断 JSON；sha `537d1956…`）：`--version` **rc0**（正常 E4 输出）；`doctor` **rc0 / 0 errors, 0 warnings**；`MANIFEST_WORDS=0`（**未告警/未检出**）→ 与 Windows D03 一致，**跨平台确认**。
  - C plain `--uninstall`：**rc1**（`... install-manifest.json is corrupt or not a Man install manifest; refusing to guess or delete anything. Remove manually: .../lib/man and .../bin`）；state 保持 YES/YES/YES；未删。
  - D 有效 C+2 旧 installer `--force`：**rc1** 同错误；state/version/doctor 保持（升级/回滚被阻断）；E 有效 E4 `--force` 重装：**rc1**；F 再次 `--uninstall` rc1；G/H 再次安装/损坏+`--force` 重装 rc1；I 最终 `--uninstall` rc1、`STATE ... YES`、`LEFT=bin,lib,` → **无静默删除/无半删/无静默错值**。
  - Windows 侧：Inno 卸载 **exit0/零残留/PATH/菜单/注册项恢复**（Inno 用自身卸载日志，不依赖该 manifest）→ **两平台都安全，但行为不同**（Linux fail-closed 阻断；Windows Inno 卸载仍可用）。
- **判定/建议**：**IR-38 [P2] 保持 OPEN**（跨平台确认；诊断/完整性检出与恢复 UX 缺口；非 P0/P1；不阻断 C+3 冻结/FI 闭合/发布冻结）。建议：①`doctor`/`--version` 对损坏 `install-manifest.json` 告警/报错（诊断码+可行动恢复提示）；②安装器错误保持可行动（已给路径）；③可考虑 `--repair-manifest`/恢复指引；④明确 D16 是否应覆盖 install-manifest（当前 D16 校验包内/便携文件集，manifest 损坏仍 ok 476 files）；⑤文档记录两平台差异；⑥加回归测试；P15/owner 闭环。

## 4. IR-35 边界（保持 OPEN）

- **不变**：Windows FI 归并后仍缺 C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM 构建差异、clean-SDK RunHello env 代理、full zip 反斜杠、0.1.0↔0.1.1 版本夹具、B04 Windows 中断、D01 Windows 回滚失败、E03 DLL/CRT/入口注入、B01 交互 UAC、全新快照/离线抓包；B10 未复跑；F-04/F-03 不因此关闭。
- **C+3 冻结携带 IR-35 OPEN + IR-38 OPEN + F-03/F-02/F-04/H3/29FI/P0**（candidate-c3-freeze 已补 IR-38；P14 核）。

## 5. 发布冻结（D121–D126）与 IR-39

### 5.1 已核实（成立）
- **release.yml 停用**：`56b9f52b`（20:31:46）移除 `on.push`，仅 `workflow_dispatch: {}` 自检；三处上传 `if: ${{ false }}`；`permissions.contents: read`；当前 HEAD 同（P14 `git show` 核）；**无自动 Release**；CI/源码/提交/其他 GitHub 正常（D124）。
- **R27 上传在停用前**：GitHub API `dev-latest` 资产 created/updated 2026-12-23T12:14–12:20Z（20:14–20:20 +08）< 停用 20:31:46；**停用后无新 Release/资产**。
- **C+3 未上传**：dev-latest 资产为 R27（B5）9 项（rpm/tar/full/portable/deb/Inno/provenance/SHA256SUMS/SHA256SUMS-linux），无 install.sh、无 C+3；C+3 仅本地归档 `candidate-c3-9b504a93`。
- **策略**：D121–D126——**只停 GitHub Release**；其他 GitHub 正常；内部包仅本地；正式发布待 1.0 全清单+全部门+全测试/验收+用户明确同意；C+3 内部冻结候选；不发布/不全过；P0 不 waiver；L2。

### 5.2 新 IR-39 [P2] OPEN（现状/声明不一致）
- **事实**：GitHub Releases API（P14 只读，HTTP 200）显示 **`dev-latest` prerelease 仍存在且公开**：id 479127198；tag `dev-latest`（`git ls-remote` 仍在，指向 `ad1369bb…`）；9 资产（R27/B5；无 C+3）；`updated_at=2026-12-23T12:20:59Z`（20:20:59+08）；`prerelease=true`、`draft=false`；各资产 download_count=1。
- **矛盾**：**D126/AGENTS 称“用户删已上传 Releases”**；D124/19 §4.47 称“已有 dev-latest=R27 历史不新增、未删除/未私有化”；API 显示 dev-latest 仍存在 → **“用户删已上传 Releases”不实/未生效**（或用户/Lead 指其他对象，但 API 仅此 1 个 Release）。
- **影响**：用户 D121–D125 要求“内部测试也不要发布到 GitHub/不要发布到 GitHub Release”；R27 为**停用前历史发布**，C+3 未上传、release.yml 已停、无新发布；但旧 `dev-latest`（R27）仍在 GitHub 公开 → 与“用户删已上传 Releases”声明及 D125 设计清单表述需一致；非产品缺陷、非 C+3；P2。
- **建议处置**：①用户/Lead 确认——**删除 dev-latest（Release + tag）**，或**保留为历史**并更正 D126/AGENTS/文档措辞（“未删/保留历史”）；②若删除：删除后 API 复核 releases 为空/tag 移除；③更新 D126/AGENTS/HANDOFF/manifest；④保持 release.yml 停用；C+3 不上传；正式发布按 D125 条件；⑤P15/用户复核。**不阻断 C+3/FI；发布决定前处理。**

## 6. P11 FI 闭合/C+3 冻结/其他状态

- **P11 FI 闭合不变**：IR-31（P0）/IR-32（P1）CLOSED_BY_REVIEW；C+3=E4 `9b504a93` 内部冻结候选（D119/D120）；C+3 ARCHIVE **10/10 bad=0**、C+2 **9/9 bad=0**（P14 复算）；C+2 sums `88ff6f05…`/514B、C+3 sums `98d3fd81…`/592B；C+2 保留（DEFECT 2；只读）；B5 不入。
- **F-03/F-02/F-04**：F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS 不变；F-01 closed；IR-09–12 PARTIAL；IR-04/08/16/22 FIXED。
- **H3**：今晚 22:00（queued 17:36；20:4x 未启动）；E02/PARTIAL；IR-24 OPEN；不提前关闭/不伪造。
- **P0**：IR-01/02/03 OPEN；IR-31 已关（P0 关闭 1）；P0 不 waiver；Gate-L NOT PASSED；1.0 未完成；无 release。

## 7. 计数与总判定（P14 / v14）

- **39 发现**：`CLOSED_BY_REVIEW` **21**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 9**（**P0 3**：IR-01/02/03；**P2 6**：IR-24/28/29/35/**38/39**；P1 0）。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（仅停 GitHub Release；其他 GitHub 正常；正式发布待 1.0 全清单+全部门+全测试/验收+用户同意）；无发布；P0 不 waiver；L2**。29FI 22/7/0/0；H3 22:00；F-03/F-02 OPEN；F-04 不变。

## 8. Housekeeping（P14 核对）

- 已回填：`manifest` updated 20:55（`verify_commit=1b3074a7`；`c3.status=frozen_candidate_p13_verified`；`ir38=OPEN`；`release_policy=D121–D126`）；candidate-c3-freeze 已列 IR-38 携带；HANDOFF 已更新（D121–D126/B5-R28/D119–D127）；F-04 20:26 更新；verify `1b3074a7`/`8c28ac27`。
- 待处理：**IR-39**（dev-latest 删除/保留+声明更正）；**IR-38**（owner 修复/决定+测试）；**IR-35** 余项；H3 22:00/E02；29FI 余 7 PARTIAL；D126 “用户删已上传 Releases” 更正；发布决定交用户（当前不建议发布）；C+2 归档/fixtures 只读；干跑工具路径守卫（P13 建议）。

## 9. 证据索引

- **29FI/Windows**：`docs/l9.5/verify-winfi-c3-review-2026-12-23.{md,json}`；`verify-29fi-execution-plan-2026-12-23.{md,json}`（22/7/0/0）；`verify-release-readiness-2026-12-23-c3/c2.*`；`winfi-c3-windows-2026-12-23.*`。
- **IR-38**：`docs/l9.5/verify-ir38-linux-d03-repro-2026-12-23.{md,json,raw,run.sh}`；`winfi-c3-windows-result-2026-12-23.json`（D03 字段）；P13 `independent-review-p13-c3-freeze-winfi-2026-12-23.md`。
- **发布冻结/IR-39**：D121–D126（19 §4.44–§4.49）；`56b9f52b`（release.yml）；GitHub API `https://api.github.com/repos/H-ATK/Man-code/releases`（dev-latest id 479127198；R27 资产；updated 20:20:59+08）；`git ls-remote --tags`（`dev-latest`→`ad1369bb…`）；`docs/l9.5/verify-29fi-execution-plan...`/readiness 注；D127。
- **P14 独立复算（摘要）**：C+2 sums=514B/`88ff6f05…`；C+3 sums=592B/`98d3fd81…`；C+3 ARCHIVE 10/10 bad=0；C+2 ARCHIVE 9/9 bad=0；release.yml 当前无 `on.push`/3 处 `if:false`/`contents:read`；56b9f52b 20:31:46；R27 资产 20:14–20:20；dev-latest release 仍存在；H3 log queued 17:36/start 22:00。

## 10. 签署与限制

- 本意见为独立评审 L2 只读复核：确认 29FI 22/7/0/0 归并、IR-38 跨平台复现（保持 OPEN）、IR-35 OPEN、发布冻结 release.yml 停用/无 C+3 上传/无停用后新发布；**新 IR-39 [P2] OPEN**（dev-latest R27 仍存在 vs “用户删已上传 Releases”/D124 措辞）；**P11 FI 闭合与 C+3 内部冻结不变**；**不代签** Lead/用户发布/验收、不宣告 C+3 release-ready/发布/29/29/F-04 全过/F-03/F-02 关闭/Gate-L/1.0 完成；P0 不 waiver；L2。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/归档/清单/共享；未跑 cargo/check/QEMU/构建/VM；未抢/未释锁。
