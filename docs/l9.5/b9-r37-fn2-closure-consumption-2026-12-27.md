# B9-R37（P36c 首轮）——D332/D333 FN-2 修复：FnOnce 闭包消费/线性化（`check_closure_consumption`）；D337 4 线性化缺口全拒；A40 保守 FP 记录——2026-12-27

> **状态（R37，2026-12-27 16:3x）**：D320 三波（P36a=R31–R32；P36b=R33–R36；P36c=R37–R40）；**FN=2 族**：① D325 族（A26 R34 FIXED；A29 R35 FIXED）；② **FN-2（D332/D333；FnOnce 闭包重复调用/复制 → 真实运行时别名）→ R37 修复**（`check_closure_consumption`）；**D337 verify R35/R36**：R35 40/40 零回归；FN-2 独立复现 + **4 线性化缺口**（`f(); let g=f; g()`、`let g=f; f()`、`let g=f; f(); g()`、`let g=f; g(); let z=f()`）→ **R37 全部拒**；**P36b 不 clean（CI D321 + FN-2→R37 修 + R35/R36 verify 待补）**；**D335 P36b 复核 `dd83f02f`**；**D330 2C `32cf8fa2`**；**D329/D331/D334/D336**；**D321/D324：CI 账单阻塞（最后成功 R31）；R32 未 clean；P36a 阻塞**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 36/40 → R37 收口后 37/40（最后 3 轮）**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. FN-2 修复（`crates/l-borrow/src/check.rs` R37）
- **FN-2（D332；真实运行时别名；R35 允/Rust E0382）**：FnOnce 闭包重复调用/可复制（`let f=|| take_w2(sa.w); f(); f()`、`let g=f; f(); g()`、`|| take_wn(sa.w.inner); f(); f()`、`vec_push(vv, sa.w)` 闭包两次）→ 同一 `&mut` 聚合重复移出 → 两个独占别名；R35 `--run` 实测 `a0=33 a1=33 b1=99`；预存 R24–R35；R36 探针 N1–N6；D337 4 线性化缺口。
- **根因**：FnOnce 闭包调用不消费闭包；每次调用 `_36 = f` 拷贝 closure → env 拷贝含 `&mut` 字段 → 闭包体从副本移出同一 `&mut` 聚合；`let g=f` 也被当复制（`_g = _f`）。
- **修**：`check_closure_consumption(f, fns, types, diags)`（check_fn 中 `check_aggregate_move_uses` 之后调用）：
  1. **可消费闭包** = closure 聚合语句的体 `closure_capture_moves(body, types)` 非空（按值移出捕获的含 `&mut` 聚合字段）；
  2. **别名传递**：`_g = copy _f`（`let g=f`）→ g 也标记可消费（不动点）；
  3. **使用计数**：闭包局部在语句 RHS/终结符操作数中的出现（赋值目标/定义不算）；**使用 >1 次或出现在循环块（CFG 可达自身的块）→ 拒**（E-BORROW-CONFLICT：`FnOnce 闭包 `f`（体按值移出捕获字段）只能消费一次：不能重复调用/复制，也不能在循环中调用（Rust E0382；否则 env 每次拷贝含 `&mut` 字段 → 重复独占别名）`）。
  4. 只读/共享闭包（体无按值移出）不受限：`|| sa.w.inner.r.a` 两次、`let r=&sa.w.inner.r.a; || *r` 两次、`let g=f; f(); g()` 均允。
- **验证（R37 构建；binary mtime 16:22；sha `299261EBFB59A3EB`）**：
  - **拒**：N1 `f(); f()`；N6 `|| take_wn(sa.w.inner); f(); f()`；N8/L2 `let g=f; f()`；N2/L3 `let g=f; f(); g()`；N12 `let g=f; g(); g()`；L1 `f(); let g=f; g()`；L4 `let g=f; g(); let z=f()`；N9 循环内调用；N14 `vec_push` 闭包两次；N11 两闭包同字段（闭包捕获规则）；**L7 `if c { f() } else { f() }` 亦拒（保守 FP；Rust 允；非 FN）**。
  - **允**：N3/N16/L6/L8 `let g=f; g()`；N4 只读两次；N7 只读复制后两次；N5 单次；N10 `if c { f() }` 单分支一次；N15 单次 `vec_push`；N13 未用闭包；L5 共享捕获两次。
  - **D337 4 线性化缺口（L1–L4）全部拒**；修复后 FN-OPEN 0（待 verify 独立复核）。
- **回归测试**：新增 `fn_once_closure_consumed_r37`（**7 允 + 8 拒**）；`borrow_soundness` 165→**166**；总测试 **1898**。

## 2. 矩阵更新（R37 版；`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 103 行：`CLOSED 78 / FP 10 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 5`；**FN-OPEN 0**。
- A34/A35=FIXED R37（FN-2）；A39=FIXED R37（4 线性化缺口）；A40=`if/else` 各一次 FP 保守（新）；A41=循环内调用 CLOSED；A42=共享捕获两次 CLOSED；A29/A26=FIXED；C23/C23b/A32=FN-DIFF；C12 对齐；HashMap B18/B19=N/A。
- 探针存档：`docs/l9.5/p36-rust-diff-probes/r37/`（N1–N16、L1–L8 + README）；verify 探针 `scripts/verify-b9-r37-fn2-*`（Rust 8 拒+6 允；R35 baseline）。

## 3. 验证/证据
- 定向预检（R37 构建；sha `299261EBFB59A3EB`）：`borrow_soundness` **166/166**；`closure_owned_capture` 7/7；`checks ref` 32/0；R-12 **11/11**；示例 19 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`）；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1902/6/1896/1898）+ `-CheckOnly` OK（B2 166/checks 406）。
- 计数：总测试 1898；`borrow_soundness` 166；`checks` 406；bins 129；诊断码 102。
- 全量门/CI：D320 波次制——P36c（R37–R40）合 1 波，波末（R40）一次全量门+CI；**CI 仍受 D321 账单阻塞**（最后成功 R31；R32 未 clean）；不跳 CI/不 waiver；R37 未 clean（波内）；FN-2 修复待 verify 独立复核；**P36b 不 clean**（CI + FN-2 修复已做但 R35/R36 verify 补全待；P36b 待 CI 恢复后重跑 R33–R36 head + verify 补全再判）。

## 4. 边界（诚实）
- **R37**：FN-2 修复 + 9 拒/7 允回归；D337 4 线性化缺口全拒；A40 `if/else` 保守 FP 记录（非 FN；Rust 允；冻结候选）；无其它运行时改动；**冻结 FP 不含 FN**；A16/D10 冻结待 Lead。
- **保守 FP（记录；非 FN）**：A40 `if c { f() } else { f() }`（静态计数 2 次拒；Rust 路径敏感允）；形参闭包/嵌套/跨函数未覆盖→R38+。
- **IR-83 保持 OPEN（不关闭/不新开）**；**V56 不变**；不预判 v57；不宣称 Rust 等价；**P36a 阻塞**；**P36b 不 clean**；**P36c 进行中（R37–R40；R38–R39 矩阵/verify；R40 final）**；**Gate-L NOT PASSED；1.0 未完成**；无发布；P0 不 waiver；L2；GAP-03/GL-11c/GAP-07/25 仍 OPEN；不代签/不发布。
