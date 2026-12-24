# GL-05 更正：R-12 → IR-42 [P0] OPEN（FP+FN/R20 回归嫌疑）＋ 旧 HTML 归档（2026-12-24 12:5x；task-40）

> 角色：并行 AI-1 `docs-delivery`（task-40；D154 全线恢复）｜**状态：🟡 文档更正完成；IR-42 [P0] OPEN；GL-05 未关闭；不发布**。
> 触发：independent P20 `a78dbcee`（`docs/l9.5/independent-review-p20-docs-icon-r12-r20-2026-12-24.md`）把 R-12 独立复核升级为 **IR-42 [P0] OPEN**；Lead task-40 要求最小更新（只写 docs 范围；不碰核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；不写修复完成/不自行关闭；P0 不 waiver；L2）。
> 范围：`docs/manual/{00,14,15,README}.md`、`docs/l9.5/gl-05-*`、`parallel-docs-requests-2026-12-22.md`、`gl-05-06-07-common-01-plan-2026-12-22.md`、`docs/l7/dogfood-report.md`、`gl-06-dogfood-d0-2026-12-22.md`、`gl-07-contract-review-2026-12-22.md`；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check.cmd/QEMU/VM；未发布。

## 1. IR-42 [P0] OPEN（原 R-12；独立 P20 复现；不是仅 FP）

独立评审 P20（`a78dbcee`）用 **`lanc` mtime 2026-12-24 11:53:00**（R20 门 11:57–12:14 所用实现期构建；`ff6bc1b3` 提交于 12:14:20）复现：**同一函数内先做 Vec 元素借用（`q = &mut *pv[0]`，甚至未读；或 R16 `v = w` + q）再做 R18 字段到字段 Vec（`sa.v = sb.v; q3 = &mut *sa.v[0]`）** 时：

| 情形 | 预期（Rust/Man R18 单测） | 实际（lanc 11:53:00） | 性质 |
|---|---|---|---|
| 写**旧** `a3`（R18 正例：`a3 = 5; *q3 = 6`） | 允许 | **exit 1：`E-BORROW-CONFLICT: 无法写入 a3：它正被 &mut a3 借用`** | **FP（误报）** |
| 写**新** `b3`（R18 负例：`b3 = 5; *q3 = 6`） | 拒绝 | **exit 0（被接受）** | **FN（漏报 / unsound）** |
| R18 单独 / 拆函数 / 官方负例 `neg-gap03-r18-field-vec.man` / 标量借用 / 仅另一 `vec_push` / R19 后 / R18 后 R16 | — | 正确 | 对照 |

- 独立 P20 结论：**R-12 成立且比 docs 原记录更严重**——原 docs 仅记“旧 a3 保守误报/P2/待分诊”；P20 发现镜像**漏报（unsound）**（P8/P9 先拒 a3、P2 放行 b3 → q3 被错挂到旧 a3 或旧 a3 事实未清）；**定级 P0（安全漏报；GAP-03 P0 不 waiver）**；登记 **IR-42 [P0] OPEN**（无新 FI-FIND；本项为编译器借用回归）。
- **R20 回归高置信**（docs 对照：R18 单独/拆函数/仅 `v=w`/R19 后/R18 后 R16 不触发 + R20 diff 触及 ancestry/别名规则）；**待主线重建 R19 `94fd5592` vs R20 `ff6bc1b3`（或二分）确认**。
- 主线建议（Lead/P20）：**R20 门虽过但属未覆盖回归 → R20 CI/回填 HOLD（verify 核实无 backfill；不得 clean 收口；若回填须标 IR-42）/带 IR-42 缺陷跟踪；R21 hotfix 优先（WIP；修 q3 映射错位 + FP+FN 双向回归测试 + 重跑门/CI；verify 对 WIP 11/11 仅临时观察、非验收）**；修前不把 R20 当已接受；GAP-03/GL-11c OPEN；P0 不 waiver；**C+3（E4 `9b504a93`）不含 R20，不受影响**；B6 不入 C+3。
- **docs 更正**：教程 §7.2、15 章 §15.3、14 章、README §9/§10、本文件、sync 文档、requests/plan 全部改为 **FP+FN / P0 / IR-42 / R20 回归嫌疑 / R20 CI·回填 HOLD / R21 hotfix WIP**；**明确“不得写 R18 同函数保证”**；示例 19 继续按轮分函数（r16/r17/r18/r19/r19b；34/34 保留），不把跨轮组合写成 R18/R19 保证；**不写修复完成/不自行关闭 IR-42**。
- **本线 12:28 复核说明（不构成修复/关闭）**：当前 `target/debug/lanc.exe` 在 12:26:41 被重建（较 P20 的 11:53:00 新；**即 R21 hotfix WIP 构建**；未提交/无门/CI；verify 对 WIP 11/11 正确仅临时观察、非验收）。用该 12:26:41 二进制跑同样最小样例（FP/FN 对照）：旧 a3 写 exit 0、新 b3 写 exit 1、R18 单独负例 exit 1（即本线 12:28 时点未复现 FP/FN）——**不能据此写“已修复/关闭”**：①构建时二进制非 P20 取证二进制；②R21 未提交/未过门/未 CI/未独立复核；③R19 vs R20 重建/二分未完成；**IR-42 仍 OPEN，以主线/independent 复核为准**。示例/教程 34/34、19/19 等重跑（`-ir42` 证据）使用的是 12:26:41 二进制，仅证明“按轮分函数示例仍通过”，**不证明 R18 同函数安全**。

## 2. 旧 HTML 归档（已恢复并 SHA 验证；归档在 `Man大文件`，不入库）

旧桌面 HTML 本身未保留副本（P20 亦指出仅哈希记录）。task-40 用 **git 历史教程 md + `build_html.py`（自 2026-12-15 未变）确定性重建**，输出大小/SHA256 与历史记录逐一匹配：

| 文件（`C:\Users\20823\Desktop\Man大文件\manual-html-archive-2026-12-24\`） | 大小 (B) | SHA256 | 来源 |
|---|---|---|---|
| `Man语言-零基础教程-2026-12-22-306698.html` | 306,698 | `10f743b9b4470d1421c4d40d7cd9e58a5c8ba16fed1a826592aeb862b368eb87` | 六期（md@2b11e209；附赠，SHA 匹配） |
| `Man语言-零基础教程-2026-12-22-307605.html` | 307,605 | `c32f815628e24c0008bfa9155a9c91c6aa35678faa0ea389e9e4e8efd804018e` | 七期（md@339f4383；匹配 307,605/`c32f8156…`） |
| `Man语言-零基础教程-2026-12-24-312043.html` | 312,043 | `0d46e05d603468b6d253c4a0f219e38bd570423253e48dfecdfe2cb91314e8c4` | 十一期（md@94303964；匹配 312,043/`0d46e05d…`） |
| `Man语言-零基础教程-2026-12-24-r16-r19-314704.html` | 314,704 | `90db3fa1899d591d01983a4e5a3f3bf102fded6a120d9ae83e2989a90d8bbcde` | 十二期（md@7a9103c8；独立 P20 匹配；桌面副本已被 IR-42 更正重建覆盖，此处为归档快照） |
| `Man语言-零基础教程-2026-12-24-ir42-316467.html` | **316,467** | **`c3b87491f9c3124f67c7c00d6236f76ba125df7a2f86b04edde34db86ea92ca6`** | **当前桌面 HTML**（IR-42 更正版；md 138,533 B@12:27:54；2026-12-24 12:27:58） |

- 归档目录含 `README.md`（来源/方法/口径）与 `SHA256SUMS.txt`（UTF-8；SHA256 复算全部匹配）；**大文件按 D54 不入库**；仓库内记录见 `docs/l9.5/gl-05-html-archive-2026-12-24.md`。
- 当前桌面 HTML：**316,467 B / `c3b87491…` @2026-12-24 12:27:58**（对应 md **138,533 B@12:27:54**）；含 IR-42 [P0] 更正；**新一期增量待 independent/Lead 复评**；不改变 IR-13 原关闭范围；GL-05 未关闭。
- 重建方法：`git show <commit>:docs/manual/00-零基础教程.md` → 临时目录 + 复制 `build_html.py` 改输出路径 → 运行 → 对比大小/SHA。

## 3. 当前状态（v24；以 19/AGENTS 为准）

- **v24：42 发现 / CLOSED 24 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 9**（P0 4：IR-01/02/03/**IR-42**；P1 1：IR-41；P2 4：IR-28/29/35/38）。
- **29FI 27/2/0/0**（B04、E03 PARTIAL；非 29/29）；**B04=PARTIAL+候选；FI-FIND-05/IR-41 P1 OPEN**（v4 A/B 真实注册表/Start Menu 路径 exit0 但残留陈旧 unins000*+prefix；fresh clean；P0 不成立；repair task-36；P20 复测待）。
- **B6**：R19 `94fd5592`（1793；门 927.9s；CI `70f38784`）；**R20 `ff6bc1b3`（1794；门 976.5s；但 IR-42 [P0] → CI/回填 HOLD（无 backfill；不得 clean 收口）/带 IR-42 缺陷跟踪；不计干净收口）**；**R21 hotfix WIP（12:26:41；verify 11/11 正确仅临时观察、非验收；未提交/无门/CI）**；本页不写入 R20 保证。
- **C+3 内部冻结/未发布；发布冻结；IR-39/IR-40 CLOSED；dev-latest 已删/无 Release**；F-03/F-02 OPEN；F-04 CWL；readiness 4/24；无发布；P0 不 waiver；L2。
- **D153 Man 图标=彼岸花种子**（仅品牌资产；C+3/安装器/exe/快捷方式/编辑器/Pure 未接入/未重打包；repair task-35 图标接入 TEMP ALL PASS；`lanc.exe` 图标待主线；真实 full Inno/C+4 待）。

## 4. 本轮证据与文件

- 新证据：本文件；`gl-05-html-archive-2026-12-24.md`；重跑证据 `gl-05-manual-verify-2026-12-24-ir42.json`（34/34）、`gl-05-tutorial-blocks-2026-12-24-ir42.json`（19/19）、`gl-05-fragments-2026-12-24-ir42.json`（66/19/33）、`gl-05-fragments-check-2026-12-24-ir42.json`（33/33）；独立证据 `independent-review-p20-docs-icon-r12-r20-2026-12-24.md`（P20；只读引用，不改）。
- 改：`docs/manual/{00,14,15,README}.md`、`docs/l9.5/gl-05-b6-manual-sync-r16-r19-2026-12-24.md`、`gl-07-contract-review-2026-12-22.md`（R20 CI/回填 HOLD 注）、`docs/l7/dogfood-report.md`、`gl-06-dogfood-d0-2026-12-22.md`、`parallel-docs-requests-2026-12-22.md`、`gl-05-06-07-common-01-plan-2026-12-22.md`。
- 未改：`crates/**`、`.github/**`、`scripts/**`（含 check.ps1）、`status/**`、`AGENTS.md`、`HANDOFF.md`、`设计文档/**`、`规划清单/**`、`docs/l9.6`、主线/verify/independent/repair 其他线文件、候选归档、图标资产。
- 不写：R18 同函数保证；IR-42 已修/已关闭；R20 已干净收口；GL-05/06/07 关闭；29/29；F-04 全过；C+3 release-ready/已发布；P0 waiver。
