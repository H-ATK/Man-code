# 待修专项第 426 轮：`stepOut` 返回地址已有用户断点的显式守护 + callee→caller 返回地址场景端到端（`dap` 106→107）（2026-12-20）

> 修复 AI 新窗口（423–462）第 4 轮；项目 **284/320**；goal 轮次头 4/40。
> 来源：待修 §3.2「DAP 长期剩余」最后一条可独立子项「`stepOut` 返回地址已有用户断点显式守护未加（行为 347 已验证）」。
> 范围：`crates/lanc/src/dap.rs`（+17/−?）、`crates/lanc/tests/dap.rs`（+1 端到端 +139、R347 注释更正；`dap` 106→107）；提交 `b1ae4b0`（基于 `ba1136e`，R11 WIP 未触碰）。

## 1. 核查：R347 探针实际覆盖了什么

R347 `dap_step_out_to_return_addr_with_user_breakpoint_stops_once`：停在 `main` 的调用行 `let _ = touch(a)` 做 `stepOut`。
此时当前帧是 `main` → `step_out_target` = 离开 `main`（返回地址在 CRT）→ **不设临时断点**；程序继续运行时命中**下一行**用户断点（line 11，`reason=breakpoint`）只停一次，continue 退出 3。
→ 它验证的是「`stepOut` 离开 main 途中遇到下一行用户断点只停一次」，**并未覆盖**「callee 内 `stepOut` 回调用者、返回地址处有用户断点」的场景（注释原称「返回地址=下一行起点」不准确）。

## 2. 修（`dap.rs`：两处 `ResumeMode::StepOut` 补 `!breakpoints.contains_key(&ret)` 守护）

- 与 `Next`（两处）、`entry` 已有守护一致：返回地址若**已有用户断点**，不再装临时断点（用户断点自己会停住）；
- 否则若 `ret` 字节已是 `0xCC`，`make_temp(ret)` 会报「临时断点与已有断点重叠」→ `resume` Err → `调试器错误：…` + `terminated`（无 stopped）；
- **如实说明**：当前 `-O0` codegen 下调用返回地址落在**调用行内**（call 后的收尾指令，行表映射回调用行），与用户断点（行首地址）不重合 → 该 Err 在 O0 下不易触发；本守护是**防御性一致性**（与 `next`/`entry` 对齐；`-O`/未来 codegen 若让返回地址落在新行行首时不至于报错+终止）。**旧代码同样通过新端到端**（1.45s）——本轮不声称「旧代码 FAILED」，行为无差异。

## 3. 新端到端（`dap` 106→**107**）：`dap_step_out_from_callee_with_user_breakpoints_at_call_and_next_line`

- 程序：`touch(x) { return x + 1 }`；`main`: `let a = 5; let _ = touch(a); let b = 3; return b`；断点先下在**调用行**与**下一行**（不自带 callee 断点，否则先停调用行）；
- 流程：停调用行（breakpoint）→ `stepIn` 进 callee（`fn` 行或 `return` 行——既有 stepIn 语义）→ `stepOut`：临时断点命中返回地址（在调用行内）→ **只在调用行停一次**（`reason=step`/`breakpoint`）→ `continue`：停在**下一行**用户断点一次（`reason=breakpoint`）→ 再 `continue` → `exitCode=3`；
- 断言：不出现「临时断点与已有断点重叠」/`terminated` 早退；不同址双停；停在正确行；退出码 3；`wait_exit` 回收。
- R347 测试注释按实际行为更正（说明其覆盖 main 级、指向 426 的 callee 场景）。

## 4. 验证（快照 `C:\tmp\man-origin-426` = `ba1136e` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码（无守护）**：新端到端通过（1.45s）——行为本就正确；守护为防御性。
- 新代码：新端到端 PASS（6.03s）；R347 PASS（1.82s）；全量 `dap` **106→107（28.77s）**；`cli` 61/61（15.42s）；`bin` 64/64；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `b1ae4b0`（`dap.rs` +17、`tests/dap.rs` +139；仅 own 2 文件；base=`ba1136e`）。

## 5. 待修清单同步

§3.2「DAP 长期剩余」：删已修子项「`stepOut` 返回地址已有用户断点显式守护未加（行为 347 已验证）」；标题改为「主体已实现：…/输出转发/stepIn-pause 竞态/stepOut 返回地址用户断点守护，`dap` 107 测试；**以下均属 GAP-24/GL-11 主线范围**」——余项：CFI/内联帧、跨平台/裸机、行表回跳、`-O2` 尾调、词法块边界（均主线/不可独立验证）。
→ **§3.2 可独立修项耗尽**（临时目录卫生余项为非 Win/Linux 平台与既有语义；其余条目均主线/外部/不做）→ 后续轮次：**待命/巡检主线 R11+ 进展与 release/CI，出现新待修/真 bug/回归即动手**（用户 2026-12-20 指示）。

## 6. 主线 / 发布 / 计数（14:22）

- **主线**：**R10 已落+收口**（门 1615/最终 1618；P-67；BI 32；诊断码 102）；**R11 WIP 进行中**（conformance/fuzz_h2/scripts/conformance-report/fuzz-long/`gap-25-qemu-five-levels-random-seeds`/`mainline-40-rounds`/`KNOWN_PITFALLS`/21 等；**未触碰**；无锁）。
- **发布**：`f89e8a9`（423 测试清理）**success**（06:18:15）→ dev-latest 一致于 `f89e8a9`（`06:18:09Z`）；`604a97b`（424）in_progress（06:18:21 起，>4min）；`ba8068c`（425）pending；`b1ae4b0`（426）待触发 → 下轮核（连续推送下 `ba8068c`/`b1ae4b0` 可能被后续取代）。
- **计数**：当前 **1618**（R10 收口口径）；423 +2、424 +1、425 +1、426 +1 → **下一门预期 1623**；`dap` **107**、`checks` **383（1 ignored；384 总）**、`cli` 61、`bin` 64、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、`lsp` 8、`fmt` 7；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：426=284/320；保持 ~40 KB。
