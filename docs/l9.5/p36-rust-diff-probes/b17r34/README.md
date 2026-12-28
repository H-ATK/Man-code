# B17-R34 探针（GAP-25/GL-11j 批 123）：**char→i64 转换 + 字符分类 4 O 级**——`'a' as i64 - 90`（7）、`'z' - 'a'`（25）、`'7' - '0'`（7）、`c >= 'a'`/`c <= 'z'` 计数（2）、`'A' as i64`（65）、`'0' as i64 - 40`（8）、"abcde" pop 求和 %100（95）、"hello" pop 数小写（5）、"a1b2c3" pop 数数字（3）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十四轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 123（错编译检测体系化；char→i64/字符分类 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| C1_char_i64 | `'a' as i64 - 90` | 7 |
| C2_delta | `'z' as i64 - 'a' as i64` | 25 |
| C3_digit | `'7' as i64 - '0' as i64` | 7 |
| C4_char_cmp | `c>='a'` + `c<='z'` → 2 | 2 |
| C5_upper_val | `'A' as i64` | 65 |
| C6_zero | `'0' as i64 - 40` | 8 |
| C7_pop_sum | "abcde" pop 求和 495 → %100 | 95 |
| C8_count_lower | "hello" pop 数小写字母 | 5 |
| C9_count_digits | "a1b2c3" pop 数数字 | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`char as i64`（'a'→97、'A'→65、'0'→48）；char 与字面量比较（`>=`/`<=`/`==`）；`c >= 'a' && c <= 'z'` 字符分类（在 `string_pop` 循环中）；数字字符转值 `'7' as i64 - '0' as i64`。
- **限制记录**：**`i64 as char` → E-CAST-INVALID**（「`i64` 不能 `as` 成 `char`」；`as` 允许：整数→整数、整数→浮点、浮点→浮点/指针→整数、指针→指针、bool/char→整数）——**无 整数→char 转换**。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
