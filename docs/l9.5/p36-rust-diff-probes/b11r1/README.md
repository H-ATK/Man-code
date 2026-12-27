# B11-R1 探针（GAP-25/GL-11j 批 11）：Never/`!` 控制流与短路运行值（A61 修复泛化；嵌套短路/if 条件/while/闭包/match）

> B11（2026-12-27 起；新批 40 轮；B11-R1 = 新批第一轮）；Man `lanc --check/--run/--emit-ir`（B11-R1 构建）；Rust 对照 rustc 1.100.1。**GAP-25/GL-11j 错编译检测体系化·批 11（运行值）**；IR-83 保持 OPEN；B10 停在 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允许形状（R68 后由 A61 修复泛化；4 O 级运行值 + 无 `load void`/`store void`）
| 用例 | 说明 | run |
|---|---|---|
| Z1_nested_and_or_short | `a=false; x = a && (b \|\| diverge())`（外层短路，内层不求值） | 2 |
| Z2_nested_and_inner_or_true | `a=true; x = a && (true \|\| diverge())`（内层短路） | 1 |
| Z3_if_cond_or_never | `if c \|\| diverge() { return 1 }`（c=true；条件中 Never 强转） | 1 |
| Z4_while_false_never_body | `while c { diverge() }`（c=false；循环体不执行） | 3 |
| Z6_closure_bool_never | 闭包体内 `c \|\| diverge()` + return | 1 |
| Z7_match_arm_bool_never | `let b: bool = match n { 1 => true, _ => diverge() }`（n=1） | 1 |

## 复跑/边界
- 4 级均相符、stderr 空；`--emit-ir` 无 `load void`/`store void`。
- 新测试 `miscompile_probes::b11_r1_never_control_flow_batch11`；`miscompile_probes` 21→**22/22**。
- 不运行任何会发散的排列（`a=true && diverge()` 等）；如 `while true { diverge() }`。
- 不写成“已验证/通用安全”；不新开 IR/P0 族；IR-83 OPEN；B11 非 B10/B9；不预判 v57。
