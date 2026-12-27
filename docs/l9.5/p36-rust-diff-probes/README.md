# P36 Rust 差分探针存档（R33；H33 HashMap 值聚合 N/A 复核）

> 角色：主线（R33；P36b）。用途：把「HashMapInsert/HashMapGetOrInsert 字段来源」「HashMapGet 聚合路径」两个 P36b 未验证必修项的分类证据固化（**N/A：类型层不支持，非 FN**）。不写成已验证；IR-83 保持 OPEN。

## 1. 文件
- `H33_hashmap_i64.man`：`HashMap<i64,i64>` 基线（`hashmap_insert`/`hashmap_get`）。
- `H33_hashmap_w2_insert.man`：`HashMap<i64, W2>` + `hashmap_insert(hm, 1i64, w1)`（W2 含 `&mut`）。
- `H33_hashmap_wn_insert.man`：`HashMap<i64, Wn>` + `hashmap_insert(hm, 1i64, h1)`。
- `H33_hashmap_agg_get_or_insert.man`：`HashMap<i64, W2>` + `hashmap_get_or_insert(hm, 1i64, w1)`。
- `H33_hashmap_i64_get_or_insert.man`：`HashMap<i64,i64>` + `hashmap_get_or_insert` 基线。

（各文件使用相同 `struct Pair/Wn/W2` 与 `main` 初始化：p1..q4 为 `Pair`，无外部依赖；`#[panic_handler]` 为 Man 必需。）

## 2. Man 实测（`lanc --check`，R32 二进制 `e22917c6` / R33 工作树；2026-12-27）
| 用例 | Man exit | 诊断 |
|---|---|---|
| H33_hashmap_i64 | 0 | 允 |
| H33_hashmap_i64_get_or_insert | 0 | 允 |
| H33_hashmap_w2_insert | 1 | `E-UNSUPPORTED`: HashMap 第一刀只支持 `HashMap<i64, i64>`（当前值 `W2`） |
| H33_hashmap_wn_insert | 1 | `E-UNSUPPORTED`（值 `Wn`） |
| H33_hashmap_agg_get_or_insert | 1 | `E-UNSUPPORTED`（值 `W2`） |

**结论**：`HashMap` 当前仅 `i64 → i64`（GL-11c 第一刀；非 i64 键/值在类型层 `E-UNSUPPORTED`，见 `crates/lanc/tests/hashmap.rs` 与 R26 报告）。
因此：
- `HashMapInsert`/`HashMapGetOrInsert` 的**字段来源**（`hashmap_insert(hm, 1, sa.w)` 等）在当前语言中**不可构造**；R26 在 `l-borrow` 中对 HashMapInsert/GetOrInsert 的字段移动跟踪是**防御性代码**（未来 HashMap 聚合值支持时生效），本矩阵不写成已验证。
- `HashMapGet` 返回**聚合**同样不可构造（值类型仅 i64；`hashmap_get` 返回 i64）。
- `HashMap<i64,i64>` 无含 `&mut` 聚合 → 无移动/别名族问题；基线用例允。
- 未来「HashMap 聚合值/Entry API」若支持，需另立 GAP/轮次按本矩阵 B18/B19 重测（非 IR-83 关闭条件）。

## 3. Rust 对照（rustc 1.100.1 --edition=2021；借用/移动层）
- `HashMap<i64,i64>`：`insert`/`get`/`entry().or_insert()` 借用层允。
- `HashMap<i64, W2>`（W2 含 `&mut Pair`）：`map.insert(1, w1)` 移动 `w1` 允；`map.entry(1).or_insert(w1)` 移动 `w1` 允；`map.get(&1).unwrap().inner.r.a` 只读允；移动后再用 `w1` 为 E0382（本库不以 HashMap 承载 `&mut` 聚合，对照仅说明借用层语义，不改变 Man 类型层 N/A 结论）。

## 4. 复跑
```powershell
$lanc = 'target\debug\lanc.exe'
Get-ChildItem docs\l9.5\p36-rust-diff-probes\H33_*.man | ForEach-Object {
  $out = & $lanc --check $_.FullName 2>&1 | Out-String
  "{0} exit={1} :: {2}" -f $_.Name, $LASTEXITCODE, (($out -split "`n" | Where-Object { $_ -match 'E-UNSUPPORTED' } | Select-Object -First 1) -join '').Trim()
}
```
预期：`i64` 两例 exit=0；`W2`/`Wn` 三例 exit=1 且 `E-UNSUPPORTED`。
