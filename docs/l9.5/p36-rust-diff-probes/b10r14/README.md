# B10-R14 探针（A57 收紧）：FnMut 闭包存活期外部写根 → 拒（对齐 Rust E0506）；A18/R2/A15/A14 回归保持

> 主线 B10-R14（2026-12-27；B10 第十四轮）；Man `lanc --check/--run`（B10-R14 构建；sha `981F691B917D620D`）；Rust 对照 rustc 1.100.1。**A57 修复（R54；IR-83 同族）；非新 IR/P0 族**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 修复：A57（R52 发现 → R54 修复；Man 允/Rust E0506 → 现拒）
| 用例 | R54 结果 | Rust | 说明 |
|---|---|---|---|
| A18d_fmut_arr_write_p5 | **REJ**（E-BORROW-CONFLICT） | E0506 | FnMut 写 `sa.arr[0]` + 外部写根 `p5.a` |
| A18h_fmut_w_then_write_p5 | **REJ**（E-BORROW-CONFLICT） | E0506 | FnMut 写 `sa.w` + 外部写根 `p5.a` |

- 根因（R52）：FnMut 写 env 字段时 lowering 把捕获源降低为临时 `&mut` 引用（`_t = ref mut sa`；env 字段 `_t`）；旧 `env_of` caps 检测因“内部名”跳过 → 捕获窗口/根规则不登记聚合 → 外部写根漏检。
- 修（`crates/l-borrow/src/check.rs`）：① `env_of` caps：内部名临时 `&mut` 引用解析回其**具名聚合目标**（`sa`）；② 根规则：若捕获 q 是 ref→聚合，根集合取该聚合的 `&mut` 字段根（p1..p6）。

## 2. 回归保持（对齐项/既有允许）
| 用例 | 结果 | 说明 |
|---|---|---|
| A18a/A18c/A18e | REJ | 只读闭包存活期写根/捕获路径/捕获前写根（Rust E0506） |
| A18b（→21）/A18j（→16）/A18f（→42） | ALLOW | 闭包死后写/读（Rust OK） |
| A18g/A18i | REJ | FnMut + 含后续 `sa.w` 读/移 |
| R2_nested_fmut_write_arr_move_w（→30） | ALLOW | 嵌套 FnMut 写 arr + 移不相交 `sa.w`（Rust 允） |
| R1_nested_fmut_write_w_move_w | REJ | 嵌套 FnMut 写 w + 移 w（Rust E0505） |
| R4_nested_readonly_move_w（→23） | ALLOW | 只读嵌套 + 移 `sa.w`（Rust 允） |
| A15_1–A15_4 | ALLOW | FnMut 写 env 字段（→9/9/5/18） |
| A15_5/A15_6/A15_7 | REJ | 闭包存活期读同路径/移/读不相交 `sa.w` |

## 3. 证据
- 回归：`root_write_after_capture_b10r12` 加 A18d/A18h 拒（3+2 拒、3 允）；`borrow_soundness` **177/0**；总测试 **1912** 不变；R-12 11/11（sha `981F691B917D620D`）；示例 19 正确；closure/drop/field/init/real_bench/miscompile(10/10)/checks 无失败；clippy 0；evidence OK（129/1916/6/1910/1912）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r14\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
