# B10-R26 探针（GAP-25/GL-11j 错编译检测体系化·批 10）：Never/`!` 代码生成边界（R25 修复泛化验证）+ GAP-03 Never 强制转换残余（A60；报 Lead）

> 主线 B10-R26（2026-12-27；B10 第二十六轮）；Man `lanc --check/--emit-ir`（B10-R26 构建；sha `01996AC0CE60B0B2`）；Rust 对照 rustc 1.100.1。**GAP-25/GL-11j 批 10 + GAP-03 新残余（A60；报 Lead）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（codegen 边界；R25 修复泛化；**不运行**：`diverge()` 不返回→hang；只 `--emit-ir`）
| 用例 | 说明 | 结果（4 O 级） |
|---|---|---|
| N1_stmt_call | `diverge()` 作 main 语句 | emit-ir exit 0；无 `store void`；含 `unreachable` |
| N6_tuple_stmt | `diverge()` 前有 tuple 绑定 | 同上 |
| N8_stmt_in_if | `if c { diverge() }` | 同上 |
| N5b_closure_never_ann | `let f = || -> ! { diverge() }` | 同上 |

- 结论：R25 `emit.rs` `Unit | Never` 修复覆盖**非闭包语句/if/元组与 `-> !` 闭包**；Never 调用结果不再 `store void`。

## 2. ⚠ GAP-03 新残余 A60（报 Lead；非新 IR/P0 族；不写成安全/不写成已实现）
| 用例 | 现象 |
|---|---|
| N3_match_expr | `let x: i64 = match n { 0 => diverge(), _ => 5 }` → `--check` **E-MIR-MISMATCH**（赋值两边类型不一致 TyId(1)/TyId(0)）；Rust 允（`!` 强制转换） |
| N4_return_call | `return diverge()` → 同 E-MIR-MISMATCH；Rust 允 |
| N7_let_never | `let x: i64 = diverge()` → 同 E-MIR-MISMATCH；Rust 允 |

- 性质：**Never（`!`）向期望类型的强制转换未实现** → 合法 Rust 形状被 Man 以内部诊断 `E-MIR-MISMATCH` 拒绝（编译拒绝，非静默错编译；非运行时别名；非 FN——Man 拒/Rust 允为保守 GAP-03 残余）。
- 分类：**GAP-03 残余（A60）**；**报 Lead 判**是否排修/是否立项；不新开 IR/P0 族；IR-83 保持 OPEN。
- 设计边界（非 bug 记录）：`let x = if ...` → E-PARSE-EXPR（Man 的 if 非表达式）；闭包必须显式 `-> T`（`|| { diverge() }` → E-PARSE-TYPE；`|| -> !` 可）。

## 3. 复跑
- `cargo test -p lanc --test miscompile_probes b10_r26_never_codegen_boundaries -- --nocapture`
- 探针：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r26\*.man | % { & target\debug\lanc.exe --emit-ir $_.FullName | Out-Null }`
