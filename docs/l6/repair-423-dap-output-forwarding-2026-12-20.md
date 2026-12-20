# 待修专项第 423 轮：DAP 调试目标 stdout/stderr 转发 `output` 事件（`dap` 103→105）（2026-12-20）

> 修复 AI 新窗口（423–462）第 1 轮；项目 **281/320**；goal 轮次头 1/40。
> 来源：待修 §3.2「DAP 长期剩余」中**可独立验证**子项（旧 `dap.rs` 头注「明确没做：调试目标 stdout/stderr 被丢弃（不转发 `output` 事件）」）。
> 范围：`crates/lanc/src/dap.rs`（+115/−?）、`crates/lanc/src/cli.rs`（+1 行 `dap --help`）、`crates/lanc/tests/dap.rs`（+2 端到端 & `Dap::drop` 日志清理，+215）；提交 `773de63` + `f89e8a9`（基于 `5b85d68`，R11 WIP 未触碰）。

## 1. 旧行为（真缺口）

`Debugger::new` 旧：

```rust
cmd.stdout(std::process::Stdio::null());
cmd.stderr(std::process::Stdio::null());
```

→ 调试目标 `print(...)` 全被丢弃：DAP 会话里看不到程序输出（`dap.rs` 头注列为已知边界）。不能直接继承协议管道（程序输出会写进父 stdout，破坏 `Content-Length` 帧，表现为会话中途 Disconnected）。

## 2. 修（临时日志 + 停点/退出按行增量转发）

- **重定向**：调试目标 stdout/stderr → `%TEMP%\lanc-dap-<adapter-pid>.{stdout,stderr}.log`（`File::create` + `Stdio::from`）；仍**不继承 DAP 协议管道**；
- **转发**：`Adapter::resume` 在 `Stopped` 前调用 `drain_debuggee_output(out, false)`（只送完整行，不把多字节字符/半行截断）；`Exited` 前调用 `drain_debuggee_output(out, true)`（含未换行尾巴 flush），**output 事件先于 `stopped` / `exited` / `terminated`**；事件体 `{"category":"stdout"|"stderr","output":"..."}`；
- **增量**：`Debugger::take_new_output(flush)` 按文件偏移读新增字节（`out_off`/`err_off`），跨停点不丢不重；
- **顺序**：同一流内严格保序；两流分文件、跨流在停点合并时 stdout 先（无法还原逐字节交错——已写入头注/`明确没做`）；
- **非实时流式**：目标持续运行且无停点期间不推送（只在停点/退出送达；已写入头注、`明确没做`、`dap --help`）；
- **清理**：正常会话 `Adapter::drop` 删两日志（重试 ~2s）；`disconnect keepDebuggee` 时日志留给目标继续写（`Adapter::drop` early return，不清）；崩溃/被强杀遗留由 **403 清扫**兜底——`sweep_dead_dap_dirs` 扩展识别 `lanc-dap-<pid>.stdout.log`/`.stderr.log` 文件（死 PID 才删）；测试 `Dap::drop` 也清（测试强杀 `lanc dap` 时 Adapter::drop 不跑）。
- `dap --help` 补一句「调试目标 stdout/stderr：在停点/退出时以 `output` 事件转发（category=stdout/stderr；不实时流式；不继承 DAP 协议管道）」。

## 3. 新增端到端（`dap` 103→**105**）

- `dap_forwards_program_stdout_as_output_events`：程序 `print("out-1 @{1}\n")`/`print("out-2 @{2}\n")` → `output` 事件 `category="stdout"`、含 `out-1 1\r\n` 与 `out-2 2\r\n`（Windows CRT 文本模式把 `\n` 写为 `\r\n`）、**先于 `exited`**、不含 `Content-Length`（不污染协议帧）。旧代码：0 个 output → FAILED（3.80s）。
- `dap_output_arrives_before_stop_and_before_exit`：断点下在 `print("after @{2}\n")` 行 → 停点前已打印的 `before 1\r\n` 在 `stopped` 前送达、`after 2` 不提前；`continue` 后 `after 2\r\n` 在 `exited` 前送达、`before 1` 不重复。旧代码：`before` 为空 → FAILED（4.41s）。
- 既有 `disconnect keepDebuggee` 等 4 项回归通过；`Dap::drop` 清日志后两测试跑完 TEMP 0 个 `lanc-dap-*.log`。

## 4. 验证（快照 `C:\tmp\man-origin-423` = `5b85d68` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧无 output 事件（3.80s）/ 旧 before 为空（4.41s）→ 新代码 PASS。
- 全量 `dap` **103→105（27.04s）**；全量 `cli` 61/61（8.11s）；`bin` 64/64；fmt/clippy 0；`musl` 跨目标 check 0；清日志/测试目录。
- 清扫实测：手造死 PID `lanc-dap-4294967000/` + `.stdout.log` + `.stderr.log` → 跑一次 `lanc dap`（stdin EOF）→ 三者全删（`lanc dap` exit 0）。
- 落盘 `773de63`（`dap.rs` +115、`cli.rs` +1、`tests/dap.rs` +215）+ `f89e8a9`（`Dap::drop` 日志清理 +9）；仅 own 3 文件；base=`5b85d68`。

## 5. 待修清单同步

§3.2「DAP 长期剩余」中删除已修子项「调试目标 stdout/stderr 不转发 `output`」；其余余项保留（CFI/内联帧、跨平台/裸机、行表回跳、`-O2` 尾调、词法块边界、`stepIn` 长调用 `pause` 竞态单测、`stepOut` 返回地址已有用户断点守护）。下一可独立项：`stepIn` 长调用期间 `pause` 竞态单测、`stepOut` 返回地址已有用户断点守护、临时目录「长期不再跑命令的残留」跨命令清扫。

## 6. 主线 / 发布 / 计数（14:00）

- **主线**：**R10 已落+收口**（`f43fc14`+`9b99434`；门 1615/0/6/132 行/591.3s/门后孤儿 0；最终 1618；P-67；BI 32；诊断码 102；R1–R10 完成，下一轮 **R11/40**）；**R11 WIP 进行中**（`crates/lanc/tests/conformance.rs`、`fuzz_h2.rs`、`scripts/conformance-report.ps1`、`fuzz-long.ps1`、`docs/l9.5/conformance-report.json`、新 `gap-25-qemu-five-levels-random-seeds-2026-12-20.md`、`mainline-40-rounds`/`KNOWN_PITFALLS`/21 等；**未触碰**；无锁）。
- **发布**：`ea52847`（420）**success**（05:55:53）→ **dev-latest 一致于 `ea52847`**（`05:55:46Z`：SHA256SUMS 05:55:45、win 05:55:41、linux 05:50:46）；`9b99434`（R10 收口）in_progress（05:55:59 起）；`773de63`（423）pending（06:00:24 起）→ 下轮核。
- **计数**：当前 **1618**（R10 收口口径）；423 新增 2（`dap` 103→105）→ **下一门预期 1620**；`dap` **105**、`cli` 61、`bin` 64、`checks` 382/1 ignored、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、`lsp` 8、`fmt` 7；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：新窗口状态块（423=281/320；窗口 423–462；goal 1/40）；保持 ~40 KB。
