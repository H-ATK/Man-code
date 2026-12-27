# B10-R4（R44+；B10 第四轮）——捕获后共享读同被捕获路径（A13 保守 FP 修复；纯只读闭包 + 外部标量只读读）——2026-12-27

> **状态（B10-R4，2026-12-27 19:0x）**：B10 第四轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**（Lead 决定；留 Gate-L/GAP-03 收口阶段）；用户选 C → **Gate-L 其他关键块**；**D363 成本红线**：每轮**单次推送**（code+docs+state 合 1 commit；不单独 docs/state/hash-fix 推送；提交哈希见 `git log`）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A13（捕获后共享读同被捕获路径；R32 起保守 FP）
- **旧**：`let f = || sa.w.inner.r.a; let t = sa.w.inner.r.a; let z = f();`——只读闭包捕获后、闭包存活期间共享读同被捕获路径被 R32 捕获窗口规则拒（A13 保守 FP；Rust 允：共享借用兼容）。
- **修（B10-R4；`crates/l-borrow/src/check.rs`）**：
  1. 新增 `closure_body_is_pure_read(body, types)`：闭包体**纯只读**——无投影赋值/无移出（`closure_capture_moves` 空）/无调用/无可变借用/无聚合；仅 `Use`/`Unary`/`Binary`/`BinaryUnchecked`/`OverflowFlag`/`Cast` 读与存储边界。
  2. 新增 `stmt_is_readonly_root_use(f, types, stmt, q)`：闭包外语句为**标量场所只读读**（目标简单局部、来源 `q.path...`、场所类型 `Int/Float/Bool/Char`；**标量守卫**：`let w = sa.w` 这类聚合移出不算只读 → R32 捕获后移出仍拒）。
  3. R32 捕获窗口规则：`local_is_aggregate(q)` 路径重叠时，若**闭包体纯只读**且**闭包外为标量只读读** → 放行；写/移出/可变借用/FnMut 仍拒。
- **效果**：只读闭包捕获后、存活期间读同路径/兄弟路径 → 允；写同路径、FnMut 外部读、读根、捕获后移出聚合 → 仍拒。

## 2. 验证（B10-R4 构建；binary sha `7C3DBD39FD620647`）
- **允（Rust 允）**：K3 共享读同路径；L3 调用后读；L4 兄弟路径读；L5 多次调用前读。
- **拒（Rust 拒）**：L1 只读闭包存活期写同路径（E0506）；L2 FnMut 存活期外部读（E0502）；L6 读根 p5（sa 已持 &mut p5；E0506）；R32 `b9r32_capture_then_move_captured_w_rejected`（捕获后移出 `let w = sa.w`）保持拒。
- **仍保守（→B10+）**：闭包体含调用（如 `string_len(*s)`）时外部共享读仍拒（非纯只读体）；闭包外经调用传参读/可变借用仍拒。
- **测试/计数**：新 `shared_read_after_closure_capture_b10r4`（**4 允+3 拒**）；`borrow_soundness` 171→**172**；总测试 1903→**1904**；`closure_owned_capture` 7/7；`checks ref` 32/0；R-12 **11/11**（sha `7C3DBD39FD620647`）；示例 19 正确；`real_bench` 通过；17 套件无失败；`l-borrow` 6/6；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1908/6/1902/1904）+ `-CheckOnly` OK（B2 172/checks 406）。
- **CI**：B10-R4 head CI run 见下轮回填（本轮单次 push；D363）；B10-R1 run `52088269927` 4/4 success；B10-R2/R3 CI 见台账；B9 R32/R36/R40 4/4 绿（D354）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 113 行：`CLOSED 84 / FP 6 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 13`；**A13=FIXED B10-R4**；A52=CLOSED B10-R4；探针 `p36-rust-diff-probes/b10r4/`（K3/L1–L6 + README）。
- 未变：FN=2 族 R34/R35/R37/R38/R39 修复；FN-OPEN 0；A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A14/A15/A17/A18/B6/B7/B13/B14 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R4**：A13 FP 修复（非 FN/P0 族；不新开 IR）；标量守卫防聚合移出误放行；纯只读判定保守；R32–R43 探针回归保持；**B9 clean 36/40 不变**；**B10 4/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363 成本红线**：本轮 1 次推送（code+docs+state 合 1 commit）；下轮回填本轮哈希与 CI。
- **后续（B10-R5+）**：A14/A15/A17/A18；B6/B7/B13/B14；调用实参/字段赋值隐式重借；GAP-03 E5/E6；**Gate-L 其他关键块**（P0/GAP-03/07/25 + GL-04c/04d + GL-11 关键缺口，按 task-114/Lead）；CI 每轮（单次推送）；B10 非 B9。
