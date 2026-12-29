# B22-R26（B22 第二十六轮；GAP-25 / GL-11j 批 310）——**XML 扫描（开/闭/自闭合标签/嵌套深度/文本/属性/实体）4 O 级**（9 形状）；`miscompile_probes` 327/327；tests 2253；**B22 26/40**——2026-12-29

> **状态（B22-R26，2026-12-29）**：**B22 第二十六轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）（~19:12 查询）**；clean 0/26（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 310：XML 扫描）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r26/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r26_xml_scan_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；样例 `<root id="7"><item>abc</item><empty/></root>`：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_opens | 开标签 2 | **2** |
  | T2_closes | 闭标签 2 | **2** |
  | T3_selfs | 自闭合 1 | **1** |
  | T4_maxdepth | 最大深度 2 | **2** |
  | T5_textlen | 文本长 3 | **3** |
  | T6_balanced | 平衡 → 1 | **1** |
  | T7_attr_id | id="7" → 7 | **7** |
  | T8_entity_lt | &lt; → 60 | **60** |
  | T9_entity_amp | &amp; → 38 | **38** |
- **可用**：字符串→字符码数组；`scan(x)` 用 `'<'`…`'>'` 找标签，`c[i+1]=='/'` 判闭、`c[j-1]=='/'` 判自闭合；`depth/maxd`；`textlen`；`attr_id` 匹配 `id="` 后读数字；`decode_ent`（`string_eq` 匹配 `&lt;`/`&amp;`/`&gt;`）。
- **注意**：仅简单格式/单 XML 样例；无命名空间/CDATA/注释/多属性；未做完整良构校验；**String 实参要 `&str`（传字面量，`string_from` 后不可直接当 `&str`）**；exit code 低 8 位。
- **矩阵**：JSON `summary.r381` + MD `批 310`；行数 129 不变；`miscompile_probes` 326→**327/327**；tests 2252→**2253**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 19:33`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/26（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R27（批 311）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
