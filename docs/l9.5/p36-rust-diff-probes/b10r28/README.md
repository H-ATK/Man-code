# B10-R28 探针（GAP-03 A61 修复）：`&&`/`||` 操作数 Never（`!`）→ bool 强制转换（短路保留；对齐 Rust）

> 主线 B10-R28（2026-12-27；B10 第二十八轮）；Man `lanc --check/--run/--emit-ir`（B10-R28 构建）；Rust 对照 rustc 1.100.1。**GAP-03 A61 修复（R68；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R67 前拒：`E-TYPE-MISMATCH` 逻辑运算两侧需要 `!`，却得到 `bool`；R68 修后允；Rust 允）
| 用例 | 说明 | run |
|---|---|---|
| X1_or_short_true_run | `c=true; b = c || diverge()`（短路：RHS 不求值） | 1（4 O 级） |
| X2_and_short_false_run | `c=false; b = c && diverge()`（短路：RHS 不求值） | 2（4 O 级） |
| X3_or_coerce_emit | `c=false; b = c || diverge()`（会发散；只编译） | emit-ir 成功、无 `load void`/`store void` |
| X4_and_coerce_emit | `c=true; b = c && diverge()`（会发散；只编译） | 同上 |

## 2. 修法（B10-R28；R68）
- `crates/l-hir/src/check.rs`：`And`/`Or` 操作数允许 Never（`!` → bool）；仍走 `lower_short_circuit`（短路保留）。
- `crates/l-codegen-llvm/src/emit.rs`：`Rvalue::Use(p)` 当 `llvm_ty == "void"`（Never 局部）时不发 `load void`（非法 LLVM IR），返回占位值 + `llty="void"`；后续 Assign 的 `llty=="void"` 跳过 store（R25/R27 已有）。
- 初版（只改 HIR）曾导致 `%t = load void` → clang 失败；已由 Use-Never 修复；X1/X2 4 O 级运行值复查通过。

## 3. 设计/解析边界（非 A61；记录）
- `match n { 0 => { diverge() }, _ => 5 }` → `E-PARSE-EXPR`（match 分支须为表达式，不接受块 `{}`；`return` 不能在臂块内）——Man 语法边界，非 Never 强制转换问题。
- `if` 非表达式（`let x = if ...` → E-PARSE-EXPR）；闭包须显式 `-> T`。

## 4. 边界/回归
- `miscompile_probes::b10_r28_never_logical_a61`（X1/X2 运行值×4 O 级 + X3/X4 emit-ir×4 O 级）；`miscompile_probes` 20→**21/21**；borrow 179；l-mir/l-hir/l-codegen-llvm、closure/drop/field/init/real_bench/enum_drop/checks、R-12、clippy、evidence 见报告。
- **A61=FIXED B10-R28**；IR-83 保持 OPEN；不新开 IR/P0 族；不写成已验证/通用安全；B9 clean 36/40 不变；B10 28/40；非 B9；不预判 v57。
