# B13-R13 探针（GAP-25/GL-11j 批 18）：`mem_replace`/`mem_swap` 经 Box 解引用/Box 字段与局部混合目标 4 O 级（S1–S4）

> B13（2026-12-27 起；新批 40 轮；B13-R13）；Man `lanc --check/--run`（B13-R12 构建，binary 未变）；Rust 对照 rustc 1.100.1（`mem::replace`/`mem::swap` 允）。**GAP-25/GL-11j 批 18（错编译检测体系化；既有原语 4 O 级扩到 Box 解引用对/Box 字段↔局部）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（Rust 允；4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| S1_swap_deref_box_pair | `mem_swap(&mut *b, &mut *c)`（b,c: Box<Q>；交换 Q 值） | 9（len 4+2 + n 2+1） |
| S2_swap_deref_box_and_local | `mem_swap(&mut *b, &mut q)`（Box 解引用 ↔ 局部 Q） | 9 |
| S3_replace_boxfield_from_local | `mem_replace(&mut p.b.s, "zz")`（Box 字段 ← 临时 String） | 6 |
| S4_swap_boxfield_and_local | `mem_swap(&mut p.b.s, &mut s)`（Box 字段 ↔ 局部 String） | 8 |

## 说明
- 与批 14（b12r1）互补：M5/M6/M8 覆盖 Box 字段 replace/swap 与 `mem_replace(&mut *b, Q)`；本轮覆盖 `mem_swap` 两 Box 解引用、Box 解引用↔局部、Box 字段↔局部。
- 测试：新 `miscompile_probes::b13_r10_mem_swap_box_deref_opt_levels`（4 形状×4 O 级）；`miscompile_probes` 33→**34/34**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
