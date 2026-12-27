# B10-R2（R41+ FP 收窄）探针：只读捕获闭包在内层闭包体中两次（A47 修复；B10-R2）

> 主线 B10-R2（2026-12-27；B10 第二轮）；Man `lanc --check`（B10-R2 构建）；**IR-83 同族保守 FP 收窄（非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R42/B10-R2 修复；R39–R41 拒；Rust 允）
| 用例 | 说明 |
|---|---|
| Q1_readonly_inner_twice | `f=|| sa.w.inner.r.a; g=|| { f(); f() }; g()`（A47；Rust Fn/Copy 允） |
| Q2_readonly_inner_twice_outer_twice | 只读内层两次 + 外层两次 |
| Q3_readonly_alias_twice | `let x=f; x(); x()`（只读） |
| Q4_readonly_nested_chain_twice | `g=|| f(); h=|| g()+g()`（只读嵌套链两次） |

## 2. 拒（保持；Rust E0382）
| 用例 | 说明 |
|---|---|
| Q5 | 可消费内层 f 两次（FnA/P2） |
| Q6 | 可消费内层循环（P1） |
| Q7 | 可消费 alias 两次（P6） |
| Q8 | 外层 h 内 g 两次（P5） |
| Q9 | 可消费别名链重复（FnB 同族） |
| Q10 | 可消费内层单次 + 外层两次（K1/N12 同族） |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs`：新增 `closure_consumption_inherited`（全局不动点：闭包体继承的可消费 cap 集合；只读捕获闭包不传播）；`check_closure_consumption` 的闭包体 seed 仅取 `inherited_caps`（不再把所有 cap 载入闭包当可消费）。
- 回归：`readonly_nested_closure_twice_b10r2`（4 允+6 拒）；`borrow_soundness` 169→170；总测试 1902；R-12 11/11（sha `9C0F06712078DD95`）；r37/r38/r39/b10r1 探针回归保持（P7/M7 允；FN-2 全拒；C 系 A40 修复保持）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r2\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
