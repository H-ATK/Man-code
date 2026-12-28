# B18-R7 探针（GAP-25/GL-11j 批 134）：**trait 对象/动态分派 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 134（错编译检测体系化；trait 对象/动态分派 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| D1_dyn_basic | `let oa: &dyn Op = &a as &dyn Op`；A(10).run(2)=10+2 | 12 |
| D2_dyn_two_impls | `apply(&a as &dyn Op,2)`=8 + `apply(&b as &dyn Op,3)`=12 | 20 |
| D3_dyn_holder | `Holder { op: &dyn Op }`：run(2)*10+tag | 121 |
| D4_dyn_two_methods | dyn 直调 run(2)*10+tag | 121 |
| D5_dyn_param_chain | `apply(oa, apply(oa,1))`：11→21 | 21 |
| D6_holder_with_k | Holder{dyn,k=5}：run(k)*10+tag | 151 |
| D7_dyn_mut | `&mut dyn Counter` 两次 bump：3、6 → 36 | 36 |
| D8_static_and_dyn | 静态 a.run(2)=12 + dyn a.run(3)=13 | 25 |
| D9_b_dispatch | B(4)：run(2)=8*10+tag(2) | 82 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`trait Op { fn run(&self, x: i64) i64 }` + `impl Op for A/B`；`let oa: &dyn Op = &a as &dyn Op` 强转；`fn apply(t: &dyn Op, x: i64) i64` 参数；struct 字段 `&dyn Op`（Holder 持对象）；**`&mut dyn Counter`（`&mut self` 方法改 self 字段）可用**：`&mut c as &mut dyn Counter`；静态调用与 dyn 调用混用；trait 多方法（run/tag）；dyn 参数链式调用
- **注意**：trait 方法声明无函数体；实现须显式 `&self`/`&mut self`；`&mut dyn` 需 `let mut c` 且强转 `&mut c as &mut dyn Counter`；未测闭包 trait 对象/泛型约束（未声称）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
