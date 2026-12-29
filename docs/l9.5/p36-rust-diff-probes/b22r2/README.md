# B22-R2 探针（GAP-25/GL-11j 批 286）：**Markdown 行内解析（标题/粗体/链接/行内码/列表/斜体/标题计数）4 O 级**——"### Title" 标题级 3、标题长 5；"a **b** c **d**" 粗体 2；"[a](b) [c](d)" 链接 2；"[hello](url)" 文本长 5；"a `x` b `y`" 行内码 2；"- a\n- b\n- c" 列表项 3；"_a_ and _b_" 斜体 2；"# H1\ntext\n## H2\n### H3" 标题行 3

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_heading_level | "### Title" 前导 '#' 数 | 3 |
| T2_heading_title_len | 标题文本长（总长−#数−空格） | 5 |
| T3_bold_count | "**" 对数（'*' 数 /4） | 2 |
| T4_link_count | "[a](b) [c](d)" 中 '[' 数 | 2 |
| T5_link_text_len | "[hello](url)" 方括号内长度 | 5 |
| T6_code_span_count | 反引号对数（'`' /2） | 2 |
| T7_list_item_count | 行首 '-' 的项数（"− a\n− b\n− c"） | 3 |
| T8_italic_count | "_a_ and _b_" 中 '_' /2 | 2 |
| T9_heading_count | 行首 '#' 的行数 | 3 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`count_ch(s, target)`；`string_remove(t,0usize)` 逐字符；`prev: char = '\n'` 跟踪行首（首字符也视为行首）；`break` 提前退出；**字符串字面量 `\n` 转义可用**（`string_from("a\nb")` 长度 3）。
- **注意**：简化 Markdown（无嵌套/转义/引用/表格）；计数按字符出现次数除常数；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
