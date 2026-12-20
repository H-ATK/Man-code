# 待修专项第 431 轮：`dap_pause_during_step_in_into_long_call_then_continue` 门满载偶发停错行 —— 按合法竞态硬化断言（无新测试，`dap` 107 不变）（2026-12-20）

> 修复 AI 新窗口（423–462）第 9 轮；项目 **289/320**；goal 轮次头 9/40。
> 来源：**主线在待修清单新增的条目**（R11 门尝试 2/4 失败；`规划清单/Man语言-待修清单.md` §3.2 第 2 条）：
> 「DAP `stepIn`+`pause` 门满载偶发停错行（修复 AI 424/426 竞态收口）——期望 stopped 在 `slow` 5/6/7/8 或 while 行，实际停在调用行 13（`reason=pause`；`dap.rs:15990`），或方向 2 期望 breakpoint 得 `reason=pause`（`dap.rs:16000`）；单跑通过。」
> 修复 AI 424 引入的测试在满载下对**合法竞态**断言过严 → 本轮按合法结果集硬化断言，并保留对旧 424 bug 的抓取力。
> 范围：`crates/lanc/tests/dap.rs`（仅改 1 个测试体；无产品代码变更、无新测试 → 计数不变 `dap` 107）；**删除**主线登记的该待修条目（已修并验证）。提交：见 `git log`（本证据随 dap 测试提交之后的 docs 提交）。

## 1. 根因（测试断言过严，非产品行为错误）

`dap_pause_during_step_in_into_long_call_then_continue`（424 写）在 `stepIn` 后**紧接** `pause`；满载时调度顺序不同：
- **合法竞态 1**：`pause` 的 `DebugBreak` 事件先到、而目标还在**调用行**（stepIn 尚未执行 `call`）→ 停点为 `reason=pause`、行=调用行 13（旧断言只接受 callee 5/6/7/8/while → FAIL「停点应在 slow 调用内」）。
- **合法竞态 2**：`pause` 打断「越过调用行用户断点」的单步窗口时，424 的暂停分支按既有设计补回调用行 0xCC（注释「宁可多停一次断点，也不丢断点」）→ 下一次 `continue` 先在**调用行**再停一次 `reason=breakpoint`，再 continue 才到 `after_line` 断点。旧测试只做**一次** continue 就要求 `after_line` → 失败（主线日志的「方向 2 期望 breakpoint 得 reason=pause」即此类满载时序下的中间停点/假停组合）。
- 单跑（1.97s）通过、门满载偶发 → 与我们 40 次并行实例（空载）未复现一致（空载时 pause 几乎总落在 callee/循环里）。

## 2. 修（`tests/dap.rs` 测试体按合法结果集硬化；F2P 保留）

- **首停**：接受 `slow` 内任意行（`fn` 5 / 首行 6 / `while` 7 / 循环体 8）**或** 调用行 13 且 `reason=pause`（pause 在进入 callee 前被处理）；`reason` 仍须 pause/step；
- **后续**：循环最多 4 次 `continue`：
  - 唯一合法中间停点 = **调用行** 13 的 `reason=breakpoint`（补回 0xCC 再命中，既有设计）；
  - **任何 `reason=pause` 的再停立即判失败**——那正是 424 修的旧 bug（迟到 DebugBreak 被误当新 pause；旧代码 continue 后在 callee `fn` 行假停 `reason=pause`）；
  - 必须在 4 次内到达 `after_line` 断点（`reason=breakpoint`）；提前 `exited` 判失败；轨迹写入失败消息；
- **收尾**：从 `after_line` 断点再 `continue` → `exited` `exitCode=0`（`200000000 & 255 == 0`；原测试未断言退出码）；随后 `terminate`；
- 失败消息带**轨迹**（每步 stopped JSON），方便下次门满载时直接定位。

## 3. 验证（快照 `C:\tmp\man-origin-431` = `c998360` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码 F2P 保留**：把 `dap.rs` 换回**第 424 轮前**版本（`5a30904:crates/lanc/src/dap.rs`）→ 硬化后的测试 **FAILED**：首停 `reason=step` line 5，continue 后 `reason=pause` line 5 → 命中「continue 后不得再出现 reason=pause（迟到 DebugBreak 被误当新 pause = 旧 424 bug）」（2.52s）→ 新代码 PASS。
- **稳定性**：测试二进制 10 个并行实例 × 2 轮 = **20/20 通过**（空载）；单跑 PASS（3.02s）。
- 全量 `dap` **107/107（29.53s）**；`cli` 64/64（21.94s）；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 说明：未能在空载下复现主线满载时的具体时序；本轮按「合法竞态集合 + 旧 bug 必失败」硬化，**如实**标注该限制（如主线门再触发，失败消息将带完整轨迹）。

## 4. 待修清单同步（按锁协议；主线该条为未提交 WIP，我修完后删除）

- 删除主线新增条目「DAP `stepIn`+`pause` 门满载偶发停错行（修复 AI 424/426 竞态收口；主线 R11 门尝试 2/4 失败）」——已修并验证（F2P+20/20 压力+全量 dap）；
- 该行是主线**未提交** WIP；删除后待修清单与 HEAD（`c998360`）相比只剩修复 AI 的 430/431 状态块更新（主线其它 WIP 文件未触碰）；
- §3.2 可独立修项再次归零（DAP 余项=主线 GAP-24；临时目录余项=非 Win/Linux 平台/既有语义；其余=外部/主线/不做）。

## 5. 主线 / 发布 / 计数（14:44）

- **主线**：**R10 已落+收口**（门 1615/最终 1618；P-67；BI 32；诊断码 102）；**R11 WIP 进行中**：主线门尝试 2/4 被本偶发测试拖累（已由本轮修复）；WIP：conformance/fuzz_h2/scripts/*/`gap-25-qemu-five-levels-random-seeds`/`mainline-40-rounds`/`KNOWN_PITFALLS`/21/待修清单（未触碰；无锁；cargo×2 在跑）；**R11 收口后需复核新计数/诊断码**。
- **发布**：**`b1ae4b0`（426）success**（06:43:15）→ **dev-latest 一致于 `b1ae4b0`**（`06:43:09Z`：SHA256SUMS 06:43:09、win 06:43:05、linux 06:38:25）；`c998360`（430）in_progress（06:43:23 起）；`ae2649b`/`ec60c7d` cancelled（连续推送取代）→ 下轮核（431 的 dap 测试提交待触发）。
- **计数**：当前 **1618**（R10 收口口径）；423 +2、424 +1、425 +1、426 +1、428 +3、429 +2、430 +2 → **下一门预期 1630**；`bin` **68**、`cli` **64**、`dap` **107**、`checks` 383（1 ignored；384 总）、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、`lsp` 8、`fmt` 7；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
