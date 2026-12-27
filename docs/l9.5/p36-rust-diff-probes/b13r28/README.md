# B13-R33 探针（GAP-25/GL-11j 批 37）：控制流 4 O 级——函数调用作条件、早返回分级、while 内嵌套 if、for 内早返回、while+continue、布尔取反

> B13（2026-12-27 起；新批 40 轮；B13-R33）；Man `lanc --check/--run`（B13-R32 构建，binary 未变）；**GAP-25/GL-11j 批 37（错编译检测体系化；控制流 4 O 级）**；IR-83 保持 OPEN；B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E1_fn_calls_in_cond | `if inc(1)==2 && inc(3)==4 { return 1 }`（inc=x+1） | 1 |
| E2_else_if_chain | grade(50)=1、grade(70)=2、grade(90)=3（早返回链）；1+20+300 | 65 |
| E3_nested_if_in_while | while 内偶/奇 + 内层 if；acc：1,2,1,2,10 | 16 |
| E4_early_return_in_for | `for i in 0..10 { if i as i64 == n { return i as i64*2 } }; return 0-1`；find(4) | 8 |
| E5_while_continue | `while i<6 { i+=1; if i%2==1 { continue }; acc+=i }` | 12 |
| E6_bool_negation | `if (a<b) && !(a==b)`（a=3,b=7） | 1 |

## 记录（v1 边界）
- **if/else-if/else 各分支均 `return` 仍 E-MISSING-RETURN**（`if n<60 { return 1 } else if n<80 { return 2 } else { return 3 }` 无尾部 return → 报错；需尾部 `return`）；`if` 不是表达式（B13 早前已记）。
- `for i in 0..10` 循环变量为 **i32**（与 i64 比较需 `i as i64`）。
- 测试：新 `miscompile_probes::b13_r29_control_flow_opt_levels`（6 形状×4 O 级）；`miscompile_probes` 52→**53/53**。
- 不写成已验证/通用安全；不新开 IR/P0 族；IR-83 OPEN；B13 非 B12/B11/B10/B9；不预判 v57。
