# B9-R38（P36c）——FN-2 嵌套传递修复（捕获并调用可消费闭包的闭包也可消费；`closure_body_uses_caps` + 不动点）；R37「FN=0」更正为 R38 修复后 FN-OPEN 0；A40 族保守 FP 冻结——2026-12-27

> **状态（R38，2026-12-27 16:4x）**：D320 三波（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40）；**FN=2 族（含嵌套）**：① D325 族（A26 R34 FIXED；A29 R35 FIXED）；② FN-2 直接（A34/A35/A39 R37 FIXED）；③ **FN-2 嵌套传递（A43；R37 允/Rust E0382；K1/K5/K8/K10）→ R38 修复**；**D342 verify R37 `014574e8`**：FN-2 修复独立核通过（28/28；旧别名关闭；合法 6/6；保持拒 2/2）；**D340 矩阵 2E `907f0b9e`**：R37 FN-2 独立确认；A40 族（if/else/提前返回）保守 FP 冻结；**D339 R37 收口 37/40**；**P36b 不 clean**（CI D321 + R35/R36 verify 补全待）；**D321/D324：CI 账单阻塞（最后成功 R31）；R32 未 clean；P36a 阻塞**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 37/40 → R38 收口后 38/40（最后 2 轮）**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. R38 新发现同族残留 FN（FN-2 嵌套）与修复（`crates/l-borrow/src/check.rs` R38）
- **FN（A43；D332 同族；IR-83 同族；P0 级；非新 IR/P0 族；R37 允/Rust E0382；真实运行时别名）**：
  - `let f = || take_w2(sa.w); let g = || f(); g(); g()`（K1/K2）：g 体调用可消费闭包 f；R37 只标记“体移出含 `&mut` 聚合”的闭包为可消费，g 未传递 → g 可重复调用；每次调用 g 拷贝 closure/env → 调用内层 f 副本 → 同一 `&mut` 聚合重复移出。
  - `let h=g; g(); h()`（K5）；三层 `h=|| g(); h(); h()`（K8）；`g=|| { let x=f; x() }; g(); g()`（K10）；`f(); g()`（K6）；`g(); f()`（K7）；`f` 与 `g` 混用（K12/K13）。
  - **更正**：R37 报告/矩阵“R37 起 FN=0”不完全——嵌套同族 A43 在 R37 仍允；R38 发现并修复；**修复后 FN-OPEN 0（待 R39/R40 verify）**。
- **根因**：R37 `check_closure_consumption` 的可消费集合只来自 closure 聚合体 `closure_capture_moves(body)`（体按值移出捕获的含 `&mut` 聚合字段）；闭包体调用/移出**捕获的可消费闭包**（env 字段类型 Closure）不在其中；g 未标记可消费 → g 的使用次数不受限。
- **修**：
  1. 新 `closure_body_uses_caps(body) -> Vec<usize>`：按 cap 局部映射收集闭包体**使用**的 cap 索引（语句 RHS/终结符操作数）。
  2. `check_closure_consumption` 收集 closure 聚合 `(target, fid, env_src_locals, caps_used)`；**不动点**：若体使用 cap i 且 env 字段 i 的源局部为**已可消费闭包** ⇒ 该闭包也可消费（覆盖直接调用、`let x=f; x()`、返回/移出 f、多层嵌套）。
  3. 外层闭包使用计数 >1/循环 → 拒（同 R37）；`f` 在 g 创建（closure 聚合操作数）计一次使用 → `f(); g()`/`g(); f()` 由 f 使用计数拒；`let h=g; g(); h()` 由 g 使用计数拒。
- **验证（R38 构建；binary mtime 16:31；sha `4F64D6CC71F99013`）**：
  - **拒**：K1/K2（g 两次）；K5（h=g; g(); h()）；K8（三层 h 两次）；K10（`let x=f; x()` 包裹）；K6（f(); g()）；K7（g(); f()）；K12/K13（混用）。
  - **允**：K3（g 一次）；K4（`let h=g; h()`）；K9（只读嵌套两次 `f=|| sa.w.inner.r.a; g=|| f(); g(); g()`）；K11（g() 后不再用 f）。
  - **Rust 对照**（`b9r38-rust`）：K1/K5/K6/K10 E0382；K3/K9 OK（与 Man 对齐）。
- **回归测试**：新增 `nested_fn_once_closure_consumed_r38`（**4 允 + 7 拒**）；`borrow_soundness` 166→**167**；总测试 **1899**。

## 2. 矩阵更新（R38 版；`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 105 行：`CLOSED 79 / FP 10 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 6`；**FN-OPEN 0**。
- A43=FIXED R38（FN-2 嵌套传递）；A44=CLOSED R38（嵌套合法）；A34/A35/A39=FIXED R37；A29/A26=FIXED；A40 族=保守 FP 冻结（D340）；C23/C23b/A32=FN-DIFF；C12 对齐；HashMap B18/B19=N/A。
- 探针存档：`docs/l9.5/p36-rust-diff-probes/r38/`（K1–K13 + Rust 对照 + README）。

## 3. 验证/证据
- 定向预检（R38 构建；sha `4F64D6CC71F99013`）：`borrow_soundness` **167/167**；`closure_owned_capture` 7/7；`checks ref` 32/0；R-12 **11/11**；示例 19 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`）；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1903/6/1897/1899）+ `-CheckOnly` OK（B2 167/checks 406）。
- 计数：总测试 1899；`borrow_soundness` 167；`checks` 406；bins 129；诊断码 102。
- 全量门/CI：D320 波次制——P36c（R37–R40）合 1 波，波末（R40）一次全量门+CI；**CI 仍受 D321 账单阻塞**（最后成功 R31；R32 未 clean）；不跳 CI/不 waiver；R38 未 clean（波内）；**FN-2 嵌套修复待 verify 独立复核**；**P36b 不 clean**。

## 4. 边界（诚实）
- **R38**：FN-2 嵌套传递修复 + 回归（4 允+7 拒）；Rust 对照 K1/K5/K6/K10 E0382、K3/K9 OK；A40 族保守 FP 冻结（D340；非 FN）；**R37「FN=0」更正：R38 起 FN-OPEN 0（嵌套同族 A43 已修；待 verify）**；无其它运行时改动；**冻结 FP 不含 FN**；A16/D10 冻结待 Lead。
- **保守 FP（记录；非 FN）**：A40 族（`if/else` 各一次、提前返回等）；形参闭包/跨函数/更复杂嵌套未覆盖→R39+（保守）。
- **IR-83 保持 OPEN（不关闭/不新开）**；**V56 不变**；不预判 v57；不宣称 Rust 等价；**P36a 阻塞**；**P36b 不 clean**；**P36c 进行中（R37–R40；R39 收尾；R40 final）**；**Gate-L NOT PASSED；1.0 未完成**；无发布；P0 不 waiver；L2；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不代签/不发布。
