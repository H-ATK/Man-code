# B13-R12 探针（C12 抽验/记录更正）：循环/分支重初始化组合——Man 拒（E-BORROW-CONFLICT）与 Rust E0499/E0382 对齐；`loop` 无条件 break 移出一次 → 允（Rust 允）

> B13（2026-12-27 起；新批 40 轮；B13-R12）；Man `lanc --check/--run`（B13-R11 构建，binary 未变）；Rust 对照 rustc 1.100.1（`--emit=metadata`；helper fn）。**C12 记录更正（UNVERIFIED→CLOSED 对齐；D330 2C 更正；R34 既有 test `loop_reinit_and_multi_cap_closure_r34` 7 允+8 拒）+ 本轮紧凑抽验 K1–K6**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 拒（Rust 拒；Man E-BORROW-CONFLICT；`--check` rc 1）
| 用例 | 说明 | Rust |
|---|---|---|
| K1_while_reinit_then_use | `while { sa.w = W(&mut p3,&mut q3); i+=1 }; sa.w.r.a` | E0499（p3/q3 重复 &mut） |
| K2_while_move_each_iter | `while { let g: W = sa.w; i+=1 }` | E0382（sa.w moved） |
| K3_while_move_reinit | `while { let g = sa.w; sa.w = W(&mut p3,&mut q3); i+=1 }` | E0499 |
| K4_loop_reinit_break | `loop { sa.w = W(&mut p3,&mut q3); if c { break } }` | E0499 |
| K6_if_move_else_reinit | `if c { let g = sa.w } else { sa.w = W(..) }; sa.w.r.a` | E0382（sa.w moved） |

## 允（Rust 允；Man 允 + 运行值）
| 用例 | 说明 | run |
|---|---|---|
| K5_loop_move_once_break_allowed | `loop { let g: W = sa.w; z = g.r.a; break }; return z`（无条件 break 移出一次并使用 g） | **1**（4 O 级、stderr 空） |

## 结论
- K5 改为 `z = g.r.a` 使用移出值（避免 W-UNUSED-VARIABLE 警告；Man run → **1**、Rust r c 0）。
- 紧凑抽验（不同 p1/p3 引用、避免探针基数冲突）复现 R34 对齐结论：循环/分支重初始化组合 = Man 拒与 Rust E0499/E0382 **对齐（非 FP、非 FN；C12 原 UNVERIFIED 冻结→D330 2C 更正为对齐）**；`loop` 无条件 break 移出一次 Man/Rust 均允。
- 测试：新 `miscompile_probes::b13_r9_c12_loop_reinit_aligned`（5 拒 + 1 允×4 O 级）；`miscompile_probes` 32→**33/33**；矩阵 C12 行 UNVERIFIED→CLOSED（对齐）→ **CLOSED 92 / UNVERIFIED 0**（合计 129 不变）。
- 边界：诊断族名不同（Rust E0499/E0382 vs Man E-BORROW-CONFLICT）为记录，不写成“已验证/等价证明”；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
