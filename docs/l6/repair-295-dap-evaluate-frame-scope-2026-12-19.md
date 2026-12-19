# 待修专项第 295 轮：DAP `evaluate` 的 frameId 语义收紧（越界报错 + 调用者帧 `$reg` 明确报错）+ `jmp`/尾调边界实测（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 295 轮 = 项目 **153/160**（续期窗口 23/30）。
> 来源：DAP 剩余边界“`evaluate` 的 `$reg` 不映射调用者寄存器 / `frameId` 越界”（292–294 遗留的诚实性边界）+ `next`/`stepOut` 对 `jmp`/尾调不识别（本轮实测其可达性）。
> 范围：`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`（+1 测试）、本证据、待修清单；不改编译器/其它 crate（R30 WIP 未触碰）。

## 1. 修复：`evaluate` 的 frameId 语义（不再静默给错帧数据）

**问题（292 遗留）**
1. 调用者帧（`frameId>1`）里求值 `$rax`/`$rip` 等：292–294 实现里 `evaluate` 的 `$reg` 仍取**当前停点线程**寄存器 → 客户端选中调用者帧时看到的是当前帧寄存器值（**误导**；仅头注释写了“不映射调用者”）。
2. `frameId` 越界（如 9，而只有 3 帧）：字面量/纯表达式仍**静默成功**；局部变量则退化成普通“未定义/求值失败”，没有指出 frameId 越界。

**修复（`dap.rs` evaluate handler，参数解析后立即校验）**
- 帧数 = `debugger.frames.len().max(1)`；`frame > 帧数` → `Err("evaluate 的 frameId={frame} 越界（当前停点只有 {count} 帧）")`（DAP 错误响应 `success:false`，不再静默成功/空局部）。
- `frame > 1` 且表达式含 `$` → `Err("`$reg` 只支持当前帧（frameId=1）；frameId={frame} 是调用者帧，寄存器未恢复（可看该帧 Locals 或 evaluate 局部）")`（**明确报错，不静默返回当前线程寄存器**）。
- 调用者帧的普通局部/表达式（`a`、`a + b`、`1 + 2`、聚合路径等）**不变**，仍可用；帧 1 的 `$reg` 行为不变（顶层 `0x…`/表达式内整数）。
- `scopes`/`variables` 对越界 frameId 仍返回空（DAP 惯例；已在头注释/待修注明）；`evaluate` 无 debugger 时不校验（保持原有错误路径）。
- 头注释：第 295 轮完成项 + “未做”边界更新（`scopes`/`variables` 越界空；`evaluate` 越界/调用者帧 `$reg` 报错；`jmp`/尾调可达性实测）。

## 2. `jmp`/尾调边界实测（`next`/`stepOut` 不识别跨函数 `jmp`）

用 `C:\tmp\tc295\tc.man`（`fn g() i64 { let z = 7i64; return z }` / `fn f() i64 { return g() }` / `main` 调 `f`）实测当前 codegen：
- **`lanc -g`**：`l.f`: `callq l.g; retq` —— **无尾调优化、无跨函数 `jmp`**；`l.g`/`main` 同为 `call/ret`。
- **`lanc -g -O2`**：`l.g`/`l.f`/`main` 均被内联为 `retq`（无跨函数 `jmp`）。
- 结论：`next`/`stepOut` 的“`jmp`/尾调不识别（`call_return` 只识别 `call`）”边界在**当前 codegen 下不可达**（`-g` 无尾调；`-O2` 内联）；保留为“若未来启用尾调/跨函数 `jmp`”的前瞻边界。`l.panic` 的 `jmp self` 无限循环不属用户断点路径。
- 未改 `call_return`（不做投机识别：`jmp` 多为函数内分支，误判风险高）。

## 3. 测试（`dap` 61→**62**）

`dap_evaluate_frame_scope_errors`（`inner ← outer ← main`；bp 在 inner `let y = x + 1i64`；`stackTrace` 3 帧）：
- 帧 1 `$rip` → `success:true` 且 `result` 以 `0x` 开头；
- 帧 2 `$rip` → `success:false`、消息含“当前帧”“调用者帧”，**不返回** `0x…` 结果；
- 帧 2 `a` → 5；帧 2 `a + b` → 15；帧 2 `1 + 2` → 3（调用者帧普通求值不变）；
- 帧 9 `a` 与帧 9 `1 + 2` → 均 `success:false` 且消息含“越界”与当前帧数 3；
- `terminate` 成功。
- 全量 `cargo test -p lanc --test dap` → **62 passed; 0 failed; 22.92s**（旧 61 无回归）。

## 4. 验证

- 快照 `C:\tmp\man-origin-293` = `git archive HEAD`@`04df285`（含 R27）+ 本轮 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R30 WIP（注：快照不含 R28/R29 的 Box/user_copy/user_range 代码；本轮 dap 改动不依赖它们，提交后由 CI 在完整树 = R29 代码 + 本轮 dap 复验）。
- `cargo test -p lanc --test dap` → 62/62；`cargo clippy -p lanc --tests -- -D warnings` → 0；`cargo fmt --all --check` → 0（快照 fmt 后回拷）。
- **未改编译器/测试语义/诊断码**：全仓测试数不变（R29 门 1455）；`dap` 62、bin 62、`test_cmd` 20/20。
- CI/release 结果见待修“最近更新 32”回填（`crates/lanc` 改动触发 CI + release）。

## 5. 边界（诚实）

- 调用者帧只恢复 RSP/RBP（PE 展开），**不恢复其它寄存器** → `$reg` 对调用者帧明确报错；`scopes`/`variables` 对调用者帧的 Locals 可用（RSP/RBP 帧基；292 已做），Registers 只给当前帧。
- `scopes`/`variables` 的 `frameId` 越界仍返回空（DAP 惯例）；`evaluate` 越界/调用者帧 `$reg` 报错（本轮）。
- `jmp`/尾调：当前 codegen 不可达（实测）；`-g` 无尾调、`-O2` 内联；保留边界。
- 仍没做（DAP）：DWARF CFI / 内联帧；跨平台/裸机；行表回跳（273）；词法块单行边界；`stepIn` 长调用/多线程 pause 边角；运行中其它请求排队/永不停止时 terminate 需等停止；`evaluate` 明确不做调用/副作用。
