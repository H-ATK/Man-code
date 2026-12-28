# B15-R13 探针（GAP-25/GL-11j 批 60）：HashMap 算法组合 4 O 级——频次统计（Vec→map→`k*c` 求和 14）、map→Vec keys 求和 15、平方值求和 55、两 map 合并 17、`Vec<(i64,i64)>`→map 17、奇数键过滤（立方）153、闭包作用于 entries 63、移除偶数键后剩余和+len 38、负/零键频次+len 55

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 60（错编译检测体系化；HashMap 算法组合 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位 → 所有返回 < 256）
| 用例 | 说明 | run |
|---|---|---|
| H1_freq | Vec [1,2,2,3,3,3] → 频次 map → Σk*c=1+4+9 | 14 |
| H2_map_to_vec_keys | map 1..5 → keys→Vec → 求和 | 15 |
| H3_squares_sum | map i→i² (1..5) → Σv | 55 |
| H4_merge_maps | A{1:2,2:3}+B{2:5,3:7} → 合并 2+8+7 | 17 |
| H5_vec_pairs_to_map | Vec<(2,5),(3,7)> → map → Σ(k+v) | 17 |
| H6_odd_keys | i→i³ (1..5)，奇数键 1+27+125 | 153 |
| H7_closure_entries | 闭包 `x+1` 作用于 entries 值 10/20/30 → 11+21+31 | 63 |
| H8_remove_even | 移除 2,4 → 剩余 1+9+25=35 + len 3 | 38 |
| H9_negative_zero_keys | 键 -2,-1,0,1,2 频次各 1 → Σc=5 + len 5*10 | 55 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- 记录：`hashmap_remove(m, k)` 返回 `bool`（非被删值）；`hashmap_get_or_insert` 返回**既有值或插入值**（M4 已覆盖）；exit code 低 8 位截断（本轮 H8 初版 335→79 系截断，非错编译；改 38）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
