# B10-R2（R42+；B10 第二轮）——只读捕获闭包在内层闭包体中两次（A47 保守 FP 修复；`closure_consumption_inherited` 全局继承上下文）——2026-12-27

> **状态（B10-R2，2026-12-27 18:0x）**：B10 第二轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（R1–R32、R37–R40）**；**P36a/P36c clean、P36b/P36 不 clean**（D355；R36 树 FN-2；R37 修复不追溯）；**IR-83 [P0] OPEN**（Lead 决定；留 Gate-L/GAP-03 收口阶段）；用户选 C → **Gate-L 其他关键块**（`docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`；B10 R2+ 建议优先 P0/GAP-03/07/25 + GL-04c/04d + GL-11 关键缺口）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A47（只读内层闭包两次；R39 起的保守 FP）
- **旧（R39–R41）**：`check_closure_consumption` 把闭包体 `__closure_*` 内 env cap 载入的 Closure 局部**一律**当“可消费候选”；`let f=|| sa.w.inner.r.a; let g=|| { let a=f(); let b=f(); a+b }; g()`（只读内层闭包两次；Rust Fn/Copy 允）被拒（**A47 保守 FP；非 FN；R39 新**）。
- **修（B10-R2；`crates/l-borrow/src/check.rs`）**：
  1. 新增 `closure_consumption_inherited(mir, types)`：**全局不动点**计算“每个闭包体继承的可消费 cap 集合”——闭包聚合 g（fn F 中；body=fid）体使用 cap k 且 env 字段 k 源局部是 F 中**可消费闭包**（体按值移出捕获字段，或经别名/嵌套传递的可消费闭包）⇒ `inherited[fid]` 含 k；**只读捕获闭包不传播**。
  2. `check_closure_consumption` 的闭包体 seed 改为仅取 `inherited_caps`（不再把所有 cap 载入闭包当可消费）；`check` 计算 inherited 并按 fn 传入 `check_fn`/`check_closure_consumption`。
- **效果**：只读内层闭包在体内两次/嵌套多次 → 允；可消费内层闭包在体内 >1/循环/alias/嵌套 → 仍拒（E0382）；FN-2 全族回归保持。

## 2. 验证（B10-R2 构建；binary sha `9C0F06712078DD95`）
- **允（Rust 允）**：Q1 只读内层两次；Q2 只读内层两次+外层两次；Q3 只读 alias 两次；Q4 只读嵌套链两次（`g=|| f(); h=|| g()+g()`）。
- **拒（Rust E0382）**：Q5 可消费内层两次（FnA/P2）；Q6 可消费内层循环（P1）；Q7 可消费 alias 两次（P6）；Q8 外层 h 内 g 两次（P5）；Q9 可消费别名链重复（FnB 同族）；Q10 可消费内层单次+外层两次（K1/N12 同族）。
- **回归**：r37 25 例、r38 13 例、r39 25 例、b10r1 探针全部保持预期（b10r1：C1/C2/C3/C7 允、C4/C5/C6/C8/C9/C10/C11/C12 拒；r39：P7 现允=A47 修复，其余 FN-2 全拒，P3/P4/P8/P9/chain2/chain3 允）。
- **测试/计数**：新 `readonly_nested_closure_twice_b10r2`（**4 允+6 拒**）；`borrow_soundness` 169→**170**；总测试 1901→**1902**；`closure_owned_capture` 7/7；`checks ref` 32/0；R-12 **11/11**（sha `9C0F06712078DD95`）；示例 19 正确；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1906/6/1900/1902）+ `-CheckOnly` OK（B2 170/checks 406）。
- **CI**：**B10-R1 head run `52088269927`（`d1ba3023`）4/4 success**；**B10-R2 head runs `52090083299`（`4c3b5cb6`）与 `52090107261`（`ca25ee99`）排队/进行中**（B10 非 B9；结果待下一轮回填）；B9 R32/R36/R40 4/4 绿（D354）；D355 clean 36/40。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 111 行：`CLOSED 82 / FP 9 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 10`；**A47=FIXED B10-R2**；A50=CLOSED B10-R2（可消费内层保持拒）；探针 `p36-rust-diff-probes/b10r2/`（Q1–Q10 + README）。
- 未变：FN=2 族 R34/R35/R37/R38/R39 修复；FN-OPEN 0；A40 族 FIXED B10-R1；A13–A18/B6/B7/B13/B14/A16-D10 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R2**：A47 FP 修复（非 FN/P0 族；不新开 IR）；可消费内层保持拒（Q5–Q10）；R37–R41 探针回归保持；**B9 clean 36/40 不变**；**B10 2/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **后续（B10-R3+）**：A16/D10 `&mut` 字段隐式重借用（Rust 实为 reborrow）；A13/A14/A15/A17/A18；B6/B7/B13/B14；GAP-03 E5/E6；**Gate-L 其他关键块**（按 Lead 计划：P0/GAP-03/07/25 收口 + GL-04c 并发/GL-04d Cap/UserPtr + GL-11 关键缺口；待 task-114 独立矩阵优先级）；CI 每轮；B10 非 B9。
