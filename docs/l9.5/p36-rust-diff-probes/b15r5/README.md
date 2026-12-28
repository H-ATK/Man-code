# B15-R5 探针（GAP-25/GL-11j 批 56）：trait 对象多实现/字段/传递 4 O 级——`&dyn Op`（A 加、B 乘两实现）静态/动态分派、`Holder { op: &dyn Op }` 字段、`fn apply(&dyn Op)` 传参、trait 两方法（run/tag）、`&mut` 修改后取 dyn、两对象分别动态分派

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 56（错编译检测体系化；trait 对象多实现 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_a_dyn | `A(10)` → `&dyn Op` → run(2)=10+2 | 12 |
| T2_b_dyn | `B(3)` → `&dyn Op` → run(4)=3*4 | 12 |
| T3_holder_dyn | `Holder(&a as &dyn Op)` → h.op.run(5)=15 | 15 |
| T4_two_calls | apply(A,1)=11 + apply(B,2)=6 | 17 |
| T5_two_methods | B(5).run(2)=10 + tag=2 | 12 |
| T6_holder_b | Holder(B(4)): run(3)=12 + tag=2 | 14 |
| T7_inherent_mut | A(10) 改 a=15 → dyn run(1)=16 | 16 |
| T8_dyn_param | apply(A(10),7)=17 | 17 |

## 记录
- 8 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **`&dyn T` 须显式 `&x as &dyn T`**（隐式 `&x` → E-TYPE-MISMATCH；同 B14-R36）；trait 默认方法/泛型方法/多 trait 对象/VTable 布局细节未测；`&&dyn`/`Vec<&dyn>` 未测。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
