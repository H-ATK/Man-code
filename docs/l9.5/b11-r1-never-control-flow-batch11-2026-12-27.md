# B11-R1（B11 新批第一轮；GAP-25/GL-11j 错编译检测体系化·批 11）——Never/`!` 控制流与短路运行值（A61 修复泛化：嵌套短路 / if 条件 / while 体 / 闭包 / match arm）；**重开 40 轮（B11 R1–R40）；B10 停在 28/40 保留、不混入**——2026-12-27

> **状态（B11-R1，2026-12-27 21:3x）**：**用户 21:1x 指令“继续。先清除后台待发送目标轮次。然后重开40轮。每轮结束后自动下一轮。”** → 旧 B10 goal 已 paused/disarmed、旧待发送轮次已清（scheduled tasks 空；无运行中 job；B10 停在 28/40 保留、不续 R29+）；**重开新批 B11 R1–R40**（B11 非 B10/B9）；基线：**B9 40/40 收口、clean 36/40（D355）**；**B10 28/40（R1–R4、R8、R11、R14、R15、R22、R25、R27、R28 FIXED）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 11；Never 控制流与短路运行值；R69）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b11_r1_never_control_flow_batch11`）：6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）**运行值**一致、stderr 空、`--emit-ir` 无 `load void`/`store void`：
  - Z1 `a=false; x = a && (b || diverge())` → **2**（外层短路；内层不求值）；
  - Z2 `a=true; x = a && (true || diverge())` → **1**（内层短路）；
  - Z3 `if c || diverge() { return 1 }`（c=true）→ **1**；
  - Z4 `while c { diverge() }`（c=false）→ **3**；
  - Z6 闭包体内 `c || diverge()` + return → **1**；
  - Z7 `let b: bool = match n { 1 => true, _ => diverge() }`（n=1）→ **1**。
- 目的：A61（R68）修复的 `&&`/`||` Never 强转 + 短路，在**嵌套短路/if 条件/while 体/闭包/match arm** 的运行值泛化验证；`miscompile_probes` 21→**22/22**。
- 探针 `docs/l9.5/p36-rust-diff-probes/b11r1/`（Z1–Z4/Z6/Z7 + README）；**不运行任何会发散的排列**（如 `a=true && diverge()`、`while true { diverge() }`）。

## 2. 验证（B11-R1；binary sha `88C170AAB2199DFB` 不变——本轮无编译器改动）
- `miscompile_probes` **22/22**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 **11/11**（sha `88C170AAB2199DFB`）；示例 19 正确；总测试 1925→**1926**；evidence OK（129/1930/6/1924/1926；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R1–R19、R21 4/4；R22–R27 全部 4/4 success**；R20 docs-only `[skip ci]`；**R28 `f2d7ec00` in_progress**；B11-R1 本轮 push 触发（下轮回填）；`241cd7dd`（非主线）failure 如实。

## 3. 矩阵/B11
- 矩阵 **122 行不变**（`CLOSED 91 / FIXED 20 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r69` 记录批 11；探针 `p36-rust-diff-probes/b11r1/`。
- **B11 台账** `docs/l9.5/mainline-40-rounds-2026-12-27-b11.md`（新批）；B10 台账保留在 `mainline-40-rounds-2026-12-27-b10.md`（停在 R28；不续 R29+；不混入）。
- 未变：A61=FIXED B10-R28；A60=FIXED B10-R27；A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B11-R1**：只增运行值/归档回归探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B10 停在 28/40（暂停保留）**；**B11 1/40；非 B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 仍未跑 `scripts\check.cmd`；B11/B10 clean 结论待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填 B11-R1 哈希与 CI。
- **后续（B11-R2+）**：GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权）→ GAP-07/GL-04d → GL-04c → GL-11j（错编译批 12 / 收尾）；GL-04a 续；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
