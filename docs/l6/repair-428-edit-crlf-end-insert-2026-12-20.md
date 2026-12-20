# 待修专项第 428 轮：`lanc edit` 对 CRLF 文件的 `End`+插入写坏行尾（`bin` 64→66、`cli` 61→62）（2026-12-20）

> 修复 AI 新窗口（423–462）第 6 轮；项目 **286/320**；goal 轮次头 6/40。
> 来源：待命巡检探针（发现型真 bug；旧清单无此项——按规则不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/edit.rs`（+42/−2，含 2 单元测试 + 注释）、`crates/lanc/tests/cli.rs`（+37 端到端）；提交 `ec60c7d`（基于 `54f39c1`，R11 WIP 未触碰）。

## 1. 复现（旧代码，真 bug：Windows 常见 CRLF 文件被写坏）

文件 `e.man` 字节 `ab\r\ncd\r\n`；`lanc edit --keys`（`End` + `x` + Ctrl-S）→ 旧结果字节：
`61 62 0d 78 0a 63 64 0d 0a` = `ab\rx\ncd\r\n` —— **CR 跑到行中间**：第一行变成 `ab\rx`（终端把 `\r` 当换行显示成多一行、文本错位），CRLF 被破坏；`x` 也没落在 `ab` 之后而是 `\r` 之后。
（`--script` 的 `end` + `i X` 同样：`ab\rX\ncd\r\n`。）
根因：`Buffer::from_text(text)` 用 `text.split('\n')`，把 `\r` 留在每行末尾；`End` 把光标放在 `line_len`（含 `\r` 之后）→ 插入落在 `\r` 与 `\n` 之间；`text()` 用 `\n` 连接 → 行内残留 `\r`。

## 2. 修（`edit.rs`：CRLF 归一 + 按原风格保存）

- `from_text`：每行 `strip_suffix('\r')`（行内不留 `\r`）；新增 `Buffer.crlf: bool`——**全部换行都是 CRLF**（`text.contains("\r\n") && !text.replace("\r\n","").contains('\n')`）才按 CRLF 保存；混合行尾/孤立 `\r` 归 LF；
- `text()`：`crlf` → 用 `"\r\n"` 连接（否则 `"\n"`）；**CRLF 文件读写往返保持 CRLF**，编辑（插入/End/Home/Enter/Backspace…）后仍 CRLF、内容位置正确；LF 文件行为不变；
- 头注说明；无 `Buffer` 字面量构造受影响（全仓只有 `from_text` 构造）。

## 3. 测试（`bin` 64→**66**、`cli` 61→**62**）

- 单元 `crlf_line_endings_are_preserved_and_end_insert_stays_on_line`：`"ab\r\ncd\r\n"` → `crlf=true`、`lines=["ab","cd",""]`；`End`+`x` → `"abx\r\ncd\r\n"`；`Down`+`Home`+`y` → `"abx\r\nycd\r\n"`；
- 单元 `mixed_line_endings_normalize_to_lf`：`"a\nb\r\nc"` → `crlf=false`、`lines=["a","b","c"]`、编辑后 LF；
- 端到端 `lanc_edit_keys_crlf_file_preserves_line_endings_on_end_insert`：CRLF 文件 + keys（`ESC [ F`、`x`、Ctrl-S）→ 字节 `abx\r\ncd\r\n`；
- 旧代码实测：端到端 **FAILED**（实际 `"ab\rx\ncd\r\n"`，3.57s）→ 新 PASS。

## 4. 验证（快照 `C:\tmp\man-origin-428` = `54f39c1` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 新代码：`bin` **66/66**；全量 `cli` **62/62（21.01s）**；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `ec60c7d`（`edit.rs` +42/−2、`tests/cli.rs` +37；仅 own 2 文件；base=`54f39c1`）。

## 5. 待修清单同步

发现型修复不进清单（旧清单无此项）；仅状态块原地更新本行（**428=286/320**；计数 → 下一门 **1626**）。

## 6. 主线 / 发布 / 计数（14:32）

- **主线**：**R10 已落+收口**（门 1615/最终 1618；P-67；BI 32；诊断码 102）；**R11 WIP 进行中**（conformance/fuzz_h2/scripts/conformance-report/fuzz-long/`gap-25-qemu-five-levels-random-seeds`/`mainline-40-rounds`/`KNOWN_PITFALLS`/21 等；**未触碰**；无锁；门在跑）。
- **发布**：**`604a97b`（424）success**（06:30:03）→ **dev-latest 一致于 `604a97b`**（`06:29:56Z`：SHA256SUMS 06:29:56、win 06:29:52、linux 06:25:02）；`b1ae4b0`（426）in_progress（06:30:11 起）；`ec60c7d`（428）待触发 → 下轮核（连续推送可能互相取代）。
- **计数**：当前 **1618**（R10 收口口径）；423 +2、424 +1、425 +1、426 +1、**428 +3** → **下一门预期 1626**；`bin` **66**、`cli` **62**、`dap` 107、`checks` 383（1 ignored；384 总）、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、`lsp` 8、`fmt` 7；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
