# B13-R28 探针（GAP-25/GL-11j 批 32）：循环/数组 4 O 级——for break/continue、for 遍历数组、嵌套数组索引、while 求和、数组逆序循环、loop break

> B13（2026-12-27 起；新批 40 轮；B13-R28）；Man `lanc --check/--run`（B13-R27 构建，binary 未变）；**GAP-25/GL-11j 批 32（错编译检测体系化；循环/数组 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_for_break_continue | `for i in 0..6 { if i==4 { break }; if i==2 { continue }; acc += i as i64 }` | 4（0+1+3） |
| W2_for_array_sum | `for x in a`（`[i64;4]` [1,2,3,4]）求和 | 10 |
| W3_nested_array_index | `[[i64;2];2]`；`a[0][0]+a[1][0]*10+a[1][1]` | 35 |
| W4_while_sum | `while i<5 { acc += i; i+=1 }` | 10 |
| W5_array_reverse_loop | 逆序拼数 `a[3-i]`（4321→低 8 位） | 225 |
| W6_loop_break | `loop { i+=1; if i>3 { break }; acc += i }` | 6 |

## 记录（非缺口；探针观察）
- `Vec<String>`：`vec_get` / `for x in v` 对非 Copy 元素 → **E-UNSUPPORTED**（「`Vec<String>` 的元素不是 Copy…`vec_get` 会复制 owned 元素（双 free）」）；`vec_truncate` 可（V5 探针 `vec_truncate(v,2)` len→2 通过）。属已知 v1 边界（不写成已支持；非本轮 batch）。
- 测试：新 `miscompile_probes::b13_r24_loops_arrays_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 47→**48/48**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
