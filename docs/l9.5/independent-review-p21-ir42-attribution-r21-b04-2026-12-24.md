# 独立评审 P21：R21/IR-42 修复与归因更正（**非 R20 回归；P20 结论撤回**）+ R20 HOLD 统一 + B04 修复 P20b + docs task-40/HTML（v25）（2026-12-24 12:5x–13:1x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-41，L2 只读）。触发：Lead “R21 IR-42 hotfix 已提交 `4c6c80c2`（门 805.9s/1795/0/6/146+QEMU 8/8）；主线分诊非 R20 回归（R5/R1）；与你 P20 的 R20 回归高置信冲突；请 P21：①核 R21 修复/测试/门/CI；②核 R5/R18/R19/R20 归因；③IR-42 关闭评估；④B04 repair task-36 `89e7dfbe`/`4c014919`；⑤docs task-40 `6abc3b72`/HTML；⑥R20 HOLD、R21 CI/回填；v24→v25”。不代签/不发布/P0 不 waiver/L2。
> **结论（P21；不代签/不发布/P0 不 waiver/L2）**：
> - **归因更正：非 R20 回归——P20 的“R20 回归高置信”撤回/更正**。独立代码链核验：**R5 `c318feaa`（B6-R5）** 引入 `vec_push` 仅入口块（`bi != 0`）登记映射；**R1 `4eec1911`（B6-R1）** 引入静态 `holder_base` 回退；二者均**早于 R18 `681d8c10`**；R18 引入字段到字段 Vec 传播并依赖该映射；R19 `94fd5592` 继承；**R20 `ff6bc1b3` diff 不触及 `vec_push`/`bi != 0`/`holder_base`/straight 逻辑**（仅 ref_bases/collect_refs/map_read_place/直接重借用/祖先别名）；R21 `4c6c80c2` 修的是**既有** `bi != 0` 门控（+straight_blocks）。→ **R20 非引入者；R18/R19/R20 均受影响（R18 起）**；R-12 是“同函数先 Vec 元素借用（越界分支→非入口直线块 bb2）+ R18 依赖”暴露的**既有 R5+R1 缺陷**。**P20 的错误**：其对照（R18 单独/拆函数/仅 v=w/R19 后/R18→R16）**未覆盖 prior-q + R18 组合**，且把 R20 diff 邻近误当因果；P21 撤回该归因。**R18/R19 同复现待构建二分确认**（P21 不构建；给方案 §1.3）；如 R19 构建意外不触发再议（代码链低风险）。
> - **R21 修复独立核验通过（针对 IR-42）**：`4c6c80c2`（直线块判定 + `vec_push` 门控；borrow 61→**63**；新测试 `same_fn_vec_borrow_then_field_vec_move` 2 允+2 拒；测试 **1795**；门 **805.9s/1795/0/6/146+QEMU 8/8**；`checks` 406/诊断码 102 不变）。**P21 用现有 R21 门构建 `lanc`（12:29:00；SHA256 `5538864A83DC94B9…`；与 verify R21 复跑同二进制）独立复跑 P20 全套 24 用例：FP 消除（K/A/B 旧 a3 Allow；P8/P9 正确拒 b3）、FN 修复（P2/P3/P4/P7/P11/J 均拒 b3）、对照全部正确（R18 单独/官方负例/拆函数/标量/仅 push 拒；C/D/E/F/H/I/M/N/O 通过）**；verify `verify-r12-ir42-r21-2026-12-24`（12:57）在 R21-4c6c80c2 上 **11/11 正确**（fp=0/fn=0；与独立矩阵一致）。R21 回归/边界合理（直线块：前驱≤1 且避开它无法到达任何 Return；循环/条件仍保守歧义）；残留风险：直线块依赖“块遍历=执行顺序”、循环/条件内 `vec_push` 仍可能 FP、R1 静态回退其它非直线块仍可能 FP——GAP-03/GL-11c 仍 OPEN，建议 R22+ 增加条件/循环 `vec_push` 探针与 active-base 校验。
> - **IR-42 仍 OPEN（未达关闭条件；不提前关闭）**：fix 已验证（R21 gate + verify 11/11 + P21 24/24），但 **R21 CI 仍 `in_progress`（run 51512273795；非 success）**、**R21 backfill 未落**、**docs R-12 仍写“R20 回归高置信/嫌疑”需更正为非 R20**、R18/R19 构建复现待确认、R20 HOLD 处置需统一；**v25：42 发现/CLOSED 24/OPEN 9（P0 4：IR-01/02/03/42；P1 1：IR-41；P2 4：IR-28/29/35/38），无新 IR**。建议关闭路径：R21 CI success + backfill（仅 ci；release 未触发；dev-latest 已删）+ docs 归因更正 + R18/R19 二分确认（或 Lead/verify 接受代码链）→ independent/Lead 关 IR-42（CLOSED_BY_REVIEW）；**R20 继续 HOLD/不 backfill/不 clean 收口**（非引入者但含既有缺陷，R21 已修；统一口径：R20 受影响/不 clean；R21 修复/回填）。
> - **B04 修复 P20b 复核：TEMP 证据满足判据（限定）；B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 不关闭**。`89e7dfbe`/`4c014919`：`[InstallDelete]`+`[UninstallDelete]` 两层清理 `unins???.exe/.dat`（仅 Inno 命名；用户文件不匹配）；`inno-interrupt-recovery-smoke.ps1` **31 ALL PASS**（inno.iss SHA `91bf341c…`；A/B/fresh/userfile；用户文件 `my-notes.txt` 保留；real PATH 未动）；**full TEMP 安装器 `feb2fe1d9360e2f7ac23acb6fb1b39e27bffe93c3c0ee65f6a1520a9e5fb1715`（91,348,943 B）A/B/fresh**：A/B 中断（unins000.dat 0B+exe 4,436,226）→重装 exit0→**单一 `unins000`（dat 122,369/exe 4,436,226；无 unins001）**、**注册表/开始菜单 target=`...\Man\unins000.exe`**→卸载 **exit0（1.8s/1.7s）→ prefix/uninsFiles/reg/menu/path 全清**；fresh 安装 exit0→单一 unins000→卸载 exit0 1.7s→全清；**F2P 基线 C3（fb79f43c…）A/B 复现旧残留（prefix+unins000.dat 0B+unins000.exe 4,452,610）**；C+3/C+2 归档未变（10/10 `98d3fd81`；9/9 `88ff6f05`）。**边界**：full-fix 为 **TEMP 全量安装器**，非 clean Win11 VM/C+4；full-fix JSON 仍为未提交 WIP（`repair-496-b04-fullfix-{A,B,fresh}` 未跟踪；md/requests 有改动未提交）→ **full-fix docs 待补**；`[InstallDelete]` 在旧卸载器正运行并发场景未测；仅匹配 `unins???` Inno 命名（用户同名文件边界）。C+3 仍含缺陷（B04 对 C+3 保持 PARTIAL）；next candidate/C+4 未定；IR-41 待 verify clean Win11/C+4 复测 + 文档归档后再评关闭。
> - **docs task-40 `6abc3b72` 复核通过（限定）+ 更正项**：HTML 当前 **316,467 B / `c3b87491f9c3124f67c7c00d6236f76ba125df7a2f86b04edde34db86ea92ca6`** 独立匹配（md 138,533 B）；旧 HTML 归档 `Man大文件\manual-html-archive-2026-12-24\` **5 份 + SHA256SUMS 全部匹配**（306,698/`10f743b9…`、307,605/`c32f8156…`、312,043/`0d46e05d…`、314,704/`90db3fa1…`、316,467/`c3b87491…`）；示例 34/34、教程 19/19、片段 33/33 用 12:26:41 R21 WIP 重跑（**临时、非验收**；现存 12:29 R21 门构建/11:53 R20 数据仍按各自时点）；GL-05/06/07 未关闭；无 overclaim 实质命中；**R-12/IR-42 归因仍写“R20 回归高置信/嫌疑”→ 必须更正为“非 R20 回归；R5+R1 既有；R18 起；R21 修复”**（P20 同错）；R20 不写入 R18 保证（保持）；旧 HTML 归档已补。
> - **R20/R21/状态**：**R20 HOLD**——CI run `51507322840` 实测 success，但含 IR-42（既有缺陷）→ 不 clean 收口/不 backfill（维持 D159/D160）；**R21 CI 待回填**（run 51512273795 in_progress；backfill 待）；R21 门过；R22 待续；B04 PARTIAL；IR-41 P1 OPEN；IR-42 OPEN；v25 42/CLOSED 24/OPEN 9；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；IR-39/40 CLOSED；dev-latest 已删/无 Release（API `[]`/`[]`）；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成；`073e6545` D162；AGENTS/HANDOFF/manifest 需按 P21 统一归因/IR-42/B04。

## 1. 归因核验（重点；P20 → P21 更正）

### 1.1 代码链（独立核验）
| 项 | 证据 | 结论 |
|---|---|---|
| **R5 门控** | `git log -S 'if bi != 0'` → **`c318feaa`（B6-R5/40）**；R21 diff 上下文原行 `if bi != 0 { vec_ambig }` | 非入口块 `vec_push` 只标歧义，**自 B6-R5 起**（12-23 晚） |
| **R1 回退** | `git log -S 'holder_base'` 最早 **`4eec1911`（B6-R1/40）**；R21 文档 §2；创建期缺映射回退静态 `holder_base[sa]`（旧 a3） | **自 B6-R1 起**（12-23 晚）；非 R20 |
| **R18 依赖** | `681d8c10`（12-24 上午）字段到字段 Vec 传播（`vec_next/vec_ambig/field_base/field_list/holder_base`）依赖 `vec_push` 映射；`94fd5592`（R19）继承；`ff6bc1b3`（R20）diff 仅 ref_bases/collect_refs/map_read_place/直接重借用/祖先别名，**不触及 vec_push/bi/holder_base/straight**（diff grep 0 命中） | R18 起受影响；R19/R20 继承；**R20 非引入者** |
| **R21 修复** | `4c6c80c2`：`straight_blocks` 判定（非入口块、避开它到不了 Return、前驱≤1）+ `if bi != 0 && !straight_blocks.contains(&bi)`；新测试 2 允+2 拒 | 修既有门控；不依赖 R20 改动 |
| **触发器** | `q=&mut *v[0]` 越界检查：bb0 switch 越界 → bb1 panic / bb2 直线延续（承载后续 R18 语句）；bb2 的 `vec_push(sa.v/sb.v)` 在 R5 门控下丢映射 → R18 映射传播缺失 → q3 回退 R1 静态 `holder_base[sa]`=旧 a3 → **旧 a3 悬空冲突（FP）+ 新 b3 无事实（FN）** | 解释 P20 全部观测（K/A/B FP；P2/P4/P7/P11 FN；P8/P9 先拒 a3）；**同函数 prior-q 是 R18 依赖的既有缺陷暴露** |

### 1.2 对 P20 的更正
- P20 写“**R20 回归高置信**”的依据是：docs 对照（R18 单独/拆函数/仅 v=w/R19 后/R18→R16 不触发）+ 现有 R20 门构建触发 + R20 diff 触及借用跟踪。**该依据不充分**：对照集**均未包含 prior-q + R18 组合**（即 R-12 真正触发条件）；R19 后对照是 R18 正例（无 prior-q）；R20 diff 邻近被误当因果。**P21 撤回“R20 回归”**；正式归因：**非 R20 回归；R5（`c318feaa`）+ R1（`4eec1911`）既有 + R18 依赖触发；R18/R19/R20 均受影响；R21 修复**。**R-12/IR-42 的 P0 定级不变**（unsound FN 仍成立）。
- 记录一致性：**P20 报告/状态 v24 的“R20 回归高置信”由 P21/v25 更正**（保留历史说明，不覆盖事实）；**docs task-40 `6abc3b72`（`gl-05-r18-ir42-correction`、sync、requests、plan、19 D159/D161 等）仍写“R20 回归高置信/嫌疑”→ 需 docs 下一轮更正为非 R20**；AGENTS/HANDOFF/manifest 同步统一（Lead）；**不得让矛盾表述留在正式记录**。

### 1.3 R18/R19 同复现确认方案（P21 不构建；建议主线/verify 执行）
1. `git worktree add <tmp>/r19 94fd5592`；`cargo build -p lanc`（或主线既有构建方式）→ 用该 `lanc.exe` 跑 `scripts/verify-r12-ir42-repro.ps1`（11 用例）或 `%TEMP%\ir_r12` 矩阵：
   - 期望（若代码链成立）：**K/B（旧 a3）Allow 期望→实际 Reject（FP）**；**P2/P4/P7/P11（新 b3）Reject 期望→实际 Allow（FN，unsound）**；R18 单独/拆函数/官方负例/仅 v=w/R18→R16 对照正确。
2. 同法 R18 `681d8c10`；可选 R16 `688ca501`（R16 无字段到字段 Vec 依赖→应不触发 R-12；但 R16 自身测试通过）。
3. R20 `ff6bc1b3` 已由 P20 矩阵（11:53 门构建）与 R21（verify 11/11 + P21 24/24）覆盖；R21 `4c6c80c2` 已由 verify 11/11 + P21 24/24 验证。
4. 若 R19 复现 → 归因闭环；若 R19 不复现 → 重新评估 R20 引入（低概率，届时以二分定位；P21 结论随之更新）。
- 备注：R18/R19 旧二进制未保留，P21 不构建（L2）；R20 二进制已被 R21 覆盖；现有 `lanc` 12:29:00 = R21 门构建（SHA `5538864A83DC94B9…`）。

## 2. R21 修复/测试/门/CI 复核

- **代码**：`check.rs` +47：`straight_blocks`（preds + 避开 b 的 Return 可达性；非入口、避开 b 无法到达 Return、pred≤1）+ `vec_push` 门控；`check_write_place` 一处 `existing` 绑定等价重构。逻辑上：直线块在所有正常 Return 路径上必经且单前驱→执行恰好一次，登记 `vec_push` 映射安全；条件/循环/多前驱仍歧义（保守）。
- **测试**：`same_fn_vec_borrow_then_field_vec_move`（R16→R18、纯 Vec 借用→R18；2 允+2 拒）；`borrow_soundness` **63/63**；总测试 **1795**（1799/6/1793/+2 rerun）；R16–R20 既有与探针保持；门 **805.9s/1795/0/6/146+QEMU 8/8**（12:35:12–12:48:38）；`checks` 406/诊断码 102 不变；clippy 通过（主线记录）。
- **独立复跑（P21；现有 R21 门构建 `lanc` 12:29:00；SHA `5538864A83DC94B9…`）**：24 用例矩阵（§3）——**FP 0、FN 0、对照 0 误**；与 verify `verify-r12-ir42-r21`（R21-4c6c80c2；11/11；fp=0/fn=0；12:57）一致。
- **CI**：R21 run `51512273795`（`4c6c80c2`）**in_progress**（P21 查询 13:0x；未 success）；R21 backfill 未落；后续 `4c014919`/`073e6545` CI 亦 in_progress；**R21 CI 待回填**。
- **残留/边界**：①`straight_blocks` 依赖“块遍历顺序=执行顺序”的 lowering 约定（R21 文档自述；直线链成立；乱序块需复核）；②循环/条件内 `vec_push` 仍 `vec_ambig`→R18 类场景可能仍 FP（未测；建议 R22+ 探针）；③R1 静态 `holder_base` 回退在其它非直线块缺失场景仍可能 FP（建议 active-base 校验/后续）；④未逐一覆盖：嵌套/字段链 prior-q、`vec_push` 后多轮组合、并发/多函数逃逸等；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不宣称 GAP-03 关闭。
- **结论**：R21 对 IR-42 的修复**充分且独立可复现**；回归/双向测试充分；门过；CI 待回填；建议 R22+ 补条件/循环探针（不阻塞 IR-42 修复结论）。

## 3. P21 独立复跑矩阵（R21 `lanc` 12:29:00；SHA `5538864A83DC94B9…`）
| 用例 | P20（R20 11:53） | **P21（R21 12:29）** | 判定 |
|---|---|---|---|
| K 旧 a3（prior q） | exit1 FP | **exit0 Allow** | FP 消除 ✓ |
| A/G 旧 a3（q 有/无写） | exit1 FP | **exit0** | ✓ |
| B 旧 a3（R16→R18） | exit1 FP | **exit0** | ✓ |
| P2/P3/P4/P7/P11/J 新 b3（FN） | **exit0 漏报** | **exit1 `无法写入 b3`** | FN 修复 ✓ |
| P8/P9 旧+新并存 | exit1（先拒 a3） | **exit1（拒 b3）** | ✓ |
| P6/L/官方负例 R18 单独 | exit1 | exit1 | ✓ |
| P10 拆函数负例 | exit1 | exit1 | ✓ |
| P1 仅 push / P5 标量负例 | exit1 | exit1 | ✓ |
| C/D/E/F/H/I/M/N/O 对照 | 通过 | 通过 | ✓ |
- 与 verify 11 用例（P2/P4/P7/P11 Reject；K/B Allow；P6/P10 Reject；C/E/F Allow）**完全一致**。

## 4. B04 修复（repair task-36）P20b 复核

- **提交**：`89e7dfbe`（inno.iss `[InstallDelete]`+`[UninstallDelete]` 各加 `unins???.exe`/`.dat`；`inno-interrupt-recovery-smoke.ps1` 368 行）+ `4c014919`（smoke 证据/基线 A/B/md/请求/索引）；**未改 C+3/归档/crates/package/图标**。
- **修复逻辑**：重装/升级/恢复先删旧/陈旧 Inno 卸载器对 → Setup 重建当前 `unins000`（消除双卸载器）；`[UninstallDelete]` 在 `dirifempty {app}` 前兜底清陈旧对（旧版安装/共存态）；仅匹配 `unins???` 三字符 Inno 命名；用户文件（`my-notes.txt`）与真实 PATH 不受影响。
- **证据（P21 独立核对）**：
  - **smoke 31 ALL PASS**（inno.iss SHA `91bf341c…`；A/B/fresh/userfile；`case_userfile` 用户文件保留；real PATH 未动；F2P 基线 C3 A/B 残留复现；inno-smoke/upgrade TEMP ALL PASS）；
  - **full TEMP `ManLang-Setup-FullFix-0.1.0-x64.exe`**（91,348,943 B；SHA `feb2fe1d…`）A/B/fresh：
    - A：中断（unins000.dat 0B+exe 4,436,226；manifest 无）→重装 exit0→**单 unins000（dat 122,369/exe 4,436,226）**、regTarget=menuTarget=`...\Man\unins000.exe`→卸载 exit0（1.8s）→**residual：prefix=false/uninsFiles=[]/reg=[]/menu=[]/pathMan=[]**；
    - B：同（menu target）；卸载 exit0（1.7s）→全清；
    - fresh：安装 exit0→单 unins000→卸载 exit0（1.7s）→全清；
    - 基线 C3 `fb79f43c…` A/B（F2P）：卸载 exit0 后 prefix=true、unins000.dat 0B+exe 4,452,610 残留 → 复现旧缺陷。
- **P20b 判据**：**修复后重装单一 unins000 ✓；注册表/开始菜单 target=该卸载器 ✓；卸载 exit0 后 prefix/unins/menu/reg/path 全清 ✓；fresh clean ✓；无双卸载器/无残留** → **TEMP 证据满足**。
- **边界/未达**：①full-fix 为 **TEMP 全量安装器**，非 clean Win11 VM/C+4 真 full；②**full-fix 三份 JSON（A/B/fresh）仍为未跟踪 WIP**，`repair-496` md/requests/索引有未提交改动 → **full-fix docs 待补/提交**；③`[InstallDelete]` 与旧卸载器并发运行未测；④仅 `unins???` 命名（用户同名文件理论边界）；⑤C+3 仍含缺陷（B04 对 C+3 PARTIAL）；C+4/下一候选未定；⑥verify/independent clean Win11 + full-fix 安装器复测未做 → **P21b**。
- **结论**：**fix 源 + TEMP 证据充分（P20b 判据满足）**；**B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 不提前关闭**；建议 repair 提交 full-fix docs（三 JSON+md/请求）、verify 用 full-fix 安装器在 clean Win11 复测 + 下一候选/ C+4 决策后再评估 IR-41 关闭；C+3 不动、不发布。

## 5. docs task-40 `6abc3b72` / HTML 增量

- **HTML**：当前桌面 `Man语言-零基础教程.html` **316,467 B / `c3b87491f9c3124f67c7c00d6236f76ba125df7a2f86b04edde34db86ea92ca6`**（独立匹配；md 138,533 B@12:27:54）；**增量复评通过（限定；不关闭 GL-05/IR-13 旧覆盖）**。
- **旧 HTML 归档（P20 建议已落）**：`Man大文件\manual-html-archive-2026-12-24\` 5 份 HTML + README + SHA256SUMS；P21 独立核对 SHA256SUMS 与文件：306,698/`10f743b9…`、307,605/`c32f8156…`、312,043/`0d46e05d…`、314,704/`90db3fa1…`、316,467/`c3b87491…` **全部匹配**；归档完整。
- **计数**：示例 34/34（`gl-05-manual-verify-2026-12-24-ir42.json`；lanc 12:26:41 R21 WIP；git_head 708fd708）；教程 19/19；片段 33/33；GL-06 18/91/5355 未完成；GL-07 0 fail/2 warn（R-03/binary_stale）+BI 0 fail/1 warn（R-11）；**GL-05/06/07 不关闭**；无 overclaim 实质命中（不写修复完成/不关 IR-42/不写 R18 同函数保证）；**R21 WIP 12:26:41 数据仅临时，不作修复验收**（R21 验收以 P21 12:29 门构建/verify 11/11 为准）。
- **必须更正**：`gl-05-r18-ir42-correction`、sync、requests、plan、19 D159/D161 仍写 **“R20 回归高置信/嫌疑”**；P21 归因为**非 R20** → **docs 下一轮（task-41/Lead）更正**为“非 R20 回归；R5+R1 既有；R18 起；R18/R19/R20 受影响；R21 修复”；同步 R21 修复/CI 待回填/IR-42 OPEN；P20 报告同错由 P21/v25 更正。
- **docs 范围**：任务 40 仅 docs；无核心/CI/状态；不发布；不代签关闭。

## 6. R20 HOLD / R21 CI / 状态与计数

- **R20 HOLD（统一口径）**：R20 `ff6bc1b3` 门 976.5s/1794；CI run `51507322840` 实测 **success**（仅 ci）；但 R20 含既有 IR-42 缺陷（非引入者）→ **不 clean 收口/不 backfill**（维持 D159/D160）；修复随 R21；不得把 R20 记为 clean。
- **R21**：`4c6c80c2`；门 805.9s/1795/0/6/146+QEMU 8/8；**CI in_progress（run 51512273795）**、backfill 待；R22 待续；B6 不入 C+3；H3 非性能；仅 core writer；release 未触发；dev-latest 已删。
- **IR/计数（v25）**：**IR-42 仍 OPEN**（fix 验证通过，但 CI/backfill/docs 更正/R18-R19 确认未齐）；**IR-41 P1 OPEN**（B04 fix TEMP 证据；full-fix docs/clean Win11 待）；**IR-39/40 CLOSED**；**42 发现；CLOSED 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 9（P0 4：IR-01/02/03/42；P1 1：IR-41；P2 4：IR-28/29/35/38）**；无新 IR；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
- **关闭评估**：IR-42 建议在（i）R21 CI success + backfill、（ii）docs 归因更正、（iii）R18/R19 构建复现或 Lead/verify 接受代码链后由 independent/Lead 关（CLOSED_BY_REVIEW）；若其中任一未达 → 保持 OPEN；P21 不提前关。B04/IR-41：待 full-fix docs + clean Win11/full-fix 复测 + C+4 决策 → P21b。
- **需 Lead 同步**：manifest `open_ir`（IR-42 归因更正、IR-42 仍 OPEN；IR-41 P1 OPEN；B04 PARTIAL/P20b 证据；R21 CI/R20 HOLD）；`ir42` 字段（非 R20；R5 `c318feaa`+R1 `4eec1911`；R18 依赖；R21 修复；CI 待；docs 更正）；`independent_commit`=P21；19 **D163**（归因统一/P20 更正）；AGENTS/HANDOFF（R-12 归因非 R20；R21 修复/CI；R20 HOLD；B04 P20b；IR-42/IR-41 OPEN）；docs task-41/下一轮更正 R-12 归因（非 R20）、full-fix docs；verify R21 复跑已 11/11（需归档/引用）+ clean Win11/B04；repair full-fix docs/提交；R20 不 backfill；R21 CI/回填；R22+；F-04 不动；发布冻结；无发布；P0 不 waiver；L2。

## 7. 已核/待核/证据

- **已核**：R21 代码/测试/门/CI 状态；归因代码链（R5 `c318feaa`、R1 `4eec1911`、R18 `681d8c10`、R19 `94fd5592`、R20 `ff6bc1b3` diff 不触及、R21 `4c6c80c2`）；P21 独立 24 用例（R21 12:29 构建）；verify 11/11（R21-4c6c80c2）；B04 fix diff/smoke 31/full-fix A/B/fresh/基线 F2P/边界；docs task-40 HTML/归档/计数/R-12 措辞；R20 HOLD/R21 CI/回填；C+3/C+2；API `[]`/`[]`。
- **待核（P21b/后续）**：IR-42 关闭条件（R21 CI success+backfill；docs 归因更正；R18/R19 构建复现）；B04 full-fix docs 提交 + verify/independent clean Win11/full-fix 复测 + C+4；R21 CI/回填；R22+；条件/循环 `vec_push` 探针；IR-28/29/35/38；F-03/F-02；docs task-41；P0 GAP-25/GL-11。
- **证据**：R21 `4c6c80c2`/`ir-42-r12-straight-block-vecpush-2026-12-24.md`；P21 矩阵 `%TEMP%\ir_r12`（24 用例）；verify `verify-r12-ir42-r21-2026-12-24.{json,raw.txt}`（11/11；lanc 12:29 sha 5538864A…）；CI run 51512273795（in_progress）、51507322840（R20 success/HOLD）；B04 `89e7dfbe`/`4c014919`、`docs/l6/repair-496-*`、`inno-interrupt-recovery-smoke.ps1`、full-fix `{A,B,fresh}`（未跟踪 WIP）；docs `6abc3b72`、HTML 316,467/`c3b87491…`、归档 SHA256SUMS；C+3 10/10 `98d3fd81`、C+2 9/9 `88ff6f05`；`073e6545` D162；F-04 07:32 未动。
- **范围**：只读；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未构建/未跑 cargo/check/QEMU/VM（仅只读现有 lanc `--check` + `%TEMP%` 复现）；未抢/未释锁（锁 absent）；仅写 independent-review-*。

## 8. 签署与限制

- 本意见为独立评审 L2 只读复核（P21；task-41）：**归因更正：非 R20 回归；R5 `c318feaa`+R1 `4eec1911` 既有、R18 起；R20 非引入者；P20 “R20 回归高置信”撤回**；**R21 修复独立验证通过**（P21 24/24；verify 11/11；门 805.9s/1795）；**IR-42 仍 OPEN**（缺口：R21 CI in_progress/backfill、docs 归因更正、R18/R19 复现），**无新 IR**；**B04 修复 TEMP 证据满足 P20b 判据**（单一 unins000、target、零残留、fresh、31 ALL PASS、F2P），**B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 不关闭**（full-fix docs/clean Win11/C+4 待）；**docs task-40/HTML 316,467/`c3b87491…`/归档 5 份匹配、34/34、19/19、33/33、GL-05/06/07 未关闭；R-12 归因需 docs 更正**；**v25：42 发现；CLOSED_BY_REVIEW 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 9（P0 4：IR-01/02/03/42；P1 1：IR-41；P2 4：IR-28/29/35/38）**；R20 HOLD/不 backfill；R21 CI 待；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成。
- 仅写 `docs/l9.5/independent-review-*`。
