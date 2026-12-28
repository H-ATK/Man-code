# B18-R9 探针（GAP-25/GL-11j 批 136）：**关联函数/构造器/方法链/多个 impl 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 136（错编译检测体系化；关联函数/构造器/方法链/多个 impl 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| N1_ctor_basic | `P::new(5)` → P(5,10)；p.sum() | 15 |
| N2_ctor_chain | `new(3)`→(3,6)；`from_sum(3,6)`→(9,18)；sum | 27 |
| N3_method_chain_value | 值 self 链 `P::new(1).bump().bump().sum()` | 9 |
| N4_checked_ctor | `checked(4)`→Ok sum 9；`checked(-1)`→Err 7 → 9*10+7 | 97 |
| N5_static_call_other | `P::plus(5)` 内调 `P::base()=10` | 15 |
| N6_associated_with_vec | `P::total(v)`（Vec 1+2+3）+ `P::zero()` | 6 |
| N7_multiple_impl | 同类型两个 `impl P` 块：new / sum | 12 |
| N8_ctor_from_tuple | `P::from_pair((3,4))`；sum | 7 |
| N9_associated_recursion | 关联函数递归 `P::gcd(48,18)` | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：关联函数 `impl P { fn new(x: i64) P { return P(x, x*2) } }` → `P::new(...)`；构造器返回 `Result<P,i64>`（`Result::Ok(P(...))` / `Result::Err(e)`）；值 `self` 方法返回 P 可链式 `P::new(1).bump().bump().sum()`；关联函数互调 `P::base()`；递归 `P::gcd(b,a%b)`；关联函数收 `Vec<i64>`；**同类型多个 `impl P` 块可用**；`(i64,i64)` 元组参数 + `t.0/t.1` 构造
- **注意**：`fn bump(self) P` 消费值并返回新 P（值语义链）；关联函数用完整类型名 `P::` 调用（未测 `Self` 别名，不声称）；构造器返回 Result 时须两层 match（`Result::Ok(p)=>p.sum()`）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
