# B18-R8 探针（GAP-25/GL-11j 批 135）：**切片（数组/Vec/String/&str）+ &[T] 参数 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 135（错编译检测体系化；切片（数组/Vec/String/&str）+ &[T] 参数 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| A1_array_slice_sum | `let s: &[i64] = &a[1..3]`；for-in 求和 20+30 | 50 |
| A2_slice_param | `fn sum(xs: &[i64]) i64`；`sum(&a[0..3])` | 60 |
| A3_str_slice | `let s = "hello"; let t = s[1..4]`；str_eq → len*10+1 | 31 |
| A4_string_slice | `let t: &str = &s[1..4]`；str_eq("bcd") | 4 |
| A5_vec_slice | `let s: &[i64] = &v[1..3]`；for-in 求和 | 50 |
| A6_extend_slice | `vec_extend(v, &a[0..2])` 后求和 1+2+3 | 6 |
| A7_str_slice_find | `"hello world"[6..11]` eq world；str_find("r")+2 | 4 |
| A8_slice_for_count | `&a[2..5]` for 计数 n*10 + 求和 12 | 42 |
| A9_two_slices | `sum(&a[0..2])*10 + sum(&a[2..5])` | 42 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：数组切片 `&a[start..end]` → `&[i64]`；for-in / `s[0usize]` 下标；`fn sum(xs: &[i64]) i64` 参数 + for-in；`&str` 切片 `s[1..4]` 与 String 切片 `&s[1..4]` → `&str`；`&v[1..3]` Vec 切片 → `&[i64]`；`vec_extend(v, &a[0..2])` 以切片为源；str 切片后 `str_eq`/`str_find` 可用
- **注意**：for-in 变量未读 → **W-UNUSED-VARIABLE**（须使用 x，否则 stderr 非空）；切片范围须在界内（越界 = trap，未在正例中触发）；切片类型写 `&[i64]` / `&str`（无 `[T]` 值所有权）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
