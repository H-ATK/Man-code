# B21-R23 探针（GAP-25/GL-11j 批 267）：**HTML 标签扫描与解析 4 O 级**——`<p>hi</p>` 标签数 2、闭合标签 1；`<a href="x" id="y">` 属性数 2；嵌套深度 3；`<div class="x">` 名字长度 3；属性值长度 3；自闭合斜杠 2；文本长度 5；标签名长度和 14

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_tag_count | `<p>hi</p>` 中 '<' 数 | 2 |
| T2_close_count | `</` 序列数 | 1 |
| T3_attr_count | `<a href="x" id="y">` 中 '=' 数 | 2 |
| T4_nesting_depth | `<a><b><c></c></b></a>` 最大深度 | 3 |
| T5_name_len | `<div class="x">` 首个标签名长度 | 3 |
| T6_attr_val_len | `<a href="xyz">` 引号内长度 | 3 |
| T7_self_close | `<br/><img src="a"/><p>` 中 '/' 数 | 2 |
| T8_text_len | `<p>hello</p>` 标签外字符数 | 5 |
| T9_tag_name_sum | `<div><span>x</span></div>` 全部标签名长度和 3+4+4+3 | 14 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`string_remove(t, 0usize)` 逐字符状态机（`in_tag`/`closing`/`first`/`name_end` 布尔 + `if/else if` 链）；`prev` 字符跟踪 `</`；引号开关 `in_val = !in_val`；`depth`/`mx` 最大嵌套；标签名/属性值长度累计。
- **注意**：简化 HTML（无注释/脚本/CDATA/嵌套引号/实体/自闭合 `<x/>` 的深度语义）；属性数按 '=' 计；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
