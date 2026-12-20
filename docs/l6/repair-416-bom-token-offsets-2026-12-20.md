# 待修专项第 416 轮：UTF-8 BOM 跳过扫描但 token 偏移仍按原始字节计（`l-frontend` lexer 21→22、`cli` 58→59）（2026-12-20）

> 修复 AI 新窗口（383–422）第 34 轮；项目 **274/280**；goal 轮次头 33/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/l-frontend/src/lexer.rs`（+13/−3）、`crates/l-frontend/tests/lexer.rs`（+1）、`crates/lanc/tests/cli.rs`（+1 端到端，+89）；提交 `2c0a880`（基于 `a46faaa`，R9 收口后；R9 代码 `eaf0087` 未动）。

## 1. 真 bug ㉟：BOM 文件的所有位置映射左移 3 字节
`l-frontend::lex` 旧实现 `let src = src.strip_prefix('\u{feff}').unwrap_or(src);`：token 的 span 是**去 BOM 后**的字节偏移；而 `lanc` 的诊断行列 / `--hover --at` / `--hints`（inlay hint，LSP 用）/ DAP 行表都用**原始 `src`**（含 BOM）做 `byte_to_position` → 偏移对不上，全部左移 3 字节。旧实测（同一文件有无 BOM 对比）：
- `--hints h.man`（无 BOM）→ `1:9 : i64` / `2:9 : i64`；BOM 版 → **`1:6` / `2:6`**（inlay hint 列错位 3）；
- `--check --diag-format json` 错误文件：无 BOM `start.character: 8`；BOM 版 **`character: 5`**（`startByte` 两边都 24，自相矛盾）；
- `--hover --at 24`：无 BOM 命中 `局部 x: i64`；BOM 版**用无 BOM 偏移 24 也命中**（旧 offsets 相对去 BOM 文本），而按原始字节 27 不命中；
- 记事本 / VS / PowerShell 5 `Set-Content -Encoding UTF8` 保存的 `.man` 正带 BOM（编译器已"容忍"能编译，但位置信息全错——LSP hover/inlay hint、诊断定位、DAP 断点都会偏）。

## 2. 修（`lexer.rs` `lex`）

不替换 `src`：`let start = if src.starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 };`，`Lexer { src, pos: start, .. }` 从 BOM 之后开始扫描——**token 的 byte offset 仍是原始 `src` 的偏移**；`&src[span]` 切片自然正确；只跳开头 BOM（文件中间 U+FEFF 仍 `E-LEX-CHAR`）；`fmt` 自行剥 BOM 后对 body 调 `lex`（body 无 BOM）不受影响；`hover`/`parser` 等调用方都传原始 src，无需改。

## 3. 测试（`l-frontend` lexer 21→**22**；`cli` 58→**59**）

- 新增 `bom_is_skipped_but_offsets_stay_in_original_bytes`（lexer）：BOM 版 vs 无 BOM 版 token 同类、offset 恰 +3、`&bom[span]` 与 `&plain[span]` 同文本、EOF 在 `bom.len()`、中间 U+FEFF 仍 `E-LEX-CHAR`、无诊断。
- 新增 `lanc_bom_positions_match_plain_text`（cli 端到端）：
  1. `--hints`：BOM 与无 BOM 输出**逐字节一致**，含 `1:9`（旧 BOM `1:6` → FAILED）；
  2. `--hover --at 24` plain / `--at 27` BOM → 均 `局部 x: i64`；BOM 用 24 → **exit 1**（旧代码 exit 0 误命中）；
  3. 错误文件诊断 JSON：BOM 与无 BOM 的 `line/character` 一致（`1/8`），`startByte/endByte` +3（24/25 → 27/28）。

## 4. 验证（快照 `C:\tmp\man-origin-416` = `a46faaa` 干净树（含 R9 收口）+ 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 lexer 下 CLI 断言失败（BOM hints `1:6` vs `1:9`，0.86s）；旧 lexer 单测 span 断言失败 → 新代码 PASS。
- `l-frontend` 全量 **67**（lexer 21→22；其余 6/3/1/4/31 不变）；全量 `cli` **58→59**（7.03s）；`checks hover` 1/1、`checks hints` 1/1、`checks doc` 11/11；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 快照小插曲：`git archive` 解压后中文目录名乱码（`设计文档`→`璁捐鏂囨。`），`grammar_contract` 找不到 05 文档 → 把 `设计文档/` 复制进快照（仅测试夹具）后 4/4 过；**仓内直接跑 `grammar_contract` 4/4 过**（非仓库问题）。
- 落盘 `2c0a880`（`lexer.rs` +13/−3、`tests/lexer.rs` +50、`tests/cli.rs` +89；仅 own 3 文件；base=`a46faaa` = R9 收口；R9 代码未动）。

## 5. 主线 R9 收口 / 发布 / 计数（13:25）

- **主线**：**R9 已落 + 收口**：`eaf0087`（GAP-03 第七刀/GL-04a+GL-10：字段级部分初始化跟踪 + 条件 return 状态修复 + match arm 作用域收口；12 文件 +1187/−87；诊断码仍 102）+ 状态提交 `a46faaa`（R9 证据/台账/HANDOFF/交接/manifest/21 §299/P-66）。
  官方门：12:56:43–13:09:22（开跑 `e40ee0c`+R9；窗内 410–414 → 门末 `0e94809`）：**exit 0 / 1603 passed / 0 failed / 6 ignored / 131 行 / 758.6s / QUALITY GATE PASSED / 门后孤儿 0**；precheck 5 232s/905；门尝试 1（`const_static_repair` `E-MIR-DEAD-NOT-LIVE`）与尝试 2（`dap_enum_payload_types` moved-from 载荷）均修后过；P-51c 410–414；**最终 1608** = 门 1603 + 410–414 五项（checks 3 + cli 2）。
  边界：循环携带初始化 `E-UNSUPPORTED`、字段级仅结构体字段、match arm 无赋值、`FnMut/FnOnce`/`*r` replace/下标移出/线程锁 SMP 等仍缺（D90 全部 1.0 必做）；GAP-03 仍 🟡；**Gate-L 未过、无发布**；诊断码 102。新批下一轮 = **R10/40**。
- **发布**：`5437f95`（414）in_progress（05:20:33 起）；`eaf0087` cancelled（被 `2c0a880` 取代）；`2c0a880` pending；dev-latest 一致于 `b613728`（`05:20:22Z`：SHA256SUMS 05:20:22、win 05:20:18、linux 05:15:49）；`7e0a9c9` failure（LLVM 下载基础设施 flake）。
- **计数**：当前 **1608**（R9 收口口径 = 门 1603 + 410–414 五项）；**416 新增 2**（`l-frontend` lexer 21→22、`cli` 58→59）→ **下一门预期 1610**；`cli` **59**、`checks` 381/1 ignored（382 总）、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、bin 63、l-frontend 67；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（416=274/280；计数 1610；R9 收口口径）；保持 ~39 KB。
- 下一步（417）：核 **R10 WIP**、`5437f95`/`2c0a880` release；继续发现型修复/待修；修完即删。
