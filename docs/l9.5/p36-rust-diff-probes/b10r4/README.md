# B10-R4（R41+ FP 收窄）探针：捕获后共享读同被捕获路径（A13 修复；B10-R4）

> 主线 B10-R4（2026-12-27；B10 第四轮）；Man `lanc --check`（B10-R4 构建；sha `7C3DBD39FD620647`）。**IR-83 同族保守 FP 收窄（非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R44/B10-R4 修复；R32–R43 拒；Rust 允）
| 用例 | 说明 |
|---|---|
| K3_shared_read_captured | `let f=|| sa.w.inner.r.a; let t=sa.w.inner.r.a; f()`（只读闭包捕获后共享读同路径） |
| L3_readonly_read_after_call | 调用后读同路径 |
| L4_readonly_sibling_read | 读兄弟路径 `sa.w.inner.s.a` |
| L5_readonly_use_after_capture_before_last | 多次调用前读 |

## 2. 拒（保持；Rust 拒）
| 用例 | 说明 |
|---|---|
| L1_readonly_write_outside | 只读闭包存活期间写同路径（E0506） |
| L2_fmut_write_outside_read | FnMut 闭包存活期间外部读（E0502） |
| L6_readonly_root_p5_read | 读根 p5（sa 已持 &mut p5；E0506） |
| b9r32_capture_then_move_captured_w_rejected | 捕获后移出被捕获聚合（`let w = sa.w`；R32 回归仍拒） |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs`：新增 `closure_body_is_pure_read`（无投影赋值/移出/调用/可变借用；仅 Use/算术/转换/比较）与 `stmt_is_readonly_root_use`（目标简单局部、来源 `q.path` 且场所类型为标量 `Int/Float/Bool/Char`）；R32 捕获窗口规则对“纯只读闭包 + 外部标量只读场所读”放行；写/移出/可变借用/FnMut 仍拒。
- 回归：`shared_read_after_closure_capture_b10r4`（4 允+3 拒）；R32 测试保持（捕获后移出聚合仍拒）；`borrow_soundness` 171→172；R-12 11/11（sha `7C3DBD39FD620647`）；r37/r38/r39/b10r1–b10r3 探针回归保持。
- 仍保守（→B10+）：闭包体含调用（如 `string_len(*s)`）时外部共享读仍拒；闭包外经调用传参读/可变借用仍拒。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r4\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
