# B17-R24 探针（GAP-25/GL-11j 批 113）：**`loop` + 函数指针（`fn(i64) -> i64`）4 O 级**——`loop { if i>=4 break; s+=i }`（6）、`loop`+`continue`（9）、嵌套 `loop`（6）、`loop` 内调函数（15）、局部函数指针变量 `f(4)`（7）、函数指针传参 `twice(add3,1)`（7）、返回函数指针 `mk()`（5）、两函数指针参数 `apply(mul2,add3,1)`（8）、`apply(add3,mul2,5)`（13）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第二十四轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 113（错编译检测体系化；loop + 函数指针 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| L1_loop_break | `loop { if i>=4 break; s+=i }` | 6 |
| L2_loop_continue | `loop` + `continue` 跳过偶数（1+3+5） | 9 |
| L7_loop_nested | 嵌套 `loop`（3×2 次 s+1） | 6 |
| L9_loop_fnptr | `loop` 内 `add3(i)`（i=1..3）→ 4+5+6 | 15 |
| L4_fnptr_var | `let f: fn(i64) -> i64 = add3` → f(4) | 7 |
| L5_fnptr_param | `twice(add3, 1)` → 4 → 7 | 7 |
| L10_fnptr_ret | `fn mk() fn(i64) -> i64`；`let f = mk()` → f(2) | 5 |
| L12_apply2 | `apply(mul2, add3, 1)` → 2*(1+3) | 8 |
| L13_fnptr_arg_second | `apply(add3, mul2, 5)` → 2*5+3 | 13 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`loop { … break … continue … }`；嵌套 `loop`；`loop` 内调函数；**`fn(i64) -> i64` 函数指针**（类型须写 `->`）：局部变量、函数参数、作为返回值、两个函数指针参数、间接调用。
- **限制记录**：
  - `for i in 1..=4`（闭区间）→ **E-PARSE-EXPR / E-PARSE-TOKEN**（`..=` 不支持；仅 `..`）。
  - `match` guard（`n if n > 3i64 => …`）→ **E-PARSE-TOKEN**（需要 `=>` 却看到 `if`；不支持 guard）。
  - `enum List { Cons(i64, Box<List>), Nil }` 递归 enum → **E-UNSUPPORTED**（`Box<T>` 暂不支持元素 `List`：元素不能含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元）。
  - struct 字段函数指针 `o.f(1i64)` → **E-METHOD-NOT-FOUND**（须 trait impl 才可方法调用）。
  - 数组元素函数指针 `fs[i](3i64)` → **E-RESOLVE-NOT-CALLABLE**（函数指针调用还没支持）。
  - 类型写 `fn(i64) i64`（缺 `->`）→ **E-PARSE-TOKEN**；须 `fn(i64) -> i64`。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
