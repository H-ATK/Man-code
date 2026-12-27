# B10-R26（B10 第二十六轮；GAP-25/GL-11j 错编译检测体系化·批 10）——Never/`!` 代码生成边界（R25 修复泛化：main 语句 / if 体内 / tuple 前置 / `|| -> !` 闭包）+ **⚠ GAP-03 新残余 A60（Never 强制转换未实现；报 Lead 判）**；B10 26/40——2026-12-27

> **状态（B10-R26，2026-12-27 20:0x）**：B10 第二十六轮（D380 恢复；D383 顺序）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；D385/D386；整体 1/3；GL-05/06 0/2；Gate-L 仍 NOT_PASSED）**；**A57/R14 verify PASS（task-133）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 批 10；Never 边界；R66）
- **R25 修复泛化验证**（`crates/lanc/tests/miscompile_probes.rs::b10_r26_never_codegen_boundaries`；归档 `b10r26/`；**只 `--emit-ir`，不运行**——`diverge()` 不返回会 hang）：
  - N1 `diverge()` 作 main 语句 → emit-ir 成功、无 `store void`、含 `unreachable`（4 O 级）；
  - N6 tuple 前置 + `diverge()` → 同上；N8 `if c { diverge() }` → 同上；N5b `let f = || -> ! { diverge() }` → 同上。
  - 结论：R25 `emit.rs` `Unit | Never` 修复覆盖非闭包语句/if/元组/`-> !` 闭包；`miscompile_probes` 18→**19/19**。

## 2. ⚠ GAP-03 新残余 A60（**报 Lead 判**；非新 IR/P0 族；不写成安全/不写成已实现）
- **现象**：Never（`!`）向期望类型的**强制转换未实现**——
  - N3：`let x: i64 = match n { 0i64 => diverge(), _ => 5i64 }` → `--check` 报内部 **`E-MIR-MISMATCH`**（赋值两边类型不一致 TyId(1)/TyId(0)）；
  - N4：`return diverge()` → 同；N7：`let x: i64 = diverge()` → 同。
  - Rust 允（`!` coerce）；Man 拒（**编译拒绝、非静默错编译；非 FN**——Man 拒/Rust 允为保守 GAP-03 残余）。
- **分类/处理**：**GAP-03 残余（A60）**；**报 Lead 判**是否排修/立项（不新开 IR/P0 族；IR-83 保持 OPEN）；探针 `b10r26/N3/N4/N7`；**不入断言**（避免把缺陷锁成期望）；矩阵新行 **A60=GAP-03**（121 行；GAP-03 3）。
- **设计边界（实测记录，非 bug）**：`let x = if ...` → `E-PARSE-EXPR`（Man 的 if 非表达式）；闭包必须显式 `-> T`（`|| { diverge() }` → `E-PARSE-TYPE`；`|| -> !` 可）。

## 3. 验证（B10-R26 构建；binary sha `01996AC0CE60B0B2` 不变）
- `cargo test -p lanc --test miscompile_probes` → **19/19 passed**；`clippy --all-targets -- -D warnings` 0。
- R-12 11/11（sha `01996AC0CE60B0B2`）；示例 19 正确；borrow 179 不变；总测试 1922→**1923**；evidence OK（129/1927/6/1921/1923；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：R1–R19、R21 4/4；R20 docs-only `[skip ci]`；R22/R23/R24 4/4 success；**R25 `0813ca2e` in_progress**；R26 本轮 push 触发（下轮回填）。另：`241cd7dd`（Lead/其他 agent 提交）CI 为 failure —— 非 B10 主线轮次，如实记录、不代签/不掩盖。

## 4. 矩阵/B10
- **121 行**：`CLOSED 91 / FIXED 18 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 3 / FN-DIFF 3`；**A60=GAP-03（R66 新残余；报 Lead 判）**；`summary.r66`；探针 `p36-rust-diff-probes/b10r26/`（N1/N3/N4/N5b/N6/N7/N8 + README）。
- 未变：A59=FIXED B10-R25；A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6+A60；HashMap B18/B19=N/A；IR-83 OPEN。

## 5. 边界（诚实）
- **B10-R26**：增 Never 边界探针/回归 + **A60 新残余（报 Lead 判；不新开 IR/P0 族）**；**不写成“已验证/无错编译保证”**；**B9 clean 36/40 不变**；**B10 26/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）→ 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 结论待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R27+，按 D364/D380/D383）**：**优先：Lead 对 A60（Never 强制转换）的裁定**（若排修 → 修 `let/return/match` Never coerce；当前内部诊断 E-MIR-MISMATCH 应改为允或明确诊断）；其次 GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权）→ GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
