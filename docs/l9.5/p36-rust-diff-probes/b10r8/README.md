# B10-R8（GAP-03 FP 收窄）探针：嵌套只读闭包深捕获路径（A14 修复；B10-R8）

> 主线 B10-R8（2026-12-27；B10 第八轮）；Man `lanc --check/--run`（B10-R8 构建；sha `F413AD210324015A`）。**IR-83 同族保守 FP 收窄（非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R48/B10-R8 修复；R31–R47 拒；Rust 允）
| 用例 | 说明 | 运行值 |
|---|---|---|
| N1_nested_move_w | 嵌套只读闭包 + 移出不相交 `sa.w` | 23 |
| N2_nested_read_w_after | 调用后读 `sa.w` | 23 |
| N3_nested_read_w_while | 调用前读 `sa.w` | 23 |
| R2_nested_fmut_write_arr_move_w | 嵌套 FnMut 写 `sa.arr[0]` + 移出 `sa.w`（Rust R2 允） | 30 |
| R4_nested_readonly_move_w | 只读嵌套 + 移出 `sa.w`（Rust R4 允） | 23 |
| Q4_nested_move_w_then_use_sa | 闭包未用（NLL 死）+ 移 `sa.w` + 读 `sa.arr[1]`（Rust 允） | 11 |

## 2. 拒（保持；Rust 拒）
| 用例 | 说明 |
|---|---|
| Q1_nested_write_same_path | 嵌套闭包存活期写捕获路径 `sa.arr[0]`（Rust E0503/E0506） |
| Q2_nested_move_captured_arr0r | 移出捕获路径 `sa.arr[1]`（Rust E0505） |
| Q3_direct_capture_then_move_w | 直接闭包捕获后移出被捕获 `sa.w`（R32 回归保持） |
| R1_nested_fmut_write_w_move_w | 嵌套 FnMut 写 `sa.w` + 外部移出 `sa.w`（Rust E0505） |
| R3_nested_fmut_write_arr_read_arr | FnMut 写 `sa.arr[0]` + 外部读 `sa.arr[1]`（Rust E0503） |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs`：新增 `closure_capture_paths_deep`（递归内层闭包捕获路径经外层 cap 前缀拼接；跳过我内层 env 复制粗化；写入捕获路径也计入）与 `closure_capture_moves_deep`（喂内层 env 的复制替换为内层真正移出；内层只读 → 不记 moved）；`closure_paths` / `env_cap_paths` / `env_cap_moves` 改用 deep。
- Rust 对照（rustc 1.100.1）：R1 E0505；R2 允；R3 E0503；R4 允 → Man 对齐（R2/R4 允；R1/R3 拒）。
- 回归：`nested_readonly_closure_capture_b10r8`（5 允+5 拒）；`borrow_soundness` 172→**173**；总测试 1907→**1908**；R-12 11/11（sha `F413AD210324015A`）；borrow/closure/drop/field/init/real_bench/miscompile 无失败；clippy 0。
- 仍保守（→B10+）：闭包含调用/间接且路径不可见时整根；Index 处路径截断（前缀重叠，如写 arr[0]+读 arr[1] 由前缀判拒，Rust 亦拒）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r8\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
