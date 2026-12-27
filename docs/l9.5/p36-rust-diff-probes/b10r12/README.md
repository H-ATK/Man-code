# B10-R12（GAP-03 矩阵复核 + 边界发现）探针：A18 捕获后经根 `&mut` 写——对齐项与 FnMut 存活期根写（A57 FN-DIFF 候选，报 Lead）

> 主线 B10-R12（2026-12-27；B10 第十二轮）；Man `lanc --check/--run`（B10-R12 构建；sha `0F8CDC9F39FFADBA`）；Rust 对照 rustc 1.100.1。**矩阵复核/边界发现（非新修复）**；IR-83 保持 OPEN；**A57 报 Lead 判**；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 对齐（Rust 拒；Man 拒）
| 用例 | 说明 |
|---|---|
| A18a_readonly_write_p5_while | 只读闭包存活期写根 `p5.a`（Rust E0506） |
| A18c_readonly_write_captured_same | 写被捕获路径 `sa.w.inner.r.a`（E0506） |
| A18e_write_p5_before_capture | 捕获前已持 `sa.w.inner.r` 的根 `p5` 写（E0506） |

## 2. 对齐（Rust 允；Man 允）
| 用例 | 说明 | 运行值 |
|---|---|---|
| A18b_readonly_write_p5_after | 闭包最后使用后写 `p5.a`（Rust OK） | 21 |
| A18j_fmut_write_p5_after_call | 调用后写 `p5.a`（Rust OK） | 16 |
| A18f_write_p5_after_closure_dead | 调用后读 `p5.a`（Rust OK） | 42 |

## 3. ⚠ A57（FN-DIFF 候选；IR-83 同族；报 Lead 判；不写成安全）
| 用例 | Man | Rust | 说明 |
|---|---|---|---|
| A18d_fmut_arr_write_p5 | **ALLOW（run=9）** | E0506 | FnMut 写 `sa.arr[0]` + 外部写根 `p5` |
| A18h_fmut_w_then_write_p5 | **ALLOW（run=18）** | E0506 | FnMut 写 `sa.w` + 外部写根 `p5`（env 持 `&mut p5` 副本，外部又写根） |

- 运行时：同一位置顺序写（run=9/18；未见双重释放/错值）；**是否 P0/FN-DIFF 由 Lead 判**；不新开 IR/P0 族；IR-83 保持 OPEN。
- A18g（FnMut arr 写 + 写 p5 + 读 `sa.w`）→ 拒（E-BORROW-CONFLICT）；A18i（FnMut arr 写 + 写 p5 + 移 `sa.w`）→ 拒。

## 4. 结论/证据
- 矩阵 A18 → **CLOSED B10-R12（对齐：只读闭包/死亡后写根；Rust E0506/OK 对照）**；新增 **A57（FN-DIFF 候选；→Lead 判）**。
- 回归：`root_write_after_capture_b10r12`（3 拒+3 允；仅对齐项）；`borrow_soundness` 176→**177**；总测试 1911→**1912**；R-12 11/11（sha `0F8CDC9F39FFADBA`）；示例 19 正确；clippy 0；evidence OK（129/1916/6/1910/1912）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r12\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
