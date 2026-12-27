# B10-R3（R41+ FP 收窄）探针：`&mut` 字段隐式重借用（A16/D10 修复；B10-R3）

> 主线 B10-R3（2026-12-27；B10 第三轮）；Man `lanc --check`（B10-R3 构建；sha `D4BBFB8853B3C1FD`）。**IR-83 同族保守 FP 收窄（非 FN/P0 族修复）**；IR-83 保持 OPEN；B10 非 B9（B9 40/40、clean 36/40 不变）。

## 1. 允（R43/B10-R3 修复；R7–R8 起拒；Rust 允 = 隐式重借用）
| 用例 | 说明 |
|---|---|
| A1_move_field_w_r | `let g: &mut Pair = sa.w.r`（字段） |
| A2_move_nested_field | `let g: &mut Pair = sa.w.inner.r`（嵌套字段） |
| A6_arr_elem_move | `let g: &mut Pair = sa.arr[0].r`（数组元素字段；Rust 重借用允） |
| A7_tuple_field_move | `let g: &mut Pair = t.0`（元组字段） |
| A3/A4 | 先读/先用 g 后读源/兄弟；兄弟读（Rust 允） |
| G3/G5 | `&mut *g` 链后读源；写 g + 读兄弟（Rust 允） |
| G6/G7 | 闭包内隐式重借（`let g: &mut Pair = sa.w.r`）与 f 后读兄弟（Rust 允） |
| B1/B2 | 显式 `&mut *sa.w.r` / `&mut *sa.w.inner.r` 保持允 |

## 2. 拒（保持；Rust 拒/同一处多借）
| 用例 | 说明 |
|---|---|
| G1_source_read_while_g_live | g 存活期间读源 `sa.w.r.a`（Rust E0505） |
| G4_write_p6_while_g_live | g 存活期间写根 p6（Rust E0506） |
| A10_move_then_use_sa_w | g 重借后重初始化 `sa.w`（旧 &mut p6 被 drop 而 g 仍用；Rust 拒） |
| A5/A9 | 同一处两次可变借用（探针基数：sa 已持 &mut p1/p5；Rust E0499） |
| H1/H2 | 显式 `&mut *sa.w.r` 后再 `&mut *g` 链——既有保守拒（非本轮回归） |
| G8 | `take_pair_ref(sa.w.r)` 调用实参隐式重借——仍按“复制 &mut”拒（未合成调用期事实；→B10+） |
| G9 | `sa.w.s = &mut p6`（字段赋值 + p6 已借）→ 拒 |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs`：`check_mut_ref_copy_out` ② 具名 `&mut` 目标 ← 投影 `&mut` 来源（非内部名）放行；事实层为 `Rvalue::Use(projected &mut)` → 具名 `&mut` 局部合成等价 Borrow（root=来源局部、path=投影+Deref、MUT），持有者/映射/NLL 与显式 `&mut *place` 一致；内部名（`<for-*>` 等）保持原拒绝（防 for-each 复制 FN）。
- 回归：`implicit_reborrow_and_mut_field_b10r3`（10 允+4 拒）；R7-R7 测试 3 处 needle 随隐式重借语义更新（DB 两副本仍拒=E0499 冲突；DC/EC 复制后写根仍拒=无法写入 z1；BL for-each 仍拒）；`borrow_soundness` 170→171；R-12 11/11（sha `D4BBFB8853B3C1FD`）；r37/r38/r39/b10r1/b10r2 探针回归保持。
- 复跑：`Get-ChildItem docs\l9.5\p36-rust-diff-probes\b10r3\*.man | % { & target\debug\lanc.exe --check $_.FullName }`
