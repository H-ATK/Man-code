# B13-R9 探针（GAP-03 A68；`drop(dive())` 实参 Never）：`drop(dive())` → 允（只求值实参；不产生 Drop）；`drop(i64/bool || dive()/unit)` 仍 E-DROP-COPY（策略不变）

> B13（2026-12-27 起；新批 40 轮；B13-R9）；Man `lanc --check/--emit-ir`（B13-R9 构建）；Rust 对照 rustc 1.100.1（`drop(dive())` rc 0；warning: drop with Copy does nothing）。**GAP-03 A68（drop Never 实参；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（仅编译；含 dive() 发散不 --run；4 O 级 emit-ir rc 0、含 `unreachable`、无 `load void`/`store void`）
| 用例 | 说明 | 修前 → 修后 |
|---|---|---|
| N4_drop_never | `drop(dive()); return 2i64` | E-DROP-COPY → 允 |
| D1_drop_never_stmt | 同上（独立文件） | → 允 |
| D2_drop_never_then_use | `let x: i64 = 7i64; drop(dive()); return x` | → 允 |
| D3_drop_never_nested_call | 两次 `drop(dive())` | → 允 |

## 拒（保持；`drop` Copy/无堆资源策略不变）
| 用例 | 说明 | 诊断 |
|---|---|---|
| D4_drop_copy_i64_reject | `drop(x)`（x: i64） | E-DROP-COPY |
| D5_drop_bool_or_never_reject | `drop(c \|\| dive())`（bool） | E-DROP-COPY |
| D6_drop_unit_reject | `drop(u())`（unit） | E-DROP-COPY |

## 修法/测试
- `l-hir/src/check.rs`：`drop` 的 needs_drop 门对 `TyData::Never` 放行（其余 Copy 仍 E-DROP-COPY）。
- `l-mir/src/lower.rs` `HirCallee::Drop`：实参类型 Never → `lower_operand(&args[0])`（发 call/副作用）后直接返回 unit；**不产生 `Statement::Drop`**（Never 无值；verify 的 Drop 目标必须 needs_drop 规则不适用）。
- 测试：新 `miscompile_probes::b13_r8_drop_never`（3 编译×4 O 级 emit-ir + 3 拒）；`miscompile_probes` 31→**32/32**。
- 边界：literal 模式对 Never 仍 E-TYPE-MISMATCH（R83 保守）；`drop(dive())` 运行不可测（发散）→ 只做编译/emit-ir 证据。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
