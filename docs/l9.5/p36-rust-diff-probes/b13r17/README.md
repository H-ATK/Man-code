# B13-R22 探针（GAP-25/GL-11j 批 26）：`&str` 比较/切片/format 4 O 级——字面量比较、`s[1..4]` 打印、`==`、切片 format、变量范围切片、切片比较

> B13（2026-12-27 起；新批 40 轮；B13-R22）；Man `lanc --check/--run`（B13-R21 构建，binary 未变）；**GAP-25/GL-11j 批 26（错编译检测体系化；`&str` 比较/切片/format 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级；stderr 空）
| 用例 | 说明 | 结果 |
|---|---|---|
| P1_str_eq_literal | `let s="hello"; if s == "hello" { return 5 }` | exit **5** |
| P2_str_slice_print | `let t = "hello"[1..4]; print("@{t}")` | stdout `ell`；exit 0 |
| P3_str_eq_eq | `"abc" == "abc"` → return 1 | exit **1** |
| P4_str_slice_format | `let t=s[1..4]; format("@{t}!") == "ell!"`；len | exit **4** |
| P5_str_slice_var_range | `i=1usize; j=3usize; let t=s[i..j]; t == "bc"` | exit **2** |
| P6_str_slice_eq | `s[1..4] == "ell"` | exit **1** |

## 记录（非缺口）
- `string_len` 参数需要 `String`（`&str` 实参 → E-TYPE-MISMATCH）；`&str` 用 `==` / `s[..]` / `@{t}` / `format` 均可用。
- 测试：新 `miscompile_probes::b13_r18_str_slice_opt_levels`（P2 stdout 断言；其余 exit 值；6 形状×4 O 级）；`miscompile_probes` 41→**42/42**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
