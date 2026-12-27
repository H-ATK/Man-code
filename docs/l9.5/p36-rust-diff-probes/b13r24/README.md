# B13-R29 探针（GAP-25/GL-11j 批 33）：`Vec<&str>` 排序/contains/for 等值、`Vec<(i64,i64)>` 取元组、`vec_extend` 切片源、`Vec<&str>` truncate+reverse 4 O 级

> B13（2026-12-27 起；新批 40 轮；B13-R29）；Man `lanc --check/--run`（B13-R28 构建，binary 未变）；**GAP-25/GL-11j 批 33（错编译检测体系化；Vec<&str>/tuple/extend 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| X1_vec_str_sort | `Vec<&str>` ["bb","aa","cc"] → `vec_sort` → a=="aa"、b=="bb" | 1 |
| X2_vec_str_contains | `Vec<&str>` contains("aa") 真 / ("zz") 假 | 1 |
| X3_vec_str_for_eq | `for s in v`（&str）等值计数：aa→1、bbb→10、c→100 | 111 |
| X4_vec_tuple_copy | `Vec<(i64,i64)>`；`vec_get(v,1)`=(3,4)；t.0*10+t.1 | 34 |
| X5_vec_extend_slice | `vec_extend(a, &b)`（b:[i64;2]=[2,3]）→len 3；a[1]+a[2] | 5 |
| X6_vec_str_truncate_reverse | `Vec<&str>` truncate(2) + reverse；v[0]=="bb" | 2 |

## 说明
- 记录：`string_len` 需 String（`&str` → E-TYPE-MISMATCH）；`&str` 等值用 `==`（X3 替代长度求和）；`Vec<&str>` 的 `vec_get`/`for` 可（Copy 元素）；与 B13-R28 记录 `Vec<String>` → E-UNSUPPORTED 对照。
- 测试：新 `miscompile_probes::b13_r25_vec_str_tuple_extend_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 48→**49/49**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
