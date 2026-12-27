# B10-R25（B10 第二十五轮；GAP-25/GL-11j **P1 codegen 修复**；Lead D382 / task-140）——闭包体 never 返回调用不再 `store void`（`emit.rs` Assign `Unit | Never`）；**A59=FIXED**；B10 25/40——2026-12-27

> **状态（B10-R25，2026-12-27 20:0x）**：B10 第二十五轮（D380 恢复后；D383：GL-07 已 CLOSED（F1 限定；整体 1/3；GL-05/06 0/2；Gate-L 仍 NOT_PASSED））；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**Lead D382：never-call `store void` = GAP-25/GL-11j P1 codegen bug，非新 P0/IR，R25 优先修（task-140）**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A59（R24 新发现 → R65 修复；GAP-25/GL-11j P1 codegen；Lead D382；task-140；非 P0/IR）
- **R24 新发现**：闭包体内调用 `!` 返回函数（`fn wr_sa(x: &mut SA) ! { x.w.inner.r.a = 9; loop { } }`；`let mut f = || { wr_sa(&mut sa); 1 }`）→ `--check` **允**，但 codegen 对 never 调用结果按普通值生成 **`store void`** → clang 报 `error: void type only allowed for function results`、产物构建失败（编译失败；非静默错编译；Rust 允）。
- **修（B10-R25；`crates/l-codegen-llvm/src/emit.rs`）**：Assign 无值跳过条件 `TyData::Unit` → **`TyData::Unit | TyData::Never`**（`llvm_ty(Never)="void"`；Never 与 Unit 同样只发 rvalue（调用/副作用），不 store）。
- **效果**：归档 `b10r24/A17mut_div_store_void.man`：`--check` exit 0；`--emit-ir` 在 `-O0/-O2/-O3/-Os` 全部 **成功**、IR **无 `store void`**、含 `unreachable`；**不运行**（`wr_sa` 不返回，运行会 hang——R24 探针曾因 `--run` 挂起被终止，已记）。

## 2. 验证（B10-R25 构建；binary sha `01996AC0CE60B0B2`）
- 新回归：`crates/lanc/tests/miscompile_probes.rs::b10_r25_never_call_in_closure_compiles`（`--check` 允；`--emit-ir` 4 O 级成功/无 `store void`/含 `unreachable`）→ `miscompile_probes` 17→**18/18**。
- `clippy --all-targets -- -D warnings` 0；`cargo test -p l-codegen-llvm` 16/16；`closure_owned_capture`/`drop_frontend`/`field_moves`/`init_flow`/`real_bench`/`enum_drop`/`checks` 无失败；borrow 179 不变；R-12 **11/11**（sha `01996AC0CE60B0B2`）；示例 19 正确；总测试 1921→**1922**；evidence OK（129/1926/6/1920/1922；B2 179/checks 406）。
- **CI 回填（本轮前查询）**：**R1–R19、R21 全部 4/4 success**；R20 docs-only `[skip ci]`；**R22 `a011e36f`、R23 `55863092`、R24 `02610896` 全部 4/4 success**；R25 本轮 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- **120 行**：`CLOSED 91 / FIXED 18 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`；**A59=FIXED B10-R25（R65；GAP-25/GL-11j P1 codegen；Lead D382；非 P0/IR）**；探针 `p36-rust-diff-probes/b10r24/`（A17mut 允许 + never-call 样本 + README R25 更新）。
- 未变：A55=FIXED B10-R22；A57=FIXED B10-R14；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R25**：1 行 codegen 修复 + 归档回归；**不写成“已验证/通用安全”**（待 verify/独立复核）；**B9 clean 36/40 不变**；**B10 25/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）→ 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 结论待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R26+，按 D364/D380/D383）**：GAP-03（A17 经函数改捕获值；B6/B13/B14 仅 Lead 授权排期）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约评估）→ GL-11j（错编译批 10 / 错误路径）；GL-04a 续；全量门锁窗口补跑；每轮单次推送+CI；不新开 IR、P0 不 waiver、不预判 v57。
