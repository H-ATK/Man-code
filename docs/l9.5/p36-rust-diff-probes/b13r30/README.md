# B13-R35 探针（GAP-25/GL-11j 批 39）：Vec<&str> 排序后二分/position、String push 循环、Vec<i64> 二分索引和、replace+push 链、reverse 后 position 4 O 级

> B13（2026-12-27 起；新批 40 轮；B13-R35）；Man `lanc --check/--run`（B13-R34 构建，binary 未变）；**GAP-25/GL-11j 批 39（错编译检测体系化；搜索/String 链 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Q1_vec_str_binary_search | `Vec<&str>` ["pear","apple","kiwi"] sort；`vec_binary_search(v,"pear")`→2 | 2 |
| Q2_vec_str_position | 同上未排序；`vec_position(v,"kiwi")`→2 | 2 |
| Q3_string_push_loop | `let mut s=string_from(""); while i<3 { string_push_str(s,"ab"); i+=1 }`；len | 6 |
| Q4_vec_binary_search_sum | `Vec<i64>` [40,10,30,20] sort；bs(20)=1、bs(40)=3；1+3 | 4 |
| Q5_replace_push_chain | `string_replace(&s,"-","+")`（s="a-b"）→"a+b"；push "!"=="a+b!"；len | 4 |
| Q6_vec_i64_reverse_then_search | [1,2,3,4] reverse；`vec_position(v,2)`→2 | 2 |

## 说明
- 记录：`vec_binary_search`/`vec_position` 对 `Vec<&str>` 可用（返回索引，`as i64` 可）；`string_push_str` 循环可用（`String` 增长）；`string_replace` 返回新 String 可再 push。
- 测试：新 `miscompile_probes::b13_r31_vec_str_search_string_chains_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 54→**55/55**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
