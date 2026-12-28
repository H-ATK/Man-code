# B18-R2 探针（GAP-25/GL-11j 批 129）：**Vec 插入/删除/扩展/drain/clear/pop 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 129（错编译检测体系化；Vec 插入/删除/扩展/drain/clear/pop 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E1_insert_middle | `[1,2,3]` 中间 `vec_insert(v,1,9)` → v[1]*10+v[3] | 93 |
| E2_insert_ends | `vec_insert(v,0,9)` + 尾 `vec_push(v,7)` → v[0]*10+v[4] | 97 |
| E3_remove_middle | `vec_remove(v,2)` 返回被删 30；30+len(3) | 33 |
| E4_pop_loop | `while vec_len(v)>0 { sum += vec_pop(v) }` [5,6,7] 求和 | 18 |
| E5_clear_len | clear 前 len=5；`vec_clear` 后 len=0 → 5*10+0 | 50 |
| E6_extend_array | `vec_extend(v, &[3i64,4i64])` → v[2]*10+v[3] | 34 |
| E7_extend_vec | `vec_extend(v, &w)`（w: Vec<i64>）→ len(5)*10+尾 5 | 55 |
| E8_drain_range | `vec_drain(v,1,4)` 后 [1,5] → v[0]*10+v[1] | 15 |
| E9_insert_remove_combo | 插 5 后删首（dropped=2）→ v[0]*10+v[3]+dropped | 50 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`vec_insert(v, usize, x)`；`vec_remove(v, usize)` 返回被删元素（须 `let` 接住）；`vec_extend(v, &[..])` / `vec_extend(v, &w)`（源须 `&[T]`）；`vec_drain(v, usize, usize)`（区间 [start,end)）；`vec_clear(v)`；`vec_pop(v)` 循环求和；`usize` 下标字面量
- **注意**：`vec_remove` 结果丢弃 → **E-UNUSED-RESULT**（须 `let` 接住）；`vec_extend(v, w)` 直接传 `Vec<i64>` → **E-TYPE-MISMATCH**（需 `&w`/`&[..]`）；`vec_drain` 结束下标开区间
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
