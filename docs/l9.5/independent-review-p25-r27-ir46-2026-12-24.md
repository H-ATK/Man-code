# 独立评审 P25：R27/IR-46 [P0] 引用局部重赋值复核；IR-46 → CLOSED_BY_REVIEW；v34（2026-12-24 20:4x–21:0x）

> 角色：独立评审 AI `independent-review`（task-63；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：R27 `a45b1880`（IR-46 候选：引用局部重赋值直写/条件写后 `&mut *r` 重借用 FN；M0/M1/M1b/M2/M3）；Lead D181 `d62f911c` 登记 **IR-46 [P0] OPEN**（v33 46/OPEN 8）；门 905.9s/1801/0/6/146+QEMU 8/8；CI `51585696897` success；回填 `7b9f5275`；C+5=A/C+4 冻结；Lead 请独立复核，若通过 P25 直接关闭 IR-46 → v34（46/CLOSED 30/OPEN 7：P0 3 IR-01/02/03；P2 4）。
> **结论（P25；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-46 → CLOSED_BY_REVIEW（P0；fix=R27 `a45b1880`；CI `51585696897`；回填 `7b9f5275`）**：R26 基线 **FN 5 类**（M0 写 x、M1 写 x、M1b 写 y、M2 写 x、M3 写旧 z；R26 exit0）；R27 全部拒（exit1 拒）；**Rust 1.100.1 对照：M0/M1/M1b/M2/M3 均 E0506 拒**；M0b 旧 z 允、仅 `*q`/q 死后/无关值允（R26/R27/Rust 均允）；M3 单分支旧值拒（Rust 亦拒）；R23–R26 回归（C1–C3/L1、`r24_*`、`r25_*`、N5/N5a/N5b/N5c/K8–K12）通过；R-12 11/11；R27 范围仅 `check.rs`+`borrow_soundness.rs`（borrow 68→**69**；总 1800→**1801**；checks 406）；门 **905.9s/1801/0/6/146+QEMU 8/8+TOTAL 34/0**；CI **`51585696897` success 4 job**；回填 **`7b9f5275`**；不碰 C+4/C+3/C+2/优化/候选树/归档；**C+4（D178）含旧 IR-43/IR-45/IR-46（R22 代码）、不含 R23–R27，冻结留档/不验收/不重打/不发布/final DEFERRED/暂不做 C+5**；R23–R27 不进 C+4。
> - **R27 报告/测试计数更正（非产品/非阻断；不新开 IR）**：R27 测试函数 `ref_local_reassignment_candidates` 实际 **6 拒+5 允（11 例）**，不是报告所写“9 拒+4 允”；测试名清单见 §1；**M1c（两分支均覆盖旧值写旧 z）不在测试内**，为额外探针/报告边界；**M1c**：R26 允、Rust 允、R27 拒（保守 FP，报告已承认；安全方向）；**q 活跃重赋 `r=&mut w`**：R26/R27 均拒、**Rust 允许**（verify `M_q_live_reassign_r.rs` rc=0 与本次 Rust 对照一致）→ R27 拒为保守拒/方向安全；**R27 报告“q 活跃重赋 r → rustc 亦拒”不准确**（应记保守拒；非 FN）；R27 核心身份 M0/M1/M1b/M2/M3 FN 与修复有效；**IR-46 仍 P0、修复有效**；R27 报告/commit 历史保留，P25/D181/docs 记录更正。
> - **R27 复核（独立）**：R27 临时 worktree `a45b1880`（`%TEMP%\ir-p25-r27`；独立 target；`lanc` 20:48:39 `6C9D8336…`）；R26 基线临时构建 `f646277b`（`D9660A48…`）；M0/M1/M1b/M2/M3 R26=0→R27=1；M0b/q only/q dead/unrelated=0/0；M3 R26=0→R27=1；M1c R26=0/R27=1；q live reassign R26=1/R27=1；R23 C1–C3/L1、R24/R25 probes、R26 N5/K、R-12 保留；R27 测试 6+5；门/CI/回填/范围如上。
> - **v34**：**46 发现；CLOSED_BY_REVIEW 30；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 总 8（5 闭：IR-31/42/43/45/**46**；3 开：IR-01/02/03）；P1 12；P2 26（17/2/3/4）；校验 30+1+4+4+7=46；29FI 28/1；readiness 4/24；C+4 独立 4/24；R27 clean 收口（B6-R27/40；R27/40）；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45/46 CLOSED；无 Release/dev-latest；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
> - **D179/D180/GAP-35（仅记录，不代签）**：D179 `63ab76b8`——当前范围=语言设计清单+编辑器开发清单（Pure 系统暂缓；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；D180 `6a3ceaac`——更新安装=先卸载旧版再安装新版（语言+编辑器统一；禁止覆盖安装；保留用户工程/配置；旧卸载失败中止；Windows Inno/Linux tar/deb/rpm 路径；验收/clean VM）；**GAP-35 OPEN**；未实现/未验收/未 clean VM；仅记录，不代签、不宣称已实现。
> - **D181/v33 + v34 + 待 Lead**：D181 `d62f911c` 登记 IR-46 [P0] OPEN（v33 46/OPEN 8：P0 4 IR-01/02/03/46；P2 4）；P25 独立复核通过 → 关闭 IR-46 → **v34**；当前 manifest `open_ir` 在 P25 时点仍 v32（D181 仅 19；R27 回填 `7b9f5275` 未改 open_ir）→ **Lead 请落 v34**（open_ir v34：46/CLOSED 30/OPEN 7；P0 3；P2 4；P1 0；ir46 CLOSED；`independent_commit`=P25；R27 clean/CI/回填 `7b9f5275`；D179/D180/GAP-35；C+4 冻结/D178；R27–R40）；docs 下轮同步 R27/IR-46/D179/D180/GAP-35；verify task-64 对齐（`verify-ir46-rust-results.json`：M0/M1/M1b/M2/M3 E0506；M0b/qonly/qdead/unrelated/M1c/M_q_live rc0；与 P25 一致；不代签）；R27 遗留 Gate/17/21 未提交 WIP（非代码；未触碰）；不代签/不发布/P0 不 waiver/L2。

## 1. R27 独立复核（R26 基线 vs R27）

### 1.1 构建/探针
| 构建 | 来源/时间 | SHA256 前缀 | 用途 |
|---|---|---|---|
| R26 基线 | 临时 worktree `f646277b`；`%TEMP%\ir-p24-r26-target`；19:48:34 | `D9660A48…` | 基线 FN |
| R27 临时构建 | 临时 worktree `a45b1880`；`%TEMP%\ir-p25-r27-target`；20:48:39 | `6C9D8336…` | R27 复核 |
| R27 门构建 | `target/debug/lanc.exe` 20:12:16 | `962F2574…` | 门/报告 R-12 |
| verify R27 rebuild | verify task-64 | —（`verify-ir46-rust-results.json`） | 对照（待最终） |
- 探针：R27 门测试临时目录 `%TEMP%\lanc-borrow-soundness-36012`（22 个 `r27_*`）；R26 `%TEMP%\r26-probe`；R24/R25 `%TEMP%\lanc-borrow-soundness-32696`；R23 `scripts\verify-ir43-cases\`；R-12 脚本。

### 1.2 结果
| 用例 | 场景 | R26 | R27 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| M0 | 直写 `r=&mut x`；写 x | **exit 0（FN）** | **exit 1 拒** | **E0506** | R26 FN；R27 修 |
| M0b | 直写 `r=&mut x`；写旧 z | 允 | **允** | 允 | 符合 Rust |
| M1 | 两分支 `r=&mut x`/`&mut y`；写 x | **exit 0（FN）** | **exit 1 拒** | **E0506** | R26 FN；R27 修 |
| M1b | 两分支；写 y | **exit 0（FN）** | **exit 1 拒** | **E0506** | R26 FN；R27 修 |
| M2 | 单分支 `r=&mut x`；写 x | **exit 0（FN）** | **exit 1 拒** | **E0506** | R26 FN；R27 修 |
| M3 | 单分支；写旧 z | **exit 0（FN）** | **exit 1 拒** | **E0506** | R26 FN；R27 修 |
| M1c | 两分支均覆盖旧值；写旧 z | 允 | **拒** | **允** | R27 保守 FP（报告承认；安全方向） |
| q 活跃重赋 r | `r=&mut w`（q 仍活跃） | 拒 | **拒** | **允** | 保守拒（非 FN；R27 报告“rustc 亦拒”不准确） |
| q only/q 死后/无关 | 仅 `*q`、q 死后写 x/y/z、无关 w | 允 | **允** | 允 | 符合 Rust |
| R23 回归 | C1–C3/L1、A1–A4/B1 | R23 期望 | **A1/A2/A3/B1=0；A4=1；C1–C3=1；L1=1** | — | 无回归 |
| R24/R25 回归 | `r24_*` 11、`r25_*`（8 拒+4 允） | 期望 | **与 R25 一致** | — | 无回归 |
| R26 回归 | N5/N5a/N5b/N5c=1；K8–K12=0 | 拒/允 | **N5 族=1；K8–K12=0** | N5 4/4 E0506（P24） | 无回归 |
| R-12 | 11 用例 | 11/11 | **11/11** | — | 无回归 |
- **R27 测试函数** `ref_local_reassignment_candidates`：实际 **6 拒+5 允（11 例）**：拒=`r27_straight_ref_reassign_write_x`、`r27_cond_ref_reassign_write_x`、`...write_y`、`r27_cond_single_ref_write_x`、`r27_cond_single_ref_write_old_z`、`r27_cond_ref_reassign_r_while_q_live`；允=`r27_straight_ref_reassign_old_z_allowed`、`r27_straight_ref_q_dead_write_allowed`、`r27_cond_ref_q_only_allowed`、`r27_cond_ref_q_dead_writes_allowed`、`r27_cond_ref_unrelated_allowed`；**M1c 不在测试内**；报告 §4“9 拒+4 允”为误；R27 报告/commit 历史保留，P25/D181/docs 更正；不新开 IR。
- **边界（R27 报告/独立）**：M1c 保守 FP；q 活跃重赋 r 保守拒（Rust 允）；M3 单分支旧值拒（Rust 亦拒）；引用链多层含重赋值（`**r` 中 r0/r1 重赋）、间接经字段/数组/枚举保存引用重赋值（R25 字段候选）、3+ 分支/循环重赋/`r=s` 条件 pass-through 混合、方法接收者/参数传递未穷举；R1 静态回退其它非直线块仍可能 FP；**GAP-03/GL-11c/GAP-07/25 OPEN**；R20 HOLD；不宣称全部引用重赋值/GAP-03 关闭。

## 2. R27 范围/门/CI/回填/测试

| 项 | 核验 | 判定 |
|---|---|---|
| 提交 | `a45b1880`（B6-R27/40）；`crates/l-borrow/src/check.rs`（+157 变更）+ `crates/lanc/tests/borrow_soundness.rs`（+87）；无其它 crates/Cargo/check.ps1/ci.yml；无 C+4/C+3/C+2/优化/候选树 | ✓ |
| 测试 | 新增 `ref_local_reassignment_candidates`（实际 6 拒+5 允；报告 9+4 误）；borrow 68→**69**；总 1800→**1801**；checks 406；bins 129；diagnostics 102；evidence OK（129/1805/6/1799/1801）；clippy 通过；回归组通过 | ✓（计数；报告测试计数更正） |
| 门 | **20:16:46–20:31:52**（905.9s；exit0；1801/0/6/146；QEMU 8/8；TOTAL 34/0；GATE PASSED；evidence OK；docs Step PASS；孤儿 0）；窗口 `63ab76b8` | ✓ |
| CI/回填 | run **`51585696897` success**（仅 ci；4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发）；回填 **`7b9f5275`**（docs-only；无 crates/C+4/C+3/C+2；含 D179/D180 记录） | ✓ |
| 边界 | 保守拒（M1c/q-live）；未穷举；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称 Gate-L/1.0 | ✓ |

## 3. IR-46 关闭 / C+4 / D179–D181 / v34

- **IR-46 族判定**：**P0 unsound FN 成立**（R26 代码 M0/M1/M1b/M2/M3 5 类 exit0；Rust E0506）；**R27 修复有效**（5 类拒；R26 基线对照；R23–R26 回归；R-12；allow 对照）；**IR-46 → CLOSED_BY_REVIEW（P0；fix=R27 `a45b1880`；CI `51585696897`；回填 `7b9f5275`）**；M1c/q-live 保守拒（安全方向；Rust 允；报告“rustc 亦拒”对 q-live 不准确）；R27 测试计数 6+5（非 9+4）；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称 GAP-03 关闭。
- **C+4（D178）**：pinned `7539ff37`/archive `candidate-c4-7539ff37` 未变；含旧 IR-43/IR-45/IR-46（R22 代码）；**R23–R27 不进 C+4**；**C+4 冻结留档（不验收/不重打/不发布/final DEFERRED/暂不做 C+5）**；下一内部候选等 B6 40/40 或 Gate-L 里程碑；C+3/C+2 不动；无 Release/dev-latest；不代签。
- **D179/D180/GAP-35（仅记录）**：D179 范围=语言设计清单+编辑器开发清单（Pure 系统暂缓；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；D180 更新安装=先卸载旧版再安装新版（语言+编辑器统一；禁止覆盖安装；保留用户工程/配置；旧卸载失败中止；Windows Inno/Linux tar/deb/rpm 路径；验收/clean VM）；**GAP-35 OPEN；未实现/未验收/未 clean VM**；不代签、不宣称已实现。
- **D181/v33 + v34**：D181 `d62f911c` 登记 IR-46 [P0] OPEN（v33 46/OPEN 8）；P25 关闭 IR-46 → **v34**；当前 manifest `open_ir` 仍 v32（45/OPEN 7；D181 仅 19；`7b9f5275` 未改 open_ir）→ **Lead 请落 v34**（46/CLOSED 30/OPEN 7；P0 3 IR-01/02/03；P2 4 IR-28/29/35/38；P1 0；ir46 CLOSED；`independent_commit`=P25；R27 clean/CI/回填 `7b9f5275`；D179/D180/GAP-35；C+4 冻结/D178；R27–R40）。
- **R27 遗留 WIP**：Gate/17/21 等未提交 WIP（非代码；docs/Lead/verify WIP；**未触碰/不抢锁**）；R27 源码 crates clean；C+4 冻结；R20 HOLD；C+3/C+2。
- **verify task-64**：`verify-ir46-rust-results.json` 已出（M0/M1/M1b/M2/M3 E0506；M0b/qonly/qdead/unrelated/M1c/M_q_live rc0；与 P25 一致；M1c/q-live 保守 FP/拒）；R27 repro/最终报告进行中；不代签、不关闭 IR-46（P25 独立复核关闭）；docs 下轮同步 R27/IR-46/D179/D180/GAP-35。
- **R28+**：待 Lead/主线；R27 clean 收口（B6-R27/40；R27/40）；R27–R40 继续（D178）；R20 HOLD；F-15/25 章审计 pending；F-03/F-02/F-04 不变。
- **待 Lead**：v34 同步（open_ir v34：46/CLOSED 30/OPEN 7；P0 3；P2 4；P1 0；ir46 CLOSED；`independent_commit`=P25；R27 clean/CI/回填 `7b9f5275`；D179/D180/GAP-35；C+4 冻结/D178；R27–R40；verify task-64）；docs 下轮同步；R28+；无发布/P0/L2；task-63 收尾。

## 4. v34 校验

- **46 发现**：`CLOSED_BY_REVIEW` **30**（P0 5：IR-31/42/43/45/**46**；P1 8：IR-05/07/15/20/26/32/36/41；P2 17：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39/44）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 7**（**P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；**P1 0**）。
- 校验：30+1+4+4+7=46；P0 8（5 闭/3 开）；P1 12（8/2/1/1/0）；P2 26（17/2/3/4）。
- 29FI **28/1**；readiness c3 **4/24**；C+4 独立 **4/24**；R27 clean 收口；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45/46 CLOSED；dev-latest 已删/无 Release（releases=[]/tags=[]）；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 5. 签署与限制

- 本意见为独立评审 L2 只读复核（P25；task-63）：**IR-46 → CLOSED_BY_REVIEW（P0；fix=R27 `a45b1880`；CI `51585696897` success 4 job；回填 `7b9f5275`）**；独立复核：R26 FN 5 类（M0/M1/M1b/M2/M3）→ R27 拒；M0b/q-only/q-dead/unrelated 允；M3 拒（Rust E0506）；M1c R26/Rust 允→R27 保守拒；q-live reassign R26/R27 拒、Rust 允（保守拒；报告“rustc 亦拒”不准确）；R23–R26 回归/R-12 11/11；R27 测试实际 6 拒+5 允（非 9+4；M1c 不在测试）；borrow 69/总 1801/checks 406；R27 范围仅 `check.rs`+`borrow_soundness.rs`；不碰 C+4/C+3/C+2/优化；**C+4（D178）冻结留档/暂不做 C+5/不验收/不重打/不发布/final DEFERRED；含旧 IR-43/IR-45/IR-46；R23–R27 不进 C+4**；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；C+3/C+2；**v34：46 发现/CLOSED 30/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）**；P0 8（5 闭/3 开）；29FI 28/1；readiness 4/24；C+4 独立 4/24；无发布；P0 不 waiver；L2；Gate-L 未通过；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38；D179/D180/GAP-35 仅记录不代签。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4；未触碰 R27 遗留 Gate/17/21 WIP/锁；独立复核仅用只读 `--check`、R-12、Rust 对照、临时 worktree（R26 `f646277b`、R27 `a45b1880`；`%TEMP%`）与 `%TEMP%` 临时输出；未跑全量门/QEMU/VM（临时构建按 task 授权）；不代签/不发布/P0 不 waiver/L2。
