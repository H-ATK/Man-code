# 待修专项第 386 轮：`lanc dap` 拒绝多余参数（旧静默忽略并启动服务）（`cli` 40→41）（2026-12-20）

> 修复 AI 新窗口（383–422）第 4 轮；项目 **244/280**；goal 轮次头 3/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+7）、`crates/lanc/src/cli.rs`（help +1/−1）、`crates/lanc/tests/cli.rs`（+1 端到端，+49）；提交 `97f0853`（基于 `78b8348`）。

## 1. 真 bug ⑥：`lanc dap --bogus` / `dap foo` / `dap --version` 被静默忽略
旧实测（stdin 关闭）：
- `lanc dap --bogus` → **exit 0**（起 DAP 服务读 stdin EOF 后立即退出；拼错的参数被吞）；
- `lanc dap foo` → exit 0；`lanc dap --version` → exit 0；`lanc dap -x` → exit 0；
- `lanc dap --help` / `-h` → 打印用法 exit 0（正常，由 `subcommand_help` 拦截）。
同 353 轮修的 `lsp --bogus` 同类（当时 `lsp` 已明确报错，`dap` 漏了）。
**修**（`main.rs` dap 分派）：`if let Some(extra) = args.get(1)` → 「错误：`dap` 不接受参数 `{extra}`（只有 --help；服务端走 stdio）」exit 2；`--help`/`-h` 仍由 `subcommand_help` 拦截（只打印用法，不启动服务）。`cli.rs` dap help 补「其它参数报错（exit 2）」。

## 2. 新增端到端（`cli` 40→**41**）
`lanc_dap_rejects_arguments_but_keeps_help`：
- `dap --bogus` / `dap foo` / `dap --version` / `dap -x` → 均 **exit 2** + 点名「`dap` 不接受参数 `{extra}`」+「只有 --help」+ 无 stdout；
- `dap --help` / `dap -h` → exit 0 +「用法：lanc dap」+「不启动服务」+「其它参数报错」+ 无 stderr。

## 3. 验证（快照 `C:\tmp\man-origin-386` = `78b8348` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`dap --bogus` 旧 exit 0（1.03s；touch mtime 触发重编）→ 新代码 PASS。
- 全量 `cli` **40→41（5.77s）**；`bin` 63/63；`checks help` 2/2；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `97f0853`（`main.rs` +7、`cli.rs` +1/−1、`tests/cli.rs` +49；仅 own 3 文件；base=`78b8348`）。

## 4. 主线 / 发布 / 计数（11:21）

- **主线 R6 已落/收口**（门 1559/最终 1566）；**R7 WIP 进行中**（预检/门在跑；`replace_drop.rs` 2 测试；`field_moves.rs`/`box_heap.rs`/`KNOWN_PITFALLS.md` 等改动；未触碰；收口由主线）。Lead 复核 `5e615ae`：342–382 已修项 **612 passed / 1 ignored / 0 failed**；`df7637a` 复核 383 删除无开放项误删。
- **dev-latest 一致**（`03:12:26Z`；`SHA256SUMS` 03:12:26、win 03:12:22、linux 03:08:27）= `72bc00f`（381）release success；`d9bcd27` release `50574578609` **in_progress**、`ecadc15` release `50574956784` **pending**（新 release 排队/上传中）→ 下轮核终态。
- **计数**：当前 **1566**；379 `checks`+1、380 `lsp`+1、381 `test_cmd`+1、384 `cli`+2、385 `cli`+2、386 `cli`+1 → **下一门预期 1574**（R7 +2 未收口，预计 ~1576）；`cli` **41**、`lsp` 7、`dap` 102、`fmt` 7、`checks` 372/1 ignored、`test_cmd` 25；诊断码 101（R7 可能新增）；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（386=244/280；计数 1574；本轮 386 说明）；保持 ~42 KB。
- 下一步（387）：核 R7 收口/门与 dev-latest；继续发现型修复/待修项；修完即删。
