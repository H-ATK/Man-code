# B13-R34 探针（GAP-25/GL-11j 批 38）：Vec 变更循环 4 O 级——push 循环+索引求和、pop 循环、vec_set、循环 insert(0)、remove 循环、for &str 分发

> B13（2026-12-27 起；新批 40 轮；B13-R34）；Man `lanc --check/--run`（B13-R33 构建，binary 未变）；**GAP-25/GL-11j 批 38（错编译检测体系化；Vec 变更循环 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| P1_push_loop_sum | `while i<5 { vec_push(v, i*i); i+=1 }`；索引循环求和 0+1+4+9+16 | 30 |
| P2_pop_loop | push 1,2,3；`while vec_len(v)>0 { x=vec_pop(v); acc=acc*10+x }` =321→低 8 位 | 65 |
| P3_vec_set | `vec_set(v,1,9)`；v[0]+v[1]=1+9 | 10 |
| P4_insert_loop | `while i<3 { vec_insert(v,0,i as i64); i+=1 }` → [2,1,0]；210 | 210 |
| P5_remove_loop_sum | `while vec_len(v)>0 { x=vec_remove(v,0); acc+=x }`（4+5+6） | 15 |
| P6_for_str_switch | `for s in v`（Vec<&str>）；add→+10、sub→+1；add,sub,add | 21 |

## 说明
- 测试：新 `miscompile_probes::b13_r30_vec_mutation_loops_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 53→**54/54**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
