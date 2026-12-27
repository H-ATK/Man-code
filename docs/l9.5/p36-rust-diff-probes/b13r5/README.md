# B13-R6 探针（GAP-03 A66；元组元素 Never 强转）：`let x: (i64, bool) = (1i64, dive())` / return / 实参 / 双 Never → 允（Rust 允）；4 O 级 emit-ir 无 `load void`/`store void`

> B13（2026-12-27 起；新批 40 轮；B13-R6）；Man `lanc --check/--emit-ir/--run`（B13-R6 构建）；Rust 对照 rustc 1.100.1（`tuple_never` rc 0）。**GAP-03 A66（元组元素 Never 强转；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 仅编译（含 dive() 发散，不 --run；4 O 级 emit-ir rc 0、无 `load void`/`store void`/`insertvalue void`）
| 用例 | 说明 | 修前 → 修后 |
|---|---|---|
| N7_tuple_elem_never | `let x: (i64, bool) = (1i64, dive())` | E-TYPE-MISMATCH「元组需要 (i64, bool)，却得到 (i64, !)」→ 允 |
| N11_tuple_let_second_never | `let x: (bool, i64) = (true, dive())` | 同上 → 允 |
| T1_tuple_return_never | `fn f() (i64, bool) { return (1i64, dive()) }` | → 允 |
| T2_tuple_arg_never | `g((1i64, dive()))`（g 形参 `(i64,bool)`） | → 允 |
| T3_tuple_two_never | `let x: (bool, i64) = (dive(), dive())` | → 允 |

## 运行（回归；4 O 级）
| 用例 | 说明 | run |
|---|---|---|
| R4_tuple_never_regression | `let x: (i64, bool) = (1i64, true); ...` → 2 | 2 |

## 修法/测试
- `crates/l-hir/src/check.rs` Tuple 推断：`want_i` 为 Some 且元素 `actual == Never` → `e.ty = Some(want)`、元素类型记 `want`（Rust 同；MIR 的 Never→T 赋值由 A60 放行、emit 跳过 store；无新 IR）。
- 测试：新 `miscompile_probes::b13_r6_tuple_never_coercion`（5 编译×4 O 级 emit-ir + 1 运行×4 O 级）；`miscompile_probes` 29→**30/30**。
- 边界另记：`drop(dive())`（Rust 允；Man E-DROP-COPY 按 needs_drop 策略保守）、`match dive()`（match 对象类型限制）仍不在本轮。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
