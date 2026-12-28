# B18-R18 探针（GAP-25/GL-11j 批 145）：**const/static 组合 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 145（错编译检测体系化；const/static 组合 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| K1_const_array_len | `const N: usize = 4` 作 `[i64; N]` 长度；for-in 求和 | 10 |
| K2_const_derived | const 推导 A=3→B=7→C=10 | 10 |
| K3_const_bool_branch | `const ON: bool = true` 分支内 1²+2²+3² | 14 |
| K4_const_in_struct | `const K=7` 作 `S(K)` 构造实参；x*2 | 14 |
| K5_const_str | `const GREET: &str = "hello"` → string_from → len | 5 |
| K6_static_in_fn | `static X=5` 在 fn 内 `*X` 两次 → 10 | 10 |
| K7_two_statics_mul | 两 static 乘加 2*3+2 | 8 |
| K8_static_bool | `static ON=true/OFF=false`：`*ON` 且 `!*OFF` → 12 | 12 |
| K9_const_loop_bound | `const LIM=6` 作 while 上界；0..6 和 | 15 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：**`const N: usize = 4usize` 可作数组长度** `[i64; N]`；const 推导（const 引用 const）/const bool 分支/const `&str`；const 作 struct 构造实参、while 上界；`static X: i64` 经 `*X` 读；`static` bool 经 `*ON`/`!*OFF`；static 可在 fn 内读；两个 static 乘加
- **注意**：`static` 读须解引用 `*X`（旧已知）；`const N` 作数组长度须 `usize` 类型（`const N: usize = 4usize`）；未测 static mut/跨线程（不声称）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
