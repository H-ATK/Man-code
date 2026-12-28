# B18-R3 探针（GAP-25/GL-11j 批 130）：**HashMap values/容量/with_capacity/clear/reserve/shrink 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 130（错编译检测体系化；HashMap values/容量/with_capacity/clear/reserve/shrink 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_values_sum | 3 键 values 求和 10+20+30 | 60 |
| M2_values_after_remove | `hashmap_remove(m,2)`→bool true；values 求和 10+30 | 40 |
| M3_with_capacity_len | `hashmap_with_capacity(8)`；len0；capacity>=8；插 3 → len*10+5 | 35 |
| M4_reserve_growth | `hashmap_reserve(m,64)` 后 capacity>=64；插 3 → len+40 | 43 |
| M5_clear_reinsert | clear 保容量且 len0；重插 (5,50) → get(5) | 50 |
| M6_shrink_to_fit | `hashmap_shrink_to_fit(m)` 后 capacity>=2；len*10+1 | 21 |
| M7_overwrite_value | 同键 insert(1,99) 覆盖：values 和=99、len=1 | 99 |
| M8_keys_values_sum | keys 和 3 *10 + values 和 30 | 60 |
| M9_try_reserve | `hashmap_try_reserve(m,32)`→true；capacity>=32；get 5+7 | 12 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`hashmap_values(m)` / `hashmap_keys(m)` for-in 可用；`hashmap_with_capacity(usize)`；`hashmap_capacity(m)` → usize；`hashmap_reserve(m, usize)`；`hashmap_try_reserve(m, usize)` → bool；`hashmap_clear(m)` 保留容量（clear 后 capacity 不变、len=0）；`hashmap_shrink_to_fit(m)`；同键 insert 覆盖、len 不变
- **注意**：`hashmap_get` 缺键 = panic（旧已知）；`hashmap_len` / `hashmap_capacity` 返回 usize；`hashmap_remove` 仍返回 bool（非被删值）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
