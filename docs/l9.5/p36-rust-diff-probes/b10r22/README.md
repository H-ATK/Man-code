# B10-R22 探针（A55 收窄）：FnMut 闭包存活期外部访问不相交字段 → 允（对齐 Rust 2021 不相交捕获）；同路径仍拒

> 主线 B10-R22（2026-12-27；B10 第二十二轮）；Man `lanc --check/--run`（B10-R22 构建；sha `06FA7FE956B3A8E9`）；Rust 对照 rustc 1.100.1（edition 2021）。**IR-83 同族保守 FP 收窄（A55；非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。**用户暂停令（D379）：R22 后暂停，不开始 R23+。**

## 1. 允（R62/B10-R22 修复；R49–R61 保守拒；Rust 允）
| 用例 | 说明 | Man run | Rust |
|---|---|---|---|
| A55a_fmut_arr_move_w | 闭包写 `sa.arr[0]` + 外部移出 `sa.w` | 30 | OK |
| A55b_fmut_arr_read_w | 闭包写 `sa.arr[0]` + 外部读 `sa.w` | 30 | OK |
| A55c_fmut_w_read_arr | 闭包写 `sa.w` + 外部读 `sa.arr[0]` | 30 | OK |
| A15_6 / A15_7 / B2 / B6（归档，R62 由拒→允） | 同族不相交移出/读/写 | 30/30/16/16 | OK |

## 2. 拒（保持；Rust 拒）
| 用例 | 说明 | Rust |
|---|---|---|
| A55d_fmut_arr_read_arr | 闭包写 `sa.arr` + 外部读 `sa.arr`（同路径） | E0503 |
| A55e_fmut_w_write_w | 闭包写 `sa.w` + 外部写 `sa.w`（同路径） | E0506 |
| A18d/A18h（B10-R14） | 闭包存活期写根 `p5.a` / 借 `&mut p5` | E0506 |
| B1/B3/B4/B5（B10-R15 归档） | 根借用/读根/写根（根规则） | E0506 |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs`：① `closure_capture_paths`/`_deep` 记录 FnMut 对 cap 子字段的**写路径**（`_1.*.arr…` 跳过 Deref 取字段前缀；Index 处截断）；② 捕获窗口 cap_paths 接受「映射到具名聚合 q 的临时 `&mut` 条目」；③ 跳过闭包 env 捕获的 `&mut` 聚合临时引用的整根 `&mut sa` 事实（窗口由路径规则 + 根规则 p1..p6 覆盖）。
- 回归：`fmut_disjoint_capture_a55_b10r22`（3 允+2 拒）；`fmut_env_write_b10r9` 增 4 允；`b10_probe_archive_reject_side_batch7`（拒绝侧 27 + 允许侧 12）；borrow **179/0**；总测试 **1919**；R-12 11/11（sha `06FA7FE956B3A8E9`）；示例 19 正确；closure/drop/field/init/real_bench/enum_drop/checks 无失败；clippy 0；evidence OK（129/1923/6/1917/1919）。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r22\*.man | % { & target\debug\lanc.exe --check $_.FullName }`

## 4. 运行值与批次（B10-R23 更新）
- 4 O 级（-O0/-O2/-O3/-Os）运行值：A55a=30、A55b=30、A55c=**10**（9+1）、A15_6=30、A15_7=30、B2=16、B6=16；stderr 空（`miscompile_probes::b10_a55_disjoint_probes_batch8_across_opt_levels`）。
- `b10_probe_archive_reject_side_batch7` 增补：拒绝侧 A55d/A55e/B3/B5（E-BORROW-CONFLICT）；允许侧 A55a/A55b/A55c。
