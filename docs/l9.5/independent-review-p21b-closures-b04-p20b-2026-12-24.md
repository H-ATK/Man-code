# 独立评审 P21b：IR-42 关闭（P0；R18/R19/R20/R21 复现 + R21 CI/回填 + docs 更正）+ IR-41/FI-FIND-05/B04 关闭（P20b clean VM 4/4）+ v26（2026-12-24 13:0x–13:3x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-43，L2 只读）。触发：Lead “P21b 输入齐了：P20b clean-VM 完成（Fresh/A/B/L 四 mode PASS）；R21 CI 51512273795 success + backfill `dd410ec0`；docs R-12 更正 `d83dba06`；repair full-fix docs `297df6c0`；R18/R19 复现确认或代码链接受；请评 IR-42/IR-41/B04 关闭、v26、C+4 前提”。补充：R22 WIP 做 R18/R19/R20/R21 构建二分（WIP 证据 R18/R19/R20 各 5/11、4 FN+2 FP；R21 11/11）；“请以主线 R22 正式提交为准”。不代签/不发布/P0 不 waiver/L2。
> **结论（P21b；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-42 → `CLOSED_BY_REVIEW`（P0）**：全部关闭条件已满足——①R21 `4c6c80c2` 修复已验证（R21 门 805.9s/1795/0/6/146+QEMU 8/8；verify R21 构建 11/11；P21 24/24）；②**R21 CI run `51512273795` = completed/success**（API 独立复核；仅 `ci`；release 未触发；dev-latest 无新增）+ 回填 **`dd410ec0`**；③docs R-12 更正 **`d83dba06`** 为非 R20（+ manifest `5330661b`/`a166133a`、verify `5330661b` 接受）；④**R18/R19/R20/R21 构建二分复现确认**：R18 `681d8c10`/R19 `94fd5592`/R20 `ff6bc1b3` 重建各 **5/11 correct、4 FN（P2/P4/P7/P11 漏报）+ 2 FP（K/B 误报）**；R21 `4c6c80c2` **11/11**；P21b 用重建二进制独立复跑 R18/R19/R20/R21（与主线 WIP JSON 一致；R22 WIP 证据待正式提交/归档）→ **非 R20 归因实证成立；R18 起受影响；R20 非引入者；R21 修复**；⑤R20 仍 **HOLD/不 backfill/不 clean**；GAP-03/GL-11c 仍 OPEN（IR-42 关闭≠GAP-03 关闭）；P0 不 waiver。
> - **IR-41 → `CLOSED_BY_REVIEW`（P1）；FI-FIND-05 关闭；B04 修复验证通过（限定）**：P20b clean Win11 VM **Fresh/A/B/L 全 PASS**（failed_checks=[]；单次；用户 13:03 运行、13:06:36 完成）——A/B：中断（0B dat+4,436,226 exe）→重装 exit0→**单一 unins000**（无 unins001）、reg/菜单 target=unins000、卸载 exit0、prefix/unins/menu/reg/path 全清；Fresh 同；**L：旧 C3（fb79f43c；4,452,610 exe）中断→fixed 新装（feb2fe1d）→单一 unins000→零残留**；4 份 unins 日志 `Removed all? Yes`、145 仅自身 in-use 重试无残留；raw 归档 `b04-p20b-results/` **28 文件 SHA256SUMS 独立复核 28/28 匹配**（含 4 份 result+summary+console+progress+unins 日志）；verify `8aeed473` 复核 PASS 4/4；repair full-fix docs `297df6c0`/task-36 completed；F2P 基线 C3 A/B 残留；C+3/C+2 归档未变（10/10 `98d3fd81`；9/9 `88ff6f05`）；**P20b 判据全部满足**。**B04**：**修复后构建（full-fix `feb2fe1d`）→ `EXECUTED_VERIFY`（限定：clean Win11 VM P20b 4/4；Legacy L；非 C+3/E4；TEMP full 安装器）**；**C+3/E4 旧构建仍 B04-PARTIAL**（C+3 冻结未重打；不回溯）；**29FI 建议 `28 EXECUTED_VERIFY / 1 PARTIAL（E03）/0/0`（B04 修复后构建 PASS；E03 PARTIAL；非 29/29）**，并显式标注“B04 依据=full-fix 构建；C+3 仍 B04 PARTIAL；C+4 未定”；若 Lead/verify 坚持 29FI 严格 C+3 冻结候选口径→保持 `27/2` 并另记 fixed-build B04 PASS；**readiness c3 保持 `4/24/0/4/1/0` 不变**（C+3 未变；REL-07/09 仍 PARTIAL；C+4/下一候选再重算）；C+3 冻结/不重打；C+4 未定；发布冻结；无发布。
> - **docs task-42 `d83dba06` 复核通过（限定）**：HTML **318,122 B/`254477a16692670f9e6da7ced7f32d535b31044ea50015bbb0628c51296a6bc9`** 独立匹配（md 142,025 B）；旧 HTML 归档 7 文件（6 HTML + README + SHA256SUMS；6/6 SHA 独立匹配：306,698/`10f743b9…`、307,605/`c32f8156…`、312,043/`0d46e05d…`、314,704/`90db3fa1…`、316,467/`c3b87491…`、318,122/`254477a1…`）；示例 **34/34**（-p21；R21 12:29 构建）、教程 **19/19**、片段 **33/33**；**R-12 归因已更正为非 R20**（R5+R1 既有、R18 依赖、R18/R19/R20 受影响、R20 非引入者、P21 撤回 P20）；GL-05/06/07 未关闭；无 overclaim 实质命中；新 HTML 增量复评通过（限定）；docs 于 P21b 前写 IR-42 OPEN/B04 PARTIAL/29FI 27/2 → **下一轮需同步 IR-42/IR-41 CLOSED、B04 修复构建 PASS、29FI 28/1、C+4 未定**；不代签关闭。
> - **R22 已正式提交 `a62031e6`（P21b 期间落库）**：B6-R22/40 “IR-42 归因闭证（R18/R19/R20/R21 同构建同脚本矩阵）+ R20 `*r0` 边界回归测试（无核心代码改动）”；15 文件含 4 份 `ir-42-repro-r*.json` + `ir-42-repro-matrix-and-r20-boundary-tests-2026-12-24.md` + `direct_deref_of_borrowed_ref_local`（3 拒+3 允；borrow 64；测试 1796）；门 **910.1s/1796/0/6/146+QEMU 8/8**（13:09:36–13:24:46）；R22 CI run `51517506048` 已排队/待回填；无核心代码改动；**R22 复现证据已正式归档（P21b 独立复跑一致）**；R22 CI/回填后续（P21c），R20 仍 HOLD/不 backfill/不 clean。
> - **v26（IR-42/IR-41 均 CLOSED）**：**42 发现；CLOSED_BY_REVIEW 26；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；校验 26+1+4+4+7=42；P0 5（2 闭/3 开）；P1 12（8 闭/2 修/1 CWL/1 部分/0 开）；P2 25（16 闭/2 修/3 部分/4 开）。29FI **28/1**（建议；B04 修复后构建；非 29/29）；readiness **4/24**；F-03/F-02 OPEN；F-04 CWL；IR-39/40 CLOSED；dev-latest 已删/无 Release（API `[]`/`[]`）；C+3 冻结；C+4 未定；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 1. IR-42 关闭核验（P0）

### 1.1 关闭条件逐项
| 条件 | 证据（P21b 独立核） | 判定 |
|---|---|---|
| R21 修复 + 回归测试 | `4c6c80c2`：straight_blocks + `vec_push` 门控；borrow **63**；测试 **1795**；新测试 `same_fn_vec_borrow_then_field_vec_move`（2 允+2 拒）；门 **805.9s/1795/0/6/146+QEMU 8/8**；verify `c6048f18` R21 构建 11/11；P21 24/24（R21 门构建 12:29 sha `5538864A…`） | ✓ |
| R21 CI + 回填 | API `/actions/runs/51512273795`：`sha=4c6c80c2 sync=completed conclusion=success updated=2026-12-24T05:02:14Z`；回填 **`dd410ec0`**（仅 `ci`；4 job 全绿；release 未触发；dev-latest 已删/无新增） | ✓ |
| 归因更正（非 R20） | P21 `60cdf009` 代码链（R5 `c318feaa` + R1 `4eec1911` 既有；R18 `681d8c10` 依赖；R20 diff 不触及）+ docs `d83dba06`（R-12 更正）；manifest `5330661b`/`a166133a`、verify `5330661b` 接受；P20 撤回 | ✓ |
| R18/R19 复现确认 | **R22 `a62031e6` 已正式提交**矩阵 + R18/R19/R20/R21 JSON（tracked；`ir-42-repro-{r18,r19,r20,r21}-2026-12-24.json`；R22 门 910.1s/1796；无核心改动）+ **P21b 独立复跑**（重建二进制 `%TEMP%\man-bisect-out\lanc-R{18,19,20,21}.exe`；11 用例 `verify-r12-ir42-repro.ps1`；输出临时）：**R18 5/11（4 FN+2 FP）；R19 5/11（4 FN+2 FP）；R20 5/11（4 FN+2 FP）；R21 11/11**；与已提交 JSON 一致 | ✓（R22 `a62031e6`） |
| R20 HOLD | R20 CI `51507322840` success 但 **无 backfill/不 clean**（R20 含既有缺陷、非引入者；R21 修复）；统一口径“R20 非引入者但受影响→HOLD；R21 修复/回填” | ✓ |
| docs 更正 | `d83dba06` 非 R20；HTML 318,122/`254477a1`；旧 HTML 7 归档；R-12 记录更正 | ✓ |

### 1.2 独立二分复跑（P21b）
| 构建 | commit | 二进制 SHA256（重建） | correct/11 | FP | FN | 判定 |
|---|---|---|---|---|---|---|
| R18 | `681d8c10` | `9d3d58cf…` | **5/11** | 2（K/B 旧 a3 误拒） | 4（P2/P4/P7/P11 新 b3 放行） | 受影响（R18 起） |
| R19 | `94fd5592` | `cff312cf…` | **5/11** | 2 | 4 | 受影响 |
| R20 | `ff6bc1b3` | `f785496d…` | **5/11** | 2 | 4 | 受影响（非引入者） |
| R21 | `4c6c80c2` | `bf0c15ee…` | **11/11** | 0 | 0 | 修复 |
- 独立复跑命令：`verify-r12-ir42-repro.ps1 -Lanc <bin> -Label P21b-Rxx -OutJson <%TEMP%>`；输出临时不入库；与 **R22 `a62031e6` 已提交的 `docs/l9.5/ir-42-repro-r*.json`** 结果一致；4 份 JSON + 矩阵文档已随 R22 正式归档（P21b 复核通过）。
- 结论：**非 R20 归因实证闭环**；**IR-42 关闭（CLOSED_BY_REVIEW，P0）**；**GAP-03/GL-11c 仍 OPEN/P0 不 waiver**；R20 CI 不 backfill/不 clean；RESIDUAL 风险（R21 后）：条件/循环 `vec_push` 保守 FP、R1 其它非直线块回退 FP、直线块顺序假设 → R22+ 探针/active-base 校验（非阻断 IR-42 关闭）。

## 2. IR-41 / FI-FIND-05 / B04（P20b clean VM）

### 2.1 P20b 结果（用户 13:03 运行；13:03:37–13:06:36；admin=true；Win11 VM）
| 模式 | 用时 | 关键证据 | 判定 |
|---|---|---|---|
| Fresh | 30s | install exit0 → `unins000.dat` 104,005B + `unins000.exe` 4,436,226B（单一）；reg/菜单 target=`unins000.exe`；卸载 exit0；residual 全清；final clean | **PASS**（failed=[]） |
| A（注册表） | 21s | 中断 `unins000.dat` 0B + `unins000.exe` 4,436,226B、manifest=false → 重装 exit0 → **单一 unins000.dat 103,911B + unins000.exe**（无 unins001/额外）；target=`unins000.exe`；注册表卸载 exit0；residual 全清 | **PASS** |
| B（开始菜单） | 24s | 同 A；`Uninstall Man Language.lnk` target=`unins000.exe`；target `/VERYSILENT`（`interactive_click=false`）；卸载 exit0；residual 全清 | **PASS** |
| L（Legacy） | 20s | 旧 C3 中断（`fb79f43c`；unins000.dat 0B + exe 4,452,610）→ **fixed 新装**（`feb2fe1d`；91,348,943B）exit0 → **单一 unins000.dat 103,911B + exe 4,436,226**（旧对被清/替换；无 unins001）；target=unins000；卸载 exit0；residual 全清 | **PASS** |
- 4 份 `unins-*.log`：`Original Uninstall EXE: ...\unins000.exe`；`Failed to delete directory (145)` 2–3 次（自身 in-use 重试）后 `Uninstallation process succeeded`/`Removed all? Yes`；最终 residual 全清（对照 B04 v4 基线 145×3+残留）。**145 本身非失败；关键=无双卸载器/无残留**。
- summary.json 仅含最后 mode L（Fresh/A/B/L 分别单独调用；verify 已说明；以 4 份 `result-<m>.json` 为准）；helper `result.exit=null` 为 Start-Process 取值问题；各 result verdict=PASS/failed=[]/console 正常。
- 原始/归档：raw `C:\ManVM\winfi-b04-p20b\final\` + mode-*；归档 `Man大文件\winfi-round2-2026-12-24\b04-p20b-results\`（29 文件含 SHA256SUMS；**P21b 独立重算 28/28 匹配**）；`verify-b04-repair-496-p20b-2026-12-24.{md,json}` 复核 PASS 4/4；`verify-winfi-b04-p20b-*` docs 副本；helper log `winfi-b04-p20b-run3.log`。
- 修复链：`89e7dfbe`（inno.iss `[InstallDelete]`+`[UninstallDelete]` `unins???.exe/.dat`；smoke 31 ALL PASS）+ `4c014919` + `297df6c0`（full-fix A/B/fresh 证据）；F2P 基线 C3 A/B 残留；inno-smoke/upgrade TEMP ALL PASS；`inno.iss` sha `91bf341c…`；用户文件 `my-notes.txt` 保留（smoke case_userfile）。
- 边界：单次/VM；B 为 shortcut silent（interactive_click=false）；静默强杀非断电/快照；full-fix 为 TEMP 修复构建（非 C+4/非发布）；C+3 未重打；C+3 仍含旧缺陷（B04 对 C+3 仍 PARTIAL）；`[InstallDelete]` 并发旧卸载器运行未测；不发布；P0 不 waiver；L2。

### 2.2 关闭/状态建议
- **IR-41 → `CLOSED_BY_REVIEW`（P1）**；**FI-FIND-05 关闭**（修复+clean VM 复测+verify 复核+full-fix docs+归档齐备）。
- **B04**：**修复后构建（`feb2fe1d`）→ `EXECUTED_VERIFY`（限定：clean Win11 VM P20b 4/4；Legacy L；非 C+3/E4；TEMP full）**；**C+3/E4 旧构建 B04 仍 PARTIAL**（旧 C3；C+3 冻结未重打；不回溯）。
- **29FI**：**建议 `28/1/0/0`**（B04 修复后构建 PASS；E03 PARTIAL；非 29/29），显式标注“B04 依据=full-fix 构建；C+3 仍 B04 PARTIAL；C+4 未定”；若坚持严格 C+3 候选口径→保留 `27/2` + 另记 fixed-build B04 PASS。**本评审推荐 28/1（带上述标注）**，因 29FI 已含 C+2/C+3 多构建证据，B04 缺陷已修复并 clean VM 验证。
- **readiness c3**：**保持 `4/24/0/4/1/0`**（C+3 候选未变；REL-07/09 仍 PARTIAL；不因 post-C 修复上调 C+3 计数）；**C+4/下一候选**重算 readiness（纳入 IR-41/FI-FIND-05 关闭、B04 修复、图标、R21+）；F-03/F-02 仍 OPEN；F-04 CWL。
- **C+4 前提**：IR-41/FI-FIND-05 关闭 + P20b 通过（✔）；C+4 范围/构建决策（含 D153 图标、R21+、installer fix、R-03/R-11 等）；C+4 构建/归档/clean VM 复测/29FI+readiness 重算；C+3 保持冻结/不重打；发布冻结/不发布；用户拍板；**不代签**。

## 3. docs task-42 `d83dba06` / HTML 增量

- **HTML**：当前 **318,122 B / `254477a16692670f9e6da7ced7f32d535b31044ea50015bbb0628c51296a6bc9`**（独立匹配；md 142,025 B@13:02:51）；**增量复评通过（限定；不关闭 GL-05/IR-13 旧覆盖）**。
- **旧 HTML 归档**：`Man大文件\manual-html-archive-2026-12-24\` 7 文件（6 HTML + README + SHA256SUMS）；**6/6 SHA 独立匹配**（306,698/`10f743b9…`、307,605/`c32f8156…`、312,043/`0d46e05d…`、314,704/`90db3fa1…`、316,467/`c3b87491…`、318,122/`254477a1…`）；归档完整（P20/P21 建议已落）。
- **证据**：示例 **34/34**（`gl-05-manual-verify-2026-12-24-p21.json`；lanc 12:29 R21 门构建；git_head 9f45f111）；教程 **19/19**；片段 **33/33**；GL-06 18/91/5355 未完成；GL-07 0 fail/2 warn+BI 1 warn（同前）；**GL-05/06/07 不关闭**；无 overclaim 实质命中；R20 不 clean/不 backfill（docs 已注明）；**R-12 归因已更正非 R20**；P21b 前 docs 仍写 IR-42 OPEN/B04 PARTIAL/29FI 27/2 → 下一轮同步 IR-42/IR-41 CLOSED、B04 fixed-build PASS、29FI 28/1、C+4 未定。
- **docs 范围**：16 文件全 docs；无核心/CI/status；commit 信息如实；不发布；不代签关闭。

## 4. R22 WIP / R20 HOLD / R21

- **R22 已正式提交 `a62031e6`**（P21b 期间落库；B6-R22/40）：R18/R19/R20/R21 同构建同脚本矩阵（R18/R19/R20 各 5/11 4FN+2FP；R21 11/11）+ R20 `*r0` 边界回归 `direct_deref_of_borrowed_ref_local`（3 拒 A/B/D + 3 允 C/E/G；borrow 64；测试 1796；**无核心代码改动**）；门 **910.1s/1796/0/6/146+QEMU 8/8**（13:09:36–13:24:46）；4 份 repro JSON + 矩阵文档已 tracked；R22 CI run `51517506048` 排队/待回填；**R22 正式提交与 WIP 一致；P21b 已独立复跑其重建二进制并复核提交证据**；R22 CI/回填后续（P21c，不提前当 clean）；R20 HOLD/不 backfill/不 clean。
- **R20**：HOLD/不 backfill/不 clean（CI success 但不 clean；R20 含既有 IR-42、非引入者；R21 修复/回填）；**不将 R20 记 clean**；docs/AGENTS/HANDOFF 统一“R20 非引入者但受影响→HOLD；R21 修复”。
- **R21**：`4c6c80c2`；门 805.9s/1795/0/6/146+QEMU 8/8；CI run 51512273795 success；回填 `dd410ec0`；仅 ci；release 未触发；dev-latest 无新增；B6 不入 C+3；H3 非性能；仅 core writer；R22 待续。
- **状态**：`8aeed473`（verify P20b/R21 复核）、`eac7e358`（D164）；manifest `open_ir` v25（R21 CI 回填已落；B04 暂 PARTIAL；29FI 27/2；readiness 4/24）；P21b 需 Lead 同步 v26/IR-42/IR-41 关闭/B04 修复构建/29FI/readiness notes/R22；AGENTS/HANDOFF/19 D165；docs 下轮；verify/repair 同步；F-04 不动；发布冻结；无发布；P0 不 waiver；L2。

## 5. v26 计数（IR-42 + IR-41 均 CLOSED）

- **42 发现**：`CLOSED_BY_REVIEW` **26**（P0 2：IR-31、**IR-42**；P1 8：IR-05/07/15/20/26/32/36、**IR-41**；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 7**（**P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；**P1 0**）。
- 校验：26+1+4+4+7=42；P0 5（2 闭/3 开）；P1 12（8 闭/2 修/1 CWL/1 部分/0 开）；P2 25（16 闭/2 修/3 部分/4 开）。
- 29FI **28/1/0/0**（建议；B04 fixed-build PASS、E03 PARTIAL；非 29/29；若严格 C+3 口径则 27/2）；readiness **4/24/0/4/1/0**；F-03/F-02 OPEN；F-04 CWL；IR-39/40 CLOSED；dev-latest 已删/无 Release（API `[]`/`[]`）；C+3 冻结；C+4 未定；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 6. 已核/待核/证据/需 Lead·verify·repair

- **已核**：R21 CI run 51512273795 success + 回填 dd410ec0；R18/R19/R20/R21 重建二分（独立复跑 11 用例）；docs d83dba06/HTML 318,122/`254477a1`/归档 7 份 6/6；P20b 四 mode + 归档 28/28 SHA + verify PASS；repair full-fix docs；C+3/C+2 未变；API `[]`/`[]`；R20 HOLD；R22 WIP 内容（不计）。
- **待核/后续**：R22 CI/回填（`a62031e6`；run 51517506048 排队；仅 ci；release 未触发；R22 正式提交/门已落；不提前当 clean）；Lead 同步 v26、IR-42/IR-41 关闭、B04/29FI/readiness、D165、docs 下轮；C+4 决策/构建/重打/复测/readiness 重算；R22+ 条件/循环 `vec_push` 探针、R1 active-base 校验；并发旧卸载器 edge；IR-28/29/35/38；F-03/F-02；P0 GAP-25/GL-11。
- **证据**：R22 `a62031e6`（IR-42 归因闭证 + R20 边界；门 910.1s/1796；repro JSON tracked）；R21 `4c6c80c2`/`dd410ec0`/CI 51512273795；verify `8aeed473`；docs `d83dba06`；repair `297df6c0`；P20b raw/归档 `b04-p20b-results`（29 文件；28/28 SHA）；二分 `%TEMP%\man-bisect-out` + `docs/l9.5/ir-42-repro-r*.json`（已提交）；HTML archive 7；C+3 10/10 `98d3fd81`、C+2 9/9 `88ff6f05`；F-04 07:32 未动。
- **范围**：只读；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未构建/未跑 cargo/check/QEMU/VM（仅只读现有 lanc / 重建二分二进制 `--check` + `%TEMP%` 输出）；未抢/未释锁（锁 13:09:17 非本线；未抢/未释）；仅写 independent-review-*。

## 7. 签署与限制

- 本意见为独立评审 L2 只读复核（P21b；task-43）：**IR-42 → CLOSED_BY_REVIEW（P0）**（R21 修复+CI/回填 `dd410ec0`+docs 更正 `d83dba06`+R18/R19/R20/R21 二分实证 R18/R19/R20 5/11 4FN+2FP、R21 11/11；非 R20；R20 HOLD；GAP-03 OPEN/P0 不 waiver）；**IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭；B04 修复后构建 EXECUTED_VERIFY（限定；C+3 仍 PARTIAL）；29FI 建议 28/1；readiness c3 4/24 不变**；**docs d83dba06/HTML 318,122/`254477a1…`/归档 7 份**通过（限定）；**v26：42 发现；CLOSED 26；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；R22 `a62031e6` 已提交/CI 待回填；R20 HOLD；R21 CI/回填完成；C+3 冻结；C+4 未定；发布冻结；无发布；P0 不 waiver；L2；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成。
- 仅写 `docs/l9.5/independent-review-*`。
