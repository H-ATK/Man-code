# B14-R36 探针（GAP-25/GL-11j 批 50）：`impl` 方法/关联函数 + trait 静态/dyn 分派 4 O 级——`&self` 读、`&mut self` 写、`self` 消费、关联函数 `P::make`、trait 静态分派、`&dyn T` 动态分派、`&dyn T` 参数、关联函数+方法链

> B14（2026-12-28 起；连续制 D413）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 50（错编译检测体系化；impl/trait/dyn 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**首个 impl/trait/dyn 4 O 级批（此前 P36 探针无 impl/trait 形状）。** `&dyn T` 需显式 `&p as &dyn T`。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| M1_method_read | `P(3,2).add(4)` → 3+4 | 7 |
| M2_method_mut | `p.add_to(5)` → p.x=8 | 8 |
| M3_method_consume | `P(10,0).consume(5)` → 15 | 15 |
| M4_assoc_fn | `P::make(3)` → P(3,6) → x+y | 9 |
| M5_trait_static | `p.mix(2)` + p.y → 6+2 | 8 |
| M6_dyn_dispatch | `(&p as &dyn T).mix(3)` → 3*3 | 9 |
| M7_dyn_param | `apply(&p as &dyn T, 4)` → 3*4 | 12 |
| M8_chained | `P::make(2).add(3)` → 2+3 | 5 |

## 记录
- 8 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- 失败/未做：`&p` 直接隐式转 `&dyn T` 不允许（E-TYPE-MISMATCH；须 `as &dyn T`）；trait 默认方法/泛型方法/多个 trait 对象/VTable 布局细节未测；未新增语言特性。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
