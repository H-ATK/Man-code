# B15-R21 探针（GAP-25/GL-11j 批 68）：`const fn` + `static` 初始化 4 O 级——运行时 const fn（add 5、sq+add 39、add(sq,sq) 25、mk 42）、`static` 经 const fn 初始化（N 7、S 30、SQ 49、Q struct 16、U sum3 6）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 68（错编译检测体系化；const fn + static 初始化 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| K1_runtime_add | add(2,3) | 5 |
| K5_runtime_sq | sq(6)+add(1,2) = 36+3 | 39 |
| K15_runtime_add_sq | add(sq(3),sq(4)) = 9+16 | 25 |
| K0_plain_static | `*N`（N=7） | 7 |
| K2e_static_add | `*S`（S=add(10,20)） | 30 |
| K3e_static_sq | `*SQ`（sq(7)） | 49 |
| K4e_static_struct | `*Q`（Q=mk(7,9)）→ 7+9 | 16 |
| K13_static_sum3 | `*U`（sum3(1,2,3)） | 6 |
| K6f_runtime_mk | mk(3,4).x*.y + *S = 12+30 | 42 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **记录**：`const fn` 可用于运行时调用与 `static` 初始化（无载荷/struct 返回）；读取 `static` 用 `*NAME`（如 `*N`）。
- **不支持/限制（记录，未入套件）**：static 初始化器不能读取另一 static（`static T: i64 = add(S, SQ)` → E-TYPE-MISMATCH：static 引用类型是 `*const i64`）；`let r: &i64 = &N` → `&*const i64`（E-TYPE-MISMATCH）；`unsafe { *S }` 作为表达式 → E-PARSE-EXPR（unsafe 块非表达式位置）；`if` 表达式不支持（R19）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
