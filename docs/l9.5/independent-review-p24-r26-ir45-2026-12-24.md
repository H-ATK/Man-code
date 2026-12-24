# 独立评审 P24：R26/IR-45 N5 族复核 → IR-45 → CLOSED_BY_REVIEW（P0）；D178 C+4 冻结/暂不做 C+5；v32（2026-12-24 20:0x–20:1x）

> 角色：独立评审 AI `independent-review`（task-57；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：R26 `f646277b`（IR-45 候选族扩展：条件分支聚合 RHS 字段投影/嵌套 N5/N5a/N5b/N5c）；CI `51578632026` success；回填 `d8a5bb22`；D178 `5f4b0ded`（用户选 A：暂不做 C+5；C+4 冻结留档/不验收/不重打/不发布/final DEFERRED；主线继续 R26–R40）；Lead 请 P23b/P24 在 R26 提交/门/CI/回填后独立复核；**IR-45 关闭仅在 R26 独立复核后**（→ v32 45/CLOSED 29/OPEN 7）。
> **结论（P24；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-45 → CLOSED_BY_REVIEW（P0）**：R25（`57e69437`，部分修复 A/B/G1–G5；R24 基线 FN 7 类；R25 报告/commit 原“9 类/9+5”历史文案已在 P23/D177 更正）+ **R26 `f646277b` 完成 N5/N5a/N5b/N5c 修复**；独立复核确认：**N5/N5a/N5b/N5c：R25 exit0（FN）→ R26 exit1 拒**（R26 临时构建 `D9660A48…`；R25 临时构建 `C03B8B12…`）；N1/N1b/N2/N3/N4/N6/N7 拒；K8–K12 允；R25 A/B/G1–G5 9/9 拒；R24 回归（`r24_*` 11 探针）通过；R-12 11/11；**Rust 1.100.1：N5 4/4 E0506 + A/B/G 9/9 E0506 + allow 对照**；R26 测试函数实际 **4 拒+4 允（8 例）**；borrow 68/总 1800/checks 406；R26 范围仅 `check.rs`+`borrow_soundness.rs`；门 **829.1s/1800/0/6/146+QEMU 8/8+TOTAL 34/0**；CI **`51578632026` success（4 job；仅 ci；release 未触发）**；回填 **`d8a5bb22`**；**IR-45 关闭条件满足**；GAP-03/GL-11c/GAP-07/25 仍 OPEN；R20 HOLD；不宣称 GAP-03/全部条件聚合关闭。
> - **R26 复核（独立）**：R26 临时 worktree `f646277b`（`%TEMP%\ir-p24-r26`；独立 target；`lanc` 19:48:34 `D9660A48…`）：N5/N5a/N5b/N5c **R25=0 → R26=1**；N1/N1b/N2/N3/N4/N6/N7=1；K8–K12=0；R25 A/B/G=1；`r24_*` 与 R25 一致；G3g/FP=1；R-12 11/11；R26 测试 4 拒+4 允；R26 门/CI/回填/范围如上；R26 报告 §5 CI 回填已由 `d8a5bb22` 完成；R26 未触碰 C+4/C+3/C+2/优化/候选树/归档。
> - **R25/R26 关系**：R25 部分修复（R24 FN 7→修 A/B/G1–G5；N5 族仍 FN）；R26 补 N5 族（R25 仍 FN 4 类）；**IR-45 族 P0 有效**（R24 7 类 FN + R25 仍 N5 4 类 FN；R25+R26 修复后 9+4 类全拒）；R25 基线/测试计数更正保留（R24 FN 7；A c3/G3 g 已拒；R25 测试 8 拒+4 允；R26 测试 4 拒+4 允）；不新开 IR；R25/R26 报告历史保留；P23/D177 记录更正。
> - **C+4（D178 `5f4b0ded`）**：用户选 A——**暂不做 C+5**；**C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）**；下一内部候选等 **B6 40/40 或 Gate-L 里程碑**再定；C+4 pinned `7539ff37` 含旧 IR-43/IR-45、**不含 R23–R26**；**R23–R26 不进 C+4**；C+3 冻结/C+2 只读；无 Release/dev-latest；不代签。
> - **v32**：**45 发现；CLOSED_BY_REVIEW 29；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 总 7（4 闭：IR-31/42/43/**45**；3 开：IR-01/02/03）；P1 12；P2 26（17/2/3/4）；校验 29+1+4+4+7=45；29FI 28/1；readiness 4/24；C+4 独立 4/24；R26 clean 收口（B6-R26/40；R26/40）；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45 CLOSED；无 Release/dev-latest；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
> - **Lead D177/v31 + D178 全量同步**：D178 `5f4b0ded` 已落（C+5=A/冻结/不重打/不发布/R26–R40）；D177 `05f35914` 已落 v30/L1；**Lead D177/v31 登记 IR-45 OPEN+R24 基线更正（R26 前基线）**；**P24 独立复核关闭 IR-45 → v32**；Lead 随后同步 v32（open_ir v32：45/CLOSED 29/OPEN 7；P0 3；P2 4；ir45 CLOSED；`independent_commit`=P24；R26 clean/CI/回填；D178 C+4 冻结/暂不做 C+5；R26–R40）；verify task-58（R25 residual `bf59af98` + R26 repro：R25 9/9、controls、R24 回归、`r26_n5_fix_verified=true`、N5 4/4 E0506；对齐；不代签）；docs task-55 L1 修正已完成，下轮 docs 同步 R25/R26/IR-45/C+4/D178；不代签/不发布/P0 不 waiver/L2。

## 1. R26 独立复核（N5 族 + 回归）

### 1.1 构建与结果
| 构建 | 来源/时间 | SHA256 前缀 | 用途 |
|---|---|---|---|
| R25 临时构建 | worktree `57e69437`；19:34:34 | `C03B8B12…` | R25 部分修复/N5 FN 对照 |
| R26 临时构建 | worktree `f646277b`；独立 target；19:48:34 | `D9660A48…` | R26 复核 |
| R26 WIP 构建 | 主树 19:29:47（R26 WIP；非验收） | `A5118D30…` | 仅参考（N5 拒） |
| verify R26 rebuild | verify task-58；19:49:31 | `06eee960…` | verify 对照（n5_fixed；与 P24 对齐） |
| R24 基线 | worktree `eb2fd0d2`；19:29:46 | `76D434F3…` | R24 FN 7 对照（P23） |
- 探针：`%TEMP%\r26-probe`（N1–N7/N5a/N5b/N5c、K8–K12）；`%TEMP%\lanc-borrow-soundness-32696`（R25/R24 测试探针）；R26 测试函数 `conditional_aggregate_rhs_field_projection`（4 拒+4 允）。

| 用例 | 场景 | R25 | R26 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| N5 | 两分支字段聚合 RHS：`o.i=Inner(sb.v)`/`Inner(sc.v)`；写 b3 | **exit 0（FN）** | **exit 1 拒** | **E0506** | R25 FN；R26 修 |
| N5a | 单分支 `if flag { o.i=Inner(sb.v) }`；写 b3 | **exit 0（FN）** | **exit 1 拒** | **E0506** | R25 FN；R26 修 |
| N5b | 两分支聚合局部 `s=SV2(sb.v)`/`SV2(sc.v)`；写 b3 | **exit 0（FN）** | **exit 1 拒** | **E0506** | R25 FN；R26 修 |
| N5c | 两分支嵌套 `o=Outer(Inner(sb.v))`/...；写 b3 | **exit 0（FN）** | **exit 1 拒** | **E0506** | R25 FN；R26 修 |
| N1/N1b/N2/N3/N4/N6/N7 | 嵌套/3 分支/条件聚合/循环等 | exit 1 | exit 1 | — | 保持拒 |
| K8–K12 | 字段聚合/嵌套的 q only/q 死后/allow 对照 | exit 0 | exit 0 | 对照 exit 0 | 允 |
| R25 A/B/G1–G5（9 探针） | R24 FN 族 | exit 1 | exit 1 | A/B/G 9/9 E0506 | 无回归 |
| R24 回归（`r24_*` 11 探针） | 条件 push/3 候选/嵌套/R18 覆盖/条件源/运行时下标/循环 if | 与 R25 一致 | **与 R25 一致** | — | 无回归 |
| R-12（11 用例） | IR-42 矩阵 | **11/11** | **11/11** | — | 无回归 |
| G3g / FP 旧值 | 额外探针 / 两分支覆盖旧值 | exit 1 | exit 1 | 字段赋值等价式 E0506 | 保守/一致（不武断称 FP） |
- **R26 回归边界（WIP 报告 → 提交）**：保守 FP 同 R25（旧值/字段目标扁平前缀）；未穷举 3+ 层嵌套聚合、聚合内含条件 push/移动组合、`o.i=Inner(...)` 后运行时下标、数组/枚举 RHS 嵌套、循环内多次移动、R1 静态回退 FP；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称全部条件聚合/GAP-03 关闭。

## 2. R26 范围/门/CI/回填/测试

| 项 | 核验 | 判定 |
|---|---|---|
| 提交 | `f646277b`（B6-R26/40）；`crates/l-borrow/src/check.rs`（改）+ `crates/lanc/tests/borrow_soundness.rs`（+70）；无其它 crates/Cargo/check.ps1/ci.yml；无 C+4/C+3/C+2/优化/候选树 | ✓ |
| 测试 | 新增 `conditional_aggregate_rhs_field_projection`（**4 拒+4 允**：N5/N5a/N5b/N5c 拒；*q/q 死后/聚合字段投影 q 后/嵌套仅 *q 允）；borrow 67→**68**；总测试 1799→**1800**；checks 406；bins 129；diagnostics 102；evidence OK（129/1804/6/1798/1800）；clippy 通过；回归组通过 | ✓ |
| 门 | **19:34:01–19:47:50**（829.1s；exit0；1800/0/6/146；QEMU 8/8；TOTAL 34/0；GATE PASSED；evidence OK；docs Step PASS；孤儿 0）；窗口 `05f35914` | ✓ |
| CI/回填 | run **`51578632026` success**（仅 ci；4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发）；回填 **`d8a5bb22`**（docs-only；无 crates/C+4/C+3/C+2；含 P23 保持 OPEN/D178 记录） | ✓ |
| 边界 | 保守 FP；R1 回退 FP；未穷举；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称 Gate-L/1.0 | ✓ |

## 3. R25 + R26 合并口径 / IR-45 关闭

- **R24 基线**：FN **7 类**（A b3、B b3、G1 d3、G2 y1、G3 x、G4 z、G5 z）；A c3、G3 g 在 R24 已拒；R25 9/9 拒；Rust 9/9 E0506；R25 测试 8 拒+4 允（P23 更正；历史文案保留；不新开 IR）。
- **R25 residual**：N5/N5a/N5b/N5c 在 R25 exit0（FN）；Rust 4/4 E0506；R26 修。
- **R26**：N5/N5a/N5b/N5c 拒；N1/N1b/N2/N3/N4/N6/N7 拒；K8–K12 允；R25 A/B/G 9/9；R24 回归；R-12 11/11；R26 测试 4 拒+4 允；Rust N5 4/4 E0506；门/CI/回填/范围。
- **IR-45 族判定**：**P0 unsound FN 族成立**（R24 7 类 + R25 N5 4 类）；**R25+R26 修复后 9+4 类全拒**；**IR-45 → CLOSED_BY_REVIEW（P0；fix=R25 `57e69437`+R26 `f646277b`；门/CI/回填；独立复核通过）**；GAP-03/GL-11c/GAP-07/25 仍 OPEN；R20 HOLD；不宣称 GAP-03 关闭。
- **C+4（D178）**：pinned `7539ff37`/archive `candidate-c4-7539ff37` 未变；含旧 IR-43/IR-45（R22）；**R23–R26 不进 C+4**；**用户选 A：暂不做 C+5；C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）**；下一内部候选等 B6 40/40 或 Gate-L 里程碑；C+3/C+2 不动；无 Release/dev-latest；不代签。

## 4. D177/v31 + D178 / verify / docs / v32 / 待办

- **D178 `5f4b0ded`**：用户选 A——暂不做 C+5；C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）；主线继续 R26–R40；下一内部候选等 B6 40/40 或 Gate-L 里程碑；C+3/C+2 不动；不发布/P0 不 waiver/L2。
- **D177/v31**：D177 `05f35914`（v30+L1 修正）已落；Lead 登记 IR-45 OPEN + R24 基线更正（D177/v31；R26 前基线）；**P24 独立复核关闭 IR-45 → v32**；Lead 随后同步 v32（open_ir v32：45/CLOSED 29/OPEN 7；P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0；ir45 CLOSED；`independent_commit`=P24；R26 clean/CI/回填；D178 C+4 冻结/暂不做 C+5；R26–R40）。
- **verify task-58**：R25 residual 报告 `bf59af98`（R25 9/9、13 对照、R24 回归、R12 11/11、N5 4/4 FN、R24 FN 7）；R26 repro：`verify-ir45-r26-repro.json`（`r25_nine_reject=true`、`r25_controls=true`、`r25_r24_regression=true`、`n5_fixed_ok=true`、`r25_fix_verified=true`、`r26_n5_fix_verified=true`；verify R26 rebuild `06eee960…`）→ 与 P24 对齐；**不代签/不关闭**；verify 最终报告可能随后；R26 独立复核由 P24 完成。
- **docs task-55**：L1 标注修正已落 D177（L1=正确保守拒/非 FP）；docs 下轮同步 R25/R26/IR-45/C+4/D178（task-55 不含 R25/IR-45；另同步）；HTML/归档下轮。
- **R26/R27**：R26 clean 收口（B6-R26/40；R26/40）；主线继续 R26–R40（D178）；R27+ 待 Lead；R20 HOLD；C+3/C+2；F-15/25 章审计 pending；F-03/F-02/F-04 不变。
- **待 Lead**：D177/v31 + D178 全量同步（open_ir v32：45/CLOSED 29/OPEN 7；P0 3；P2 4；P1 0；IR-45 CLOSED；`independent_commit`=P24；R26 clean/CI/回填 `d8a5bb22`；R24 基线更正；D178 C+4 冻结/暂不做 C+5；R26–R40；verify task-58）；docs 下轮同步；R27+；无发布/P0/L2；task-57 收尾。
- **task-57**：P23（保持 OPEN/v31）→ P24（R26 复核/IR-45 关闭/v32）完成；收尾。

## 5. v32 校验

- **45 发现**：`CLOSED_BY_REVIEW` **29**（P0 4：IR-31/42/43/**45**；P1 8：IR-05/07/15/20/26/32/36/41；P2 17：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39/44）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 7**（**P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；**P1 0**）。
- 校验：29+1+4+4+7=45；P0 7（4 闭/3 开）；P1 12（8/2/1/1/0）；P2 26（17/2/3/4）。
- 29FI **28/1**；readiness c3 **4/24**；C+4 独立 **4/24**；R26 clean 收口；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44/45 CLOSED；dev-latest 已删/无 Release（releases=[]/tags=[]）；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 6. 签署与限制

- 本意见为独立评审 L2 只读复核（P24；task-57）：**IR-45 → CLOSED_BY_REVIEW（P0；fix=R25 `57e69437`+R26 `f646277b`；R26 门 829.1s/1800/0/6/146+QEMU 8/8+TOTAL 34/0；CI `51578632026` success 4 job；回填 `d8a5bb22`）**；独立复核：R25 9/9 拒；N5/N5a/N5b/N5c R25 exit0 FN → R26 拒；N1/N1b/N2/N3/N4/N6/N7 拒；K8–K12 允；R24 回归；R-12 11/11；Rust N5 4/4 E0506 + 9/9 E0506；R26 测试 4 拒+4 允；borrow 68/总 1800/checks 406；R24 FN 7 类（A c3/G3 g 已拒）；R25 测试 8 拒+4 允；R25 报告/commit 原 9 类/9+5 文案已更正（P23/D177；不新开 IR）；**C+4（D178）冻结留档/暂不做 C+5/不验收/不重打/不发布/final DEFERRED；R23–R26 不进 C+4**；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；C+3/C+2 不动；**v32：45 发现/CLOSED 29/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）**；P0 7（4 闭/3 开）；29FI 28/1；readiness 4/24；C+4 独立 4/24；无发布；P0 不 waiver；L2；Gate-L 未通过；1.0 未完成；不代签 C+4 验收/发布或关闭 IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4；独立复核仅用只读 `--check`、R-12、Rust 对照、临时 worktree（R24 `eb2fd0d2`、R25 `57e69437`、R26 `f646277b`；`%TEMP%`；未改主线/锁）与 `%TEMP%` 临时输出；未跑全量门/QEMU/VM（临时构建按 task 授权）；不代签/不发布/P0 不 waiver/L2。
