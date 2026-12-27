# B10-R9（GAP-03 矩阵复核）探针：A15 FnMut 闭包写 env 字段——当前实测已允（矩阵更正 + 回归锁）

> 主线 B10-R9（2026-12-27；B10 第九轮）；Man `lanc --check/--run`（B10-R9 构建；sha `F413AD210324015A`）。**矩阵状态复核/回归锁（非新修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（当前已允；Rust 允；R31 时点矩阵标 FP 拒）
| 用例 | 说明 | 运行值 |
|---|---|---|
| A15_1_fmut_arr_write | `let mut f = || { sa.arr[0].inner.r.a = 9; ... }; f()` | 9 |
| A15_2_fmut_w_write | 写 `sa.w.inner.r.a` | 9 |
| A15_3_fmut_twice | 两次调用递增（1→2→3） | 5 |
| A15_4_fmut_then_read_after | 闭包最后使用后外部读同路径 | 18 |

## 2. 拒（Rust 拒）
| 用例 | 说明 |
|---|---|
| A15_5_fmut_read_outside_while | 闭包存活期间外部读同路径（E0502/E0503；`无法读取 … 正被 &mut sa 借用`） |

## 3. 仍保守（A55；→B10+；Rust 允）
| 用例 | 说明 |
|---|---|
| A15_6_fmut_arr_write_move_w | 闭包存活期间移出不相交 `sa.w` → 拒（env 复制整根 `sa` 的根借用） |
| A15_7_fmut_write_then_read_w | 闭包存活期间读不相交 `sa.w...` → 拒（同上） |

## 4. 结论/证据
- **A15 主形状（FnMut 写 env 字段）当前已允**（R7 探针 K1/K2/N4 首次观测；B9 后期/B10 轮次引入；**非 B10-R9 新修**）；矩阵 `A15` 由 FP 更正为 **CLOSED B10-R9**；新增 `A55` 记录残留保守 FP（FnMut 存活期访问不相交字段）。
- 回归：`fmut_env_write_b10r9`（4 允+1 拒）；`borrow_soundness` 173→**174**；总测试 1908→**1909**；R-12 11/11（sha `F413AD210324015A`）；示例 19 正确；clippy 0；evidence OK（129/1913/6/1907/1909）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r9\*.man | % { & target\debug\lanc.exe --check $_.FullName }`

> **B10-R22 更新（A55 收窄；R62）**：`A15_6`（移出不相交 `sa.w`）、`A15_7`（读不相交 `sa.w`）现 **ALLOW**（Rust 2021 不相交捕获允；run=30）；`A15_5`（同路径读）仍拒（Rust E0503）。
