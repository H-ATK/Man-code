# R39 D344 残留 FN 修复探针（FnA 内层闭包两次 / FnB 别名链后嵌套；D344/D345）

> 主线 R39（2026-12-27；P36c）；Man `lanc --check`（R38 → R39 修复后）；Rust 对照见 `b9r39-rust`（FnA/FnB/h();x() E0382；chain2/chain3 once OK）。**R38 构建 FnA/FnB 允（真实运行时别名）→ R39 拒**。IR-83 保持 OPEN。

## 1. 拒（R39；R38 允 → R39 拒；Rust E0382）
| 用例 | 说明 |
|---|---|
| FnA_vecpush_inner_twice / P2_inner_f_twice | 外层闭包内调用同一可消费内层闭包两次（`let g=|| { let a=f(); let b=f(); a+b }; g()`） |
| FnB_alias_chain_vecpush / FnB_alias_chain_take | 别名链后嵌套：`let g=|| f(); let x=g; let h=|| x(); h(); h()` |
| FnB_three_alias | 三层别名链 `y=x; h=|| y(); h(); h()` |
| FnB_h_then_x_ok | `h(); x()`（x 已移入 h 后调用；Rust E0382） |
| P1_inner_f_loop | 外层闭包体内循环调用 f（`while i<2 { s=s+f() }`） |
| P5_inner_g_twice_in_h | h 体调用 g 两次 |
| P6_inner_x_twice | `let x=f; x(); x()` |
| P7_readonly_inner_twice | **保守 FP（Rust 允；Man 拒；A47；非 FN）** |
| M7_if_else_return / M8_mut_f_twice | `if c { return f() } return f()`（A40 族 FP）/ mut f 两次 |

## 2. 允（R39 保持；Rust 允）
| 用例 | 说明 |
|---|---|
| chain2_once | `let g=|| f(); let x=g; let h=|| x(); h()` |
| chain3_once | `let g=|| f(); let x=g; let y=x; let h=|| y(); h()` |
| P3_inner_f_once / P9_inner_x_once | 内层 f / x 单次 |
| P4_inner_f_loop_once_iter | `while i<1 { return f() }`（循环块含 return 不可回边→非循环块） |
| P8_readonly_inner_once_outer_twice | 只读内层单次 + 外层两次 |
| M1/M2 dyn Fn、M3/M4 借用闭包、M5 重赋值、M6 元组调用 | 语言层不支持/拒绝（非 FN）；M5 由两闭包同字段拒 |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs` R39：① 闭包体 `__closure_*` 内 env cap 载入的 Closure 局部（+ `let x=f` 别名）→ 可消费候选，使用 >1/循环 → 拒；② 别名传播与嵌套不动点**合并迭代**（`let x=g` 的 g 可能本轮才可消费）。
- 回归：`borrow_soundness::fn_once_nested_inner_and_alias_chain_r39`（6 允+8 拒）；borrow 167→168；总测试 1900；R-12 11/11（sha `38F9CDF4…`）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\r39\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
- 预期：FnA/FnB 系、P1/P2/P5/P6/P7、M7/M8 拒；chain2_once/chain3_once/P3/P4/P8/P9 允；M1–M6 拒（语言层/捕获规则）。
