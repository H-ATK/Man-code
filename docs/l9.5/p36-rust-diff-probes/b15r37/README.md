# B15-R37 探针（GAP-25/GL-11j 批 82）：`usize` 算术/索引/转换 4 O 级——变量下标（40）、usize 算术（7）、usize→i64（15）、i64→usize 下标（4）、`Vec` 变量下标（20）、usize 循环求和（10）、usize 比较（1）、usize 除（14）、usize 移位（16）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 82（错编译检测体系化；usize 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| U1_usize_index | i=3usize；a[i]=40 | 40 |
| U2_usize_arith | 2*3+1=7 → as i64 | 7 |
| U3_usize_to_i64 | (5usize as i64)+10 | 15 |
| U4_i64_to_usize | x=3 as usize；a[k]=4 | 4 |
| U5_vec_index | Vec [10,20]；v[1]=20 | 20 |
| U6_usize_loop | while i<len 求和 1+2+3+4 | 10 |
| U7_usize_cmp | 7usize == 7usize → 1 | 1 |
| U8_usize_div | 100usize/7usize=14 | 14 |
| U9_usize_shift | 1usize << 4usize=16 | 16 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`usize` 变量/算术 `+ * /`、移位 `<<`、比较 `==`/`<`；**数组 `a[i]` 与 `Vec` `v[i]` 变量下标（usize）**；`i64 as usize` / `usize as i64` 显式转换；`while i < len_usize`。
- 未测：usize 溢出/回绕、负 i64→usize 转换（可能 panic/E）、`isize`、`usize` 边界（2^64-1）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
