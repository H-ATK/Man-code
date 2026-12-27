# B13-R8 探针（GAP-03 A67；match 对象为 Never）：`match dive() { _ => 1i64 }`（let/return/臂也发散）→ 允（发 Unreachable）；literal 模式仍拒（保守）

> B13（2026-12-27 起；新批 40 轮；B13-R8）；Man `lanc --check/--emit-ir`（B13-R8 构建）；Rust 对照 rustc 1.100.1（`match dive() { _ => {} }` 允）。**GAP-03 A67（match 对象 Never；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（仅编译；含 dive() 发散不 --run；4 O 级 emit-ir rc 0、含 `unreachable`、无 `load void`/`store void`）
| 用例 | 说明 | 修前 → 修后 |
|---|---|---|
| N5_match_scrut_never | `match dive() { _ => 1i64 }; return 2i64` | E-TYPE-MISMATCH → 允 |
| K1_match_never_let | `let x: i64 = match dive() { _ => 1i64 }; return x` | → 允 |
| K2_match_never_return | `return match dive() { _ => 7i64 }` | → 允 |
| K3_match_never_dive_arm | `match dive() { _ => dive2() }`（臂也发散） | → 允 |

## 拒（保持；保守边界：Never 只允 `_` 通配臂）
| 用例 | 说明 | 诊断 |
|---|---|---|
| K4_match_never_lit_and_wild | `match dive() { 0i64 => 1i64, _ => 2i64 }`（Rust 允；unreachable warning） | E-TYPE-MISMATCH（模式字面量需 `!` 得 `i64`） |
| K5_match_never_no_wild | `match dive() { 0i64 => 1i64 }` | E-TYPE-MISMATCH |

## 修法/测试
- `l-hir/src/check.rs`：`never_match` → 允许 Never 作 match 对象（其余检查沿用：字面量模式对 `!` 报 mismatch；无 `_` 不穷尽 → 拒）。
- `l-mir/src/lower.rs` `lower_match`：`raw_ty == Never` → `lower_operand(scrutinee)`（发 call/副作用）后 `Terminator::Unreachable`，不降级臂（返回死临时；后续 emit 因 current=None 忽略）。
- 测试：新 `miscompile_probes::b13_r7_match_never`（3 编译×4 O 级 emit-ir + K4/K5 拒）；`miscompile_probes` 30→**31/31**。
- 边界：`drop(dive())`（Rust 允；Man E-DROP-COPY 按 needs_drop 策略保守）仍另记。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
