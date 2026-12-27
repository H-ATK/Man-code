# B12-R1 探针（GAP-25/GL-11j 批 14）：`mem_replace`/`mem_swap` 目标形状 4 O 级运行值（局部/字段/`*r`/`arr[i]`/Box 字段/`*b` Box 解引用）

> B12（2026-12-27 起；新批 40 轮；B12-R1 = 新批第一轮）；Man `lanc --check/--run`（B12-R1 构建）；Rust 对照 rustc 1.100.1（`mem::replace`/`mem::swap` 语义）。**GAP-25/GL-11j 批 14（错编译检测体系化；GL-04a/GL-11c 既有原语 4 O 级）**；IR-83 保持 OPEN；B11 停在 6/40、B10 停在 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| M1_replace_local | `mem_replace(&mut s, "bb")` 局部（"aaaa"→"bb"）：len(old)+len(s) | 6 |
| M2_replace_field | `mem_replace(&mut h.s, "zz")` 字段：old+s+x | 6 |
| M3_replace_deref_ref | `mem_replace(&mut *r, "bbb")`（r: &mut String）：old+s | 7 |
| M4_replace_array_index | `mem_replace(&mut a[0], "zzz")`：old+a0+a1 | 6 |
| M5_replace_box_field | `mem_replace(&mut p.b.s, "zz")`：old+new+p.k | 8 |
| M6_swap_box_fields | `mem_swap(&mut p.b.s, &mut p.b.t)`：s+t+p.k | 8 |
| M7_swap_fields | `mem_swap(&mut h.s, &mut h.x)`：s+x | 4 |
| M8_replace_deref_box | `mem_replace(&mut *b, Q(..))`（b: Box<Q>）：old.s+b.s+b.n | 8 |

## 拒（保持；自别名）
| 用例 | 说明 | 诊断 |
|---|---|---|
| M9_self_alias_replace | `mem_replace(&mut h.s, h.s)`（旧值与新值共享堆缓冲） | E-BORROW-CONFLICT |

## 测试
- 新 `miscompile_probes::b12_r1_mem_replace_swap_opt_levels`（8 允 ×4 O 级 + M9 拒绝）；`miscompile_probes` 24→**25/25**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B12 非 B11/B10/B9；不预判 v57。
