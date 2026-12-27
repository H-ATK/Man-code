# task-127：R-03 修复验收 + fresh `contract-all` **0 fail / 0 warn / 5 info**（供 O4；旧 0/1/5 = R-03 前）— 2026-12-27 19:4x

> 角色：verify-release（task-127）。范围：R-03 验证 + fresh contract-all 证据归档；**不关闭 GL-07**、不宣 Gate-L/1.0、不代签、不预判 v57；无付费（公开仓/本地）；**B10 非 B9**（B9 clean 36/40 不变；IR-83 OPEN；A57/R14 见 task-133 另行）。
> **结论**：①R-03 修复（B10-R13 `d145d184` / task-125）**verify 通过**：`lanc --help` 含 `termcheck`；`lanc termcheck --help` exit 0（不执行探针）；`lanc termcheck --bogus` exit 2；`contract-cli -CheckOnly` **0 fail/0 warn/1 info PASS**；②**fresh `contract-all -CheckOnly` = `fail=0 warn=0 info=5 -> PASS`（rc0；9s）**，已产出并归档，**供 O4**；旧 `gl-07-contract-all-2026-12-27.*` 确认为 R-03 前 0/1/5（warn=`shipped_not_in_help_termcheck`），未改写旧档。

## 1. R-03 行为验证（当前树构建 `target/debug/lanc.exe`；19:41 构建）

| 检查 | 结果 |
|---|---|
| `lanc --help` | 含 `lanc termcheck —— 终端能力探针（…只读；详见 lanc termcheck --help）` |
| `lanc termcheck --help` | **exit 0**；用法 3 行（不执行探针） |
| `lanc termcheck --bogus` | **exit 2**；错误 `termcheck 不接受参数 --bogus（只有 --help）` |
| `contract-cli -CheckOnly` | **0 fail / 0 warn / 1 info → PASS**；`dispatched=15`、`doc 8.1=15`、`help long flags=34`；仅 INFO `subcommand_help_table_gaps: test` |
| `contract-all -CheckOnly` | **fail=0 warn=0 info=5 → PASS**（rc0；diagnostics 102 codes/28 extras/0 missing；attrs/keywords/cli PASS） |

## 2. fresh contract-all 0/0/5（供 O4）

- 运行：2026-12-27 19:41:16–19:41:25 (+08:00)；工作树 HEAD **`34b7fc60`**（B10 R21/R22 状态；B10 非 B9；B10 活跃）；`target/debug/lanc.exe` mtime 19:41:21（B10 在 19:41:40 重建，构建后运行；clang 在 PATH）；`scripts/contract-all.ps1 -CheckOnly -OutDir <archive> -Label fresh-contract-all-2026-12-27`。
- 输出：`diagnostics: PASS (102 codes, 28 extras, 0 missing)`；`attrs: PASS`；`keywords: PASS`；`cli: PASS`；**`TOTAL: fail=0 warn=0 info=5 -> PASS`**；退出码 0。
- **5 INFO（非阻塞）**：`diagnostics/diag_extra_in_doc`；`attrs/planned_attr_in_doc_only`；`attrs/unsupported_dead_entries`；`attrs/special_cased_attr_in_unsupported`；`cli/subcommand_help_table_gaps`（现仅 `test`；`termcheck` 已补 entry）。
- **归档（O4 可链接）**：`Man大文件\task-127-r03-fresh-contract-all-2026-12-27\`
  - `fresh-contract-all-2026-12-27.json`（61,637 B，机器可读；`gitHead=34b7fc60`、`generated_at=2026-12-27T19:41:25.80+08:00`、`summary={fail:0,warn:0,info:5,ok:true}`）
  - `fresh-contract-all-2026-12-27.md`（5,455 B）
  - `contract-all-console.txt`、`contract-cli-console.txt`
- **旧档（R-03 前，保留不改）**：`docs/l9.5/gl-07-contract-all-2026-12-27.{md,json}`（head `b553ead0`；**0 fail/1 warn/5 info**；warn=`cli/shipped_not_in_help_termcheck`；`termcheck` 未进 `--help`）。fresh 已无该 warn。

## 3. 残余 / 边界（不写成已解决）

1. **GL-07 未关闭**：R-04 BI 单一源/生成化、证据复跑/审计、外部/独立复核、9 planned names 仍待；B6 0/3 可签核不变。
2. fresh 运行在 **B10 R21/R22 工作树**（HEAD `34b7fc60`；非 B9、非 clean/门证据）；B9 clean 36/40（D355）不变；**A57/B10-R14 另见 task-133**（不写成安全声明）。
3. 构建并发：`target/debug/lanc.exe` 在 19:41:21 运行、19:41:40 被 B10 重建；fresh 输出 cli/termcheck 一致；contract-cli 复跑 help flags=34。
4. 旧 `gl-07-contract-all-2026-12-27.*` 0/1/5 保留；task-124 CI run `52097317089`（`b8fed8d6`，R-03 前）为 contract-all 0 fail/1 warn/4 info PASS；R-03 后 CI 应为 0 warn（本次未重查 CI）。
5. 5 INFO 非阻塞（fail-only）；不发布/无付费；不宣称安全/门通过。
6. **docs-delivery task-131/O4**：可链接本报告 + archive `Man大文件\task-127-r03-fresh-contract-all-2026-12-27\`；旧档请标“R-03 前”。

## 4. 证据

- 本报告 + `verify-task-127-r03-fresh-contract-all-2026-12-27.json`；archive（见 §2；含 `SHA256SUMS`）。
- 关联：`docs/l9.5/gl-07-contract-all-2026-12-27.{md,json}`（旧 0/1/5）；`docs/l9.5/gl-07-r03-bi-ci-a57-b10-status-2026-12-27.md`；`docs/l9.5/b10-r13-r03-termcheck-help-2026-12-27.md`；`docs/l9.5/verify-task-124-contract-bi-ci-2026-12-27.*`（BI 进 CI）。
