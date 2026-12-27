# R36 FN-2 探针（FnOnce 闭包重复调用/复制 → 真实运行时别名；D332/D333）

> 主线 R36（2026-12-27）；Man `lanc --check`（R35 构建 `d07cb22b`）；Rust 对照在 `docs/l9.5/verify-b9-r35-rust-results.json` 或见下。**当前 R35 构建全部 ALLOW（FN-2）；Rust 拒（E0382）；必修 R37（P36c 首轮；D333）**。不写成已修；IR-83 保持 OPEN。

| 用例 | Man R35 | Rust | 分类 |
|---|---|---|---|
| N1 `let f=|| take_w2(sa.w); f(); f()` | **允（FN-2）** | E0382 | **OPEN-FN（D332；P0 级；必修 R37）** |
| N2 `let f=|| take_w2(sa.w); let g=f; f(); g()` | **允（FN-2）** | E0382 | **OPEN-FN（必修 R37）** |
| N6 `let f=|| take_wn(sa.w.inner); f(); f()` | **允（FN-2）** | E0382 | **OPEN-FN（必修 R37）** |
| N3 `let f=|| take_w2(sa.w); let g=f; g()`（移动后单次调用） | 允 | OK | CLOSED（R36 对齐；修后须保持） |
| N4 `let f=|| sa.w.inner.r.a; f(); f()`（只读两次） | 允 | OK | CLOSED（只读闭包两次允；修后须保持） |
| N5 `let f=|| take_w2(sa.w); f()`（单次调用） | 允 | OK | CLOSED（单次调用正常；修后须保持） |

**D332 实测（Lead/独立）**：`let f=|| -> i64 { vec_push(vv, sa.w); return 0i64 }; f(); f();` → `--run` `a0=33 a1=33 b1=99`（vv[0]/vv[1] 同指一个 `&mut Pair`；写 vv[0] 后 vv[1] 变 99）；Rust E0382；`let g=f; f(); g()` 同；`|| take_w2(sa.w); f(); f()` 同；只读闭包两次调用允；单次调用正常。
**根因**：FnOnce 闭包调用不消费闭包；闭包变量可复制（每次调用 `_36 = f` 拷贝 closure → env 拷贝含 `&mut` 字段 → 闭包体从副本移出同一 `&mut` 聚合 → 两份独占别名）。MIR：`_36 = _33; _37 = ref _36.env; call closure(copy _36.code)(copy _37)`；闭包体 `_1 = _0.*.cap0; call take_w2(copy _1.w)`。
**修法（R37；D332/D333）**：闭包调用后标记已消费；`let g=f` 移动并标记 f 已移；调用已消费/已移闭包拒；只读闭包（体无按值移出）两次调用保持允；回归：只读闭包两次/单次 move 闭包/`let g=f; g()`/两闭包移同字段/`f(); f()` 拒/`let g=f; f()` 拒。
**复跑**：
```powershell
$lanc = 'target\debug\lanc.exe'
Get-ChildItem docs\l9.5\p36-rust-diff-probes\r36\N*.man | ForEach-Object {
  $out = & $lanc --check $_.FullName 2>&1 | Out-String
  "{0} exit={1} :: {2}" -f $_.Name, $LASTEXITCODE, (($out -split "`n" | Where-Object { $_ -match 'E-BORROW|error' } | Select-Object -First 1) -join '').Trim()
}
```
预期（R35 构建）：N1/N2/N6 允（FN-2，待 R37 修）；N3/N4/N5 允。
