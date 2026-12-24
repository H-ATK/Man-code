# IR-45 [P0] 独立复核（verify；task-58）：R25 `57e69437` 仅**部分修复**——A/B/G1–G5 9/9 拒；**N5/N5a/N5b/N5c 在 R25 仍 exit0=FN**；R24 基线 FN 7 类；R26 WIP 修 N5 族（**待 R26 提交/门/CI/回填后复核**）— 2026-12-24 19:4x（D176/D177；v31）

> 触发：Lead task-58——R25 `57e69437` 修复 IR-45 [P0]（条件分支多次移动/覆盖 last-wins → 保守多源；A/B/G1–G5 9 类）；随后 Lead 19:3x 更新：**R25 不是完整修复**——R26 WIP 发现 R25 仍有 FN 族 **N5/N5a/N5b/N5c**（条件分支聚合 RHS 字段投影/嵌套）；**IR-45 仍 [P0] OPEN；R25 只是部分修复；R26 WIP 未提交**。本报告先出 **R25 residual 证据**（R25 9 类 + 对照 + R24 基线 + R-12 + Rust + **N5 residual**）；**R26 提交/门/CI/回填后，在 R26 提交构建复核 N5 族应拒 + R25 9/9 + R24 回归 + R-12 11/11 + Rust 对照**，再并入最终结论。**不代签/不关闭 IR-45；C+4 不含 R23–R26、仍冻结/deferred/不重打/不发布；不碰 R26 WIP/核心/C+3/C+2/归档；不抢门/锁；不发布/P0 不 waiver/L2。**
> 独立 P23（`29c23e76`；v31）与本次 verify 独立结论一致：**R24 基线 FN 7 类**（A 写 b3、B 写 b3、G1 旧 d3、G2 y1、G3 写 x、G4 旧 z、G5 旧 z）；**A 写 c3、G3 写 g 在 R24 已拒**；R25 9/9 拒；Rust 9/9 E0506；R25 测试实际 **8 拒+4 允（12 例）**；N5 residual；IR-45 OPEN（v31：45 发现/CLOSED 28/OPEN 8；P0 4：IR-01/02/03/IR-45）；R26 WIP 未提交。

## 1. 构建/环境（临时独立构建；不碰主线 target/WIP/锁）

- **R25 rebuild**：`git archive 57e69437` → `C:\tmp\ir45-r25-src`；`cargo build --offline -p lanc --target-dir C:\tmp\ir45-r25-target`（14.11s）；二进制 `C:\tmp\ir45-r25-target\debug\lanc.exe`，7,892,480B，sha256 **`d1727035cdd97d3f96f856aef92642d79ce0a7f491b5fe7268472d6b9059a2b2`**，19:29:19；`lanc 0.1.0 (commit unknown); LLVM 23.1.7`。**未用 `target/debug/lanc.exe`**（19:29 被主线 R26 WIP 构建覆盖为 `47f03102…`）；mainline R25 门构建/R25 doc 报告 sha `81B96471…` 仅作对照；重建 sha 因构建路径/非确定性不同、大小一致。
- **R24 baseline rebuild**：`git archive eb2fd0d2`（R24 仅 +84 tests；核心=R23）→ `C:\tmp\ir45-r24-src`；独立 target `C:\tmp\ir45-r24-target`；二进制 7,842,304B，sha256 **`21d77589ecb44ef9501d7b25cc4fb5eb244b76b04a799df02287a21333256fab`**，19:30:03。
- 环境：Windows 11 宿主；rustc/cargo 1.100.1/对应；临时目录/独立 target；只读源；未抢全量门/锁；未改主线/R26 WIP/C+4/C+3/C+2/归档。
- 证据：raw `Man大文件\ir45-verify-2026-12-24\`（R25 residual 阶段 62 文件+SHA256SUMS：`r25-rebuild/lanc.exe`、`r24-rebuild/lanc.exe`、`cases/` 28、`rust-cases/` 25、`r12-r25.json`、`r12-r24.json`、`rust-results.json`、`logs/`、`r25-residual-repro.json`；R26 结果后追加）；JSON `verify-ir45-repro-2026-12-24.json`；脚本 `scripts/verify-ir45-repro.ps1`、`scripts/verify-ir45-cases/`、`scripts/verify-ir45-rust-cases/`；R-12 `verify-ir45-r12-{r25,r24}.json`；Rust `verify-ir45-rust-results.json`。

## 2. R25 复核（`57e69437`；R25 rebuild `d1727035…`）

| 组 | 结果 |
|---|---|
| **A/B/G1–G5 9 类 FN 探针** | **9/9 拒**（rc=1，`error[E-BORROW-CONFLICT]`，报对应被借变量）：A1 `b3`、A2 `c3`、B1 `b3`、G1 `d3`、G2 `y1`、G3 `x`、G3b `g`、G4 `z`、G5 `z` |
| **允许对照（13）** | **13/13 允**：G4b（仅 `*q`+死后写）、K1/K2/K3（字段：仅*q、q 死后、无关 d3）、K4/K5（Vec）、K6（聚合 q 死后）、K7（条件 vec_push 仅*q）、K8–K12（N5 族对照：q 死后/仅*q） |
| **R24 回归** | `R24_reg_old_a3_allow` rc0（允）；`R24_reg_new_b3_reject` rc1 E-BORROW-CONFLICT（拒）→ **通过**（mandatory_blocks 修正保留） |
| **R25 tests** | `cargo test --offline -p lanc --test borrow_soundness`：**67 passed / 0 failed / 0 ignored（9.33s）**（含 R24 10 测试 + R25 `conditional_multiple_moves_conservative_multibase`；该函数实际 **8 拒+4 允**，与 P23/v31 一致；R25 doc §4 “9 拒+5 允”计数偏高——G3b/G4b 在 verify 探针中另行覆盖：G3b 拒、G4b 允） |
| **R-12 11/11** | `verify-r12-ir42-repro.ps1 -Lanc <R25 rebuild>`：**correct=11/11 mismatch=0 fp=0 fn=0**（sha `D1727035…`；`verify-ir45-r12-r25.json`） |
| **Rust 对照（rustc 1.100.1）** | 9 类等价 Rust：**9/9 E0506**（cannot assign to `b3/c3/d3/y1/x/g/z` because borrowed）；controls K1/K2/K3/G4b/K7/K8–K12 rc=0；R24 回归 new b3 E0506、old a3 E0506（Rust 保守；Man R25 按 R24 回归允 old a3——安全方向，非 FN） |
| **范围** | `git diff eb2fd0d2..57e69437 -- crates/` 仅 `check.rs`（+326）+ `borrow_soundness.rs`（+90），+416；无其它 crates/Cargo/CI；docs/status/evidence 另列（commit 共 13 文件） |

## 3. R24 基线 FN（`eb2fd0d2` rebuild `21d77589…`；与 P23/v31 一致）

- **R24 基线 FN = 7 类**：A1（写 b3）、B1（写 b3）、G1（旧 d3）、G2（y1）、G3（写 x）、G4（旧 z）、G5（旧 z）→ rc=0（接受）。
- **A2（写 c3，flag=false）与 G3b（写 g，flag=false）在 R24 已是拒**（rc=1；last-wins 命中 else/较后候选）；**R24 基线并非 9/9 FN**——R25 doc §3 表 “R24 写 c3/g exit0” 偏高；P23/Lead 已更正为 **R24 基线 FN 7 类**；与 last-wins 根因一致（较早分支/旧值漏报）。
- **N5/N5a/N5b/N5c 在 R24 亦 4/4 FN**（rc=0）；R24 对照 13/13 允；R24 回归 old 允/new 拒；R-12 **11/11**（`verify-ir45-r12-r24.json`）。
- R24 基线合计 FN：**11**（9 类中 7 + N5 4）；R25 9/9 拒但 N5 4/4 仍 FN。

## 4. **N5 族 residual（R25 仍 FN；R26 WIP 修）**

| 用例 | 场景（R26 doc §1） | R24 | **R25（rebuild）** | Rust | R26（待提交构建复核） |
|---|---|---|---|---|---|
| N5 | `if flag { o.i = Inner(sb.v) } else { o.i = Inner(sc.v) }`；写 b3 | exit0（FN） | **exit0（FN）** | E0506 | 期望拒（待核） |
| N5a | 单分支 `if flag { o.i = Inner(sb.v) }`；写 b3 | exit0（FN） | **exit0（FN）** | E0506 | 期望拒（待核） |
| N5b | `if flag { s = SV2(sb.v) } else { s = SV2(sc.v) }`；写 b3 | exit0（FN） | **exit0（FN）** | E0506 | 期望拒（待核） |
| N5c | `if flag { o = Outer(Inner(sb.v)) } else {...}`；写 b3 | exit0（FN） | **exit0（FN）** | E0506 | 期望拒（待核） |

- 对照 K8–K12（N5 族允许：q 死后/仅*q）在 R25 均 rc=0；Rust 对照 K8–K12 均 rc=0。
- **结论：R25 仅部分修复 IR-45**——A/B/G1–G5 9 类已修，但 N5 族（条件分支聚合 RHS 字段投影/嵌套）仍为 unsound FN；**IR-45 [P0] 保持 OPEN**；R26 WIP（`docs/l9.5/ir-45-r26-conditional-agg-rhs-field-projection-2026-12-24.md`，19:32；未提交）声称修 N5 族；**verify 未触碰/未构建 R26 WIP**；待 R26 提交/门/CI/回填后，从提交构建复核 N5 族应拒 + R25 9/9 + R24 回归 + R-12 11/11 + Rust 对照。
- 探针来源：N5/N5a/N5b/N5c、K8–K12 复制自 mainline `r26-probe`（未提交探针，19:28–19:29；内容与 R26 doc/R26 WIP test 对应；复制到 `scripts/verify-ir45-cases/`，未改）；A/B/G/K1–K7 由 verify 依据 mainline `r25-probe` 捕获内容重建（原 `%TEMP%\r25-probe` 被清；内容经 R25/R26 行为与 R25 测试语义核对；R24 回归 2 例按 committed R25 test 精确重建）；sha 见 JSON。

## 5. R25 门 / CI / 回填 / 范围（已核；verify 未重跑全量门）

- **全量门**（R25 doc §5 + manifest；mainline）：**18:59:55–19:14:04（848.2s）；1799 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；QUALITY GATE PASSED；EVIDENCE COUNTS OK**；`evidence-counts`：tests 1803 / ignored 6 / cargo_passed 1797 / gate_expected 1799（+2 rerun）；`manifest.tests=1799`；`borrow_soundness=67`。**verify 不重跑全量门（不抢门/锁）**；以 R25 记录 + CI 独立绿 + 我们独立测试复核。
- **CI run `51573236079`**：**completed/success**（GitHub API 实查）；4 job 全绿：`test (ubuntu-24.04-arm)`、`test (windows-latest)`、`linux-full (ubuntu; full workspace v1)`、`test (ubuntu-latest)`；head=`57e69437…`；该 head 仅 1 run = `ci`；**release 未触发**（`releases=[]`；release.yml 停用）；**回填 `1eac7c22`** docs-only（7 文件 +13/-13：HANDOFF/ir-45 doc/B6 log/manifest/Gate/17/21；无代码/CI）；**仅 ci**。
- **C+4**：`7539ff37` 是 `57e69437` 的祖先；`57e69437` 非 `7539ff37` 祖先 → **C+4 不含 R25/R24/R23**；C+4 仍冻结/deferred/不可验收/非 release-ready/不重打/不发布；C+3 冻结/C+2 只读；R20 HOLD。

## 6. 状态/边界（R25 residual 阶段；19:4x）

- **IR-45 [P0] OPEN**；**R25 部分修复**；**R26 待提交/门/CI/回填**；R26 完成后 verify 复核 N5 族拒 + 回归 → 最终报告；**不代签/不关闭 IR-45**；P0 不 waiver；不发布；L2；GAP-03/GL-11c/GAP-07/25 OPEN；Gate-L 未过；1.0 未完成。
- 状态协调：Lead 已登记 IR-45；independent P23 `29c23e76`/v31（45 发现/CLOSED 28/OPEN 8；P0 4：IR-01/02/03/IR-45；R24 基线更正；N5 residual；R26 WIP）；verify 本报告与 P23/v31 一致；`status/manifest.json` 19:36 仍 v29（Lead 同步 v31 中）；以 Lead/independent 为准，verify 不自行改共享状态。
- 限制：R24/R25 为临时独立构建（debug；sha 与 mainline 门构建不同）；R25 门未由 verify 重跑；R26 WIP 未构建/未复核；N5 探针来自 mainline WIP 探针（未提交；内容与 R26 doc 对应）；Rust 对照为等价翻译；单次；非全量 fuzz；非物理。
- 待：**R26 提交 + 门 + CI + 回填** → verify 构建/复核 N5 族（应拒 E-BORROW-CONFLICT）+ R25 9/9 + R24 回归 + R-12 11/11 + Rust 对照 → 合并最终报告；IR-45 关闭由 independent/Lead（R26 独立复核后）；C+4 不涉及。

---

## 7. R26 最终复核（`f646277b`；R26 rebuild `06eee960…`；19:49–19:5x）——N5 族已修；R25 9/9 保持；IR-45 仍 OPEN（待 independent P24/Lead）

- **R26 commit**：`f646277b`（`fix(gap-03): B6-R26/40——IR-45 候选族扩展：条件分支聚合 RHS 的字段投影/嵌套（N5/N5a/N5b/N5c FN 拒）`）；19:48:45 落库；范围：`git diff 57e69437..f646277b -- crates/` **仅 `crates/l-borrow/src/check.rs`（+143/-…；2 文件合计 +179/-34）+ `crates/lanc/tests/borrow_soundness.rs`（+70）**，无其它 crates/Cargo/CI；docs/status/evidence 另列（commit 共 12 文件 +265/-49）。
- **R26 rebuild**：`git archive f646277b` → `C:\tmp\ir45-r26-src`；独立 target `C:\tmp\ir45-r26-target`；`cargo build --offline -p lanc` 成功（19:49:31）；二进制 **`06eee9602610ae89e32d9595a966a9b7b9cc5fad8712ed35e0a2c3dfff614d62`**（7,901,696B）；`lanc 0.1.0 (commit unknown); LLVM 23.1.7`；**未用 `target/debug`（R26 WIP/主线构建）**。
- **R26 复核结果（`-N5Mode fixed`）**：
  - **R25 A/B/G1–G5 9 类**：**9/9 拒**（E-BORROW-CONFLICT，对应 b3/c3/d3/y1/x/g/z）——R25 修复保持；
  - **13/13 对照允**（G4b/K1–K3/K4–K7/K8–K12）；**R24 回归** old-a3 允 / new-b3 拒；
  - **N5 族**：**N5/N5a/N5b/N5c 4/4 拒**（`无法写入 b3：它正被 &mut b3 借用`；`n5_fixed_ok=true`）→ **R26 修复 N5 族生效**；
  - **`borrow_soundness` 68/68 passed**（R26 rebuild；`cargo test --offline -p lanc --test borrow_soundness`；8.12s；含 R25 9 类/R24 10 测试/R26 `conditional_aggregate_rhs_field_projection` 4 拒+4 允）；
  - **R-12 11/11**（`verify-ir45-r12-r26.json`；sha `06EEE960…`；correct=11/11 mismatch=0 fp=0 fn=0）；
  - **Rust 对照**：N5/N5a/N5b/N5c 4/4 **E0506**；R25 9/9 E0506；controls K8–K12/K1–K3/G4b/K7 rc=0（`verify-ir45-r26-repro.json` + `verify-ir45-r26-repro` 与 `verify-ir45-rust-results.json`）。
- **R26 门 / CI / 回填（核）**：
  - 全量门（R26 doc/manifest；verify 未重跑/不抢门锁）：**19:34:01–19:47:50（829.1s ≈13.8min）；1800 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；QUALITY GATE PASSED；EVIDENCE COUNTS OK**；R26 `evidence-counts`：tests 1804 / ignored 6 / cargo_passed 1798 / gate_expected **1800**；`manifest.tests=1800`；`borrow_soundness=68`。
  - CI **run `51578632026`**（head `f646277b`；created 19:48:21）：**completed/success（API 实查）**；4 job 全绿（`ubuntu-24.04-arm` 11:49:09Z、`ubuntu-latest` 11:49:04Z、`linux-full` 11:55:41Z、`windows-latest` 12:02:16Z）；head 仅 `ci`；**release 未触发**（`releases=[]`）；**回填 `d8a5bb22`** docs-only（7 文件 +20/-20：HANDOFF/ir-45 r26 doc/B6 log/manifest/Gate/17/21）；R25 CI `51573236079` success + 回填 `1eac7c22`（docs-only）；R26 回填见 JSON。
  - 范围/发布：仅 `ci`（无 release；`releases=[]`；release.yml 停用）；无发布；P0 不 waiver；L2。
- **C+4**：`7539ff37` 为 R25/R26 祖先；R26 非 `7539ff37` 祖先 → **C+4 不含 R23–R26**；C+4 冻结/deferred/不可验收/非 release-ready/不重打/不发布；C+3 冻结/C+2 只读；R20 HOLD。
- **IR-45 状态**：**OPEN [P0]**（R25 部分修复→R26 修 N5 族；R26 修复经 verify 独立复核；**不代签/不关闭**；待 independent P24/Lead R26 独立复核→v32/v33 关闭；R26 门/CI/回填以独立/Lead 复核为准）；R24 基线 FN 7 类 + N5 4 类（合计 11 类）已更正/确认；R26 新增测试 68/1800；v31（P23）：45 发现/CLOSED 28/OPEN 8（P0 4：IR-01/02/03/IR-45）；`status/manifest` 19:48 仍 v29（Lead 同步 v31 中）；**不自行改共享状态**。
- **限制**：R24/R25/R26 为临时 debug 构建（sha 与门构建不同；已注）；R26 门未由 verify 重跑；N5 探针来自 mainline `r26-probe`（R26 commit 后已随 `borrow_soundness.rs` 落库；verify 探针复制）；Rust 等价翻译；单次/非全量 fuzz；非物理。
- **证据**：raw `Man大文件\ir45-verify-2026-12-24\`（+ R26：`r26-rebuild/lanc.exe`、`verify-ir45-r26-repro.json`、`verify-ir45-r12-r26.json`、`r26-logs/`；最终 SHA256SUMS）；docs `verify-ir45-repro-2026-12-24.{md,json}`、`verify-ir45-r26-repro.json`、`verify-ir45-r12-{r25,r24,r26}.json`、`verify-ir45-rust-results.json`；脚本 `scripts/verify-ir45-repro.ps1`、`scripts/verify-ir45-cases/`（28）、`scripts/verify-ir45-rust-cases/`（25）。
---

## 8. 最终状态（2026-12-24 20:1x；R26 CI/回填完成；D178；IR-45 仍 OPEN 待 P24）

- **R26 复核完成**：R26 rebuild `06eee960…`（`f646277b`）：**R25 9/9 拒保持；N5/N5a/N5b/N5c 4/4 拒（E-BORROW-CONFLICT b3）；13/13 对照允；R24 回归 old 允/new 拒；R-12 11/11；`borrow_soundness` 68/68；Rust N5 4/4 E0506 / R25 9/9 E0506**；R26 门 829.1s/1800/0/6/146+QEMU 8/8（记录；verify 未重跑）；**CI `51578632026` completed/success（4/4 job 绿；head 仅 `ci`；release 未触发；`releases=[]`）；回填 `d8a5bb22` docs-only**（7 文件 +20/-20）。
- **R25 部分修复/R26 残项修复均经 verify 独立复核**：R24 基线 FN 7 类（+N5 4 类=11）；R25 9/9 拒但 N5 4/4 FN；R26 N5 4/4 拒；R25/R26 测试 1799→1800、borrow 67→68；与 P23 `29c23e76`/v31 一致。
- **IR-45 仍 [P0] OPEN**：**不代签/不关闭**；R26 复核后由 **independent P24** 独立复核 → Lead 决定关闭（v32/v33）；`status/manifest` 20:06:57（`d8a5bb22`）stage 已标 "IR-45 仍 OPEN 待 independent P24 复核"；`open_ir` 仍 v29（Lead 同步 v31/v32 中）；verify 不自行改共享状态。
- **D178（`5f4b0ded`；用户选 A）**：**暂不做 C+5**；**C+4 冻结留档**（不验收/不重打/不发布/final DEFERRED）；**C+4 不含 R23–R26**（`7539ff37` 为 R25/R26 祖先；R26 非其祖先）；下一内部候选等 B6 40/40 或 Gate-L 里程碑；C+3 冻结/C+2 只读；R20 HOLD；R27 待续；不发布/P0 不 waiver/L2。
- **证据**：raw `Man大文件\ir45-verify-2026-12-24\`（R26 文件已加；最终 SHA256SUMS 更新）；`verify-ir45-repro-2026-12-24.{md,json}`（最终）、`verify-ir45-r26-repro.json`、`verify-ir45-r12-{r25,r24,r26}.json`、`verify-ir45-r26-repro.json`、`verify-ir45-rust-results.json`；`scripts/verify-ir45-repro.ps1`、`cases/` 28、`rust-cases/` 25。
- **待**：independent P24 R26 复核/IR-45 关闭（v32/v33）；R27 起（非本任务）；C+4 冻结留档；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不发布/P0 不 waiver/L2。
---

## 9. P24 独立复核结论（`ba71e6aa`；20:08；v32）——**IR-45 → CLOSED_BY_REVIEW（P0）**

- **independent P24**（`ba71e6aa`；`independent-review-p24-r26-ir45-2026-12-24.md`）：R26 `f646277b` 完成 N5/N5a/N5b/N5c 修复；独立复核（独立 worktree 构建 `D9660A48…`）N5 R25=0→R26=1、R25 A/B/G=1、K8–K12=0、R24 回归一致；**IR-45 → CLOSED_BY_REVIEW（P0）**；**v32：45 发现 / CLOSED_BY_REVIEW 29 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；**verify R26 结果（`06eee960…`）与 P24 独立构建（`D9660A48…`）一致**。
- **verify 口径**：verify 独立复核确认 R25 部分修复（A/B/G1–G5 9/9；N5 4/4 residual FN；R24 基线 FN 7 类）与 R26 残项修复（N5 4/4 拒；R25 9/9 保持；R24 回归；R-12 11/11；Rust N5 4/4 E0506；R26 68/68）；**verify 不代签/不关闭**——IR-45 关闭由 independent P24/Lead（v32）作出；本报告记录并与之对齐。
- **D178 `5f4b0ded`**：用户选 A——暂不做 C+5；C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）；C+4 pinned `7539ff37` 含旧 IR-43/IR-45、**不含 R23–R26**；R23–R26 不进 C+4；下一内部候选等 B6 40/40 或 Gate-L 里程碑；C+3 冻结/C+2 只读；R20 HOLD；R27 待续；不发布/P0 不 waiver/L2。
- **状态**：IR-45 **CLOSED_BY_REVIEW（P0；v32）**；P24 已落库；Lead v32 全量同步中/按 Lead；manifest `open_ir` 以 Lead 同步为准；verify 不自行改共享状态；task-58 证据完成；无 sign-off/无发布/P0 不 waiver/L2。
