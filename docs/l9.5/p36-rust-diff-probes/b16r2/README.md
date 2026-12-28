# B16-R2 探针（GAP-25/GL-11j 批 85）：**tuple 数组/解构/交换 4 O 级**——`let (a,b)=t` 解构（34）、tuple 数组下标（7）、for-in tuple 数组（66）、tuple 交换（21）、3-tuple（65=321&0xFF）、嵌套 tuple `t.1.0`（23）、struct tuple 字段（56）、函数返回 tuple（89）、tuple 数组元素赋值（98）

> B15 40/40 收口后 D413 连续制 → **B16（2026-12-29；B16 第二轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 85（错编译检测体系化；tuple 数组/解构 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_let_destructure | `let (a,b)=(3,4)`；a*10+b | 34 |
| T2_tuple_array | `[(i64,i64);2]`；a[1].0+a[1].1=3+4 | 7 |
| T3_for_tuple_array | for-in tuple 数组求和 11+22+33 | 66 |
| T4_tuple_swap | t=(1,2)；a=t.1;b=t.0 → 21 | 21 |
| T5_tuple3 | 3-tuple `(1,2,3)`；1+20+300=321 → 321&0xFF | 65 |
| T6_nested_tuple | `((1,2),(3,4))`；t.1.0 + t.0.1*10=3+20 | 23 |
| T7_tuple_struct | `struct P { pos: (i64,i64) }`；56 | 56 |
| T8_tuple_fn | `fn mk() (i64,i64)` → (8,9) → 89 | 89 |
| T9_tuple_array_assign | `a[0]=(9,8)` → 98 | 98 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。**T5 返回 321 → exit code 低 8 位 = 65**。
- **可用**：**`let (a, b) = t` 解构**；tuple 数组类型 `[(i64, i64); 2]` + `a[i].0` 访问与 `a[0] = (9,8)` 赋值；`for p in a` 迭代 tuple 数组；tuple 交换；3-tuple；嵌套 tuple 字段链 `t.1.0`；struct 字段类型为 tuple（`p.pos.0`）；函数返回 tuple。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
