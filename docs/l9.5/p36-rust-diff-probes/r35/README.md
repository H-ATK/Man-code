# R35 闭包体按值移出字段 → 外层源字段移出（D325 同族 FN）探针

> 主线 R35（2026-12-27）；Man `lanc --check`（R34 → R35 修复后）；Rust `rustc 1.100.1 --edition=2021`。**G1/G2 修复前 Man 允（FN）/修复后拒**；H7/H8 = FN-DIFF（rustc E0499 保守；Man 允；运行时安全；D329 先例接受文档化）。不写成已验证；IR-83 保持 OPEN。

## 1. 闭包体按值移出字段后外层再用（G1/G2；修复）
| 用例 | Man R34 | Man R35 | rustc | 分类 |
|---|---|---|---|---|
| G1 `|| take_wn(sa.w.inner); f(); sa.w.inner.r.a` | 允（FN） | **拒**（已移动字段 `sa.w.inner`） | E0382 | FIXED R35（A29） |
| G2 `|| take_w2(sa.w); f(); sa.w.inner.r.a` | 允（FN） | **拒**（`sa.w`） | E0382 | FIXED R35（A29） |
| G3 `|| take_w2(sa.w); let g=sa.w; ...` | 拒 | 拒（闭包捕获） | E0382 | CLOSED（A33） |
| G5 `|| take_wn(sa.w.inner); sa.w = ..; f()` | 拒 | 拒（闭包捕获） | E0382/E0505 | CLOSED（A33） |
| G6 `|| take_wn(sa.w.inner); let h=sa.w.inner; f()` | 拒 | 拒（闭包捕获） | E0382/E0505 | CLOSED（A33） |
| H9 `|| take_wn(sa.w.inner); sa.w.inner.r.a; f()`（调用前） | 拒 | 拒（闭包捕获） | E0382 | CLOSED（A33） |

**修（R35）**：`closure_capture_moves(body, types)` 收集闭包体按值移入 env 的字段路径（Call 实参/Aggregate 字段/Use 聚合/容器值/Return；仅叶为含 `&mut` 聚合）；`env_cap_moves` 在 env 聚合语句处并入 `state`（`check_aggregate_move_uses` 与 CFG `transfer_fields` 均如此）→ 外层再用命中「已移动字段」。

## 2. 对齐与 FN-DIFF
| 用例 | Man R35 | rustc | 分类 |
|---|---|---|---|
| G4 `|| { let a = sa.w.inner.r.a; a }; f(); sa.w.inner.r.a` | 允 | OK | CLOSED（A31 读后读） |
| H1 `|| take_wn(sa.w.inner); f(); sa.w.r.a`（兄弟） | 允 | OK | CLOSED（A30） |
| H2 `|| take_w2(sa.w); f(); sa.arr[0].inner.r.a` | 允 | OK | CLOSED（A30） |
| H3 `|| take_wn(sa.w.inner); f(); sa.arr[0].inner.r.a` | 允 | OK | CLOSED（A30） |
| H5 `|| take_wn(sa.w.inner); sa.w.r.a; f()`（调用前兄弟） | 允 | OK | CLOSED（A30） |
| **H7** `|| take_wn(sa.w.inner); f(); sa.w = W2(..)` | 允 | **E0499** | **FN-DIFF（rustc 保守；运行时安全；非 P0；D329 先例接受文档化；A32）** |
| **H8** `|| take_wn(sa.w.inner); f(); sa.w.inner = Wn(..); sa.w.inner.r.a` | 允 | **E0499** | **FN-DIFF（同上；A32）** |

H7/H8 说明：Rust 因闭包 env 类型仍含旧 `&mut` 根，循环/重初始化时保守报 E0499；Man 允；闭包为 FnOnce，调用后 env 已移出、旧 `&mut` 已 drop；重初始化新 `&mut` 到 p5 无同时别名 → 运行时安全；与 C23/C23b 同类（D329 判为 Rust 保守差异、非 Man FN/P0）。

## 3. 复跑
```powershell
$lanc = 'target\debug\lanc.exe'
Get-ChildItem docs\l9.5\p36-rust-diff-probes\r35\M*.man, docs\l9.5\p36-rust-diff-probes\r35\G*.man, docs\l9.5\p36-rust-diff-probes\r35\H*.man -ErrorAction SilentlyContinue | ForEach-Object {
  $out = & $lanc --check $_.FullName 2>&1 | Out-String
  "{0} exit={1} :: {2}" -f $_.Name, $LASTEXITCODE, (($out -split "`n" | Where-Object { $_ -match 'E-BORROW|error' } | Select-Object -First 1) -join '').Trim()
}
```
预期（R35 Man）：G1/G2/G3/G5/G6/H9 拒；G4/H1/H2/H3/H5/H7/H8 允。
