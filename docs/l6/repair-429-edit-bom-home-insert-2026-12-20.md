# 待修专项第 429 轮：`lanc edit` 对带 UTF-8 BOM 文件 `Home`+行首插入把 BOM 挤到文件中间（`bin` 66→67、`cli` 62→63）（2026-12-20）

> 修复 AI 新窗口（423–462）第 7 轮；项目 **287/320**；goal 轮次头 7/40。
> 来源：待命探针（428 CRLF 修复后顺着查 BOM；发现型真 bug；旧清单无此项——不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/edit.rs`（+36/−1，含 1 单元测试 + 注释）、`crates/lanc/tests/cli.rs`（+49 端到端）；提交 `ae2649b`（基于 `9222677`，R11 WIP 未触碰）。

## 1. 复现（旧代码，真 bug：带 BOM 的源文件编辑后直接报非法字符/写坏）

文件 `b.man` = `EF BB BF` + `fn main() i64 {\n    return 0\n}\n`（Notepad/VS 保存的 BOM 文件）；`lanc edit --keys`（`Home` + 空格 + Ctrl-S）→ 旧结果：空格插到 **BOM 之前**（字节 `20 EF BB BF 66 6e ...`，BOM 跑到文件中段）→ 之后 `lanc --check` 报 `E-LEX-CHAR: 非法字符`（`x` 版本：`78 EF BB BF ...` 同样；`--script` 的 `home` + `i X` 同样）。
根因：`Buffer::from_text` 不认 BOM，把 `\u{feff}` 当第 1 行普通字符 → 光标 `Home` 在 BOM 之前 → 行首插入落在 BOM 前；`text()` 原样写出 → BOM 被挤到文件中间。

## 2. 修（`edit.rs`：BOM 单独保存、保存时放回文件头）

- `Buffer` 新增 `bom: bool`；`from_text` 先 `strip_prefix('\u{feff}')` 记标志（之后再做 428 的 CRLF 检测/行剥离，BOM+CRLF 组合两者都保留）；
- `text()`：`bom` 时先写 `\u{feff}` 再 `lines.join(sep)`；行内容与光标列不再包含 BOM（`Home` 是文本第 0 列）；
- 与 428 一致：LF/BOM、CRLF/BOM 往返保持；BOM 仍在文件头时 `lanc --check` 正常通过。

## 3. 测试（`bin` 66→**67**、`cli` 62→**63**）

- 单元 `bom_is_preserved_and_home_insert_stays_after_bom`：`"\u{feff}ab\ncd\n"` → `bom=true`、`lines=["ab","cd",""]`、`Home`+`x` → `"\u{feff}xab\ncd\n"`；`"\u{feff}ab\r\ncd\r\n"` → `bom=true, crlf=true`、`Home`+`y` → `"\u{feff}yab\r\ncd\r\n"`；
- 端到端 `lanc_edit_keys_bom_file_keeps_bom_at_start_on_home_insert`：BOM+合法 `fn main` 源 + keys（`ESC [ H`、`' '`、Ctrl-S）→ 字节 `EF BB BF 20 66 6e ...`（空格在 BOM 之后），且 `lanc --check` **exit 0**（旧代码 BOM 被挤到中段 → E-LEX-CHAR）；
- 旧代码实测：端到端 **FAILED**（BOM 被挤到空格后，1.39s）→ 新 PASS。

## 4. 验证（快照 `C:\tmp\man-origin-429` = `9222677` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 新代码：`bin` **67/67**；全量 `cli` **63/63（15.99s）**；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `ae2649b`（`edit.rs` +36/−1、`tests/cli.rs` +49；仅 own 2 文件；base=`9222677`）。

## 5. 备注：`fmt` 的 CRLF 行为是有意为之（364 已测）

`lanc fmt` 对 CRLF 输入统一输出 LF、`--check` 把 CRLF 报为「需要格式化」——这是第 364 轮**明确决定并测试**的（`fmt_normalizes_crlf_and_check_reports_it`），非缺陷；`edit` 则保留 CRLF（428）与 BOM（429）。两者分工：formatter 规范化 LF，编辑器不破坏原文件。

## 6. 待修清单同步

发现型修复不进清单；仅状态块原地更新本行（**429=287/320**；计数 → 下一门 **1628**）。

## 7. 主线 / 发布 / 计数（14:36）

- **主线**：**R10 已落+收口**（门 1615/最终 1618；P-67；BI 32；诊断码 102）；**R11 WIP 进行中**（conformance/fuzz_h2/scripts/conformance-report/fuzz-long/`gap-25-qemu-five-levels-random-seeds`/`mainline-40-rounds`/`KNOWN_PITFALLS`/21 等；**未触碰**；无锁）。
- **发布**：dev-latest 一致于 `604a97b`（`06:29:56Z`）；`b1ae4b0`（426）in_progress（06:30:11 起，>6min）；`ec60c7d`（428）pending；`ae2649b`（429）待触发 → 下轮核（连续推送可能互相取代）。
- **计数**：当前 **1618**（R10 收口口径）；423 +2、424 +1、425 +1、426 +1、428 +3、**429 +2** → **下一门预期 1628**；`bin` **67**、`cli` **63**、`dap` 107、`checks` 383（1 ignored；384 总）、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、`lsp` 8、`fmt` 7；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
