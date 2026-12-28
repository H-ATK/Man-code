# B15-R16 探针（GAP-25/GL-11j 批 63）：引用参数与可变借用 4 O 级——`&mut i64` 递增（7）、带增量参数（17）、`&mut S` 字段修改（12）、`&i64` 读取（18）、`&mut` 重借用（10）、双 `&mut` 交换（21）、`&S` 读（13）、`&mut s.n` 字段借用（6）、嵌套 `&mut` 传递（4）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 63（错编译检测体系化；引用参数与可变借用 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| R1_inc | x=5; inc(&mut x) ×2 → 7 | 7 |
| R2_addv | x=10; addv(&mut x,7) → 17 | 17 |
| R3_bump | S(3); bump 4,5 → 12 | 12 |
| R4_sumref | x=9; sumref(&x)+sumref(&x) → 18 | 18 |
| R5_reborrow | r=&mut x; addv(r,4); addv(r,5) → 10 | 10 |
| R7_two_mut | swap2(&mut a,&mut b): a=1,b=2 → 21 | 21 |
| R9_ref_struct | S(13) 经 &S 读 → 13 | 13 |
| R10_field_mut | &mut s.n: 1+5 → 6 | 6 |
| R11_outer | outer(&mut s,2)→ bump×2 → 4 | 4 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- 记录：`&mut T` 参数 + `*p = *p + d` 解放；`&mut s.n` 字段可变借用可用；`&mut` 重借用（r 传两次）可用；嵌套函数传 `&mut` 可用；`&mut [i64;4]` 内下标访问不支持（E-TYPE-MISMATCH「只有数组、切片和 Vec 能下标访问」；R6 未入套件）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
