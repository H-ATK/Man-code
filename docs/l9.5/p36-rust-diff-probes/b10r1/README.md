# B10-R1（R41+ FP 收窄）探针：FnOnce 闭包消费路径敏感计数（A40 族；D340 冻结 FP → 修复）

> 主线 B10-R1（2026-12-27；P41/B10 首轮）；Man `lanc --check`；Rust 对照（`C1`/`C2` 允；`C4`/`C5`/`C6`/`C8`/`C9`/`C11` 拒 E0382；Rust 实测 C1/C2/C9 允、C9 分支后再用 E0382、C11 同分支两次 E0382）。**IR-83 同族保守 FP 收窄（非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 状态不变）。

## 1. 允（R41/B10-R1 修复；R37–R40 拒；Rust 允）
| 用例 | 说明 |
|---|---|
| C1_if_else_each_once | `if c { r = f() } else { r = f() }`（两分支各一次） |
| C2_early_return_guard | `if c { return f() } return f()`（提前返回守卫） |
| C7_both_return | `if c { return f() } else { return f() }` |
| C3_alias_each_branch | 分支内 `let g=f; r=g()` 各一次 |

## 2. 拒（保持；Rust E0382）
| 用例 | 说明 |
|---|---|
| C4_seq_reject | `f(); f()` 顺序两次 |
| C5_join_use_reject / C10 | 分支后再用（join） |
| C6_branch_then_use_reject | 先用后分支再用 |
| C8_loop_use_reject | `while i < 2 { f() }` 循环内 |
| C9_alias_each_then_reject | alias 分支各一次后再用 |
| C11_if_else_once_same_branch_twice_reject | 同分支两次 |
| C12_alias_each_twice_branch | 分支内 alias 两次 |

## 3. 说明
- 修：`crates/l-borrow/src/check.rs` `check_closure_consumption` 使用计数由扁平出现次数改为 CFG 前向 may-count（`in_max`；cap 2）+ 循环块标记；分支互斥各一次 → join max=1 → 允；路径总使用 ≥2 或循环块使用 → 拒。
- 回归：`fn_once_path_sensitive_consumption_b10r1`（4 允+7 拒）；`borrow_soundness` 168→169；总测试 1901；r37/r38/r39 探针回归保持（FN-2 全拒；只读允；A47 P7 仍保守拒）。
- 边界：may-count 不做路径“已移动”精确状态；`f(); if c { f() }` 等仍拒（保守）；A47 只读内层两次仍 FP（→B10+）；不新开 IR/P0 族。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r1\*.man | % { & target\debug\lanc.exe --check $_.FullName }`

> **B10-R21 归档修复**：`C10_if_then_else_use_reject.man` 原缺 `take_w2` 辅助函数（`--check` 报 `E-RESOLVE-UNDEFINED` 而非本意的 borrow 拒绝）→ 已补 `fn take_w2(x: W2) i64`；现 `--check/--run` 均 exit 1 + `error[E-BORROW-CONFLICT]`（FnOnce 闭包重复消费）。
