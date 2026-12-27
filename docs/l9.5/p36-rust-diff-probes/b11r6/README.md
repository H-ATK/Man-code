# B11-R6 探针（GAP-25/GL-11j 批 13）：嵌套 Box 解引用 drop（`drop(*b)` / `drop(**b)` on `Box<Box<Q>>`）与 Box 元组字段 drop；4 O 级 + MIR free 验证

> B11（2026-12-27 起；新批 40 轮；B11-R6）；Man `lanc --check/--run/--emit-mir`（B11-R6 构建）；**GAP-25/GL-11j 批 13（错编译检测体系化；GL-04a 收窄形状）**；IR-83 保持 OPEN；B10 停在 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（Rust 允；4 O 级运行值）
| 用例 | 说明 | run |
|---|---|---|
| P1_drop_inner_box_only | `b: Box<Box<Q>>; drop(*b)`（丢外层 Box+内层 Box+Q） | 1 |
| P2_drop_double_deref | `drop(**b)`（丢内层 Box+Q；外层 free） | 7 |
| P3_drop_field_inner_box | `drop(*p.b); p.k`（`p.b: Box<Box<Q>>`） | 2 |
| P4_drop_field_double_deref | `drop(**p.b); p.k + 1` | 3 |
| P6_box_tuple_field_drop | `b: Box<(String, i64)>; drop(b.0); b.1` | 5 |
| N1_drop_double_deref_box | 同 P2（7） | 7 |

## 拒（保持；Rust E0382 同）
| 用例 | 说明 | 诊断 |
|---|---|---|
| P5_use_after_double_deref | `drop(**b); b.n` | E-USE-AFTER-MOVE |

## MIR 验证（无泄漏/无重复析构）
- P2 `drop(**b)`：`drop(_1.*)`（内层 Box drop glue：析构 Q + free 内层）+ `free(copy _1)`（free 外层）——外层不重复 drop 已移出的内层。
- P1 `drop(*b)`：`drop(_1)`（Box<Box<Q>> drop glue：free 外层 + 内层 Box drop：析构 Q + free 内层）。
- P3/P4 同构（`p.b.*` / `p.b`）。

## 边界
- 词法边界：`p.b.*.s` 字段语法不合法（E-PARSE-TOKEN；Man 字段访问须字段名）；`**b`/`*p.b`/`**p.b` 可。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B11 非 B10/B9；不预判 v57。
