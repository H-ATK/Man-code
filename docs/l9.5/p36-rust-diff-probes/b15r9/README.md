# B15-R9 探针（GAP-25/GL-11j 批 57）：trait 进阶 4 O 级——多 trait 同类型（static/dyn）、多参数+元组返回 trait、`&mut self` trait 方法、`Pair for B`、trait 返回 struct、`Holder { op: &dyn Base }`

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 57（错编译检测体系化；trait 进阶 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| D5_two_traits | A(10): base+10? dbl=20 → base 10 + dbl 20 | 30 |
| D6_two_traits_dyn | A 经 &dyn Base + &dyn Double → 10 + 20 | 30 |
| D7_pair_multiarg | A(10).pair(1,2) = (11,12) → 23 | 23 |
| D8_b_double | B(3).dbl=103 + A(10).dbl=20 | 123 |
| D9_dyn_pair | A 经 &dyn Pair.pair(1,2) → 23 | 23 |
| D10_mut_self | A(10).bump(5) → a=15 | 15 |
| D12_holder | Holder(B(3)).op.base() = 3*2 | 6 |
| D13_pair_b | B(3).pair(1,2)=(4,6) → 10 | 10 |
| D14_trait_returns_struct | A(10).mk(2)=Pt(12,20) → 32 | 32 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **不支持（记录）**：**trait 默认方法**（`trait T { fn f(&self) i64 { ... } }` → E-PARSE-ITEM「trait 里目前只支持 fn 方法签名，却看到 `{`」）；**trait 关联函数**（`A::make()` → E-METHOD-NOT-FOUND「类型 `A` 没有关联函数 make」）；`impl` 固有方法/关联函数见 B14-R36。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
