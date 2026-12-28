# B15-R18 探针（GAP-25/GL-11j 批 65）：嵌套元组/结构体组合 4 O 级——嵌套元组 `((i64,i64),i64)` 解构（6）、struct 含元组字段（5）、元组含 struct（9）、嵌套 struct（18）、3 元组解构（123）、`Vec<(i64,(i64,i64))>` for（21）、元组字段可变（10）、`[(i64,i64);2]`（10）、struct 内元组字段可变（15）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 65（错编译检测体系化；嵌套元组/结构体组合 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_nested_tuple | `((1,2),3)` → ((a,b),c) 解构 → 6 | 6 |
| T2_tuple_in_struct | WithT((2,3)): w.t.0+w.t.1 | 5 |
| T3_struct_in_tuple | `(P(2,3),4)` → t.0.x+t.0.y+t.1 | 9 |
| T4_nested_struct | Outer(P(5,6),7) → 5+6+7 | 18 |
| T5_three_tuple | (1,2,3) 解构 → 1*100+2*10+3 | 123 |
| T6_vec_nested_tuple | `Vec<(i64,(i64,i64))>` 2 元素 for 求和 | 21 |
| T7_tuple_mut | t=(1,2); t.0=5; t.1+=3 → 5+5 | 10 |
| T8_array_tuples | `[(1,2),(3,4)]` 字段和 | 10 |
| T9_witht_mut | WithT((2,3)): w.t.0 += 10 → 12+3 | 15 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- 记录：嵌套元组解构 `let ((a,b),c) = t` 可用；struct/元组互嵌字段访问 `t.0.x`/`w.t.0` 可用；元组/struct 内元组字段可变赋值可用；`Vec`/数组元素为元组可用（T10 struct 传参额外验证 13，不在 9 形套件）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
