# B13-R17 探针（GAP-25/GL-11j 批 22）：Vec/String 变更操作 4 O 级——push/get/set/len、insert/remove、truncate/pop、string_push_str、string_insert/truncate、string_pop/remove

> B13（2026-12-27 起；新批 40 轮；B13-R17）；Man `lanc --check/--run`（B13-R16 构建，binary 未变）；**GAP-25/GL-11j 批 22（错编译检测体系化；Vec/String 变更操作 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空）
| 用例 | 说明 | run |
|---|---|---|
| H1_vec_push_get_set_len | `vec_push`×3、`vec_set(v,1,20)`、`vec_get(v,1)`、`vec_len` → 20 + 3*10 | 50 |
| H2_vec_insert_remove | [1,3] → `vec_insert(v,1,2)` → `vec_remove(v,0)`=1；get(0)=2、get(1)=3 → 1+2+3*10 | 33 |
| H3_vec_truncate_pop | [1,2,3,4] → `vec_truncate(v,2)` → `vec_pop(v)`=2；len=1 → 2+10 | 12 |
| H4_string_push_str_len | `string_from("ab")` + `string_push_str(s,"cde")` → len | 5 |
| H5_string_insert_truncate | `string_insert(s,1,'x')` len==4；`string_truncate(s,3)` → len | 3 |
| H6_string_pop_remove_len | `string_pop(s)`='d'、`string_remove(s,0)`='a'；len | 2 |

## 说明
- 记录：`string_reverse` 参数需要 `&str`（String 实参 E-TYPE-MISMATCH；非缺口记录）；丢弃有返回值调用触发 E-UNUSED-RESULT（H6 绑定并使用 char）。
- 测试：新 `miscompile_probes::b13_r14_vec_string_ops_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 37→**38/38**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
