# B18-R6 探针（GAP-25/GL-11j 批 133）：**闭包捕获/组合 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 133（错编译检测体系化；闭包捕获/组合 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| L1_two_params | 两参闭包 `|x: i64, y: i64| -> i64`；f(3,4)=3*4+1 | 13 |
| L2_capture_struct | 捕获 struct 字段 `p.x=5`；f(2)=2+5*2 | 12 |
| L3_mut_accum | FnMut 闭包 `inc()` 3 次（1,2,3）在 while 内累加 | 6 |
| L4_compose | g(x)=x+1；f=g*2；h=g(f(x))+3；h(3) | 12 |
| L5_nested | 嵌套闭包捕获外层参数 a=3：inner(a)=6 | 6 |
| L6_tuple_return | 闭包返回 `(i64,i64)`：f(4)=(4,8) → 12 | 12 |
| L7_capture_vec | 闭包只读捕获 Vec 读 len=3；f()*10+f() | 33 |
| L8_closure_with_fn | 闭包调顶层 fn dbl(5)=10 + 捕获 k=7 | 17 |
| L9_state_step | FnMut 状态 `state=state*3+1` 两次：4、13 → 17 | 17 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`|x: i64, y: i64| -> i64 { return ... }` 两参闭包；捕获局部/struct 字段/顶层 fn；`let mut inc = || -> i64 { ... }` FnMut 修改捕获并调用；闭包互调/三层 compose；嵌套闭包捕获外层参数；闭包返回 `(i64,i64)`；`r.0`/`r.1`；闭包只读捕获 Vec 并多次调用
- **注意**：闭包须显式 `->` 返回类型（旧已知；省略 → E-PARSE-TYPE）；闭包只在局部绑定后调用；未测/未声称闭包作 struct 字段或 Vec 元素；FnMut 捕获变量须 `let mut`
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
