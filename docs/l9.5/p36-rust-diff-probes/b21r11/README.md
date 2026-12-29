# B21-R11 探针（GAP-25/GL-11j 批 255）：**模板引擎与占位符渲染 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 255（错编译检测体系化；模板引擎与占位符渲染 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_single_placeholder | 单占位符：Hello {{name}}! → Hello Man!（10）→ 10*10+1=101 | 101 |
| T2_multiple_placeholders | 多占位符：{{a}}-{{b}}-{{a}} → x-yz-x（6）、替换 3 次 → 3*10+6=36 | 36 |
| T3_adjacent_placeholders | 相邻占位符：{{a}}{{b}}{{c}} → ABCD（4）、替换 3 次 → 3*10+4=34 | 34 |
| T4_filter_upper | upper 过滤器：{{name|upper}}! 对 man → MAN!（4）、替换 1 次 → 4*10+1=41 | 41 |
| T5_filter_len | len 过滤器：{{name|len}} 对 hello → 5（1 字符）、替换 1 次 → 1*10+1=11 | 11 |
| T6_literal_braces | 字面花括号：set {x} and {{a}} → set {x} and V（13）、替换 1 次 → 13*10+1=131 | 131 |
| T7_missing_literal | 缺失占位符保留原文：→ 1+{{missing}}=2（15）、缺失 1 → 15*10+1=151 | 151 |
| T8_filter_chain | 过滤器组合：{{name|upper}}-{{name|len}} 对 man → MAN-3（5）、替换 2 次 → 5*10+2=52 | 52 |
| T9_comprehensive | 综合模板：Hi man, you have 5 chars in MAN.（32）、替换 3 次 → 32*10+3=323 → 323%256=67 | 67 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`{{name}}` 占位符扫描（`{{` 开、`}}` 闭）；`&[&str]` keys/vals 查表（`string_eq_str`）；占位符内 `|upper`/`|len` 过滤器；`uppercase` 用 `string_replace` 映射 m/a/n/h/e/l/o；`len` 用数字串逐位取字符；字面 `{x}` 原样复制；缺失占位符保留 `{{name}}` 并计数；替换次数/缺失次数/输出长度三种返回值
- **注意**：占位符名/值短 ASCII；upper 仅映射 m/a/n/h/e/l/o 七个字母；len 仅单个 0–9；未测嵌套块/条件/循环/转义 `\{{`/HTML 转义；未测 UTF-8/大模板/递归；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
