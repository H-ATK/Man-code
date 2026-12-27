# B13-R2 探针（GAP-25/GL-11j 批 16）：R46/B10-R6 `drop(p.s)` 自有聚合字段析构形状 4 O 级运行值

> B13（2026-12-27 起；新批 40 轮；B13-R2）；Man `lanc --run`（B13-R2 构建）；Rust 对照 rustc 1.100.1。**GAP-25/GL-11j 批 16（错编译检测体系化；GL-04a 基础字段 drop 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（Rust 允；4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| F1_drop_field_run | `drop(p.s); p.k`（P{s:String,k:i64}） | 1 |
| F2_drop_nested_field_run | `drop(o.p.s); len(o.z)`（O{p,z}） | 2 |
| F3_cond_drop_field_run | `if c { drop(p.s) }; p.k`（c=true） | 7 |
| F4_drop_vec_field_run | `vec_push(v.v, 1); drop(v.v); v.k`（V{v:Vec<i64>,k}） | 7 |

## 测试
- 新 `miscompile_probes::b13_r2_drop_field_opt_levels`（4 形状×4 O 级）；`miscompile_probes` 26→**27/27**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
