# B18-R13 探针（GAP-25/GL-11j 批 140）：**struct 数组字段/嵌套 struct/数组元素 struct 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 140（错编译检测体系化；struct 数组字段/嵌套 struct/数组元素 struct 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| P1_array_field_rw | `Bag { a: [i64;3] }` 写 b.a[1]=20；求和 | 24 |
| P2_array_field_for | `for x in b.a` 数组字段 for-in 求和 4+5+6 | 15 |
| P3_nested_struct | `Outer { i: Inner, k }`：o.i.v*10+o.k | 73 |
| P4_struct_array | `[Pt; 2]` 数组 for-in：sum (x+y) 1+2+3+4 | 10 |
| P5_nested_array_field | `rows: [[i64;2];2]` 写 `m.rows[1][0]=9` → 1*100+9*10+4 | 194 |
| P6_array_of_structs | `Outer { ps: [Pair;2] }`：ps[1].b*10+ps[0].a | 41 |
| P7_nested_field_method | `&mut self` bump 经 `o.i.bump(3)`、`bump(4)` → 8+12+2 | 22 |
| P8_array_from_fn | 数组 `[make(2),make(5)]`（函数返回 struct）：arr[0].x*10+arr[1].y | 26 |
| P9_array_elem_copy | 数组元素 struct 拷贝 c=arr[0]；改 c.x=9；原 arr[0].x 不变 | 19 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：struct 字段 `[i64; 3]` / `[[i64; 2]; 2]` / `[Pair; 2]`；`b.a[i] = v` 写；`for x in b.a` 数组字段 for-in 可用；嵌套 struct 字段链 `o.i.v` 读写；`&mut self` 方法经 `o.i.bump(d)`；数组字面量含 struct `[Pt(1,2), Pt(3,4)]`；`for p in pts` 可用；数组元素 struct 值拷贝语义（改副本不影响原元素）；函数返回 struct 作数组元素 `[make(2), make(5)]`
- **注意**：数组长度固定 `[T; N]`；未测动态长度字段（Vec 已另行覆盖）；struct 字段数组元素写需 `let mut` 绑定；嵌套访问链长度有限（本批 2 层）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
