# B13-R4 探针（GAP-25/GL-11j 批 17）：Box 根上的字段链 drop（`drop(p.b)` / `drop(p.b.s)` / `drop(*p.b)` / `drop(p)` on `Box<P>`）4 O 级 + 部分移出后整根拒绝

> B13（2026-12-27 起；新批 40 轮；B13-R4）；Man `lanc --check/--run`（B13-R4 构建）；Rust 对照 rustc 1.100.1。**GAP-25/GL-11j 批 17（错编译检测体系化；GL-04a 收窄链 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（Rust 允；4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| G1_drop_boxroot_field | `p: Box<P>; drop(p.b); p.k`（丢 Box 字段） | 2 |
| G2_drop_boxroot_boxfield | `drop(p.b.s); p.k + 1`（Box 字段内字段） | 3 |
| G3_drop_deref_boxroot_boxfield | `drop(*p.b); p.k`（Box 解引用） | 2 |
| G4_drop_boxroot_whole | `drop(p)`（整 Box） | 5 |

## 拒（保持；Rust E0382 同）
| 用例 | 说明 | 诊断 |
|---|---|---|
| G5_use_boxroot_after_field_drop | `drop(p.b); p.b.n` | E-USE-AFTER-MOVE |

## 测试
- 新 `miscompile_probes::b13_r3_boxroot_chain_drop_opt_levels`（4 允 ×4 O 级 + G5 拒）；`miscompile_probes` 27→**28/28**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
