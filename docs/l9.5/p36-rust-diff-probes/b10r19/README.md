# B10-R19 探针（GAP-25/GL-11j 错编译检测体系化·批 6）：B10-R6–R15 其余允许形状 多 O 级运行值

> 主线 B10-R19（2026-12-27；B10 第十九轮）；Man `lanc --run`（B10-R19 构建；sha `D7332DD52F5E0894`）；**GAP-25/GL-11j 编译器正确性——错编译检测批 6（补充覆盖）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 多 O 级运行探针（`miscompile_probes::b10_late_closure_probes_batch6_across_opt_levels`；8 形状 × 4 O 级）
| 形状 | 断言值 | 覆盖 |
|---|---|---|
| r1_early_return | 21 | B10-R1 C2 提前返回守卫 + FnOnce 消费 |
| r1_both_return | 21 | B10-R1 C7 两分支各 return（helper `g7`；尾随 `return 0` 满足语法） |
| r3_array_elem | 7 | B10-R3 A6 数组元素字段隐式重借用 `sa.arr[0].r` |
| r2_chain_arr | 2 | B10-R2 A47 只读链 + 数组元素 `sa.arr[0].inner.r.a` |
| a15_fmut_env | 18 | B10-R9/A15 FnMut 写 env 后读同路径（9+9） |
| a14_n1_move_w | 23 | B10-R8/A14 只读嵌套 + 移 `sa.w` + 读 `w.inner.r.a`（2+21） |
| a18j | 16 | B10-R12/A18j FnMut 写 `sa.w`，调用后写根 `p5.a`（9+7） |
| a18f | 42 | B10-R12/A18f 只读闭包调用后读根 `p5.a`（21+21） |

- 结果：**8 形状 × 4 O 级（-O0/-O2/-O3/-Os）全部相符、stderr 空**；`miscompile_probes` 13→**14/14**；总测试 1916→**1917**。
- 边界：helper 两分支都 `return` 时 Man 语法仍要求尾随 `return`（`E-MISSING-RETURN`；探针 `g7` 加尾随 `return 0i64`）——记录、非错编译。

## 证据
- 测试：`b10_late_closure_probes_batch6_across_opt_levels`；`miscompile_probes` 14/14；总测试 1917；R-12 11/11（sha `D7332DD52F5E0894` 不变）；示例 19 正确；clippy 0；evidence OK（129/1921/6/1915/1917）。
- 复跑：`cargo test -p lanc --test miscompile_probes b10_late_closure_probes_batch6 -- --nocapture`；探针：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r19\*.man | % { & target\debug\lanc.exe --run $_.FullName }`
