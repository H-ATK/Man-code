# `lanc dap`：嵌套 `Vec<Vec<T>>` / `Vec<Struct>` 元素显示与深层 `evaluate`（2026-12-17，第 209 轮）

> 前情：第 204 轮 `Vec` 元素子项/子 ref；第 205 轮枚举 payload 子 ref；第 206 轮 `evaluate` payload 子路径。
> 当时嵌套 `Vec<Vec<T>>` 的内层 `Vec<T>` 没有合成 DIE，`Vec<Point>` 无同类型局部变量时 `Point` DIE 也被 LLVM 丢弃，
> 所以外层只显示 ptr/len/cap、`elems` 缺失。本轮补 **元素类型递归发 DIE + 全部结构类型进 retainedTypes**。

## 1. 根因

- `debug_synthetic_id` 对 `Vec<T>`/`&[T]` 只建外层合成聚合（ptr/len/cap 字段），**不递归元素类型**：
  - `Vec<Vec<i64>>` 的内层 `Vec<i64>` 合成结构体不存在 → `format_vec_elements` 取不到元素步长/DIE；
  - `Vec<Point>` 的 `Point` 结构体 DIE 不会被创建（除非另有 `Point` 局部变量）；
- `retainedTypes` 只保留名字含 `::` 的 `Enum::Variant`；即使递归创建了内层 `Vec<i64>`/`Point`，它们不被任何
  `DILocalVariable` 直接引用，仍会被 LLVM 从 DWARF 丢掉（实测 `outer` 的 `elems` 可用但 `pts` 的 `elems` 缺失）。

## 2. 实现（`crates/l-codegen-llvm/src/emit.rs`）

- `debug_type_id` 的合成类型分支返回后，若类型是 `Vec<T>` 或 `&[T]`，递归调用 `debug_type_id(T, depth+1)`
  确保元素类型 DIE 被创建（`Vec<Vec<T>>` 内层 `Vec<T>`、`Vec<Point>` 的 `Point`、`Vec<String>` 的 `String`、`Vec<Enum>` 的枚举/payload 结构体）；
- `retainedTypes` 收集改为 **`struct_ids` 全部值**（`debug_type_id` 只为用到的类型建 DIE；含结构体、枚举、payload 合成结构体、`Vec`/`&[T]`/String 合成结构体）——
  内层容器/元素结构体不再被 LLVM 丢弃。
- DAP 侧无需新逻辑：内层 `Vec<T>` 合成结构体存在后，既有 `format_aggregate`（`elems:`）、`aggregate_variables`
  （`[i]` 子项/子 ref）、`eval_path`（`Index`/`Field`/`len`）自动生效。

## 3. 回归（`crates/lanc/tests/dap.rs`，dap 21 → 22；全仓 1273 → 1274）

- 新增 `dap_expands_nested_vec_and_struct_elements`：
  - 源码：`let mut outer: Vec<Vec<i64>> = vec_new()`；`a=[1,2]`、`b=[3,4]` push 进 outer；`let mut pts: Vec<Point> = vec_new()`，`vec_push(pts, Point(5, 6))`（**无 `Point` 局部变量**）；`n = vec_len(outer)+vec_len(pts)`=3；停 `return n`（第 24 行）；
  - Locals（含 a/b/n/outer/pts）：`outer` ref 1002，值 `Vec<Vec<i64>> { ptr, len: 2, cap: 4, elems: [Vec<i64> { ptr, len: 2, cap: 4, elems: [1, 2] }, Vec<i64> {... elems: [3, 4] }] }`；
    `pts` ref 1003，值 `Vec<Point> { ptr, len: 1, cap: 4, elems: [Point { x: 5, y: 6 }] }`（**无需 Point 局部**）；
  - 展开 `outer`（1002）：`ptr`/`len`/`cap` + `[0]` 内层 `Vec<i64> { ... elems: [1, 2] }`（ref 1004）、`[1]`（ref 1005）；展开 1004 → `ptr`/`len` + `[0]=1`/`[1]=2`；
  - `evaluate`：`outer[0][1]`=2、`outer[1].len`=2、`pts[0].x`=5、`pts[0].y`=6（深层路径；`pts[0].x` 此前待修清单标“未做”，本轮验证已可用）；
  - 继续运行 → exit 3。
- 既有 21 条 DAP 测试全过（含 204/205/206 的 Vec/枚举/payload 测试；`retainedTypes` 扩充未破坏既有解析）；
- dap 21→**22**、全仓 1273→**1274**；诊断码 99 不变。
- 首轮测试揭示 `Vec<Point>` 无 `elems`（`Point` DIE 未保留）→ 将 `retainedTypes` 改为全部结构类型后通过。

## 4. 仍没做（不假装）

- `Vec` 各层展开仍只列前 8 个元素子项；>32 固定数组第 32+ 字段；payload 只展开一层；
- 深层 `evaluate` 的其它组合（如 `outer[0][0]` 之外的枚举 payload 嵌套结构体字段）未系统覆盖；`pts[0].x` 已验证可用；
- 指针解引用/pointee、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台/裸机；
- `Vec` 元素类型为 `&str`/切片/闭包等未在 DAP 中验证（`debug_type_name` 仅支持标量/指针/结构体/枚举/String/str/Vec/数组）。
