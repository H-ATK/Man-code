# B17-R35 P-462 回归探针（**D429：GAP-25/GL-11j P1 codegen bug 修复回归 V1–V7**；l-mir 修复后入套件）

- **缺陷**：`v[s.n]` / `v[tt.0]` 等**带投影的裸字段作 Vec/切片下标** → `--check` 通过、clang 报 invalid IR（`icmp ult %struct.0 %t5, %t6` / `icmp ult { i64, i64 } ...`）。根因：`crates/l-mir/src/lower.rs` 的 Vec/切片下标两处（`lower_expr` 读路径 / `try_place` 写路径）用 `idx_place.local`（根局部）做边界检查与 `Projection::Index { index }`，未先把字段值读进临时局部（`lower_array_index`）；数组路径早已走该助手所以正常。
- **修复（B17-R35）**：两处改用 `let (idx_local, idx_ty) = self.lower_array_index(index)?;`，边界检查 `Lt` 与 `Projection::Index.index` 均用 `idx_local`。
- **修前/修后（同一批探针，`lanc --check` 均 0）**：
  | 用例 | 说明 | 修前 -O0 | 修后 -O0/-O2/-O3/-Os |
  |---|---|---|---|
  | V1_simple_struct_index | `S(1usize)` 字段 `v[s.n]` | clang invalid IR（exit 1） | **20** |
  | V2_tuple_field_index | `tt=(1,0)` 元组字段 `v[tt.0]` | clang invalid IR | **20** |
  | V3_nested_struct_field | 嵌套字段 `v[s.i.n]` | clang invalid IR | **20** |
  | V4_array_elem_index | 数组元素 `v[a[1]]` | clang invalid IR | **20** |
  | V5_write_field_index | 写 `v[s.n] = 99i64` 再读 | clang invalid IR | **99** |
  | V6_loop_field_index | `while s.n < 2` 累加 `v[s.n]`（10+20） | clang invalid IR | **30** |
  | V7_struct_elem_field | `Vec<Pt>` + `v[s.n].x` | clang invalid IR | **20** |
- **注**：V1/V2 对应归档 `b17r9-defect/V1_simple_struct_index.man`、`V4_tuple_field_index.man`（原档案保留不动）；V3–V7 为本轮新增的同类投影下标形态（嵌套字段/数组元素/写路径/循环/元素字段链）。
- 归档 `b17r9-defect/` 保留（不删证据）；套件测试 `miscompile_probes::b17_r35_p462_field_index_regression`（7 形×4 O 级，stderr 空）。
- **不称安全；不关 IR-83；不 waiver；P-462 待 Lead/独立复核确认。**
