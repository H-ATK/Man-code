# B17-R17 探针（GAP-25/GL-11j 批 106）：**`const` / `static` 4 O 级**——`const MAX=10`（10）、派生 `const B=A*2+1`（7）、const 循环上界（6）、const bool（1）、`A+10`（15）、`static X=5` → `*X`（5）、`*X+7`（12）、`static ON: bool` → `*ON` if（1）、两 static `*A**B`（6）；另验 const char（1）、const f64 as i64（3）、const 作实参（20）、const usize 作 Vec 下标（30）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十七轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 106（错编译检测体系化；const/static 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| C1_const_val | `const MAX: i64 = 10i64` → MAX | 10 |
| C2_const_derived | `const A=3`；`const B=A*2+1` → B | 7 |
| C3_const_loop | `const N=4`；while i<N 求和 0+1+2+3 | 6 |
| C4_const_bool | `const ON: bool = true` → if ON → 1 | 1 |
| C5_const_add | `const A=5` → A+10 | 15 |
| S1_static_star | `static X: i64 = 5i64` → `*X` | 5 |
| S4_static_add | `*X + 7` | 12 |
| S5_static_bool | `static ON: bool = true` → `if *ON` → 1 | 1 |
| S6_static_two | `*A * *B`（2*3） | 6 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。另验：C6 const char `CH == 'x'`→1；C7 `const F: f64 = 3.5` → `F as i64`→3；C8 `twice(MAX)`→20；C9 `const K: usize = 2usize` → `v[K]`→30。
- **可用**：`const NAME: i64/bool/char/f64/usize = …`；const 派生（`A*2+1`）；const 作 while 上界/实参/Vec 下标/比较；`static X: i64 = 5i64` **读须解引用 `*X`**（`static ON: bool` → `*ON`）。
- **限制记录**：`static X: i64` 直接当值（`return X`）→ **E-TYPE-MISMATCH**（返回需 i64 却得 `*const i64`；static 名字在表达式中是地址）；`unsafe { … }` 块语法在表达式中 → E-PARSE-EXPR（`static mut` 访问未测通）；`if` 作表达式（`let x = if c {1} else {2}`）→ **E-PARSE-EXPR**（if 仅语句）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
