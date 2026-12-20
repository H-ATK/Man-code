# 待修专项第 388 轮：`lanc audit unsafe` 拒收未知选项（旧把 `-…` 当文件名/多给输入）（`cli` 43→44）（2026-12-20）

> 修复 AI 新窗口（383–422）第 6 轮；项目 **246/280**；goal 轮次头 5/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+25/−6）、`crates/lanc/tests/cli.rs`（+1 端到端，+64）；提交 `96f4ae2`（基于 `7dcbee7`）。

## 1. 真 bug ⑩：`audit unsafe` 的未知选项被当文件名
旧实测：
- `audit unsafe --bogus` → 「错误：读不到 `--bogus`：系统找不到指定的文件。」（把选项当输入文件）；
- `audit unsafe --bogus d.man` → 「错误：`lanc audit unsafe` 只接受一个输入文件（多给了 `d.man`）」；
- `audit unsafe d.man --bogus` → 「错误：`lanc audit unsafe` 只接受一个输入文件（多给了 `--bogus`）」；
- `audit unsafe -x d.man` 同（与 385 单文件编译选项同类；373 只加了多输入检查、未校验 `-…`）。
**修**（`run_audit`）：遍历 `args[1..]`——`-…` → 「错误：`lanc audit unsafe` 不认识选项 `{a}`（`lanc audit --help` 看用法）」exit 2；否则首个非选项为文件、第二个 → 「只接受一个输入文件（多给了 `{a}`；已有 `{prev}`）」exit 2；无文件 → 用法 exit 2；`--help`/`-h` 仍由 `subcommand_help` 拦截（exit 0 用法）。

## 2. 新增端到端（`cli` 43→**44**）
`lanc_audit_unsafe_rejects_unknown_options`：
- 4 组（`--bogus` 单独 / `--bogus d.man` / `d.man --bogus` / `-x d.man`）→ **exit 2** + 点名「`lanc audit unsafe` 不认识选项」+ 不出现「读不到」+ 不输出审计；
- 多输入 `d.man e.man` → 保留 373 行为：exit 2 +「只接受一个输入文件」+「已有 `d.man`」；
- 单文件 → exit 0 +「unsafe 审计：d.man」；`audit unsafe --help` → exit 0 +「用法：lanc audit unsafe」。

## 3. 验证（快照 `C:\tmp\man-origin-388` = `7dcbee7` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`audit unsafe --bogus` 旧报「读不到 `--bogus`」（1.42s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **43→44（6.59s）**；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `96f4ae2`（`main.rs` +25/−6、`tests/cli.rs` +64；仅 own 2 文件；base=`7dcbee7`）。

## 4. 主线 / 发布 / 计数（11:28）

- **主线**：R4/R5/R6/R7 已落/收口（R7 `f7d416c`+`0cbbe15`；门尝试 2 **1572/0/6/129 行/549.2s**；最终 **1577**；**诊断码 102**：`E-*` 99 + `W-*` 3，R7 新增 `E-UNINIT-USE`）；无新 R8 WIP（工作树干净）。
- **dev-latest 一致**（`03:27:56Z`；`SHA256SUMS` 03:27:56、win 03:27:53、linux 03:23:13）= **`d9bcd27`（384 修复）release `50574578609` completed `success`**（03:28:02）；`7eec093`（387）release `50575485184` **in_progress**；`96f4ae2`（388）release `50575738810` **pending**；`0cbbe15`/`97f0853`/`ecadc15` cancelled → 下轮核终态。
- **计数**：当前 **1577**（R7 最终）；387 `cli` +2、388 `cli` +1 → **下一门预期 1580**；`cli` **44**、`lsp` 7、`dap` 102、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（388=246/280；计数 1580；本轮 388 说明）；保持 ~42 KB。
- 下一步（389）：核 dev-latest（`7eec093`/`96f4ae2` release）终态与 R7 后主线动向；继续发现型修复/待修项；修完即删。
