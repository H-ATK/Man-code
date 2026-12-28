# B14-R4 探针（GAP-25/GL-11j 批 44）：HashMap 收尾/边界 4 O 级——remove 部分后 entries、增长后 remove、多表并置、enum 载荷 HashMap、循环 get_or_insert、覆盖后 entries、remove 后 keys/values

> B14（2026-12-28 起；新批 40 轮；连续制 D413）；Man `lanc --check/--run`（B13 终稿构建，binary 未变）；**GAP-25/GL-11j 批 44（错编译检测体系化；HashMap 收尾/边界 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| P1_remove_partial_entries | insert (1,10)..(4,40)；remove(2)；len 3；entries 和 k*10+v | 160 |
| P2_growth_then_remove | 100 键 i→i；remove 偶数键（50）；len 50；entries 值 sum/10 | 250 |
| P3_multi_tables | 两表 a/b 并置；get(a,2)+get(b,2)+len(a)+len(b) | 59 |
| P4_enum_payload_hashmap | `enum E { A(HashMap<i64,i64>), B(i64) }`；E::A(m)；match 非块臂 get(t,1) | 10 |
| P6_loop_get_or_insert | while i<10：get_or_insert(m,i,i*3)；acc；len 10 | 135 |
| P7_entries_after_overwrite | insert(1,10),(2,20),insert(1,100)；entries 值和 | 120 |
| P8_keys_values_after_remove | insert 1,2,3；remove(2)；keys 和 4 + values 和 40 | 44 |

## 说明（v1 语法边界）
- enum 载荷可含 `HashMap<i64,i64>`；**match 块臂 `=> { ... }` 仍 E-PARSE-EXPR**（改用表达式臂 `E::A(t) => hashmap_get(t,1i64)` 可）。
- `for (k,v) in entries` 中若 `k` 未使用触发 `W-UNUSED-VARIABLE`；用 `k * 0i64` 消除（本批 P2/P7）。
- 测试：新 `miscompile_probes::b14_r4_hashmap_boundary_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 59→**60**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
