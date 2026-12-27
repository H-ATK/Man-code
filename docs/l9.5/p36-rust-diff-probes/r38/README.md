# R38 FN-2 嵌套传递探针（捕获并调用/移出可消费闭包的闭包也可消费）

> 主线 R38（2026-12-27；P36c）；Man `lanc --check`（R37 → R38 修复后）；Rust `rustc 1.100.1 --edition=2021` 对照。**R37 构建 K1/K5/K8/K10 允（FN-2 嵌套同族；真实运行时别名）→ R38 拒**。IR-83 保持 OPEN。

## 1. 拒（R38；R37 允 → R38 拒；Rust E0382）
| 用例 | 说明 |
|---|---|
| K1 `let g=|| f(); g(); g()`（f=|| take_w2(sa.w)） | 嵌套 g 重复调用 |
| K2 同 K1 | 同上 |
| K5 `let h=g; g(); h()` | 嵌套 g 复制后调用 |
| K8 `h=|| g(); h(); h()`（三层） | 三层嵌套重复调用 |
| K10 `g=|| { let x=f; x() }; g(); g()` | 嵌套移出内层 f 后 g 两次 |
| K6 `let g=|| f(); f(); g()` | f 在 g 创建后（已移入）再用 |
| K7 `let g=|| f(); g(); f()` | 同上 |
| K12/K13 | f 与 g 混用（f 已移入 g） |

## 2. 允（R38 保持；Rust 允）
| 用例 | 说明 |
|---|---|
| K3 `let g=|| f(); g()` | 嵌套单次 |
| K4 `let h=g; h()` | g 移入 h 后单次 |
| K9 `f=|| sa.w.inner.r.a; g=|| f(); g(); g()` | 只读嵌套两次 |
| K11 `g()` 后不再用 f | 单次 |

## 3. 修法/证据
- `crates/l-borrow/src/check.rs` R38：`closure_body_uses_caps(body)`（闭包体使用的 cap 索引）+ `check_closure_consumption` 不动点：体使用 cap i 且 env 字段 i 源为已可消费闭包 ⇒ 外层闭包也可消费；外层使用计数 >1/循环 → 拒；`f` 在 g 创建（closure 聚合操作数）计一次使用 → `f(); g()`/`g(); f()` 拒。
- 回归：`borrow_soundness::nested_fn_once_closure_consumed_r38`（4 允+7 拒）；borrow 166→167；总测试 1899；R-12 11/11（sha `4F64D6CC…`）。
- 复跑：
```powershell
$lanc = 'target\debug\lanc.exe'
Get-ChildItem docs\l9.5\p36-rust-diff-probes\r38\K*.man | ForEach-Object {
  $out = & $lanc --check $_.FullName 2>&1 | Out-String
  "{0} exit={1} :: {2}" -f $_.Name, $LASTEXITCODE, (($out -split "`n" | Where-Object { $_ -match 'E-BORROW|error' } | Select-Object -First 1) -join '').Trim()
}
```
预期：K1/K2/K5/K6/K7/K8/K10/K12/K13 拒；K3/K4/K9/K11 允。
