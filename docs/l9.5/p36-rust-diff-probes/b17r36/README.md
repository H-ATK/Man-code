# B17-R36 探针（GAP-25/GL-11j 批 124）：**字符串数字解析（`&str` 参数 + pop/char 转换 + 位权累加）4 O 级**——`parse("123")`（123）、`parse("42")`（42）、`parse("9")`（9）、digits sum "12345"（15）、pop 反序累加 123→321 %100（21）、`parse("12")+parse("34")`（46）、`parse("100")`（100）、`parse("250")`（250）、`parse("42") > parse("7")`（1）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十六轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 124（错编译检测体系化；字符串数字解析 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| N1_parse123 | `parse("123")`（pop + 位权累加） | 123 |
| N2_parse42 | `parse("42")` | 42 |
| N3_parse9 | `parse("9")` | 9 |
| N4_digit_sum | "12345" pop 数字和 | 15 |
| N5_reverse | "123" pop `n=n*10+d` → 321 %100 | 21 |
| N6_sum_parsed | `parse("12") + parse("34")` | 46 |
| N7_parse100 | `parse("100")` | 100 |
| N8_parse250 | `parse("250")` | 250 |
| N9_compare | `parse("42") > parse("7")` → 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`fn parse(s: &str) i64`（**函数返回类型不写 `->`**；参数 `&str` 接受 `string_from(...)` 的 `&s` 与字面量 `"42"`）；`string_from(s)` 从 `&str` 新建 String；`string_pop` 逐字符取（含 char→i64 `-'0'`）；位权累加 `n + d*place`；反序累加 `n*10+d`；`parse` 结果参与算术/比较。
- **注**：本批原定 B17-R35（因 D429 P-462 修复轮顺延至 R36；探针内容不变）；修后 l-mir 运行正常。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
