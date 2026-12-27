# B10-R11（B10 第十一轮；GAP-03 FP 收窄）——A17 闭包经共享引用调用（间接读 env）——纯只读体扩展；B10 11/40——2026-12-27

> **状态（B10-R11，2026-12-27 20:0x）**：B10 第十一轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R11 GAP-03（A17）；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A17（闭包经共享引用调用/间接读 env；R31–R50 保守 FP）
- **旧**：`let f = || rd_sa(&sa);`（闭包体只把捕获聚合取**共享引用**传给函数；未见字段路径 → 捕获路径整根保守）→ 闭包存活期间外部读 `sa.arr[0].inner.r.a` / `sa.w.inner.r.a` 被拒（A17 保守 FP；Rust 允）。
- **修（B10-R11；`crates/l-borrow/src/check.rs`）**：扩展 `closure_body_is_pure_read`——允许对捕获值取**共享引用**并把它/只读派生值传给函数：`ro` 记录只读派生局部（env cap 载入 / 只读派生 / 共享引用 / 调用结果）；`Rvalue::Ref{mutable:false}`、`Rvalue::Call`（全部实参为常量或 `ro` 局部）纳入纯只读体；仍拒可变引用、聚合构造、投影赋值、移出。纯只读闭包 + 外部标量只读读 → 放行（A13 守卫复用）；外部写/移出仍拒。

## 2. 验证（B10-R11 构建；binary sha `3B1B8AAED74B439F`）
- **允（Rust 允；`--run` 运行值）**：A17a `rd_sa(&sa)` + 外部读 `sa.arr[0].inner.r.a` → **22**；A17d 调用后读 → **22**；A17e 外部读 `sa.w.inner.r.a` → **42**。
- **拒（Rust 拒）**：A17b 闭包存活期外部写 `sa.arr[0].inner.r.a`（Rust E0506）；A17c 闭包存活期移出 `sa.w`（Rust E0505）；A13/A14/R32 回归保持。
- **Rust 对照**（rustc 1.100.1）：A17a 读允；A17e 读 w 允；A17b2 写 E0506；A17c 移 w E0505 → Man 对齐。
- **测试/计数**：新 `borrow_soundness::indirect_env_shared_ref_b10r11`（**3 允+2 拒**）；`borrow_soundness` 175→**176**；总测试 1910→**1911**；R-12 **11/11**（sha `3B1B8AAED74B439F`）；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1915/6/1909/1911）+ `-CheckOnly` OK（B2 176/checks 406）。
- **CI 回填**：B10-R8 `f8778fc3`、R9 `7d14524a`、R10 `dc23818a` 状态见回填（本轮前查询：R8/R9 in_progress、R10 待）；R1/R3–R7 4/4；R2 hash-fix windows audit flake 如实；R11 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 117 行：`CLOSED 89 / FP 4 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 15`；**A17=FIXED B10-R11**；**A56=CLOSED B10-R11**（A17 边界：写/移出仍拒）；探针 `p36-rust-diff-probes/b10r11/`（A17a–e + README）。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A53 drop(field) CLOSED B10-R6；A18/B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R11**：A17 FP 修复（非 FN/P0 族；不新开 IR）；闭包体经函数**改**捕获值（&mut 参数/可变方法）不视为纯只读；经函数读非标量/聚合路径外部使用仍保守；嵌套闭包+调用组合待评估；**B9 clean 36/40 不变**；**B10 11/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R12+）**：按 D364：GAP-03（A18 根写评估；B6 值传递 `Vec` `extend` 移动语义；B13 `&mut *vec_get` 引用语义；A17 经函数改捕获值/嵌套组合）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项评估）→ GL-04c（首个受限增量：`Once`/`SpinLock` 类型层或 23 章静态契约，多 crate 设计）→ GL-11j；GL-04a 续（临时字段/经 Box 字段保守项）；每轮单次推送+CI。
