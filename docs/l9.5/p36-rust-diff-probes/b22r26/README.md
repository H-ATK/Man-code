# B22-R26 探针（GAP-25/GL-11j 批 310）：**XML 扫描（开/闭/自闭合标签/嵌套深度/文本/属性/实体）4 O 级**——`<root id="7"><item>abc</item><empty/></root>`：开 2、闭 2、自闭合 1、深 2、文本 3、平衡 1、id=7、&lt;→60、&amp;→38

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_opens | 开标签 2（root,item） | 2 |
| T2_closes | 闭标签 2 | 2 |
| T3_selfs | 自闭合 1（empty） | 1 |
| T4_maxdepth | 最大嵌套深度 2 | 2 |
| T5_textlen | 文本 "abc" 长 3 | 3 |
| T6_balanced | 开==闭且 depth 归 0 → 1 | 1 |
| T7_attr_id | root id="7" → 7 | 7 |
| T8_entity_lt | "&lt;" → '<'=60 | 60 |
| T9_entity_amp | "&amp;" → '&'=38 | 38 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：字符串→字符码数组；`scan(x)` 用 `'<'`…`'>'` 找标签，`c[i+1]=='/'` 判闭、`c[j-1]=='/'` 判自闭合；`depth/maxd`；`textlen`；`attr_id` 匹配 `id="` 后读数字；`decode_ent` 用 `string_eq` 匹配 `&lt;`/`&amp;`/`&gt;`；`guard` 读取 s 防 unused。
- **注意**：仅简单格式/单 XML 样例；无命名空间/CDATA/注释/多属性/嵌套实体解码；未做完整良构校验（只 open==close 且 depth 归零）；String 实参要 `&str`（传字面量，`string_from` 后不可直接当 `&str`）；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
