# B13-R1 探针（GAP-25/GL-11j 批 15）：嵌套字段链 drop（`o.p.b` / `o.p.b.s` / `*o.p.b`）4 O 级 + 部分移出后整根/整 Box 拒 + `&mut Box` 解引用拒

> B13（2026-12-27 起；新批 40 轮；B13-R1 = 新批第一轮）；Man `lanc --check/--run`（B13-R1 构建）；Rust 对照 rustc 1.100.1。**GAP-25/GL-11j 批 15（错编译检测体系化；GL-04a 收窄链 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| O1_drop_nested_boxfield | `drop(o.p.b); o.k`（`o: O{p: P{b: Box<Q>,k}, k}`；丢 Box 字段） | 3 |
| O2_drop_nested_boxfield_field | `drop(o.p.b.s); o.p.k + o.k`（Box 内字段） | 5 |
| O3_drop_nested_boxfield_deref | `drop(*o.p.b); o.k`（Box 解引用） | 3 |

## 拒（保持；Rust 拒）
| 用例 | 说明 | 诊断 |
|---|---|---|
| O5_use_after_partial_boxfield | `drop(o.p.b.s); drop(o.p.b)`（Rust E0382） | E-USE-AFTER-MOVE |
| O6_use_whole_after_partial_boxfield | `drop(o.p.b.s); drop(o)`（Rust E0382） | E-USE-AFTER-MOVE |
| O7_drop_deref_mut_box_ref | `drop(*r)`（r: &mut Box<Q>；Rust E0507） | E-DROP-REF |

## 边界记录
- O4 `**o.p.b` → E-TYPE-MISMATCH「只能解引用指针、引用或 `Box<T>`」：`o.p.b` 仅一层 Box；`*o.p.b` 已得 Q；非缺陷（写法错误）。
- 嵌套 Box<Box<Q>> 的双解引用 `**b` 由 B11-R6 覆盖（可）。

## 测试
- 新 `miscompile_probes::b13_r1_drop_nested_chain_opt_levels`（3 允 ×4 O 级 + 3 拒）；`miscompile_probes` 25→**26/26**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
