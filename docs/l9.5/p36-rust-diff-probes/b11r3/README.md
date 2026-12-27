# B11-R3 探针（GL-04a 收窄）：经 Box 字段可 `drop`（`drop(p.b.s)` / `drop(b.s)` / 临时 Box 字段 / 嵌套）

> B11（2026-12-27 起；新批 40 轮；B11-R3）；Man `lanc --check/--run`（B11-R3 构建）；Rust 对照 rustc 1.100.1。**GL-04a 收窄（R71；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B10 停在 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（Rust 允；R71 起允；4 O 级运行值）
| 用例 | 说明 | run |
|---|---|---|
| Q5_box_field_drop | `drop(p.b.s); p.k` | 2 |
| S1_local_box_field_drop | `let b: Box<P>; drop(b.s); b.k` | 3 |
| S2_temp_box_field_drop | `drop(box_new(P(..)).s)` | 4 |
| S3_box_field_sibling_read | `drop(p.b.s); p.b.k + p.k` | 5 |
| S6_nested_boxfield | `drop(o.p.b.s); o.p.k + o.p.b.k` | 5 |
| Q1_tuple_field_drop | `drop(t.0); t.1` | 1 |

## 拒（保持；Rust 拒或保守）
| 用例 | 说明 | 诊断 |
|---|---|---|
| S4_drop_boxfield_then_box | `drop(p.b.s); drop(p.b)` | E-USE-AFTER-MOVE（Rust E0382 同） |
| S5_drop_boxfield_then_whole | `drop(p.b.s); drop(p)` | E-USE-AFTER-MOVE（Rust E0382 同） |
| Q2_box_deref_drop | `drop(*b)`（Box 解引用移动；Rust 允） | E-DROP-REF（保守→后续） |

## 修法/测试
- `crates/l-hir/src/check.rs::is_drop_place`：Field 基允许 `Box(inner)`（inner Struct/Tuple）且 base 为合法 drop place（直接/自有字段/临时 Box）；lowering 的 Box 字段移出/部分移动已支持（R6 后 `let s: String = p.b.s` 可运行）。
- 测试：`drop_frontend::drop_box_field_b11r3`（6 允 + 3 拒）；`drop_temporary_owned_values_b11r2` box_field 由拒→允；`box_field_move` 负例 `drop(p.b.s)` → 改为 `drop(*b)`（仍拒）。
- 回归：drop_frontend 12/12；box_field_move 6/6；field_moves 3/3；init_flow 11/11；borrow 179/0；real_bench 5/5；checks 406 passed/1 ignored；l-hir/l-mir/l-codegen-llvm；R-12 11/11；clippy 0；evidence 见报告。

> **B11-R4 更新（R72；GL-04a 收窄）**：`Q2_box_deref_drop`（`drop(*b)`）现 **允许**（Rust 允；`drop(*b)` ≡ drop(b)；见 `b11r4/` 与 `drop_frontend::drop_box_deref_b11r4`）；经 `&mut`/`&Box` 解引用仍拒（Rust E0507）。
