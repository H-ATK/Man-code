# 待修专项第 293 轮：DAP `stepOut` 返回地址（PE 展开）+ `stepOut` 运行中 `pause`（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 293 轮 = 项目 **151/160**（续期窗口 21/30）。
> 来源：DAP 剩余“`stepOut`/`stepIn` 运行中与多线程 pause 边角”（292 遗留）；`stepOut` 此前**无任何测试**且实测失效。
> 范围：`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`（+2 测试）、本证据、待修清单；不改编译器/其它 crate（R28 WIP 未触碰）。

## 1. 发现并修复的缺陷：`stepOut` 失效（断点停在 inner → 直接跑完程序）

- **现象**（手工 DAP 驱动 `C:\tmp\dbg293`）：bp 停在 `inner` 的 `let y = x + 1i64` 后发 `stepOut` → 应答成功，随后 **`exited exitCode=11` + `terminated`**（没有停在 `outer` 调用行）。
- **根因**：`return_address(ctx)` 旧实现：`if ctx.rbp != 0 { read_u64(ctx.rbp + 8) } else { read_u64(ctx.rsp) }`。Man 函数是 **RSP 帧**（无帧指针）；`RBP` 里是调用者/CRT 的值（非 0）→ 读 `[RBP+8]` 得到**错误地址** → `stepOut` 的临时断点永远不会命中 → 程序一路跑完。
- **修复**：
  - `return_address` 改用 292 轮的 **PE `.pdata` 展开**：`unwind_step(ctx.rip, ctx.rsp, ctx.rbp)` 的返回地址；失败时兜底 `[RSP]`（叶子/无 `.pdata`）。
  - 新增 `step_out_target`：返回地址必须落在 **Man 函数**内（`function_at(ret-1)` 有值）才设临时断点；**顶层 `main`（返回 CRT）→ `None`**。
  - `ResumeMode::StepOut` 两个分支（断点停点 / 非断点停点）：先 `set_tf(tid, false)`（避免残留 TF 单步进 CRT/未知区）；有目标 → 临时断点到返回地址；无目标（顶层 main）→ **直接跑到退出**（不再用 TF 单步停在未知地址）。
  - `stop_addr` 分支的 StepOut 此前也统一带着 TF（同 291 的 `next`-在-call 问题）→ 一并关掉；命中临时断点后 `on_breakpoint` 临时断点分支按 `step` 停（行=调用者调用行），`stackTrace` 顶帧=调用者。

## 2. 测试（`dap` 59→**61**）

1. `dap_step_out_returns_to_caller`：`inner ← outer（含 `Pair` 取址 → **RBP 帧**）← main`：
   - bp 在 inner `let y = x + 1i64` → `stepOut`：`reason=step`、`line`=outer 调用行（`let r = inner(b)`）；`stackTrace` 2 帧（`l.outer`/`main`）；`evaluate a`=5；
   - 再 `stepOut`（outer 是 RBP 帧 → 验证 SET_FPREG 展开用于 stepOut）：`reason=step`、`line`=main 调用行（`let out = outer(v)`）；`stackTrace` 1 帧（`main`）；`evaluate v`=5；
   - `continue` → exitCode=11。
2. `dap_pause_during_step_out_stops_in_callee`：main bp 在 `let r = slow()`（`slow` 永续 `while i >= 0i64 { i = i + 1i64 }`）：
   - 顶层 main 的 `stepOut` → 无 Man 调用者 → 直接跑（无临时断点）；
   - 250ms 后 `pause` → `reason=pause`、`line`=slow 循环行 7/8；`stackTrace` 2 帧（`l.slow` ← `main`，main 行=调用行）；`evaluate i` 成功；`terminate`。
- 全量 `cargo test -p lanc --test dap` → **61 passed; 0 failed; 20.46s**（旧 59 无回归）。

## 3. 验证

- 快照 `C:\tmp\man-origin-293` = `git archive HEAD`@`04df285`（含 R27 代码）+ 本轮 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R28 WIP。
- `cargo test -p lanc --test dap` → 61/61；`cargo clippy -p lanc --tests -- -D warnings` → 0；`cargo fmt --all --check` → 0（快照 fmt 后回拷）。
- 修复前手工驱动：`stepOut` → `exited exitCode=11`；修复后回归测试停在调用行。
- **计数**：R27 门 **1449**；本轮 +2 → **1451 预期**（待 R28 门确认）；`dap` **61**、bin 62、`test_cmd` 20/20。

## 4. 边界（诚实）

- 顶层 `main` 的 `stepOut` 语义 = 跑到程序退出（exited/terminated）；不再在 CRT/未知地址停住。
- `next` 仍不支持 `jmp`/尾调跳过（`call_return` 只识别 `call`）；`stepOut` 同样依赖返回地址，对优化尾调不保证。
- 未单测：`stepIn` 进入长调用期间 `pause`（291 的 `next` 跨调用 pause 已覆盖同类临时断点路径）；多线程目标（仅单线程）；`stepOut` 自 `pause` 停点且被调函数有限长（回归里是永续循环 + terminate）。
- 仍没做（DAP）：DWARF CFI/内联帧、跨平台/裸机、行表回跳（273）、`jmp`/尾调、词法块单行边界、`stepIn` 长调用/多线程 pause 边角、运行中其它请求排队/永不停止时 terminate 需等停止。
