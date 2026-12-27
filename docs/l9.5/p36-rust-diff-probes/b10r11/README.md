# B10-R11（GAP-03 FP 收窄）探针：A17 闭包经共享引用调用（间接读 env）——纯只读体扩展（B10-R11）

> 主线 B10-R11（2026-12-27；B10 第十一轮）；Man `lanc --check/--run`（B10-R11 构建；sha `3B1B8AAED74B439F`）。**IR-83 同族保守 FP 收窄（非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R51/B10-R11 修复；R31–R50 拒；Rust 允）
| 用例 | 说明 | 运行值 |
|---|---|---|
| A17a_read_outside | `let f=|| rd_sa(&sa)` + 外部读 `sa.arr[0].inner.r.a` | 22 |
| A17d_after_call_read | 调用后读同路径 | 22 |
| A17e_read_w_outside | 外部读 `sa.w.inner.r.a` | 42 |

## 2. 拒（保持；Rust 拒）
| 用例 | 说明 |
|---|---|
| A17b_write_outside | 闭包存活期外部写 `sa.arr[0].inner.r.a`（Rust E0506） |
| A17c_move_w_outside | 闭包存活期移出 `sa.w`（Rust E0505） |
| A13 L1/L2、R32 捕获后移出 | 既有回归保持（同路径写/FnMut/移出被捕获字段） |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs`：`closure_body_is_pure_read` 扩展——允许对捕获值取**共享引用**并把它/只读派生值传给函数（`ro` 只读派生局部：env cap 载入/只读派生/共享引用/调用结果；仍拒可变引用、聚合构造、投影赋值、移出）；纯只读闭包 + 外部标量只读读放行（A13 守卫复用）；外部写/移出仍拒。
- Rust 对照（rustc 1.100.1）：A17a 读允；A17e 读 w 允；A17b2 写 E0506；A17c 移 w E0505 → Man 对齐。
- 回归：`indirect_env_shared_ref_b10r11`（3 允+2 拒）；`borrow_soundness` 175→**176**；总测试 1910→**1911**；R-12 11/11（sha `3B1B8AAED74B439F`）；示例 19 正确；clippy 0。
- 仍保守（→B10+）：闭包体经函数**改**捕获值（&mut 参数/可变方法）不视为纯只读；经函数读非标量/聚合路径外部使用仍拒；嵌套闭包+调用组合待评估。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r11\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
