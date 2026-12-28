# B18-R37 探针（GAP-25/GL-11j 批 164）：**函数指针/高阶回调（双参 fnptr/struct 字段/Vec 元素/数组表/谓词/fold/pick/三层链）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 164（错编译检测体系化；函数指针/高阶回调（双参 fnptr/struct 字段/Vec 元素/数组表/谓词/fold/pick/三层链）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| N1_fnptr_two_args | `fn(i64,i64)->i64` 参数；apply2(add,20,22) | 42 |
| N2_fnptr_struct_method | struct 字段 `f` 经 `&self` 方法调用：inc(5)+10 | 16 |
| N3_fnptr_field_assign | 字段重赋值 `o.f = dbl`；dbl(3) | 6 |
| N4_fnptr_vec_dispatch | `Vec<fn(i64)->i64>` 取元素赋局部变量调用：6+10 | 16 |
| N5_fnptr_array_table | `[fn(i64)->i64;3]` 函数表：5+8+16 | 29 |
| N6_fnptr_predicate | 谓词 `fn(i64)->bool` + `&[i64]` 过滤求和 2+4+6 | 12 |
| N7_fnptr_fold | 高阶 fold：add 和 10 + mul 积 24 | 34 |
| N8_fnptr_pick | `pick(bool) -> fn(i64)->i64`：11+9 | 20 |
| N9_fnptr_chain3 | 三层链 `sq(dbl(inc(2)))`=36 | 36 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`fn(...) -> ...` 作参数/返回值；双参 `fn(i64,i64)->i64`；struct 字段 `f: fn(i64)->i64` + `&self` 方法里 `let g= self.f; g(x)`；**`Vec<fn(i64)->i64>` 元素**（取元素赋局部变量后调用）；**`[fn(i64)->i64;3]` 数组函数表**；谓词 `fn(i64)->bool` + `&[i64]` 过滤；高阶 fold（`fn(i64,i64)->i64`）；`pick(bool) -> fn(i64)->i64`；三层链 `chain(sq,dbl,inc,2)`
- **注意**：**数组元素直接调用 `ops[i](x)` → E-RESOLVE-NOT-CALLABLE「只能调用函数名」**；须先 `let f: fn(...) = ops[i]` 再 `f(x)`（本批 N5 首版实测）；fn 指针字段经 `&self` 读出需先赋局部变量；未测闭包转 fn 指针/higher-order generic
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
