# B14-R1 探针（GAP-25/GL-11j 批 41）：`HashMap<i64,i64>` 基础操作 4 O 级——insert/get/覆盖、contains/len、remove、get_or_insert、entries for 解构、clear+复插

> B14（2026-12-28 起；新批 40 轮；连续制 D413）；Man `lanc --check/--run`（B13 终稿构建，binary 未变）；**GAP-25/GL-11j 批 41（错编译检测体系化；HashMap i64/i64 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_insert_get_overwrite | insert(1,10),(2,20),insert(1,11)；get(1)*10+get(2) | 130 |
| M2_contains_len | insert 3 键；len=3；contains(2) 真；contains(9) 假 | 31 |
| M3_remove_len_get | insert 1,2；remove(1) 真、remove(9) 假；len*10+get(2) | 30 |
| M4_get_or_insert | get_or_insert(5,50)=50；get_or_insert(5,999)=50（不覆盖）；len=1；a+b+len*100 | 200 |
| M5_entries_for | `for (k, v) in hashmap_entries(m)`；acc += k*10+v（(1,10),(2,20)） | 60 |
| M6_clear_reinsert | insert(3,30)；clear；len=0；insert(7,70)；len*100+get(7) | 170 |

## 说明
- 记录：HashMap 仅 `i64` 键/值（非 i64 → E-UNSUPPORTED；B18/B19 值聚合 N/A）；`hashmap_get` 缺键=有定义失败/panic（本批不取缺键）；`hashmap_remove` 存在才删返回 bool；`get_or_insert` 已存在返回旧值不覆盖；`for (k,v) in hashmap_entries(m)` 元组解构可用；`hashmap_keys/values` 亦可（未归档）。
- 测试：新 `miscompile_probes::b14_r1_hashmap_ops_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 56→**57**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B14 非 B12/B11/B10/B9；不预判 v57。
