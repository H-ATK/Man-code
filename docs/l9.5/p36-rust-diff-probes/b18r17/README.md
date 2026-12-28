# B18-R17 探针（GAP-25/GL-11j 批 144）：**`&mut` 参数/借用方法组合 4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 144（错编译检测体系化；`&mut` 参数/借用方法组合 4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| U1_mut_i64_inc | `fn inc(p: &mut i64) { *p = *p + 1 }` 两次 → 7 | 7 |
| U2_mut_struct_bump | `fn bump(s: &mut S, d)` 两次 10+3+4 | 17 |
| U3_swap2 | `swap2(&mut x, &mut y)`：3↔8 → 8*10+3 | 83 |
| U4_mut_vec_push | `fn push2(v: &mut Vec<i64>, x)` 两次；len*10+last | 27 |
| U5_mut_string_push | `fn append(s: &mut String, c: char)` 两次；len | 4 |
| U6_mut_vec_set | `fn set(v: &mut Vec<i64>, i: usize, x)` 写 v[1]=9；和 13 | 13 |
| U7_mut_method_via_ref | `fn twice(s: &mut S, d)` 调 `s.add(d)` 两次；r+n | 10 |
| U8_mut_array_param | `fn fill(a: &mut [i64], x)` 写 2,4,6；和 12 | 12 |
| U9_mut_two_params | `addboth(x: &mut i64, y: &mut i64, d)`：6*10+15 | 75 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`&mut i64` 解引用写 `*p = *p + 1i64`；`&i64` 读 `*p`；`&mut S` 字段写 `s.n = s.n + d`；`&mut Vec<i64>`：`vec_push(v, x)`、`v[i] = x`；`&mut String`：`string_push_char(s, c)`；`&mut [i64]` 切片参数下标写；`&mut self` 方法经 `&mut S` 参数调用；两个 `&mut` 参数同调；`swap2(&mut x, &mut y)` 交换
- **注意**：`fn fill(a: &mut [i64; 3])` 直接 `a[i]` → **E-TYPE-MISMATCH**（改 `&mut [i64]` 切片参数或 `(*a)[i]` 可用）；`&mut` 参数写须 `*p =` 或字段/下标；不可变借用别名冲突由 borrow 检查（未在正例触发）；调用处需显式 `&mut x`
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
