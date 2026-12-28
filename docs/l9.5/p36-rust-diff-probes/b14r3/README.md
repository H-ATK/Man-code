# B14-R3 探针（GAP-25/GL-11j 批 43）：HashMap 综合/边界 4 O 级——entries 乘积和、with_capacity/capacity、remove 全部+复插、覆盖 len 不变、clear 保留容量、entries 与 len 一致、get_or_insert after remove

> B14（2026-12-28 起；新批 40 轮；连续制 D413）；Man `lanc --check/--run`（B13 终稿构建，binary 未变）；**GAP-25/GL-11j 批 43（错编译检测体系化；HashMap 综合/边界 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| N1_entries_product_sum | `for (k,v) in hashmap_entries(m)`；acc += k*v（(1,2),(3,4),(5,6)） | 44 |
| N2_with_capacity | `hashmap_with_capacity(10)`；len 0；capacity>=10；插 10 键 len 10 | 4 |
| N3_remove_all_reinsert | insert 1,2,3；逐个 remove；len 0；insert(9,90)；len 1；get(9) | 90 |
| N4_overwrite_len | insert(1,1),(1,2),(1,3)；len 1；get(1)*10+len | 31 |
| N5_clear_capacity_kept | with_capacity(8)；insert 2；c1；clear；c2==c1；len 0 | 7 |
| N6_entries_len_consistency | 4 键；`vec_len(hashmap_entries(m))*10+hashmap_len(m)` | 44 |
| N7_get_or_insert_after_remove | get_or_insert(2,20)；remove(2)；get_or_insert(2,200) | 200 |

## 说明
- 记录：`hashmap_with_capacity(10)` 后 `hashmap_capacity(m) >= 10`；clear 保留容量（c1==c2）；remove 全部后 len 0 可复插；entries 长度 == len；remove 后 get_or_insert 重新按 default 插入。
- 测试：新 `miscompile_probes::b14_r3_hashmap_combined_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 58→**59**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
