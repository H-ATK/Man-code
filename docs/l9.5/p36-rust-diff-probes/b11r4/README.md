# B11-R4 探针（GL-04a 收窄）：Box 解引用移动 `drop(*b)`（`*b` 本地/字段/临时 Box）→ 允（= drop(Box)；Rust 允）

> B11（2026-12-27 起；新批 40 轮；B11-R4）；Man `lanc --check/--run/--emit-mir`（B11-R4 构建）；Rust 对照 rustc 1.100.1。**GL-04a 收窄（R72；FP 收窄；非新 IR/P0 族）**；IR-83 保持 OPEN；B10 停在 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（Rust 允；R72 起允；4 O 级运行值）
| 用例 | 说明 | run | MIR |
|---|---|---|---|
| D1_drop_box_deref_local | `let b: Box<Q>; drop(*b)` | 1 | `drop(_1)`（Box 整根） |
| D2_drop_box_deref_field | `drop(*p.b); p.k` | 2 | `drop(_1.b)` |
| D3_drop_box_deref_temp | `drop(*box_new(Q(..)))` | 4 | `drop(_8)` |
| Q2_box_deref_drop（b11r3） | `drop(*b)` → 0 | 0 | — |

## 拒（保持；Rust 拒）
| 用例 | 说明 | 诊断 |
|---|---|---|
| D4_drop_deref_mut_ref_reject | `drop(*r)`（r: &mut Q；Rust E0507） | E-DROP-REF |
| D5_drop_deref_shared_box_ref_reject | `drop(*rb)`（rb: &Box<Q>；Rust E0507） | E-DROP-REF |
| D6_use_box_after_deref_drop | `drop(*b); b.n`（Rust E0382） | E-USE-AFTER-MOVE |

## 修法/测试
- `crates/l-hir/src/check.rs::is_drop_place`：`Unary Deref` 且被解引用表达式类型 `Box(_)` 且为合法 drop place → 允许（`&mut`/`&Box` 解引用仍拒）。
- `crates/l-mir/src/lower.rs` Drop 降级：`*Box` 归约到 Box 本身（`drop(*b)` ≡ `drop(b)`：释放 Box 分配 + 析构内部 + 标记 Box 已移动；直接 `b.*` 只会析构内部、不释放 Box → 泄漏/重复析构）。
- 测试：`drop_frontend::drop_box_deref_b11r4`（3 允 + 3 拒）；`drop_temporary_owned_values_b11r2` box_deref 拒→允；`box_field_move` 负例改 `&Box` 解引用。
- 回归：drop_frontend 13/13；box_field_move 6/6；field_moves 3/3；init_flow 11/11；borrow 179/0；real_bench 5/5；checks 406 passed/1 ignored；l-hir/l-mir/l-codegen-llvm；R-12 11/11；clippy 0；evidence 见报告。

## R7 补注：Copy 内型 `Box<i64>` 的 `drop(*b); *b` → E-DROP-COPY（Rust 允；保守 FP；非不安全；task-152 O8；D391/D392）

- **R7（D391 裁定；D392 接受文档化）**：`let b: Box<i64> = box_new(...); drop(*b); *b`（内型为 **Copy**）→ Man **`E-DROP-COPY` 拒**；Rust **允**（Rust 对 `*b` 的 Copy 值 drop 合法，之后 `*b` 仍可读）。**Man 保守拒 = FP（非不安全/非 P0）**；接受文档化，**不新开 IR/P0**；**不写成已验证/安全**；不改代码/探针（D391/D392 记录为准）。
- **与 B11-R4（R72）边界**：B11-R4 仅放开 **`Box<Q>` 非 Copy 内型**的 `drop(*b)`（D1–D3 允；= drop(Box)）；**Copy 内型（如 `Box<i64>`）仍按 Copy 规则拒 `E-DROP-COPY`**（保守；Rust 允）；旧 `b11r2/R3` 按 A63 已允许（README 已注）。
- **无独立新探针**（本补注仅文档；如 verify 需要可另加 `Box<i64>` 用例）；不重跑、不改结论/台账/矩阵；B11 非 B9/B10。
