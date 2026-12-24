# 独立评审 P26：R28/IR-47 [P0] 元素/引用槽赋值 + 条件引用字段直接 `&mut` 复核；IR-47 → CLOSED_BY_REVIEW；R28 clean / 暂停；v36（2026-12-24 21:2x–21:5x）

> 角色：独立评审 AI `independent-review`（task-68；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：R28 `110b9d2b`（新 P0 IR-47：元素/引用槽赋值 `sv.v[0]=&mut x`/`sc.a[0]=`/`sv.v[0]=r` + 条件引用字段直接 `&mut` → R27 代码 FN/FP）；Lead D187 `5fccdcb0` 登记 **IR-47 [P0] OPEN**（v35 47/CLOSED 30/OPEN 8；P0 4：IR-01/02/03/47）；门 834.9s/1802；CI `51592276033` success；回填 `2876e8a7`；**pause `87bd1e6b`（用户：本轮结束后暂停；B6-R28 clean 收口后暂停；R29–R40 未启动；恢复需用户明确指令）**；Lead 请独立复核，若通过 P26 直接关闭 IR-47 → v36。
> **结论（P26；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；CI `51592276033` success 4 job；回填 `2876e8a7`）**：R27 基线 **FN 8 例**（R1 写 x；Q4b 写 x、写 else y；R2b 写 x；R3b 写 else y；R5b/R6 写 x；Q5b 写 else y；另 Q4b else y 为独立补测）→ R28 全部拒；**Rust 1.100.1 对应 8/8 E0506**；R1 旧 z（R27 拒→R28 允）与 Q5b 旧 z/条件元素旧值（R27/R28 均拒）见 §1.3 更正；R23–R27 回归（C1–C3/L1、A1–A4/B1、R24/R25 探针、R26 N5/K、R27 M 探针）保留；R-12 11/11；R28 范围仅 `check.rs`+`borrow_soundness.rs`；borrow 69→**70**；总 1801→**1802**；checks 406；测试 `element_ref_slot_and_ref_field_conditional` 实际 **7 拒+3 允（10 例，与报告一致）**；门 **834.9s/1802/0/6/146+QEMU 8/8+TOTAL 34/0**；CI **`51592276033` success（4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 ci；release 未触发）**；回填 `2876e8a7`（docs-only）；不碰 C+4/C+3/C+2/优化/候选树/归档；**R28 clean 收口**；**暂停（`87bd1e6b`；R29–R40 未启动；B6 28/40；余 12 轮；恢复需用户明确指令）**。
> - **R28 报告/行为更正（非阻断；不新开 IR；历史保留）**：① **R1 旧 z**：测试 `r28_straight_vec_elem_old_z_allowed` 在 q 活跃时写 z；实测 **R27=拒、R28=允、Rust（带 q）=E0506 拒**（不带 q 时 Rust/R27/R28 均允）；R28 报告“旧 z 允（rustc 允）”只在**无 q** 成立；带 q 时 Rust 保守拒，R27 拒与 rustc 一致，**不能以 rustc 证明 R27 旧 z 为 FP**；R28 允许旧 z 语义上安全（槽替换结束旧借用），但**与 rustc 带 q 行为不一致**（宽松方向；记录为保守/语义差异，非新 FN；若未来要求严格对齐 rustc 可复议）；② **Q5b 旧 z**：R27/R28/Rust 均拒（对齐）；**条件元素旧 z**：R27/R28/Rust 均拒（对齐）；R28 报告称“保守”，但 Rust 亦拒，非 FP；③ **Q4b 写 else y（q 活跃）** 不在 R28 测试内；独立补测 R27=exit0（FN）→ R28=exit1 拒（Rust E0506）→ 修复行为成立；报告 §3“Q4b 写 x/y”行为由测试（x）+补测（y）确认；④ R28 测试计数 **7 拒+3 允** 准确（与 R25/R27 误计不同）。
> - **v36**：**47 发现；CLOSED_BY_REVIEW 31；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 总 9（6 闭：IR-31/42/43/45/46/**47**；3 开：IR-01/02/03）；P1 12；P2 26（17/2/3/4）；校验 31+1+4+4+7=47；29FI 28/1；readiness 4/24；C+4 独立 4/24；R28 clean 收口（B6-R28/40；R28/40）；**暂停**（用户；R29–R40 未启动；余 12 轮；恢复需用户明确指令）；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45/46/47 CLOSED；无 Release/dev-latest；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
> - **D185/D186（白帽可选组件，仅记录不代签）**：D185 白帽/安全工具并入 Pure 统一系统可选组件（默认不装、安装可选、不做独立白帽 OS）；**D186 用户选 A：不列入 1.0/BOMB、不阻塞**；BOMB/1.0 全清单不变；白帽工具待 Pure 系统开发（Gate-S 及之后）再写；当前未设计/未实施/不排期；未来扫描/渗透/CTF/逆向应做，仅不做 DDoS/CC/DoS；合法授权/隔离/合规；不代签、不宣称已实现。**D183/D184**：Pure 不永久移除、保留 1.0/BOMB、慢速开发；当前主攻语言+编辑器。**D179/D180/GAP-35**：范围=语言+编辑器；更新=先卸载再安装；GAP-35 OPEN；未实现/未验收。
> - **D187/v35 + v36 + 暂停**：D187 `5fccdcb0` 登记 IR-47 [P0] OPEN（v35 47/OPEN 8；P0 4）；P26 关闭 → **v36**；当前 manifest `open_ir` 在 P26 时点仍 v35 → **Lead 请落 v36**（open_ir v36：47/CLOSED 31/OPEN 7；P0 3；P2 4；P1 0；ir47 CLOSED；`independent_commit`=P26；R28 clean/CI/回填 `2876e8a7`；暂停 `87bd1e6b`；R29–R40 未启动；D185/D186 记录；D179/D180/GAP-35；C+4 冻结/D178；verify task-69）；docs task-67 待；repair task-62 待；R28 clean；暂停；恢复需用户；task-68 收尾。

## 1. R28 独立复核（R27 基线 vs R28）

### 1.1 构建/探针
| 构建 | 来源/时间 | SHA256 前缀 | 用途 |
|---|---|---|---|
| R27 基线 | worktree `a45b1880`；`%TEMP%\ir-p25-r27-target`；20:48:39 | `6C9D8336…` | 基线 FN/FP |
| R28 临时构建 | worktree `110b9d2b`；`%TEMP%\ir-p26-r28-target`；21:26:48 | `73A21E14…` | R28 复核 |
| R28 门构建 | 主树门 20:58:35–21:12:30（报告 R-12 sha `F1A44A1D…`） | `F1A44A1D…`（报告） | 门/报告对照 |
- 探针：R28 门测试目录 `%TEMP%\lanc-borrow-soundness-29172`（10 个 `r28_*`）；R27 `%TEMP%\lanc-borrow-soundness-36012`（22 个 `r27_*`）；R23 `scripts\verify-ir43-cases\`；R24/R25/R26 探针；R-12 脚本；独立补测 Q4b else y、R1 旧 z 无 q、Q5b 旧 z、条件元素旧 z。

### 1.2 结果
| 用例 | 场景 | R27 | R28 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| R1 | 直写 Vec 元素 `sv.v[0]=&mut x`；写 x | exit 0（FN） | **exit 1 拒** | **E0506** | R27 FN；R28 修 |
| Q4b x | 条件 Vec 元素写 x | exit 0（FN） | **exit 1 拒** | **E0506** | 修 |
| Q4b y | 条件 Vec 元素写 else y（**补测；不在测试内**） | exit 0（FN） | **exit 1 拒** | **E0506** | 修 |
| R2b | 直写数组元素 `sc.a[0]=&mut x`；写 x | exit 0（FN） | **exit 1 拒** | **E0506** | 修 |
| R3b | 条件数组元素写 else y | exit 0（FN） | **exit 1 拒** | **E0506** | 修 |
| R5b | 元素槽 `sv.v[0]=r`（直写）；写 x | exit 0（FN） | **exit 1 拒** | **E0506** | 修 |
| R6 | 元素槽 `sv.v[0]=r`（条件）；写 x | exit 0（FN） | **exit 1 拒** | **E0506** | 修 |
| Q5b | 条件引用字段 `w.r=&mut x/y`；写 else y | exit 0（FN） | **exit 1 拒** | **E0506** | 修 |
| Q4b q only / q 死后 | 仅 `*q`、q 死后写 x/y/z | 允 | **允** | 允 | 符合 |
| R1 旧 z（带 q） | 写旧 z；q 活跃 | 拒 | **允** | **E0506（带 q）；无 q 时允** | 语义安全/宽松方向；非 rustc 严格对齐；见 §1.3 |
| Q5b 旧 z | 写旧 z | 拒 | **拒** | E0506 | 对齐（非 FP） |
| 条件元素旧 z | 写旧 z | 拒 | **拒** | E0506 | 对齐（非 FP） |
| R23 回归 | C1–C3/L1、A1–A4/B1 | 期望 | **C1–C3/L1=1；A1/A2/A3/B1=0；A4=1** | — | 无回归 |
| R24/R25 回归 | `r24_*` 11、`r25_*` | 期望 | **一致** | — | 无回归 |
| R26 回归 | N5/N5a/N5b/N5c | 拒 | **1/1/1/1** | — | 无回归 |
| R27 回归 | M0/M1/M1b/M2/M3、M0b、q only/q dead、M1c、q-live、读链探针 | 期望 | **与 R27 完全一致** | — | 无回归 |
| R-12 | 11 用例 | 11/11 | **11/11** | — | 无回归 |
- **R28 测试函数** `element_ref_slot_and_ref_field_conditional` 实际 **7 拒+3 允（10 例）**（报告正确）：拒=`r28_straight_vec_elem_write_x`、`r28_cond_vec_elem_write_x`、`r28_straight_array_elem_write_x`、`r28_cond_array_elem_else_write_y`、`r28_straight_elem_refvar_write_x`、`r28_cond_elem_refvar_write_x`、`r28_cond_ref_field_else_write_y`；允=`r28_straight_vec_elem_old_z_allowed`、`r28_cond_vec_elem_q_only_allowed`、`r28_cond_vec_elem_q_dead_writes_allowed`；**Q4b else y 不在测试内**（补测已证 R27=0→R28=1）；**R1 旧 z 测试为带 q 版本**（见 §1.3）。
- R28 边界（报告/独立）：嵌套字段元素（`o.i.v[0]`）、`*sv.v[0]` 复合目标、枚举/RHS 数组嵌套、3+ 分支、循环内元素赋值未穷举；动态下标目标走 `(root,prefix)` 较粗；条件元素/引用字段旧值写拒（与 rustc 一致）；R1 静态回退其它非直线块仍可能 FP；**GAP-03/GL-11c/GAP-07/25 OPEN**；R20 HOLD；不宣称全部元素/引用赋值/GAP-03 关闭。

### 1.3 更正/观察（非阻断；不新开 IR）
- **R1 旧 z**：`sv.v[0]=&mut x` 后带 q 写旧 z；R27=拒、R28=允；**Rust 带 q E0506 拒**（去掉 q 后 Rust/R27/R28 均允）。R28 报告“R1 旧 z 允（rustc 允）”只在无 q 成立；带 q 时 rustc 保守拒，R27 与 rustc 一致，不能据此断言 R27 旧 z 为 FP。R28 允许旧 z 语义安全（槽替换结束旧借用），但与 rustc 带 q 行为不一致（宽松方向）；记录为**保守/语义差异**，非新 FN；若未来要求严格 rustc 对齐可复议。
- **Q5b 旧 z / 条件元素旧 z**：R27/R28 均拒；Rust E0506 均拒 → 对齐；R28 报告“保守”但 Rust 亦拒，非 FP。
- **Q4b else y（q 活跃）**：独立补测 R27=0→R28=1（E-BORROW-CONFLICT y；Rust E0506）→ 修复成立；报告 §3“Q4b 写 x/y”由测试 x + 补测 y 确认。
- R28 报告历史保留；P26/D187/docs 记录更正；**IR-47 的 P0 核心 FN（写新 x/y）成立且 R28 修复有效**；R1 旧 z 宽松差异不改变关闭结论（安全方向；无新 IR）；R28 测试计数 7+3 准确。

## 2. R28 范围/门/CI/回填/暂停

| 项 | 核验 | 判定 |
|---|---|---|
| 提交 | `110b9d2b`（B6-R28/40）；`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`（+1 测试）；无其它 crates/Cargo/check.ps1/ci.yml；无 C+4/C+3/C+2/优化/候选树 | ✓ |
| 测试 | 新增 `element_ref_slot_and_ref_field_conditional`（实际 7 拒+3 允）；borrow 69→**70**；总 1801→**1802**；checks 406；bins 129；diagnostics 102；evidence OK（129/1806/6/1800/1802）；clippy 通过；回归组通过 | ✓ |
| 门 | **20:58:35–21:12:30**（834.9s；exit0；1802/0/6/146；QEMU 8/8；TOTAL 34/0；GATE PASSED；evidence OK；docs Step PASS；孤儿 0）；窗口 `95871809` | ✓ |
| CI/回填 | run **`51592276033` success**（4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 ci；release 未触发）；回填 **`2876e8a7`**（docs-only；无 crates/C+4/C+3/C+2） | ✓ |
| 暂停 | `87bd1e6b`：用户“本轮结束后先暂停”；**B6-R28 clean 收口后暂停**；**R29–R40 未启动**（B6 28/40；余 12 轮）；恢复需用户明确指令；无 `lanc/cargo/rustc` 进程；锁已释放；R28 探针已删 | ✓ |
| 边界 | 保守/语义差异如实；未穷举；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称 Gate-L/1.0 | ✓ |

## 3. IR-47 关闭 / C+4 / D179–D187 / 暂停 / v36

- **IR-47 族判定**：**P0 unsound FN 成立**（R27 代码：R1 x、Q4b x/y、R2b、R3b、R5b/R6、Q5b y 均 exit0；Rust E0506）；**R28 修复有效**（8/8 拒；R23–R27 回归；R-12；allow 对照）；**IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；CI `51592276033`；回填 `2876e8a7`）**；R1 旧 z 宽松差异/Q5b 旧 z/条件元素旧 z 见 §1.3；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称 GAP-03 关闭。
- **C+4（D178）**：pinned `7539ff37`/archive `candidate-c4-7539ff37` 未变；含旧 IR-43/IR-45/IR-46/IR-47（R22 代码）；**R23–R28 不进 C+4**；**C+4 冻结留档（不验收/不重打/不发布/final DEFERRED/暂不做 C+5）**；下一内部候选等 B6 40/40 或 Gate-L；C+3/C+2 不动；无 Release/dev-latest；不代签。
- **D185/D186（仅记录不代签）**：D185 白帽/安全工具并入 Pure 统一系统可选组件（默认不装、安装可选、不做独立白帽 OS）；**D186 用户选 A：不列入 1.0/BOMB、不阻塞**；BOMB/1.0 全清单不变；白帽工具待 Pure 系统开发（Gate-S 及之后）再写；当前未设计/未实施/不排期；扫描/渗透/CTF/逆向未来应做，仅不做 DDoS/CC/DoS；合法授权/隔离/合规；不代签、不宣称已实现。
- **D183/D184**：Pure 不永久移除、保留 1.0/BOMB、慢速开发（低优先级；Gate-L→Gate-E→Gate-S 不变）；当前主攻语言+编辑器。**D179/D180/GAP-35**：范围=语言+编辑器；更新=先卸载再安装；GAP-35 OPEN；未实现/未验收；不代签。
- **D187/v35 + v36 + 暂停**：D187 `5fccdcb0` 登记 IR-47 OPEN（v35 47/OPEN 8）；P26 关闭 → **v36**；当前 manifest open_ir 仍 v35 → **Lead 请落 v36**（47/CLOSED 31/OPEN 7；P0 3；P2 4；P1 0；ir47 CLOSED；`independent_commit`=P26；R28 clean/CI/回填 `2876e8a7`；暂停 `87bd1e6b`；R29–R40 未启动；D185/D186 记录；D179/D180/GAP-35；C+4 冻结/D178；verify task-69）；docs task-67 待；repair task-62 待；**暂停**（恢复需用户明确指令）；R20 HOLD；R29–R40 未启动。
- **verify task-69**：R28/IR-47 复核进行中/待最终；与 P26 对齐；不代签、不关闭 IR-47（P26 独立复核关闭）；docs 下轮同步 R28/IR-47/D185/D186。
- **待 Lead**：v36 同步；docs 下轮同步；暂停口径（AGENTS/19/manifest/HANDOFF 暂停；R29–R40 未启动；恢复需用户）；repair task-62（D180/GAP-35）；verify task-69；无发布/P0/L2；task-68 收尾。

## 4. v36 校验

- **47 发现**：`CLOSED_BY_REVIEW` **31**（P0 6：IR-31/42/43/45/46/**47**；P1 8：IR-05/07/15/20/26/32/36/41；P2 17：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39/44）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 7**（**P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；**P1 0**）。
- 校验：31+1+4+4+7=47；P0 9（6 闭/3 开）；P1 12（8/2/1/1/0）；P2 26（17/2/3/4）。
- 29FI **28/1**；readiness c3 **4/24**；C+4 独立 **4/24**；R28 clean 收口；**暂停**（R29–R40 未启动；余 12 轮；恢复需用户）；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45/46/47 CLOSED；dev-latest 已删/无 Release（releases=[]/tags=[]）；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 5. 签署与限制

- 本意见为独立评审 L2 只读复核（P26；task-68）：**IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；CI `51592276033` success 4 job；回填 `2876e8a7`）**；独立复核：R27 基线 FN 8 例（R1 x、Q4b x/y、R2b、R3b、R5b/R6、Q5b y）→ R28 拒；Rust 8/8 E0506；Q4b q only/q 死后允；R23–R27 回归/R-12 11/11；R28 测试 7 拒+3 允（准确）；Q4b else y 补测；R1 旧 z：R27 拒/R28 允/Rust 带 q 拒（无 q 允）→ 语义安全/宽松差异，非 rustc 对齐；Q5b/条件元素旧 z：R27/R28/Rust 均拒（对齐；非 FP）；报告历史保留、P26/D187/docs 更正；R28 范围仅 `check.rs`+`borrow_soundness.rs`；borrow 70/总 1802/checks 406；不碰 C+4/C+3/C+2/优化；**C+4（D178）冻结留档/暂不做 C+5/不验收/不重打/不发布/final DEFERRED；含旧 IR-43/IR-45/IR-46/IR-47；R23–R28 不进 C+4**；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；C+3/C+2；**v36：47 发现/CLOSED 31/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）**；P0 9（6 闭/3 开）；29FI 28/1；readiness 4/24；C+4 独立 4/24；R28 clean；**暂停（R29–R40 未启动；恢复需用户）**；无发布；P0 不 waiver；L2；Gate-L 未通过；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38；D185/D186 仅记录不代签；D179/D180/GAP-35 仅记录不代签。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/R28 WIP；未触碰 R29/暂停后工作；独立复核仅用只读 `--check`、R-12、Rust 对照、临时 worktree（R27 `a45b1880`、R28 `110b9d2b`；`%TEMP%`）与 `%TEMP%` 临时输出；未跑全量门/QEMU/VM（临时构建按 task 授权）；不代签/不发布/P0 不 waiver/L2。

## 6. 状态更新（21:29–21:30；B7 新批启动）

- **B6 中止于 R28/40**：`87bd1e6b` 暂停后，用户「清除待发送目标→重新开 40 轮从 R1 跑」；**B6 在 R28/40 收口处中止（历史保留；R29–R40 未启动）**；**B7 R1–R40 新批启动**（`4ce4a39e`、`fa5919db`：新 goal `goal-02990ad0-05e1-4b34-95b7-762e6b2abd6e` active/armed；roundsStarted=0；maxGoalRounds=40 → B7-R1 = 1/40；goal rounds 29–68；台账 `mainline-40-rounds-2026-12-24-b7.md`）；锁 21:29:41 由主线/Lead 持有；**B7 R1+ 未审/未触碰**；本 P26 结论不变（IR-47 CLOSED/v36；R28 clean；B6 28/40）；B7 新轮复核待 Lead 另派；不代签/不发布/P0 不 waiver/L2。
