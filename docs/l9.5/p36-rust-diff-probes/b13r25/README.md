# B13-R30 探针（GAP-25/GL-11j 批 34）：`&[struct]` 切片遍历、`vec_extend` struct 切片、Vec<struct> truncate+reverse、while+vec_get、`&mut Vec<i64>` 参数、enum 元组载荷 match 4 O 级

> B13（2026-12-27 起；新批 40 轮；B13-R30）；Man `lanc --check/--run`（B13-R29 构建，binary 未变）；**GAP-25/GL-11j 批 34（错编译检测体系化；切片/Vec<struct>/enum 载荷 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Y1_slice_struct_param | `let s: &[In] = &a[0..2]`；`fn sump(ps: &[In])`；`for p in ps { acc += p.x }` | 4 |
| Y2_vec_extend_structs | `vec_extend(a, &b)`（b:[In;2]）→len 3；a[2].x*10+a[2].y | 56 |
| Y3_vec_struct_truncate_reverse | `Vec<In>` truncate(2)+reverse；v[0]=(3,4)；x*10+y | 34 |
| Y4_while_vec_get | `while i < vec_len(v) { let p: In = vec_get(v,i); acc += p.x+p.y; i+=1 }` | 10 |
| Y5_fn_mut_vec_param | `fn push2(v: &mut Vec<i64>) { vec_push(v,2) }`；1+2 | 3 |
| Y6_enum_tuple_payload_match | `enum E { N(i64), S(i64,i64), Z }`；`match e {...}`；40+300+7=347→低 8 位 | 91 |

## 说明
- 测试：新 `miscompile_probes::b13_r26_slices_vec_struct_enum_payload_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 49→**50/50**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
