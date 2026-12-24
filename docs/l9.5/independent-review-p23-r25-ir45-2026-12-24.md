# 独立评审 P23：R25/IR-45 [P0] 部分修复 + R24 基线更正 + N5 residual（R26 WIP）；IR-45 保持 OPEN；v31（2026-12-24 19:2x–19:4x）

> 角色：独立评审 AI `independent-review`（task-57；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：Lead task-57（P23）——R25 `57e69437` 修复 IR-45（条件分支多次移动/覆盖 last-wins → 保守多源）；R24 `eb2fd0d2` 仅扩展回归；CI `51573236079`；回填 `1eac7c22`；Lead 请独立复核 R25 构建（9 类应拒、*q/q 死后/无关允、R24 回归、R-12 11/11、Rust 对照、R24 基线 FN）、范围/门/CI/回填、C+4 不含 R23–R25。
> **紧急更正（Lead 19:3x）**：刚落库的 **R26 WIP 报告**（`docs/l9.5/ir-45-r26-conditional-agg-rhs-field-projection-2026-12-24.md`，未提交；R26 `check.rs`/`borrow_soundness.rs` 修改中）发现 **R25 仍有 FN 族 N5/N5a/N5b/N5c**（条件分支聚合 RHS 字段投影/嵌套：`if flag { o.i = Inner(sb.v) } else { o.i = Inner(sc.v) }` 后写 `b3` 等）；**R25 exit0（FN）、rustc 拒；R26 WIP 修**。故 **IR-45 仍 P0 且 R25 仅部分修复，不在 R25 上关闭**；P23 改 **OPEN 版**。
> **结论（P23；不代签/不发布/P0 不 waiver/L2）**：
> - **IR-45 保持 OPEN [P0]**（**R25 部分修复；R26 WIP 修 N5 族；关闭仅 R26 独立复核后**）：R25 修复经独立复核有效（R24 基线 FN **7 类**；A c3/G3 g 在 R24 已拒；R25 9/9 拒；Rust 9/9 E0506；R24 回归通过；R-12 11/11；R25 测试 **8 拒+4 允**）；**但 R25 对 N5/N5a/N5b/N5c 仍 exit0（独立 R25 临时构建 `C03B8B12…`；Rust E0506 拒；R26 WIP 报告/探针 `%TEMP%\r26-probe`）**；R26 WIP（`check.rs`+tests 修改中；测试 68/总 1800；R26 报告 §5 门/CI 待回填）**未提交/无门/CI/回填**，当前 `target/debug/lanc.exe`（19:29:47 `A5118D30…`）为 R26 WIP 构建（N5 拒=WIP 预览，**非验收**）；待 R26 提交/门/CI/回填后 **P23b/P24** 独立复核 N5 族+R25 A/B/G+R24 回归+R-12+Rust；**IR-45 关闭仅在 R26 独立复核后（届时 v32：45/CLOSED 29/OPEN 7）**。
> - **R25 基线更正（Lead 已采纳）**：**R24 基线 FN 7 类**（A 写 b3、B 写 b3、G1 旧 d3、G2 y1、G3 写 x、G4 旧 z、G5 旧 z）；**A 写 c3、G3 写 g 在 R24 已被拒**；**R25 9/9 拒；Rust 1.100.1 9/9 拒（E0506）**；R25 测试函数实际 **8 拒+4 允（12 例）**（不是 9+5；G3 g 为额外探针，不在测试内）；R25 报告/commit/IR-45 原“9 类 R24 exit0 / 9 拒+5 允”为历史文案，**已由 P23/Lead D177 记录更正**（历史保留；不新开 IR；IR-45 仍 P0、R25 修复部分有效）；保守旧值场景 R25 拒（Rust 字段赋值等价式亦 E0506；不武断称 FP）。
> - **R25 复核（独立）**：R25 `57e69437`（`check.rs`+326、`borrow_soundness.rs`+90；无其它 crates/Cargo/check.ps1/ci.yml；不碰 C+4/C+3/C+2/优化）；门 **848.2s/1799/0/6/146+QEMU 8/8+TOTAL 34/0**；CI **`51573236079` success（仅 ci；4 job 全绿；release 未触发）**；回填 **`1eac7c22`**；borrow 67/总 1799/checks 406；R24 回归（`r24_*` 11 探针）通过；R-12 11/11（R25 门构建 `81B96471…`/R25 临时构建 `C03B8B12…`/R24 临时构建 `76D434F3…` 均 11/11）；R25 9/9 拒、N5 族仍 FN、allow 对照符合。
> - **v31**：**45 发现；CLOSED_BY_REVIEW 28；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/**IR-45**；P2 4：IR-28/29/35/38；P1 0）**；P0 总 7（3 闭：IR-31/42/43；4 开：IR-01/02/03/45）；P1 12；P2 26（17/2/3/4）；校验 28+1+4+4+8=45；29FI 28/1；readiness 4/24；C+4 独立 4/24；R25 轮收口（B6-R25/40）；R26 WIP；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44 CLOSED；无 Release/dev-latest；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
> - **C+4**：pinned `7539ff37` 含旧 IR-43/IR-45（R22 代码）；**R23–R26 不进 C+4** → **冻结/不重打/不发布/不可验收/非 release-ready/final DEFERRED**；C+5 由用户/Lead；不代签。
> - **Lead D177/v31 登记+基线更正**：D177 `05f35914` 已落 v30+L1 修正（L1=正确保守拒/非 FP；不含 R25/IR-45 结论）；Lead 随后同步 **v31（IR-45 登记 OPEN；R24 基线更正；R25 报告/IR-45 文案更正）**；**IR-45 保持 OPEN，关闭待 R26 独立复核→v32**；verify task-58（R25/IR-45 复现中；R-12 r24/r25 11/11、Rust 9 E0506+allow 对照；与 P23 对齐；不代签）；docs task-55 不含 R25/IR-45，下轮 docs 另同步。

## 1. R25 复核（R24 基线 vs R25 部分修复；独立）

### 1.1 构建与对照
| 构建 | 来源/时间 | SHA256 前缀 | 用途 |
|---|---|---|---|
| R24 基线 | 临时 worktree `%TEMP%\ir-p23-r24` @ `eb2fd0d2`（R24 仅 +84 测试；核心=R23）；独立 target；19:29:46 | `76D434F3…` | 基线 FN 对照 |
| R25 门构建 | `target/debug/lanc.exe` 18:55:25（R25 门 18:59–19:14 源码=R25；报告 R-12 sha `81B96471…`） | `81B96471…` | R25 门/CI 复核 |
| R25 临时构建 | 临时 worktree `%TEMP%\ir-p23-r25` @ `57e69437`；独立 target；19:34:34 | `C03B8B12…` | R25 复核（N5/R12/9 类） |
| R26 WIP 构建 | `target/debug/lanc.exe` 19:29:47（R26 WIP；N5 拒=WIP 预览，**非验收**；R26 报告 R-12 sha `47F03102…`） | `A5118D30…` | 仅 WIP 预览，不作 R25/R26 验收 |
- R25 门/CI 源码=`57e69437`；R24 核心=R23 `304ff0ab`（R24 `git diff 304ff0ab..eb2fd0d2 -- crates/l-borrow/src/check.rs` 空）；R25 未改其它 crates/Cargo/ci/check.ps1；未触碰 C+4/C+3/C+2/优化/候选树/归档。

### 1.2 结果（R25 独立复核；R24 基线更正）
| 类/探针 | 场景 | R24 基线 | R25 | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| A1 | 两分支字段 Vec 移动；写较早 b3 | **exit 0（FN）** | **exit 1 拒** | **E0506** | R24 FN；R25 修 |
| A2 | 两分支字段 Vec 移动；写最后 c3 | **exit 1 拒** | exit 1 拒 | E0506 | **R24 已拒**（last-wins 最后分支）；非基线 FN |
| B1 | 两分支 Vec 局部移动；写 b3 | **exit 0（FN）** | **exit 1 拒** | E0506 | R24 FN；R25 修 |
| G1 | 单分支字段移动；写旧 d3 | **exit 0（FN）** | **exit 1 拒** | E0506 | R24 FN；R25 修 |
| G2 | 两分支数组字段；写较早 y1 | **exit 0（FN）** | **exit 1 拒** | E0506 | R24 FN；R25 修 |
| G3 x | 两分支聚合；写较早 x | **exit 0（FN）** | **exit 1 拒** | E0506 | R24 FN；R25 修 |
| G3 g | 两分支聚合；写最后 g（额外探针；不在 R25 测试内） | **exit 1 拒** | exit 1 拒 | E0506 | **R24 已拒**；非基线 FN |
| G4 | 单分支聚合；写旧 z | **exit 0（FN）** | **exit 1 拒** | E0506 | R24 FN；R25 修 |
| G5 | 聚合源 `s=t` 单分支；写旧 z | **exit 0（FN）** | **exit 1 拒** | E0506 | R24 FN；R25 修 |
| Allow（*q/q 死后/无关） | A/B/G4/G3 的 `*q`、q 死后、无关值、K 对照 | exit 0 | **exit 0** | 对照 exit 0 | 允（符合 Rust） |
| R24 回归（`r24_*`，11 探针） | 条件 push/3 候选/嵌套/R18 覆盖/条件源/运行时下标/循环 if | 与 R24 期望一致 | **一致** | — | 无回归 |
| R-12（11 用例） | IR-42 矩阵 | **11/11** | **11/11** | — | 无回归 |
- **更正后的 R24 基线 FN = 7 类**：A b3、B b3、G1 d3、G2 y1、G3 x、G4 z、G5 z；**A c3、G3 g 在 R24 已拒**；**R25 9/9 拒**；**Rust 9/9 拒（E0506）**；R25 测试函数 `conditional_multiple_moves_conservative_multibase` 实际 **8 拒+4 允（12 例）**（不是 9+5；G3 g 为额外探针）；R25 测试含 A 写 c3（R24 已拒的保持项）。**原“9 类 R24 exit0 / 9 拒+5 允”为历史文案，已更正（P23/Lead D177）；不新开 IR；IR-45 仍 P0。**
- 保守旧值场景：两分支均覆盖旧值（写旧 d3）R25 仍拒；Rust 字段赋值等价式 E0506（一致）；整结构赋值式 Rust 可允；**不武断称 FP**，记保守拒/字段赋值等价式一致（方向安全）。
- R25 未穷举：R25 报告边界（嵌套聚合字段条件移动/3+ 分支/早返回 join/循环内多次移动/R1 静态回退 FP）；**N5 族为 R25 覆盖缺口（见 §2）**。

## 2. N5 residual（R25 仍 FN；R26 WIP 修；IR-45 保持 OPEN）

- **R26 WIP 报告**：`docs/l9.5/ir-45-r26-conditional-agg-rhs-field-projection-2026-12-24.md`（19:32 落库；**未提交**；`crates/l-borrow/src/check.rs`、`crates/lanc/tests/borrow_soundness.rs` 修改中；报告称测试 1799→1800、borrow 67→68、checks 406；门/CI 待回填）；探针 `%TEMP%\r26-probe`（N1–N7/N5a/N5b/N5c、K8–K12）。
- **N5 族（R25 仍 FN）**：N5 `if flag { o.i = Inner(sb.v) } else { o.i = Inner(sc.v) }` 后写 b3；N5a 单分支 `if flag { o.i = Inner(sb.v) }`；N5b 两分支 `s = SV2(sb.v)`；N5c 两分支 `o = Outer(Inner(sb.v))`；写分支值 b3。
  - **独立 R25 临时构建**（`57e69437`；`C03B8B12…`；19:34:34）：**N5/N5a/N5b/N5c 全部 exit 0（FN）**；N1b/N2/N3/N4/N6/N7 exit1；K8–K12 允；A/B/G1–G5 9/9 拒；FP 旧值写拒；R-12 11/11。→ **R25 只是部分修复；N5 族为真实 unsound FN 残留**（R26 报告归因：Aggregate 字段操作数非空投影被跳过；嵌套聚合临时候选按字段键保存而后续只查空键）。
  - **Rust 对照（独立）**：N5/N5a/N5b/N5c 等价式均 **E0506**（cannot assign to b3 because borrowed）→ R25 放行=unsound FN。
  - **R26 WIP 预览（非验收）**：当前 `target/debug/lanc.exe`（19:29:47 `A5118D30…`；R26 WIP 构建）对 **N5/N5a/N5b/N5c exit1 拒**；N1b/N2/N3/N4/N6/N7 exit1；K8–K12 允；R26 报告 R-12 sha `47F03102…`（另一 WIP 构建）；**R26 未提交/无门/CI/回填；WIP 预览不作验收/关闭依据**。
- **R26 边界（WIP 报告）**：聚合 RHS 字段投影/嵌套；保守 FP 同 R25（旧值/扁平前缀更粗粒度）；未穷举 3+ 层嵌套聚合、聚合内含条件 push/移动组合、`o.i=Inner(...)` 后运行时下标、数组/枚举 RHS 嵌套、循环内多次移动、R1 静态回退 FP；GAP-03/GL-11c/GAP-07/25 OPEN。
- **判定**：**IR-45 保持 OPEN [P0]**；R25 修复部分有效（A/B/G1–G5 9/9 拒、R24 回归、R-12、allow；R24 FN 7 类）；**N5/N5a/N5b/N5c 仍 FN**；**IR-45 关闭仅在 R26 提交构建+门/CI/回填后独立复核**（N5 族 R25 FN/R26 拒 + R25 A/B/G + R24 回归 + R-12 11/11 + Rust 对照）→ 届时 **v32（45/CLOSED 29/OPEN 7）**。

## 3. R25 范围/门/CI/回填/测试

| 项 | 核验 | 判定 |
|---|---|---|
| 提交 | `57e69437`（B6-R25/40）；`check.rs` +326、`borrow_soundness.rs` +90；无其它 crates/Cargo/check.ps1/ci.yml；无 C+4/C+3/C+2/优化/候选树 | ✓ |
| 测试 | borrow 66→**67**；总 1798→**1799**；checks 406；bins 129；diagnostics 102；evidence OK（129/1803/6/1797/1799）；clippy 通过；新增测试实际 **8 拒+4 允**（原报告 9+5 误，更正） | ✓（计数） |
| 门 | **18:59:55–19:14:04**（848.2s；exit0；1799/0/6/146；QEMU 8/8；TOTAL 34/0；GATE PASSED；evidence OK；docs Step PASS；孤儿 0）；窗口 `320c6342` | ✓ |
| CI/回填 | run **`51573236079` success**（仅 ci；4 job：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发）；回填 **`1eac7c22`**（docs-only；无 crates/C+4/C+3/C+2） | ✓ |
| 边界 | R25 部分修复；N5 族仍 FN；保守旧值；R1 回退 FP；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称 Gate-L/1.0 | ✓ |

## 4. R24 / C+4 / D177 / verify / 待办

- **R24**：`eb2fd0d2` 仅 +84 测试（+1 测试；borrow 66；总 1798；门 818.1s/1798/0/6/146+QEMU 8/8；CI `51565756908` success 4 job；回填 `320c6342` docs-only；旧“IR-43 仍待复核”文案为历史；Lead D177 更正 IR-43 CLOSED 不变）；R24 不进 C+4；R24 核心=R23，IR-45 基线=R24 7 类 FN。
- **C+4**：pinned `7539ff37`/archive `candidate-c4-7539ff37` 未变（mtime 13:57:51）；含旧 IR-43/IR-45（R22 代码）；**R23–R26 不进 C+4**（pin 不含 R23–R26；R25 是 pin 后代；R26 亦不在 pin）；**冻结/不重打/不发布/不可验收/非 release-ready/final DEFERRED**；C+5 用户/Lead；无 Release/dev-latest；C+3 冻结/C+2 只读；R20 HOLD；不代签。
- **D177/v31**：D177 `05f35914`（v30+L1 修正/task-55）已落（L1=正确保守拒/非 FP；不含 R25/IR-45）；Lead 随后同步 **v31（IR-45 登记 OPEN；R24 基线更正：R24 FN 7、c3/g 已拒、R25 9/9、R25 测试 8+4；R25 报告/IR-45 文案更正）**；**IR-45 保持 OPEN；关闭待 R26 独立复核→v32**；docs task-55 不含 R25/IR-45，下轮 docs 另同步。
- **verify task-58**：IR-45 独立复现进行中（`verify-ir45-r12-r24/r25` 均 11/11；`verify-ir45-r26`/Rust 结果：9 E0506+allow 对照；与 P23 对齐；R25 部分修复/N5 残留待 R26；不代签；不关闭 IR-45）。
- **R26**：WIP（检查中/未提交；门/CI 待）；Lead/主线继续；**R26 提交/门/CI/回填后 P23b/P24 独立复核**：N5/N5a/N5b/N5c（R25 FN、R26 应拒）+ R25 A/B/G1–G5 + R24 回归 + R-12 11/11 + Rust；IR-45 关闭→v32（45/CLOSED 29/OPEN 7：P0 3 IR-01/02/03；P2 4）。
- **待 Lead**：D177/v31 同步（open_ir v31：45 发现/CLOSED 28/OPEN 8；P0 4：IR-01/02/03/**45**；P2 4；P1 0；IR-45 OPEN；`independent_commit`=P23；R25 轮收口/CI/回填；R24 基线更正；R24 回填旧文案；C+4 冻结/deferred/C+5；R26 WIP；verify task-58）；docs 下轮同步；R26 提交/门/CI/回填→P23b/P24；R20 HOLD；C+3/C+2；无发布/P0/L2；task-57 继续（不关闭）。

## 5. v31 校验

- **45 发现**：`CLOSED_BY_REVIEW` **28**（P0 3：IR-31/42/43；P1 8：IR-05/07/15/20/26/32/36/41；P2 17：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39/44）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 8**（**P0 4**：IR-01/02/03/**IR-45**；**P2 4**：IR-28/29/35/38；**P1 0**）。
- 校验：28+1+4+4+8=45；P0 7（3 闭/4 开）；P1 12（8/2/1/1/0）；P2 26（17/2/3/4）。
- 29FI **28/1**；readiness c3 **4/24**；C+4 独立 **4/24**；R25 轮收口；R26 WIP；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44 CLOSED；dev-latest 已删/无 Release（releases=[]/tags=[]）；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 6. 签署与限制

- 本意见为独立评审 L2 只读复核（P23；task-57）：**IR-45 保持 OPEN [P0]**（R25 部分修复：R24 FN 7 类、c3/g 已拒、R25 9/9 拒、Rust 9/9 E0506、R24 回归、R-12 11/11、allow；**N5/N5a/N5b/N5c 仍 FN**：独立 R25 临时构建 `C03B8B12…` exit0、Rust E0506；R26 WIP 修 N5 族；R26 未提交/无门/CI/回填；关闭仅 R26 独立复核后）；**R25 报告/commit/IR-45 原“9 类 R24 exit0 / 9+5”文案已更正**（R24 FN 7；c3/g 已拒；R25 9/9；测试 8+4；历史保留；不新开 IR）；**保守旧值场景不武断称 FP**；**C+4 pinned 7539ff37 含旧 IR-43/IR-45、不含 R23–R26 → 冻结/deferred/不可验收/不重打/不发布；C+5 用户/Lead；R23–R26 不进 C+4**；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；C+3/C+2 不动；**v31：45 发现/CLOSED 28/OPEN 8（P0 4：IR-01/02/03/45；P2 4；P1 0）**；P0 7（3 闭/4 开）；29FI 28/1；readiness 4/24；C+4 独立 4/24；无发布；P0 不 waiver；L2；Gate-L 未通过；1.0 未完成；不代签 C+4 验收/C+5/发布或关闭 IR-45/IR-01/02/03/28/29/35/38。
- 仅写 `docs/l9.5/independent-review-*`；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4；独立复核仅用只读 `--check`、R-12 脚本、Rust 对照、临时 worktree（R24 `eb2fd0d2`/R25 `57e69437`；`%TEMP%`；未改主线/锁）与 `%TEMP%` 临时输出；未跑全量门/QEMU/VM（R24/R25 临时构建按 task 授权）；不代签/不发布/P0 不 waiver/L2。
