# 待修专项第 302 轮：DAP `stepIn` 退化成 `next` 的 P0 修复 + `stepIn`/`disconnect` 端到端（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 302 轮 = 项目 **160/200**（窗口 3/40）。
> 来源：待修 §3.2 `lanc dap` 仍未做——写 `stepIn`/`disconnect` 端到端时发现 **`stepIn` 在常见调用行上退化为 `next`**（此前测试从未覆盖 `stepIn`/`disconnect`：`tests/dap.rs` 中 `"stepIn"` 0 次、`"disconnect"` 0 次）。
> 范围：`crates/lanc/src/dap.rs`（`StepState.step_in` + `on_single_step` 模式区分 + 文档头）、`crates/lanc/tests/dap.rs`（+2 端到端）；提交 `606a862`（基于 `f7f5034`；R32 GAP-25 WIP 未触碰）。

## 1. 问题（修复前实测复现）

- 程序：`SRC`（`add` 返回 `a+b`；`main`: `let x = add(1i64,2i64)` / `let y = x+3i64` / `return y`），断点设在调用行 `let x = add(1i64, 2i64)`。
- 发 `stepIn` 期望进入 `add`（line 6/7、2 帧 `l.add`←`main`）；**修复前实测停在 line 12（`let y = x + 3i64`，main）**——`stepIn` 退化成 `next`。
- 根因：`on_single_step` 的「越过调用」逻辑（`call_return` → 返回地址 `temp_break` + 关 TF）**不区分模式**：`next` 与 `stepIn` 都走它。断点行首若不是 `call`（`-O0` 下常见：先物化参数再 `call`），TF 单步走到 `call` 时命中该分支 → 设返回地址临时断点、关 TF → 停在下一行。只有断点恰好落在 `call` 指令（或行首即 `call`）时 `stepIn` 才偶然进入被调函数。
- 同时 `stepIn` 的首个端到端此前**完全缺失**；`disconnect` 也无测试。

## 2. 修复（`dap.rs`）

- `StepState` 增 `step_in: bool`：`StepIn`（断点分支与非断点分支）→ `true`；`Next`（4 处构造）→ `false`；`StepOut`/`Continue` 不设 StepState（不变）。
- `on_single_step`：`let step_in = self.step.as_ref().is_some_and(|s| s.step_in);`，**仅 `!step_in` 时**执行 `call_return` → 返回地址临时断点 + 关 TF；`stepIn` 保持 TF，让单步真正执行 `call` 并停进被调函数（`new_fn != from_fn` 触发 reason=step）。
- `next` 语义不变（仍越过调用）；`pause` 清理（298）已把 `StepState` 一并清空，兼容。
- 模块文档头补 302 说明。

## 3. 新增端到端（`crates/lanc/tests/dap.rs`，`dap` 65→**67**）

1. **`dap_step_in_enters_callee_then_step_out_and_exit`**（`stepIn` 首次覆盖）：
   - 断点 `let x = add(1i64, 2i64)` → `stepIn` → `reason=step`、停在 `add`（`fn add`/`return a + b` 行）、`stackTrace` **2 帧**（`l.add` + `main`，main 行=调用行）；
   - `stepOut` → `reason=step`、回 main 调用行、`stackTrace` **1 帧** `main`；
   - `continue` → `exited` `exitCode=6`（`1+2+3`）。
2. **`dap_disconnect_terminates_debuggee_and_exits`**（`disconnect` 首次覆盖）：
   - 会话 1：`disconnect {"terminateDebuggee":true}` → `success=true`、DAP 子进程 3s 内退出；
   - 会话 2：`disconnect {}`（默认 `terminateDebuggee=true`）→ 同上；
   - 两会话后测试目录可删（`exe` 不再被占用 ⇒ 调试目标确实被终止；若未终止则目录残留 → 断言失败）。

**验证**（快照 `C:\tmp\man-origin-302` = `f7f5034` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）：
- **修复前**：`dap_step_in_enters_callee_then_step_out_and_exit` FAILED——`stepIn 应停在 add（6/7）：{..."reason":"step",...,"line":12}`（退化实证）；
- **修复后**：`cargo test -p lanc --test dap` → **67 passed / 0 failed（9.26s）**（含 `next` 越过调用、`stepOut`、运行中 `pause` 等全部既有回归）；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0。
- 落盘 `606a862`（`dap.rs` +33/−?、`tests/dap.rs` +265；+291/−7）；提交前两文件在 repo clean；base=HEAD=`f7f5034`；只 `git add` 自己的 2 文件；R32 的 GAP-25 WIP（`tests/conformance.rs`、`conformance-report.json`、`scripts/conformance-report.ps1`、`docs/l9.5/mainline-40-rounds-2026-12-19.md` 等）未触碰。

## 4. 计数 / CI / 发布

- **计数**：`dap` 65→**67**；`cli` 15、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2；下一门预期 **1474**（1467 + 299 dap 1 + 300 cli 4 + 302 dap 2；301 不增计数）。
- **CI/发布（21:58 观察）**：301 `6d47254` CI 进行中 / release pending；300 `a39c73c` CI 进行中 / release `50495200181` **in_progress**；`6cffdb1` CI 进行中；`398e3c6` CI 进行中；R32 `f7f5034`（OQ-U-10 裁决文档）CI 进行中；302 `606a862` CI 已触发。dev-latest 21:55 仍为 R32 轮资产（13:51:57Z，5/5+3/3 已核对一致）；300/301/302 release 将依次覆盖 → 下轮按最终 run 核对。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- `disconnect {"terminateDebuggee":false}`（保留调试目标运行）未测（会留后台进程；代码路径仅跳过 `kill` 并退出 DAP，行为保持既有；按需后续可加受控测试）。
- `stepIn` 进入长调用期间 `pause` 仍属竞态、未单测；多线程目标暂不可测（Man 尚无线程原语，301 核实）；`pending_reinsert` 竞态、CFI/内联帧、跨平台/裸机 DAP、行表回跳、`jmp`/尾调、词法块启发式、`evaluate` 调用限制等既有边界不变。
- `stepIn` 对间接调用（fn 指针/`dyn`/闭包）走同一 TF 单步路径、现不再被 `call_return` 拦截（`call_return` 只识别直接/间接 call 指令用于 `next`）；未单独加间接调用 `stepIn` 测试（`next` 间接调用已有 291 测试）。
