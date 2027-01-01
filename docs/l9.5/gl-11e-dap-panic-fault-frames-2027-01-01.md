# GL-11e DAP 并行切片：panic 故障帧（2027-01-01）

> 角色：dap-debug（D515 并行车道；Lead 指派 GL-11e 的 DAP/调试器代码部分）。
> 口径：D514 清单优先阶段——不关 GL-11e/Gate/IR、不称 clean、不新开 P0；只写 DAP 写域（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本文件、`docs/l9.5/open-issues-2027-01-01.md` 追加）。
> **未触碰** b29 WIP/核心文件（`l-frontend`/`l-hir`/`l-types`/`l-mir`/`l-codegen-llvm`/`lanc/src/main.rs`）；未改 `emit.rs`；无付费；不删测试/证据。
> 状态：切片 1（panic 故障帧）实现并定向验证；**GL-11e 未关闭**（CFI/跨平台/裸机等仍在，见 §5）。

## 1. 定向盘点（GL-11e / GAP-24 / triage / `dap.rs`）

- **Gate 清单**：`规划清单/Man三环Gate清单.md:207` GL-11e = **DAP 多帧/CFI/完整变量/panic 故障帧**；`lanc test`；CI/Linux 全量；full 安装包/干净 VM；证据脚本（GAP-24/GL-01/GL-10）。当前 Gate-L **NOT_PASSED**、GL-11e 未关（本切片不关）。
- **GAP-24**（`规划清单/Man三环Gate清单.md:179`、22 章）：调试信息与可观测性——DWARF 变量/CFI/多帧/跨平台 DAP、panic/串口帧。
- **`dap.rs` 现状（头注释 + 定向 grep/读段）**：
  - **多帧**：第 292 轮已实现——PE `.pdata`/`.xdata` 启发式展开（RSP 帧与 RBP 帧；最多 16 帧；仅 Man 函数帧、到 CRT 停；CHAININFO/内联/尾调边界）；`stackTrace` top→callers、调用者帧 Locals/evaluate（295）、分页（`startFrame`/`levels`）。**不是 DWARF CFI**。已有测试：`dap_stack_trace_frames_and_caller_locals`、`dap_stack_trace_recursive_frames`、`dap_stack_trace_honors_start_frame_and_levels`。
  - **CFI**：**未做**（无 `.debug_frame`/`.eh_frame` 解析；DAP 仅 Windows x64；Linux/跨平台/裸机 DAP 未做）。需要 codegen/平台侧产出与宿主支持，非 DAP 写域可独立完成 → 未改，留给后续/Lead。
  - **完整变量**：标量/指针/结构体/枚举（含 payload）/String/Vec/固定数组/切片/解引用/路径/evaluate 等已多轮落地（头注释第 162–270 等轮）；剩余边界见头注释「明确没做」（>128 数组、Vec 展开 >32、payload 字段类型不可用、复杂表达式/方法调用、char/寄存器部分等）。
  - **panic 故障帧**：本轮前**未做**——非断点异常只报 Win32 异常码（`last_exception` + 334 轮 `exceptionInfo`）；Man panic 是 `call @l.panic` 软件路径（handler 常为 `loop {}` 或 `exit(9)` 型）→ loop 型旧 DAP 无任何 stopped 事件（只能 pause，且不知道是 panic）；exit 型直接 exited。本轮补。
  - **pause/步进/异常/输出**：第 289/291–293/295/298/301–305/326/328/329/331/333/334/342/359/423/424/426 等已落；本轮未改其语义（只复用断点/单步/pause 清理路径）。
- **`lanc test`**：`crates/lanc/src/test_runner.rs` 已有 `--list/--filter/--exact/--jobs/--timeout/--fail-fast/--retry`、失败 stdout/stderr 捕获、auto panic handler `exit(9)` 等；本轮未改（不在本轮最小切口内，未发现需动它的依赖）。
- **triage `verify-task-148-dap-failure-triage-2026-12-27.md`**：Windows 3 个 `dap_disconnect_keep_debuggee_*_runs_free` 在 att1 固定 2.4s sleep + `proc_cpu` 采样失败（flaky 候选，根因未完全证实）；att2 重跑成功；后续 task-153 已改 `wait_proc_cpu_alive` 轮询加固。本轮全量 DAP 测试 110/110 通过，**未复现、不称 clean**。
- **DAP 测试**：本轮前 107 个（`crates/lanc/tests/dap.rs`）；本轮 +3 = **110**（`cargo test -p lanc --test dap`：110 passed）。

## 2. 本轮最小切口：panic 故障帧

**问题**：Man panic 走 `call @l.panic`（用户 `#[panic_handler]` 的 DWARF 符号 `l.panic`）；旧 DAP 只在硬件异常停，panic 后：
- `loop {}` handler：目标静默进入死循环，无 stopped 事件；用户只能 pause 停在 handler 里、看不到 panic 调用处；
- `exit(9)` handler：直接 `exited`，无法查看 panic 现场。

**实现（只改 `crates/lanc/src/dap.rs`；不改 codegen/前端）**：
1. `Debugger::new` 在初始加载器断点（线程挂起、内存可写）后调用 `arm_panic_breakpoint()`：从 DWARF 函数表找 `l.panic`（或 `.panic` 后缀），在其入口 `low` 写隐藏 0xCC（`panic_bp: Option<Breakpoint>`，与用户断点表分开；找不到/入口已是 0xCC/读写失败则不装，保持旧行为）。
2. `on_breakpoint` 顶部识别隐藏断点命中：还原入口原字节、RIP 回退到入口；清理打断中的 `temp_break`/`StepState`/TF；`stop_tid`/`stop_addr` 与普通断点一致；`mark_stale_pause()`；`pending_exception=false`、`last_exception=None`、`last_panic=true`；以 `reason=exception` 停住，`text` 给「panic 故障帧…；调用者帧 `<name>:<line>` 为 panic 发生处；continue 继续执行 handler」。
3. `exceptionInfo`：`last_panic` 时回 `exceptionId="panic"`、`description="Man panic（panic 故障帧）"`、`breakMode="always"`、`details{message,typeName/fullTypeName="ManPanic"}`（硬件异常路径不变）。
4. `reinsert_breakpoint()` 统一两处 `pending_reinsert`（单步越过断点后、pause 清理）：用户断点或 panic 隐藏断点仍占位时补回 0xCC（`continue` 从 panic 停点单步越过入口后，之后若再进 handler 仍可停）。
5. `detach`（`disconnect {"terminateDebuggee":false}`）：脱离前还原 panic 隐藏断点原字节，避免目标后续跑到 `l.panic` 入口撞裸 0xCC（未处理断点异常）。
6. `resume`：清 `last_panic`（`exceptionInfo` 只在本次停点有效，与 `last_exception` 同生命周期）。
7. 头注释补充实现说明与诚实边界（见 §4）。

**不改**：`emit.rs`/前端/类型/MIR/`main.rs`/其他核心；不新增 DAP 请求/能力位（复用 `exceptionInfo`；`supportsExceptionInfoRequest` 已为 true）。

## 3. 测试与验证（轻量自检）

新增（`crates/lanc/tests/dap.rs`）：
1. `dap_panic_fault_frame_and_exception_info`：`main → mid → boom` 嵌套，`boom` 里 `MAX + x` 运行期溢出 → `call l.panic`；handler 为 `exit(9)` 型。
   - stop：`reason=exception`、`text` 含「panic 故障帧」与调用者帧 `l.boom`、无「第二次机会」；
   - `exceptionInfo`：success + `exceptionId=panic` + `Man panic` + `breakMode=always` + `typeName=ManPanic`；
   - `stackTrace`：`totalFrames=4`，帧名 `l.panic`/`l.boom`/`l.mid`/`main`；`l.boom` 行号在 `[声明行, panic 表达式行]`（当前实际=声明行，见 §4/open-issue），`l.mid`/`main` 行号=调用行（14/19）；
   - 调用者帧 Locals/evaluate：`l.boom` 帧 `x=5`；`l.mid` 帧 `y=5`/`x=2`；`main` 帧 `v=2`；
   - `continue`：单步越过隐藏断点 → handler `exit(9)` → `exited exitCode=9`，无额外 `stopped`（不误报第二次机会）。
2. `dap_panic_hidden_breakpoint_is_restored_on_detach`：用户断点停在 `main` 调用行（此时 panic 隐藏断点仍在目标内存）→ `disconnect {"terminateDebuggee":false}` → detach → 目标继续跑到 panic 并执行 handler `exit(9)`；测试先 `OpenProcess` 拿句柄，等目标退出后 `GetExitCodeProcess` 断言 **=9**（若入口 0xCC 未还原会以未处理断点异常 `0x80000003` 退出）→ 同时验证用户断点恢复 + panic 隐藏断点恢复 + detach 放行。
3. `dap_panic_loop_handler_continue_pause_and_terminate`：`loop {}` 型 handler（既有 DAP 测试源常见形态）：命中原 panic 入口即停（旧行为永远无 stopped）；`stackTrace` 3 帧 `l.panic←l.boom←main`；`continue` 后进 handler 循环，`pause` 仍能停在 handler 里（`reason=pause`，栈仍含 `l.panic`/`l.boom`）；`terminate` 成功结束。

验证命令与结果（本机 Windows x64；D514 轻量自检，不跑全量门/CI 等待）：
- `cargo build -p lanc` → 成功（增量 3.60s）。
- `cargo fmt --check -p lanc` → 无 diff。
- `cargo test -p lanc --test dap dap_panic_` → **3 passed; 0 failed**（2.74s）。
- `cargo test -p lanc --test dap`（相关回归：全部 DAP 端到端）→ **110 passed; 0 failed; 0 ignored**（22.74s）。
- diff 自审：`git diff --stat` 仅 `crates/lanc/src/dap.rs`（+140/-7 级）、`crates/lanc/tests/dap.rs`（+3 测试）、`docs/l9.5/open-issues-2027-01-01.md`（追加 1 条）、本文件；未触碰 b29 WIP/核心文件；无 `git add -A`/reset/clean；仅推 main。

## 4. 诚实边界 / 新发现（不称 clean）

1. **panic 调用帧行号 = 函数声明行**（新发现，已登记 `docs/l9.5/open-issues-2027-01-01.md` **ISS-20270101-03**，P2，非阻塞，交 fixer）：`llvm-dwarfdump --debug-line` 把溢出/越界 panic 冷路径的 `call @l.panic` 归到函数声明行（实测 `l.boom` 的 call 在 `0x...1070` → line 8 `fn boom(x: i64) i64 {`，而表达式 `return m + x` 是 line 10；越界 `a[i]` 同样归 line 8）。DAP 只如实报 DWARF 行表、不伪造行号；后果：panic 调用者帧显示声明行，且声明行之前声明的局部（`boom` 的 `m`，声明行 9）按块可见性启发式不列（Locals 只列参数 `x`，`evaluate m` 失败）。`l.mid`/`main` 调用者帧行号与局部正常。修复需 codegen 侧给冷块/陷阱块正确 debug location（dap-debug 未改 `emit.rs`）。
2. **捕获机制边界**：仅 `l.panic` 入口隐藏断点；硬件异常（空指针解引用等）仍走原 `reason=exception` + Win32 码路径（`dap_exception_stop_and_exception_info` 等回归通过）。无 `l.panic`（无 handler/被 DCE/无 DWARF）不装，行为不变；入口已有外部 0xCC 不覆盖（不装）；用户行断点若落在 `l.panic` 入口同址，命中按 panic 故障帧处理（不再报 breakpoint）；panic handler 无参数，message 不含 panic 文本/源码位置（`#[panic_handler] fn on_panic() !` 无参，codegen 未传 panic 消息）。当前 `-g`/`-g -O2` 实测 panic 调用均为 `call @l.panic`；若未来 codegen 改尾跳，调用者帧会缺（边界，未发生）。
3. **多帧仍是 PE `.pdata`/`.xdata` 启发式，不是 DWARF CFI**；本轮未实现 CFI（`.debug_frame`/`.eh_frame`）、Linux/跨平台 DAP、裸机/QEMU 串口帧、panic backtrace 协议、跨平台 panic 捕获；这些属 GL-11e/GAP-24 剩余，未关闭。
4. **既有 flake 历史**：triage task-148 的 Windows 3 个 `disconnect_keep_debuggee_*_runs_free` 是固定 sleep/CPU 采样时序敏感（后续已轮询加固）；本轮全量 DAP 110/110 通过，不称 clean、不关闭任何 flake/issue。
5. **未做**：`lanc test` 相关（本轮未改）；full 安装包/干净 VM/CI/Linux 全量/证据脚本（非本切片）；未关 GL-11e、未关 GAP-24、未关 Gate-L、未关 IR-83；不称 clean/安全/1.0；无付费。

## 5. GL-11e 剩余（本车道视角，供 Lead 排期；不删不减）

- CFI（DWARF `.debug_frame`/`.eh_frame`）与 Linux/跨平台 DAP（dap.rs 仅 Windows x64 后端；`serve()` 非 Windows 不支持）——需 codegen/平台支持，非 DAP 写域可独立。
- 完整变量剩余（>128 数组、Vec 展开 >32、payload 字段类型不可用、复杂表达式/方法调用、char/寄存器部分等，详见 `dap.rs` 头注释）。
- panic：消息/位置参数（需 codegen 传 panic 信息；当前无参）、panic backtrace 输出协议、裸机/串口帧、`lanc test` 的 panic 捕获/回溯（test_runner 现仅 exit 码/输出/超时）。
- GL-11e 其他项：`lanc test` 完善；CI/Linux 全量；full 安装包/干净 VM；证据脚本（GAP-24/GL-01/GL-10）——按 D514 留到最终验证阶段/Lead 安排；本文件不做完成度外推。
- ISS-20270101-03（codegen panic 冷块行号归因）交 fixer；属 GL-11e 调试体验/调试信息质量，不阻塞本切片。

## 6. 证据 / 复现

- 代码：`crates/lanc/src/dap.rs`（`arm_panic_breakpoint`/`on_breakpoint` panic 分支/`reinsert_breakpoint`/`exceptionInfo` panic 分支/`detach` 还原/`last_panic`）；测试：`crates/lanc/tests/dap.rs` 三个 `dap_panic_*` 测试。
- 复现：`cargo test -p lanc --test dap dap_panic_ -- --nocapture`；全 DAP：`cargo test -p lanc --test dap`。
- 行号归因证据：`llvm-dwarfdump --debug-line <exe>`（`0x...1038 line 10` → `0x...1070 line 8` → `0x...1075 line 10`）；`llvm-objdump -d <exe>`（`callq l.panic` @ `0x...1070`；越界场景 @ `0x...109e` 同样 line 8）。
- 关联：`docs/l9.5/verify-task-148-dap-failure-triage-2026-12-27.md`（DAP flaky triage）；`docs/l9.5/open-issues-2027-01-01.md` ISS-20270101-03；`规划清单/Man三环Gate清单.md:179/207`；`dap.rs` 文件头「范围」与「明确没做」。
- 本切片**不是** GL-11e 完成/验收/clean 声明；不关 Gate-L/GAP-24/IR-83。

## 7. 更新（2027-01-01 稍后）：ISS-20270101-03 已修，切片 1 断言收紧

- fixer `3376fbaae` 已修 `ISS-20270101-03`（`crates/l-codegen-llvm/src/emit.rs`，Lead 复核 `panic_debug_loc` 1/1 通过；open-issues 由 fixer/Lead 回填 FIXED；本线未改 `emit.rs`/未覆盖 fixer 的 open-issues 修改）。
- 修复后实测：panic 调用帧 `l.boom` 行号=**10**（`return m + x`，原为声明行 8）；`stopped` 文本 `l.boom:10`；`stackTrace` `l.panic:4 / l.boom:10 / l.mid:14 / main:19`；`l.boom` Locals 含 `m=9223372036854775807` 与 `x=5`。
- 切片 2 中已按 Lead 邀请收紧 `dap_panic_fault_frame_and_exception_info`：去掉 `[声明行, 表达式行]` 宽松区间，精确断言 `l.boom` 行号=表达式行、`m` 可见并在 `evaluate frameId=2 m` 可读；该测试仍通过（见切片 2 报告 `gl-11e-dap-caller-frame-registers-2027-01-01.md`）。
- 本文件 §4 第 1 条的「行号=声明行」描述保留为切片 1 当时事实；现状以本节 + open-issues `ISS-20270101-03`（FIXED）为准。
