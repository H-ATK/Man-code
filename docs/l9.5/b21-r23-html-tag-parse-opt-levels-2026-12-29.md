# B21-R23（B21 第二十三轮；GAP-25 / GL-11j 批 267）——**HTML 标签扫描与解析 4 O 级**（9 形状：标签数、闭合、属性数、嵌套深度、名字长度、属性值长度、自闭合斜杠、文本长度、标签名长度和）；`miscompile_probes` 284/284；tests 2210；B21 23/40——2026-12-29

> **状态（B21-R23，2026-12-29）**：**B21 第二十三轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/23（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 267：HTML 标签扫描与解析）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r23/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r23_html_tag_parse_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_tag_count | `<p>hi</p>` 中 '<' 数 | **2** |
  | T2_close_count | `</` 序列数 | **1** |
  | T3_attr_count | `<a href="x" id="y">` 中 '=' 数 | **2** |
  | T4_nesting_depth | `<a><b><c></c></b></a>` 最大深度 | **3** |
  | T5_name_len | `<div class="x">` 首个标签名长度 | **3** |
  | T6_attr_val_len | `<a href="xyz">` 引号内长度 | **3** |
  | T7_self_close | `<br/><img src="a"/><p>` 中 '/' 数 | **2** |
  | T8_text_len | `<p>hello</p>` 标签外字符数 | **5** |
  | T9_tag_name_sum | `<div><span>x</span></div>` 标签名长度和 | **14** |
- **可用**：`string_remove(t,0usize)` 逐字符状态机（`in_tag`/`closing`/`first`/`name_end` 布尔 + if/else if 链）；`prev` 字符跟踪 `</`；引号开关 `in_val = !in_val`；`depth`/`mx` 最大嵌套；标签名/属性值长度累计。
- **注意**：简化 HTML（无注释/脚本/CDATA/嵌套引号/实体/自闭合深度语义）；属性数按 '=' 计；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r338` + MD `批 267`；行数 129 不变；`miscompile_probes` 283→**284/284**；tests 2209→**2210**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:38`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R22 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/23；不称 clean**。
- **下一步**：B21-R24（批 268）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
