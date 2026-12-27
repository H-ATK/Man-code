# B10-R27 探针（GAP-03 A60 修复）：Never（`!`）强制转换 → 允（match 分支 / return / let / 实参 / 闭包 return）；对齐 Rust

> 主线 B10-R27（2026-12-27；B10 第二十七轮）；Man `lanc --check/--run/--emit-ir`（B10-R27 构建；sha 见报告）；Rust 对照 rustc 1.100.1。**GAP-03 A60 修复（R67；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R66 前拒：内部 E-MIR-MISMATCH 或 E-TYPE-MISMATCH；R67 修后允；Rust 允）
| 用例 | 说明 | run |
|---|---|---|
| T1_match_never_arm_run | `let x: i64 = match n { 0 => diverge(), _ => 5 }`，n=1 | 5（4 O 级） |
| T2_match_never_else_run | `let x: i64 = match n { 1 => 7, _ => diverge() }`，n=1 | 7（4 O 级） |
| T3_match_no_ann_run | `let x = match n { 0 => diverge(), _ => 5 }`（无类型标注；R66 报 E-TYPE-MISMATCH） | 5（4 O 级） |
| b10r26/N3_match_expr | `let x: i64 = match n { 0 => diverge(), _ => 5 }`（R66 E-MIR-MISMATCH） | 编译过；emit-ir 无 store void |
| b10r26/N4_return_call | `return diverge()` | 同上（不运行：diverge） |
| b10r26/N7_let_never | `let x: i64 = diverge()` | 同上 |
| U1_closure_return_never | `let f = || -> i64 { return diverge() }` | 同上 |
| U2_let_infer_then_return | `let x = diverge(); return x` | 同上 |
| U3_arg_coerce_never | `take(diverge())` | 同上 |

## 2. 修法（B10-R27；R67）
- `crates/l-mir/src/verify.rs`：Assign 类型一致检查放行 `value_ty == Never`（`!` 可强转到任意期望类型；Rust 同）。
- `crates/l-codegen-llvm/src/emit.rs`：Assign RHS `llty == "void"`（Never）时不 store（同 R25 Unit 处理）；noreturn 调用后路径不可达。
- `crates/l-hir/src/check.rs`：match 分支类型合并——arm 为 Never 时强转到其他 arm 类型；首 arm 为 Never 时采用后续 arm 的类型（T3 无标注场景）。
- 测试：`miscompile_probes::b10_r27_never_coercion_a60`（3 运行值×4 O 级 + 6 emit-ir 形状×4 O 级）；不运行：N3/N4/N7/U1/U2/U3（含 diverge）。
- 回归：borrow 179、miscompile 20、closure/drop/field/init/real_bench/enum_drop/checks、R-12 11/11、clippy 0、evidence OK。

## 3. 边界（诚实）
- 只修 **Never 强制转换**；不写成“已验证/通用安全”；**A60=FIXED B10-R27**；IR-83 保持 OPEN；不新开 IR/P0 族；B9 clean 36/40 不变；B10 27/40；非 B9；不预判 v57。
