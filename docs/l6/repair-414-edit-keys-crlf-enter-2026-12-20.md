# 待修专项第 414 轮：`lanc edit --keys` 的 CRLF 按键文件——`\r\n` 算一个 Enter（`cli` 57→58）（2026-12-20）

> 修复 AI 新窗口（383–422）第 32 轮；项目 **272/280**；goal 轮次头 31/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/screen.rs`（+31/−1，含既有单测断言补充）、`crates/lanc/tests/cli.rs`（+1 端到端，+59）；提交 `5437f95`（基于 `b80a819`）。

## 1. 真 bug ㉞：CRLF 按键文件每个换行变两个空行
旧实测（`f.man` = `abc\n`；按键字节 `i Z\r\n\x13` 即「输入 `i Z`、回车、Ctrl-S 保存」）：
- CRLF 版 → 文件写成 **`i Z\n\nabc`**（多一个空行；3 行）；
- LF 版 `i Z\n\x13` → `i Z\nabc`（2 行）；
- 根因：`screen::parse_keys` 对 `b'\r'` 和 `b'\n'` **各发一个 `Msg::Enter`**；Windows 记事本（默认 CRLF）保存的按键文件、或粘贴 CRLF 文本 → 每个换行都成两个 Enter。
（`--script` 的行解析本来就吃 CRLF，不受影响。）

## 2. 修（`screen.rs` `parse_keys`）

`b'\r'`：若下一字节是 `b'\n'` → 消费 2 字节、发**一个** `Msg::Enter`；否则消费 1 字节。`b'\n'` 仍一个 Enter。孤立 `\r`/`\n` 各一个；`\r\r` 两个；`\n\r` 两个（不是 CRLF）；终端按 Enter 仍只发 `\r`（或 `\n`），交互路径行为不变。

## 3. 测试（`cli` 57→**58**；`bin` 仍 63，含既有单测补充）

- 既有 `screen::tests::parses_text_and_enter_and_backspace` 补断言：`a\r\nb` → 一个 Enter；`a\r\r\nb` → 两个；`a\n\rb` → 两个。
- 新端到端 `lanc_edit_keys_crlf_counts_as_one_enter`：
  1. `i Z\r\n\x13` → `i Z\nabc\n`（旧代码 `i Z\n\nabc\n` → FAILED）；
  2. `i Z\n\x13` → 同；
  3. 孤立 `\r` → 一个 Enter；
  4. `\r\r` → 两个 Enter；`\r\n\r\n` → 两个 Enter（每个 CRLF 一个）；
  5. 负例 `\n\r` → 两个 Enter。

## 4. 验证（快照 `C:\tmp\man-origin-414` = `b80a819` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `i Z\n\nabc\n`（1.51s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **57→58（8.48s）**；`bin` 63/63（含 screen 单测）；`checks edit` 3/3；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `5437f95`（`screen.rs` +31/−1、`tests/cli.rs` +59；仅 own 2 文件；base=`b80a819`）。

## 5. 主线 / 发布 / 计数（13:14）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`lower.rs`、`dap.rs`、`replace_drop.rs`、新 `partial_init.rs`、新 `gap-03-partial-init` 证据、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22 未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：`d81735e` success → dev-latest 一致于 `d81735e`（`05:08:18Z`）；`7e0a9c9` failure（基础设施 flake：LLVM 下载 connection reset）；**`b613728`（413）in_progress**（05:10 起；linux-full 在跑，ETA ~05:20）；`5437f95` queued → 下轮核。
- **计数**：当前 **1589**（R8 最终）；396–414 累计 +18（`cli` +8、`checks` +10）→ **下一门预期 1607**；`cli` **58**、`checks` **381/1 ignored**（382 总）、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（414=272/280；计数 1607；本轮 414 说明）；保持 ~44 KB。
- 下一步（415）：核 **R9 收口/门** 与 release（`b613728`/`5437f95`）；继续发现型修复/待修；修完即删。
