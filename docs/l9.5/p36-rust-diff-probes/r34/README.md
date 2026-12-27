# R34 差分探针（循环/分支重初始化 + 多 cap/间接闭包）——P36b

> 主线 R34（2026-12-27）；Man 侧 `lanc --check`（R32 二叉 `e22917c6`；无运行时改动）；Rust 侧 `rustc 1.100.1 --edition=2021`。**C23 = M10（FN-DIFF，待 Lead）**；其余与 rustc 对齐。不写成已验证；IR-83 保持 OPEN。

## 1. 循环/分支重初始化（M1–M10）
| 用例（Man 文件 / Rust `.rs`） | Man | rustc | 分类 |
|---|---|---|---|
| M1_while_reinit_then_use（`while` 重初始化 fresh 根后使用） | 拒（&mut 根冲突） | E0499 | CLOSED |
| M2_while_move_each_iter（`while` 每轮移出） | 拒（已移动） | E0382 | CLOSED |
| M3_while_move_reinit（`while` 移出+重初始化） | 拒（&mut 根冲突） | E0499 | CLOSED |
| M4_if_move_else_reinit（`if` 移出/`else` 重初始化后使用） | 拒（已移动） | E0382 | CLOSED |
| M5_if_both_reinit（`if` 双分支重初始化 fresh） | 允 | OK | CLOSED |
| M6_loop_reinit_break（`loop` 重初始化+break） | 拒（&mut 根冲突） | E0499 | CLOSED |
| M7_loop_move_break（`loop` 移出+条件 break） | 拒（已移动） | E0382 | CLOSED |
| M8_loop_move_once_break（`loop` 无条件 break 移出一次） | 允 | OK | CLOSED |
| M9_if_move_both（两分支各移出一次） | 允 | OK | CLOSED |
| **M10_while_move_after_reinit（循环内重借用+移出+重赋后使用）** | **允** | **E0499** | **FN-DIFF（rustc-conservative；运行时安全；非 P0；待 Lead 决定修/接受）** |

**C23/M10 说明**：`while i<2 { sa.w = W2(fresh13); let g = sa.w; sa.w = W2(fresh15); i+=1 }; sa.w.inner.r.a`。Rust 在循环内对字段重借用保守报 E0499（`X_b` 两次重赋、`Z3`/`Z4` 结构字段重借也 E0499；`Z1`/`Z2` 简单局部重借允）；Man 允许。逐次执行：每轮 `g` 在轮末 drop；重赋前旧值已移出/覆盖 → 无同时别名（运行时安全）。**不是 unsoundness/P0**；需 Lead 决定：对齐 rustc（循环内字段重借用保守规则）或接受为 Rust-conservative 差异并冻结文档化。

## 2. 多 cap/间接 env 闭包（M34_* / R_M*）
| 用例 | Man | rustc | 分类 |
|---|---|---|---|
| M34_two_roots_move_disjoint（`sa.arr`+`sb.arr` 两 cap；移 `sa.w`） | 允 | OK | CLOSED |
| M34_two_roots_sb_only（只读 `sb.w`；移 `sa.w`） | 允 | OK | CLOSED |
| M34_indirect_rd_sa_then_move（`rd_sa(&sa)` 后移 `sa.w`） | 拒 | E0505 | CLOSED |
| M34_indirect_rd_w_then_move（`rd_w(&sa.w)` 后移 `sa.w`） | 拒 | E0505 | CLOSED |
| M34_indirect_rd_arr_then_move_w（`rd_w(&sa.arr[0])` 后移 `sa.w`） | 允 | OK | CLOSED |
| M34_indirect_rd_target_after_move（移出目标后 `rd_w(&sa.arr[0])`） | 允 | OK | CLOSED |

Rust 对照文件：`R_M1_*..R_M6_*.rs`（`M34_indirect_rd_sa_then_move.rs` 等早期版本使用 `&sa.w` 而非 move，已由 `R_M3`/`R_M4` 的 move 版本取代）。

## 3. 复跑
```powershell
$lanc = 'target\debug\lanc.exe'
Get-ChildItem docs\l9.5\p36-rust-diff-probes\r34\M*.man | ForEach-Object {
  $out = & $lanc --check $_.FullName 2>&1 | Out-String
  "{0} exit={1} :: {2}" -f $_.Name, $LASTEXITCODE, (($out -split "`n" | Where-Object { $_ -match 'E-BORROW|error' } | Select-Object -First 1) -join '').Trim()
}
Get-ChildItem docs\l9.5\p36-rust-diff-probes\r34\R_M*.rs | ForEach-Object {
  $o = & rustc --edition=2021 -o "$env:TEMP\r34check.exe" $_.FullName 2>&1 | Out-String
  "{0} rustc exit={1}" -f $_.Name, $LASTEXITCODE
}
```
预期（Man）：M1–M4/M6/M7 拒；M5/M8/M9/M10 允；M34_* 与表一致。Rust：M1–M4/M6/M7 拒；M5/M8/M9/M10 中 M10 拒（E0499）；R_M1/R_M2/R_M5/R_M6 允；R_M3/R_M4 拒（E0505）。
