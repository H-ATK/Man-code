# B22-R2（B22 第二轮；GAP-25 / GL-11j 批 286）——**Markdown 行内解析（标题/粗体/链接/行内码/列表/斜体/标题计数）4 O 级**（9 形状）；`miscompile_probes` 303/303；tests 2229；**B22 2/40**——2026-12-29

> **状态（B22-R2，2026-12-29）**：**B22 第二轮**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/2（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 286：Markdown 行内解析）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r2/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r2_markdown_inline_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_heading_level | "### Title" 前导 '#' 数 | **3** |
  | T2_heading_title_len | 标题文本长（9−3−1） | **5** |
  | T3_bold_count | "**" 对数（'*'/4） | **2** |
  | T4_link_count | '[' 数 | **2** |
  | T5_link_text_len | "[hello](url)" 方括号内 | **5** |
  | T6_code_span_count | 反引号对数（'`'/2） | **2** |
  | T7_list_item_count | 行首 '-' 项数 | **3** |
  | T8_italic_count | '_a_ and _b_' 的 '_'/2 | **2** |
  | T9_heading_count | 行首 '#' 行数 | **3** |
- **可用**：`count_ch(s, target)`；`string_remove(t,0usize)` 逐字符；`prev: char` 初始换行符跟踪行首；`break`；**字符串字面量换行转义可用**（a+换行+b 长度 3）。
- **注意**：简化 Markdown（无嵌套/转义/引用/表格）；计数按字符次数除常数；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r357` + MD `批 286`；行数 129 不变；`miscompile_probes` 302→**303/303**；tests 2228→**2229**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:35`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/2（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R3（批 287）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
