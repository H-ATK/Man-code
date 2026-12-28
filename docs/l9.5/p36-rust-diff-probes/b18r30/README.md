# B18-R30 探针（GAP-25/GL-11j 批 157）：**多函数模块/相互调用（函数链/多参/clamp/Vec/struct/enum/Option/切片/tuple）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 157（错编译检测体系化；多函数模块/相互调用（函数链/多参/clamp/Vec/struct/enum/Option/切片/tuple）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| F1_fn_chain | 函数链 f→g→h(4) = (4*2+3)*2 | 22 |
| F2_clamp | `clamp(x,lo,hi)` 三例 3+0+5 | 8 |
| F3_sum_vec_helper | `fn sum(v: Vec<i64>) i64` → 1+2+3+4 | 10 |
| F4_struct_helpers | `make(n) Pt` + `add(Pt,Pt) Pt` → (4,8) | 48 |
| F5_enum_helpers | `classify→code` 1+2+3 | 6 |
| F6_option_helper | `safe_div→Option` 5 + None→7 | 12 |
| F7_fact_dsum | `dsum(fact(5))`=dsum(120) | 3 |
| F8_slice_helper | `fn arrsum(a: &[i64])` + `arrsum(&arr)` | 10 |
| F9_tuple_return | `fn minmax → (i64,i64)` → p.1*10+p.0 | 73 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：多函数链式调用 f→g→h；多参数 helper `clamp(x,lo,hi)`；**Vec 按值传参** `fn sum(v: Vec<i64>) i64` + for-in；**struct 返回/传参** `make(n) Pt`、`add(Pt,Pt) Pt`；**enum 返回 + match 映射** `classify→code`；**Option 返回 + match 解包** `safe_div`；`&[i64]` 切片参数接受 `&arr`（`[i64;4]` 自动借为切片）；**tuple 返回** `fn minmax(a,b) (i64,i64)` + `p.1*10+p.0`
- **注意**：helper 均顶层 `fn`（v1 无模块/命名空间）；未测跨文件；Vec 按值传参为 move 语义（调用后原 Vec 不可再用）；`&[i64]` 接受 `&arr`；未测 `&Vec` 直接传参
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
