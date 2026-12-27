# B10-R15 探针（GAP-03 FP 收窄）：A17 嵌套间接闭包（`f=|| { let g=|| rd_sa(&sa); g() }`）——纯只读体递归；A57 兄弟边界

> 主线 B10-R15（2026-12-27；B10 第十五轮）；Man `lanc --check/--run`（B10-R15 构建；sha `D7332DD52F5E0894`）；Rust 对照 rustc 1.100.1。**IR-83 同族保守 FP 收窄（非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R55/B10-R15 修复；R52–R54 拒；Rust 允）
| 用例 | 说明 | 运行值 |
|---|---|---|
| C1_nested_indirect_read_outside | `let f=||{let g=|| rd_sa(&sa); g()+1};` + 外部读 `sa.arr[0].inner.r.a` | 23 |
| C4_direct_read_same_path | 直接 `rd_sa(&sa)` + 外部读 `sa.w.inner.r.a`（A17 保持） | 42 |

## 2. 拒（保持；Rust 拒）
| 用例 | 说明 |
|---|---|
| C2_nested_indirect_write_outside | 嵌套只读闭包存活期外部写 `sa.arr[0].inner.r.a`（Rust E0506） |
| C3_nested_indirect_move_w | 闭包存活期移出 `sa.w`（Rust E0505） |

## 3. A57 兄弟边界（B10-R14 收紧后；均拒；Rust 对照）
| 用例 | 说明 |
|---|---|
| B1_fmut_arr_borrow_mut_p5 | FnMut 写 arr + 外部 `&mut p5` 借用/写（Rust E0506） |
| B2_fmut_arr_write_sa_w_field | FnMut 写 arr + 外部写 `sa.w…`（越界保守；Rust 视别名） |
| B3_fmut_w_borrow_mut_p5 | FnMut 写 w + 外部 `&mut p5` 借用/写（E0506） |
| B4_fmut_arr_read_p5_while | FnMut 写 arr + 外部读 `p5.a`（E0506） |
| B5_fmut_w_write_p5_while | FnMut 写 w + 外部写 `p5.a`（E0506；A18h 类） |
| B6_fmut_arr_move_sa_w_then_use | FnMut 写 arr + 移 `sa.w` 后写 w（保守拒；Rust 允） |

## 4. 修法/证据
- `crates/l-borrow/src/check.rs`：`closure_body_is_pure_read(body, fns, types, depth)` 递归扩展——允许内层闭包构造/只读 env 复制（内层体纯只读且字段常量/只读派生）；`Statement::Panic` 视为纯只读；移出判定改用 `closure_capture_moves_deep`（喂内层 env 复制不计）。相邻纯只读嵌套情形 → 外部标量读放行（A13 守卫）；写/移出仍拒。
- Rust 对照：C1 允；C2 E0506；C3 E0505 → Man 对齐。
- 回归：`nested_indirect_env_b10r15`（2 允+2 拒）；`borrow_soundness` 177→**178**；总测试 1912→**1913**；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；closure/drop/field/init/real_bench/miscompile(10/10)/checks/cli 无失败；clippy 0；evidence OK（129/1917/6/1911/1913）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r15\*.man | % { & target\debug\lanc.exe --check $_.FullName }`

> **B10-R22 更新（A55 收窄；R62）**：`B2_fmut_arr_write_sa_w_field`（写不相交 `sa.w`）、`B6_fmut_arr_move_sa_w_then_use`（移 `sa.w` 后写 w）现 **ALLOW**（Rust 允；run=16）；`B1/B3/B4/B5`（根借用/读根/写根）仍拒。
