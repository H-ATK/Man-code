# B13-R4 探针（GAP-03 A65；if/while 条件为 Never）：`if dive() {}` / `while dive() {}` 编译（发 `unreachable`）而非 E-MIR-SWITCH-NOT-INT；短路形状 4 O 级运行值

> B13（2026-12-27 起；新批 40 轮；B13-R5）；Man `lanc --check/--emit-ir/--run`（B13-R5 构建）；Rust 对照 rustc 1.100.1。**GAP-03 A65（Never→bool 条件强制转换；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 仅编译（发散，不 --run；4 O 级 emit-ir 皆可；无 `load void`）
| 用例 | 说明 | 修前 → 修后 |
|---|---|---|
| N1_if_cond_never | `if dive() { return 1i64 } return 2i64` | E-MIR-SWITCH-NOT-INT → 允（emit-ir 含 `unreachable`） |
| N2_while_cond_never | `while dive() { } return 2i64` | E-MIR-SWITCH-NOT-INT → 允（emit-ir 含 `unreachable`） |

## 运行（短路保留；4 O 级）
| 用例 | 说明 | run |
|---|---|---|
| R1_if_or_never_short_circuit | `c=true; if c || dive() { return 5 } return 0` | 5 |
| R2_if_and_never_short_circuit | `c=false; if c && dive() { return 5 } return 6` | 6 |
| R3_while_or_never_returns | `c=true; while c || dive() { return 7 } return 0` | 7 |

## 修法/测试
- `crates/l-mir/src/lower.rs` `lower_if`/`lower_while`：条件 `ty == Never` → `lower_operand(cond)`（发 call/副作用）后 `Terminator::Unreachable`，不降级分支（分支不可达）；HIR 侧已由通用 Never 兼容接受（无需改）。
- 测试：新 `miscompile_probes::b13_r5_never_if_while_condition`（2 编译 + 3 运行×4 O 级）；`miscompile_probes` 28→**29/29**。
- 边界：`drop(dive())`（E-DROP-COPY）、`match dive()`（match 对象类型限制）、`(i64, dive())` 元组元素 Never 强转（E-TYPE-MISMATCH）、`loop {}`/`if` 作为表达式（parse）仍另记，不在本轮。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
