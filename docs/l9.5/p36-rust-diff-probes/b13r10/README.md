# B13-R14 探针（GAP-25/GL-11j 批 19）：drop-flag 混合路径（条件 drop+else 重赋值/未初始化声明/仅条件 drop/条件 move/循环 drop+重赋值/for·while 覆盖旧值）4 O 级运行值

> B13（2026-12-27 起；新批 40 轮；B13-R14）；Man `lanc --run`（B13-R13 构建，binary 未变）；Rust 对照（语义：均不双 drop/不漏 drop，exit 0）。**GAP-25/GL-11j 批 19（错编译检测体系化；B2-R4/R19 drop 标志混合路径 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值 0；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| F1_drop_else_reinit | `if c { drop(s) } else { s = string_from("bb") }`；f(true)+f(false) | 0 |
| F2_flagged_drop_else_init | `let mut s: String`（未初始化）+ then 初始化+drop / else 初始化 | 0 |
| F3_drop_only_branch | 仅 `if c { drop(s) }`（false 路径作用域末 flag 守卫补析构） | 0 |
| F4_cond_move | `if c { let t: String = s; ... }`（条件整根 move；else 保留 s） | 0 |
| F5_loop_drop_reinit | `while i<3 { drop(s); s = string_from("bb"); i+=1 }` 后 len(s)==2 | 0 |
| F6_for_overwrite | `let mut s = string_from("zz")`；`for i in 0..3 { if i == 1 { s="aaa" } else { s="aa" } }`；len(s)==2（循环覆盖旧值先按 flag 析构） | 0 |
| F7_while_overwrite | `let mut s = string_from("zz")`；`while i<4 { if i == 2 { s="aaa" } else { s="bb" }; i+=1 }`；len(s)==2（同上 while 形态） | 0 |

## 说明
- 对应 init_flow.rs `mixed_conditional_drop_and_reinit_use_drop_flags` / `mixed_conditional_move_loop_and_param_use_drop_flags` / `loop_carried_init_overwrite_drops_previous_values` 的**运行级**形状；此前仅默认 `--run`；本轮锁定 4 O 级（防 drop-flag 代码生成在优化级出错→双 free/漏析构）。
- 测试：新 `miscompile_probes::b13_r11_drop_flags_mixed_path_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 34→**35/35**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
