# B19-R32 探针（GAP-25/GL-11j 批 198）：**闭包捕获进阶（数组捕获/tuple 捕获/bool 谓词/Option 返回/FnMut 捕获 Vec push/bool 翻转/闭包别名二次调用/双捕获/捕获 String 多次） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 198（错编译检测体系化；闭包捕获进阶（数组捕获/tuple 捕获/bool 谓词/Option 返回/FnMut 捕获 Vec push/bool 翻转/闭包别名二次调用/双捕获/捕获 String 多次） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| A1_capture_array | 闭包捕获数组 [1,2,3] 求和 6、两次调用 → 66 | 66 |
| A2_capture_tuple | 闭包捕获 tuple：(3,4)→25、(1,1)→2 → 252 | 252 |
| A3_bool_predicate | 闭包谓词 is_even 统计 [1..6] 偶数 3 个、n=6 → 36 | 36 |
| A4_closure_option | 闭包返回 Option：f(5)=Some(5)→5、f(−2)=None→10 → 15 | 15 |
| A5_fnmut_vec_push | FnMut 闭包捕获 Vec push：add(1/2/3) 返回 1,2,3 和 6、3 次 → 63 | 63 |
| A6_bool_toggle | FnMut 翻转 bool：5 次调用返回 1,0,1,0,1 → 和 3、5 次 → 35 | 35 |
| A7_closure_alias | 闭包别名 g=f：g(1)=11、g(2)=12 → 122 | 122 |
| A8_two_captures | 双捕获 a=3、b=4：闭包 3x+4 在 x=1,2,3 → 7+10+13=30 | 30 |
| A9_capture_string | 闭包捕获 String "hello" 只读两次 → 5*10+5=55 | 55 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：闭包捕获数组 `[i64;3]` 只读多次调用；捕获 tuple (`p.0`/`p.1`)；`|x: i64| -> bool` 谓词；闭包返回 `Option<i64>`；`let mut add = |x: i64| -> i64 { vec_push(v, x); ... }` FnMut 捕获 Vec（push 后接 `vec_len`）；FnMut 翻转捕获 bool（`on = !on`）；`let g = f` 闭包别名后多次调用；双局部捕获；捕获 `String` 只读（`string_len(w) as i64`）
- **注意**：闭包仅局部绑定；未测闭包作 struct 字段/Vec 元素/函数参数（须 fn 指针）；未测捕获数组写；FnMut 捕获 Vec 后未再读原 Vec；未测逃逸闭包/生命周期；返回类型仍须显式 `->`（B18 已知）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
