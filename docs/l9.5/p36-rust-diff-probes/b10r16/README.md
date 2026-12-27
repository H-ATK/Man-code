# B10-R16 探针（GAP-25/GL-11j 错编译检测体系化·批 3）：B10-R8–R15 允许形状 多 O 级运行值；A17 经 &mut 函数调用边界（D1–D5）

> 主线 B10-R16（2026-12-27；B10 第十六轮）；Man `lanc --run`（B10-R16 构建）；Rust 对照 rustc 1.100.1。**GAP-25/GL-11j 编译器正确性——错编译检测批 3**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 多 O 级运行探针（`miscompile_probes::b10_closure_probes_batch3_across_opt_levels`；-O0/-O2/-O3/-Os；9 形状 × 4 级）
| 形状 | 断言值 | 覆盖 |
|---|---|---|
| a17_read | 22 | R51 直接 `rd_sa(&sa)` + 外部读 `sa.arr[0]` |
| a17e_read_w | 42 | R51 外部读 `sa.w` |
| a14_nested_write | 23 | R48 嵌套只读 `g` + 读 `sa.w` |
| r2_nested_fmut | 30 | R48/R51 嵌套 FnMut 写 `sa.arr[0]` + 移 `sa.w` |
| a15_twice | 5 | R49 FnMut 写 env 两次递增 |
| a18b_after | 30 | R52 只读闭包后写根 `p5.a` |
| c1_nested_indirect | 23 | R55 嵌套间接 `rd_sa(&sa)` + 外部读 |
| b7_vec_extend | 2 | R50 `vec_extend(vv, &[i64;2])` |

- 结果：**9 形状 × 4 O 级全部相符**；`miscompile_probes` 10→**11/11**；总测试 1913→**1914**。

## 2. A17 经 `&mut` 函数调用边界（D1–D5；均拒；Rust 对照）
| 用例 | 说明 | Rust |
|---|---|---|
| D1_mutcall_write_p5_while | `f=||{wr_sa(&mut sa); 1}` + 外部写 `p5.a` | E0506 |
| D2_mutcall_borrow_mut_p5 | + 外部 `&mut p5` 借用/写 | E0506 |
| D3_mutcall_write_sa_w | + 外部写 `sa.w…` | E0506 |
| D4_mutcall_read_p5_while | + 外部读 `p5.a` | E0506 |
| D5_mutcall_move_w | + 外部移 `sa.w` | E0505 |

- 结论：闭包经 `&mut` 函数**改**捕获值时，Man 不视为纯只读，外部写/读/移全部拒（对齐 Rust）；无新增 Man-允/Rust-拒 缺口。

## 3. 证据
- 测试：`b10_closure_probes_batch3_across_opt_levels`（9 形状×4 O 级 + b7）；`miscompile_probes` 11/11；总测试 1914；R-12 11/11（sha `D7332DD52F5E0894` 不变）；clippy 0；evidence OK（129/1918/6/1912/1914）。
- 复跑：`cargo test -p lanc --test miscompile_probes b10_closure_probes_batch3 -- --nocapture`；探针：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r16\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
