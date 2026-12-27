# R37 FN-2 修复探针（FnOnce 闭包消费/线性化；D332/D333/D337）

> 主线 R37（2026-12-27；P36c 首轮）；Man `lanc --check`（R37 修复后构建）；Rust 对照见 `verify-b9-r37-fn2-rust-results.json`（8 拒+6 允；verify）。**修复后 FN-2/4 线性化缺口均拒；只读/共享/单次 move 保持允**。IR-83 保持 OPEN。

## 1. 拒（R37；R35 允 → 现拒；Rust E0382）
| 用例 | 说明 |
|---|---|
| N1 `|| take_w2(sa.w); f(); f()` | 重复调用 |
| N6 `|| take_wn(sa.w.inner); f(); f()` | 重复调用（字段来源） |
| N8/L2 `let g=f; f()` | 复制后 f 再用 |
| N2/L3 `let g=f; f(); g()` | 复制后 f 调用 |
| N12 `let g=f; g(); g()` | g 重复调用 |
| L1 `f(); let g=f; g()` | 线性化缺口 1 |
| L4 `let g=f; g(); let z=f()` | 线性化缺口 4 |
| N9 `while … { f() }` | 循环内调用（Rust E0382） |
| N14 `vec_push(vv, sa.w)` 闭包 `f(); f()` | D332 运行时别名 case（`rt_dc_push`） |
| N11 两闭包 `|| take_w2(sa.w)` | 两 env 移同字段（闭包捕获规则） |
| **L7 `if c { f() } else { f() }`** | **保守 FP（Rust 允；Man 按 2 次拒；非 FN；记录）** |

## 2. 允（R37 保持；Rust 允）
| 用例 | 说明 |
|---|---|
| N3/N16/L6/L8 `let g=f; g()` | 移动一次后单次调用 |
| N4 只读闭包两次 | `|| sa.w.inner.r.a` |
| N7 只读闭包复制后两次 | `let g=f; f(); g()`（Fn/Copy） |
| N5 单次调用 | `|| take_w2(sa.w); f()` |
| N10 `if c { f() }` 单分支一次 | 未再使用 |
| N15 单次 `vec_push` 闭包 | `f()` 一次 |
| N13 未使用闭包 | — |
| L5 共享捕获闭包两次 | `let r=&sa.w.inner.r.a; let f=|| *r; f(); f()` |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs` R37：`check_closure_consumption`（closure 聚合体按值移出捕获字段 → 可消费；`let g=f` 别名传递；统计闭包局部 RHS/终结符使用；**>1 次或循环块 → 拒**；赋值目标不算）。
- 回归：`borrow_soundness::fn_once_closure_consumed_r37`（7 允 + 8 拒）；borrow 165→166；总测试 1898；R-12 11/11（sha `299261EB…`）。
- 复跑：
```powershell
$lanc = 'target\debug\lanc.exe'
Get-ChildItem docs\l9.5\p36-rust-diff-probes\r37\N*.man, docs\l9.5\p36-rust-diff-probes\r37\L*.man | ForEach-Object {
  $out = & $lanc --check $_.FullName 2>&1 | Out-String
  "{0} exit={1} :: {2}" -f $_.Name, $LASTEXITCODE, (($out -split "`n" | Where-Object { $_ -match 'E-BORROW|error' } | Select-Object -First 1) -join '').Trim()
}
```
预期：N1/N2/N6/N8/N9/N11/N12/N14 拒；N3/N4/N5/N7/N10/N13/N15/N16 允；L1/L2/L3/L4/L7 拒；L5/L6/L8 允。
