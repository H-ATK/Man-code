# B15-R12 探针（GAP-25/GL-11j 批 59）：方法组合 4 O 级——`&mut self` 方法调用另一方法、方法返回新 struct、`&self` 方法调用 `&self` 方法、struct 含 `Vec` 字段的方法 push/sum、方法链（with→with）、方法参数为另一 struct、元组 struct 方法 prod/swap

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 59（错编译检测体系化；方法组合 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_add2 | Counter(0) add 3 + add2(2) → n=7 | 7 |
| M2_with | Counter(10).with(5) → 15 | 15 |
| M3_twice | Counter(21).twice = get+get | 42 |
| M4_buf | Buf(Vec) push 2,5,7 → sum | 14 |
| M5_add_returns_struct | (1+2+4)=7 + with(10)=17 → 24 | 24 |
| M6_nested_method_self | 100 → with(1) → 101 → with(2) → 103 | 103 |
| M7_plus_other | Counter(10).plus(Counter(7)) | 17 |
| M8_pair_prod | Pair(2,3).prod | 6 |
| M11_pair_swap | Pair(2,9).swap → 9*10+2 | 92 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **不支持（记录；未入 4 O 套件）**：**递归 `Box<List>`/`Box<Tree>`**（`enum List { Cons(i64, Box<List>), Nil }`）→ E-UNSUPPORTED「`Box<T>` 暂不支持元素 `List`：元素不能含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元（生命周期与别名追踪后续轮）」。即 Box 递归数据类型暂不可用。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
