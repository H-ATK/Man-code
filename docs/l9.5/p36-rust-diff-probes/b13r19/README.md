# B13-R24 探针（GAP-25/GL-11j 批 28）：String 变换 4 O 级——`string_replace`（&String/字面量/重叠/空 from）、`string_reverse`、`string_eq`

> B13（2026-12-27 起；新批 40 轮；B13-R24）；Man `lanc --check/--run`（B13-R23 构建，binary 未变）；**GAP-25/GL-11j 批 28（错编译检测体系化；String 变换 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| R1_string_replace_from | `string_replace(&s, "-", "+")`（s="a-b-c"）== `"a+b+c"`；len | 5 |
| R2_string_replace_literal | `string_replace("banana", "na", "NA")` == `"baNANA"`；len | 6 |
| R3_string_reverse | `string_reverse("abcde")` == `"edcba"`；len | 5 |
| R4_string_replace_overlap | `string_replace("aaaa", "aa", "X")` == `"XX"`；len | 2 |
| R5_string_eq_strings | `string_eq(string_from("xy"), string_from("xy"))` 真 | 1 |
| R6_string_replace_empty_from | `string_replace(&s, "", "Z")` == `"abc"`（空 from 原样拷贝）；len | 3 |

## 说明
- 记录：`string_reverse` 参数需 `&str`（返回 String：`string_reverse("abcde")` → `"edcba"`；此前 B13-R17 记录“String 实参 E-TYPE-MISMATCH”与此一致）；`string_replace` 接受 `&String` 或 `&str` 字面量；`str_eq(&String, "lit")` 可用。
- 测试：新 `miscompile_probes::b13_r20_string_transform_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 43→**44/44**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
