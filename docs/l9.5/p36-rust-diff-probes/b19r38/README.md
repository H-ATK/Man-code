# B19-R38 探针（GAP-25/GL-11j 批 204）：**字符串构建与格式化（format 拼接/多占位/format_into 缓冲/join 数字/数字串位数/浮点 bool 模板/FizzBuzz 计数/模板替换/补零） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 204（错编译检测体系化；字符串构建与格式化（format 拼接/多占位/format_into 缓冲/join 数字/数字串位数/浮点 bool 模板/FizzBuzz 计数/模板替换/补零） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_format_concat | format("v=@{n}") + "!" → "v=42!" 相等 → 31 | 31 |
| W2_format_multi | 多占位 format("@{a}-@{b}-@{c}") → "1-2-3" 相等 → 31 | 31 |
| W3_format_into_buf | format_into 缓冲："x=@x" x=42 → Ok(4) → 41 | 41 |
| W4_join_numbers | 循环 format 拼接 "1,2,3,4,5" 相等 → 31 | 31 |
| W5_digit_count_sum | 数字串 12345 → 位数 5、数字和 15 → 155 | 155 |
| W6_format_float_bool | 模板 bool/f64：format("@{b}/@{x}") → "true/1.5" 相等 → 31 | 31 |
| W7_fizzbuzz_counts | FizzBuzz 1..15：Fizz 计 5、Buzz（非 3 倍）计 2 → 52 | 52 |
| W8_template_replace | string_replace("hello NAME", "NAME", "Man") → "hello Man" → 31 | 31 |
| W9_zero_pad | 补零：n=7 → 前缀 2 个 '0' + "7" → "007" → 31 | 31 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`format("v=@{n}")` 命名占位（变量须在作用域）；`string_push_str` 拼接 String；`format_into(&mut buf, "x=@x")` → `Result<usize,usize>`，`&mut [u8; 32]`；循环内 `format("@{i}")` + 逗号拼接；`string_pop` 数位/数字和；`@{b}`/`@{x}` 模板（bool/f64）；`str_find`/`string_eq_str` 断言；`string_replace` 模板替换；补零按 `string_len` 前缀
- **注意**：模板语法仅 `@name`/`@{name}`；format_into 缓冲 32 字节；未测宽度/精度/对齐格式说明符；字符串长度小；未测错误格式化/嵌套模板；未测多字节 UTF-8 格式
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
