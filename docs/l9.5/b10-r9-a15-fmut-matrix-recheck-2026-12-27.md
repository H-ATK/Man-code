# B10-R9（B10 第九轮；GAP-03 矩阵复核）——A15 FnMut 写 env 字段当前实测已允（矩阵更正 + 回归锁；A55 残留保守）；B10 9/40——2026-12-27

> **状态（B10-R9，2026-12-27 20:0x）**：B10 第九轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R9 GAP-03（A15 矩阵复核）；**D363/D365**：每轮**单次推送**（code+docs+state 合 1 commit）；**D366**：用户 mm.pdf 核对 gross $318.79 / discount $318.79 / net $0.00 → **不欠 $300**；无支付方式/无订阅；public 免费；成本纪律继续（docs-only 用 `[skip ci]`/合并；代码不 skip）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 矩阵复核：A15（FnMut 闭包写 env 字段）——当前已允（非 B10-R9 新修）
- **矩阵原状态**：A15「闭包写 env 字段/FnMut（`sa.arr[0].inner.r.a=9`）拒/FP（既有 check_closure_mut_capture）」——为 **R31 时点**状态；B9 后期/B10 轮次后**当前实测已允**（R7 探针 K1/K2/N4 首次观测；归因未逐轮溯源，**非 B10-R9 新修**）。
- **本轮更正**：矩阵 `A15` → **CLOSED B10-R9（R49；矩阵状态更正：当前已允；非新修）**；新增 `A55` 记录**残留保守 FP**：FnMut 闭包存活期间访问**不相交**字段 `sa.w`（移出/读）仍拒（env 复制整根 `sa` 的根借用；Rust 2021 不相交捕获允）→ 冻结→B10+。
- **回归锁**：新 `borrow_soundness::fmut_env_write_b10r9`（4 允+1 拒）；探针 `p36-rust-diff-probes/b10r9/`（A15_1–A15_7 + README）。

## 2. 验证（B10-R9 构建；binary sha `F413AD210324015A`）
- **允（Rust 允；`--run` 运行值）**：A15_1 写 `sa.arr[0].inner.r.a` 并读 → **9**；A15_2 写 `sa.w.inner.r.a` → **9**；A15_3 两次调用递增（1→2→3）→ **5**；A15_4 闭包最后使用后外部读同路径 → **18**。
- **拒（Rust 拒）**：A15_5 闭包存活期间外部读同路径（`无法读取 … 正被 &mut sa 借用`；Rust E0502/E0503）。
- **仍保守（A55；Rust 允）**：A15_6 FnMut 存活期移出 `sa.w` → 拒（`无法读取 sa.w：正被 &mut sa 借用`）；A15_7 FnMut 存活期读 `sa.w.inner.r.a` → 拒。
- **测试/计数**：新 `fmut_env_write_b10r9`（**4 允+1 拒**）；`borrow_soundness` 173→**174**；总测试 1908→**1909**；R-12 **11/11**（sha `F413AD210324015A`）；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -Update`（129/1913/6/1907/1909）+ `-CheckOnly` OK（B2 174/checks 406）。
- **CI 回填**：B10-R7 `53ca27c6` run `52095012418`（本轮前 in_progress）；B10-R8 `f8778fc3` run `52096155174` queued；R8 本轮前状态见台账；R1/R3–R6 4/4；R2 hash-fix windows audit flake 如实；R9 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 116 行：`CLOSED 87 / FP 5 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 14`；**A15=CLOSED B10-R9**；**A55=FP（A15 残留）**；探针 `p36-rust-diff-probes/b10r9/`。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A53 drop(field) CLOSED B10-R6；A17/A18/B6/B7/B13/B14 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R9**：矩阵状态复核/回归锁（**非新修复**；A15 当前已允为既有行为）；A55 残留保守（FnMut 存活期访问不相交字段→拒，Rust 允；→B10+）；不新开 IR/P0 族；**B9 clean 36/40 不变**；**B10 9/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366**：本轮 1 次推送；账单核对结果以用户 Billing/mm.pdf 为准（gross=discount、net $0；不欠 $300；无支付/订阅；public 免费）；成本纪律继续；下轮回填本轮哈希与 CI。
- **后续（B10-R10+）**：按 D364：GAP-03（A17 间接 env 窄化、A18 根写；B6/B7/B13/B14 复核/评估）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项评估）→ GL-04c（首个受限增量：`Once`/`SpinLock` 类型层或 23 章静态契约，多 crate 设计）→ GL-11j；GL-04a 续（临时字段/经 Box 字段保守项）；每轮单次推送+CI。
