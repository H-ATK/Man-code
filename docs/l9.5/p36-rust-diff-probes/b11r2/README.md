# B11-R2 探针（GL-04a 收窄）：临时自有聚合值/字段可 `drop`（Rust 允；B10-R6 时保守拒）

> B11（2026-12-27 起；新批 40 轮；B11-R2）；Man `lanc --check/--run/--emit-ir/--emit-mir`（B11-R2 构建）；Rust 对照 rustc 1.100.1。**GL-04a Drop 全语义收窄（R70；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B10 停在 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（Rust 允；R70 起允；4 O 级运行值）
| 用例 | 说明 | run |
|---|---|---|
| T1_drop_temp_field | `drop(P(string_from("ab"), 1i64).s)` | 1 |
| T2_drop_temp_nested_field | `drop(O(P(...), string_from("cd")).p.s)` | 2 |
| T3_drop_temp_whole | `drop(P(string_from("ab"), 1i64))` | 3 |
| T4_drop_temp_string | `drop(string_from("hi"))` | 0 |

## 拒（保持；Rust 拒）
| 用例 | 说明 | 诊断 |
|---|---|---|
| R1_drop_index_field_reject | `drop(a[0].s)` 下标字段（Rust E0508） | E-DROP-REF |
| R2_drop_ref_field_reject | `drop(r.s)` 经 `&mut`（Rust E0507） | E-DROP-REF |
| R3_drop_box_field_reject | `drop(p.b.s)` 经 Box（Rust 允；Man 仍保守 → 后续） | E-DROP-REF |
| `drop(p.s); drop(p)` | 部分移出后整根 | E-USE-AFTER-MOVE |

## 修法/测试
- `crates/l-hir/src/check.rs` `is_drop_place`：临时自有聚合（Call/Tuple/ArrayLit/Repeat/Variant）及其字段允许；lowering 复用 `lower_place`（物化临时）+ `Drop{temp}` + 作用域末只析构剩余字段。
- 测试：`drop_frontend::drop_temporary_owned_values_b11r2`（4 允 + 4 拒）；`drop_temporary_is_allowed_b11r2`；`drop_owned_field_moves_out_b10r6` E7 由拒→允；`field_moves`/`init_flow` 负例改为下标字段。
- 回归：drop_frontend 11/11；field_moves 3/3；init_flow 11/11；box_field_move 6/6；borrow 179/0；real_bench 5/5；checks 406 passed/1 ignored；l-hir/l-mir/l-codegen-llvm；R-12 11/11；clippy 0；evidence 见报告。

> **B11-R3 更新（R71；GL-04a 收窄）**：`R3_drop_box_field_reject`（`drop(p.b.s)` 经 Box 字段）现 **允许**（Rust 允；见 `b11r3/` 与 `drop_frontend::drop_box_field_b11r3`）；`R1/R2`（下标/经 &mut）仍拒；`drop(*b)`（Box 解引用移动）仍保守拒。
