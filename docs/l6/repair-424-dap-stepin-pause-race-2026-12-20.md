# 待修专项第 424 轮：`stepIn` 进入长调用期间 `pause` 的竞态（旧 continue 后假停 `reason=pause`；`dap` 105→106）（2026-12-20）

> 修复 AI 新窗口（423–462）第 2 轮；项目 **282/320**；goal 轮次头 2/40。
> 来源：待修 §3.2「DAP 长期剩余」子项「`stepIn` 进入长调用期间 `pause` 竞态未单测」（R298 备注）——一写端到端即复现真 bug。
> 范围：`crates/lanc/src/dap.rs`（+54/−?）、`crates/lanc/tests/dap.rs`（+1 端到端 +146）；提交 `604a97b`（基于 `5a30904`，R11 WIP 未触碰）。

## 1. 复现（旧代码 3/3 失败，真 bug）

程序：`fn slow(n) { let mut i=0; while i<n { i=i+1 }; return i }`；`main`: `let r = slow(200000000i64); let z = r & 255; return z`；断点在调用行与 `let z` 行。
流程：停在调用行 → 发 `stepIn` → **紧接着**发 `pause`（不等 stopped）。
旧代码结果：第一次停 `reason=step`（stepIn 停进 callee `fn` 行 5）；随后 `continue` → **又停 `reason=pause` 于 line 5**（不是 `let z` 行的真实断点）。3/3 稳定复现。

## 2. 根因

`pause` 处理 = `DebugBreakProcess` → 调试器注入线程的断点事件（`EXCEPTION_BREAKPOINT`，非我们设的地址）。
`stepIn` 的单步陷阱（`EXCEPTION_SINGLE_STEP`）与 `DebugBreak` 断点事件**竞争**：单步先到 → `on_single_step` 报 `Stopped(step)`，但 `DebugBreak` 事件已注入、稍后才到；下一次 `continue` 时 `wait_loop` 收到它 → `on_breakpoint` 在「不是我们设的断点」分支把它当成**新的 pause 停住**（`reason=pause`，line 5）。
同理任何「非 pause 停点（用户断点/单步/temp 断点/异常/退出）抢在迟到的 DebugBreak 事件之前」都会留下这个迟到事件。

## 3. 修（`dap.rs`：`pause_pending` / `stale_pause` 计数）

- `Debugger` 新增 `pause_pending: u32`（已注入 `DebugBreakProcess`、事件未消费的个数）与 `stale_pause: u32`（对应停点已由别的路径报告、收到即吞掉的过期 DebugBreak 事件数）；
- `drain_pending_requests`：注入 `DebugBreak` 时 `pause_pending += 1`（`asked` 保证一次 drain 只注入一次）；
- 非 pause 停点在返回前调 `mark_stale_pause()`（`stale_pause += pause_pending; pause_pending = 0`）：temp 断点停（step/entry）、用户断点停、单步停、单步落在已有用户断点、异常停；
- `on_breakpoint` 外部断点分支：`stale_pause > 0` → 吞掉（`return Ok(None)` → `wait_loop` 继续运行、不报 pause）；否则是本次 pause 的停点 → `pause_pending` 减一，若还有多个（连发 pause 注入多次）余下记过时；
- `Exited` / `kill` / `detach`：清零两计数（不会再有事件）；
- 头注补第 424 轮说明、把 R298 备注「`stepIn` 进入长调用期间 pause …未单测」改为已端到端（多线程目标仍未单测）。

## 4. 新端到端（`dap` 105→**106**）：`dap_pause_during_step_in_into_long_call_then_continue`

- 停在调用行 → `stepIn` + 紧接 `pause`（不等 stopped）：两者都应答（`stepIn` 应答 + `pause` 应答均在 stopped 前）；停点 `reason` 为 `pause` 或 `step` 均可（竞态两种顺序都合法），但必须在 callee 内（`fn` 行 / 首行 / `while` 行 / 循环体行——`stepIn` 停 `fn` 行是既有语义，与 `dap_step_in_enters_callee_then_step_out_and_exit` 一致）；
- `continue`：必须停在 `let z` 行的真实断点（`reason=breakpoint`），**不得假停 `reason=pause`**（旧代码在此失败）；随后 terminate。

## 5. 验证（快照 `C:\tmp\man-origin-424` = `5a30904` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`continue` 后停 `reason=pause` line 5（3.86s，3/3 复现）→ 新代码 PASS（连续 3 次稳定：2.98s / 2.55s / 4.53s）。
- 全量 `dap` **105→106（26.02s）**（含 pause→next/stepOut、disconnect keep、异常、entry 等既有回归）；`cli` 61/61（5.79s）；`bin` 64/64；fmt/clippy 0；`musl` 跨 target check 0；清测试目录/日志。
- 落盘 `604a97b`（`dap.rs` +54、`tests/dap.rs` +146；仅 own 2 文件；base=`5a30904`）。

## 6. 待修清单同步

§3.2「DAP 长期剩余」：删掉已修子项「`stepIn` 进入长调用期间 `pause` 竞态未单测」；标题计数 `dap` 103→**106**。仍余：CFI/内联帧、跨平台/裸机、行表回跳、`-O2` 尾调、词法块边界、`stepOut` 返回地址已有用户断点显式守护（行为 347 已验证）。

## 7. 主线 / 发布 / 计数（14:07）

- **主线**：**R10 已落+收口**（`f43fc14`+`9b99434`；门 1615/最终 1618；P-67；BI 32；诊断码 102；R1–R10 完成，下一轮 **R11/40**）；**R11 WIP 进行中**（`conformance.rs`/`fuzz_h2.rs`/`scripts/conformance-report.ps1`/`fuzz-long.ps1`/`conformance-report.json`/新 `gap-25-qemu-five-levels-random-seeds-2026-12-20.md`/`mainline-40-rounds`/`KNOWN_PITFALLS`/21 等；**未触碰**；无锁）。
- **发布**：`9b99434`（R10 收口）**success**（06:06:16）→ **dev-latest 一致于 `9b99434`**（`06:06:11Z`：SHA256SUMS 06:06:11、win 06:06:07、linux 06:01:56）；`f89e8a9`（423 测试清理）in_progress（06:06:23 起）；`773de63` cancelled（连续推送取代）；`604a97b`（424）待触发 → 下轮核。
- **计数**：当前 **1618**（R10 收口口径）；423 +2、424 +1 → **下一门预期 1621**；`dap` **106**、`cli` 61、`bin` 64、`checks` 382/1 ignored、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、`lsp` 8、`fmt` 7；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：424=282/320；保持 ~40 KB。
