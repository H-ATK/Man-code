# 待修专项第 292 轮：DAP 多帧栈回溯 + 调用者帧 Locals / evaluate（PE `.pdata` 展开）（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 292 轮 = 项目 **150/160**（续期窗口 20/30）。
> 来源：待修清单 DAP 剩余“**CFI/多帧栈回溯**”（`stackTrace` 原只返回当前帧 1 帧；`scopes`/`evaluate` 只认当前帧）。
> 范围：`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`（+2 测试）、本证据、待修清单；不改编译器/其它 crate（R27 WIP 未触碰）。

## 0. 起点

- `stackTrace` 只回 1 帧（`current_frame`）；`scopes` 只给当前帧 Locals（ref=2）+ Registers（ref=1）；`evaluate` 只读当前帧局部。
- 关键事实（实测 `-g` 二进制）：Man 函数**不用帧指针**，`DW_AT_frame_base` 多为 `DW_OP_reg7 RSP`（帧基=当前 RSP），无 `.eh_frame`；PE 有 **`.pdata`/`.xdata`** x64 unwind 信息（如 `l.slow`: `ALLOC_SMALL 104`；地址取址大局部时 LLVM 会用 **RBP 帧寄存器**：`PUSH_NONVOL RBP` + `ALLOC_LARGE 208` + `SET_FPREG RBP, 0x80`，且 `DW_AT_frame_base (DW_OP_reg6 RBP)`）。

## 1. 交付（`dap.rs`）

**A. PE 运行时函数表与展开器**
- `load_pdata`：从被调试映像读 DOS/NT 头与节表（仅 PE32+），取 `.pdata` 的 `RUNTIME_FUNCTION`（Begin/End/UnwindInfo RVA）表；失败返回空表（空表 → 只显示当前帧，不假装多帧）。
- `unwind_step(pc, rsp, rbp) -> Option<(ret, caller_rsp, caller_rbp)>`：按 `.xdata` 的 `UNWIND_INFO`/`UNWIND_CODE` 展开一步：
  - 支持 `PUSH_NONVOL`（RBP 压栈 → 恢复 RBP）、`ALLOC_SMALL`/`ALLOC_LARGE`、**`SET_FPREG`**（RBP 帧：`RSP = RBP - FrameOffset*16`）、`SAVE_NONVOL`/`SAVE_NONVOL_FAR`（RBP 恢复）、跳过 `SAVE_XMM128*`、`PUSH_MACHFRAME`；
  - **序言部分**：按 `CodeOffset` 只应用已执行完的操作（停在函数入口/序言中也能正确展开）；
  - 无 `.pdata` 条目按叶子函数（`ret=[RSP]`，caller RSP=RSP+8）；`CHAININFO` 返回 `None`（停止展开，不伪造）；
  - 跟踪 RSP **与 RBP**（RBP 帧调用者也能还原帧基）。
- `FrameInfo { name, line, rsp, rbp }` + `unwind_frames`：top→callers，最多 16 帧；caller 的控制 PC = 返回地址-1（函数/行映射到**调用行**）；**仅保留 Man 函数帧**（返回地址落在 `.debug_info` 函数范围内），到 CRT/未知地址即停；`stop_info` 里展开并缓存，`stack_frames()` 供 DAP。
- 兼容：`frames` 为空（无停点/解析失败）时 `stack_frames` 退回 `current_frame`；`visible_locals` 无帧时也退回旧路径。

**B. DAP 多帧协议**
- `stackTrace`：返回 `stackFrames`（id 1..N；name/line/column/source）+ `totalFrames=N`。
- `scopes`：按 `frameId`（缺省 1）：帧 1 → Locals ref=**2** + Registers ref=**1**（不变）；帧 N≥2 → **Locals ref=100+N**（不给 Registers）；`frameId` 越界 → 空 `scopes`。
- `variables`：ref=2 → 帧 1 Locals；ref∈[100,1000) → 帧 `ref-100` Locals；ref≥1000 → 聚合子变量（不变）；其余 → 寄存器（当前帧）。
- `evaluate`：按 `frameId` 取对应帧可见局部（字面量/路径/表达式/解引用/聚合路径都走同一逻辑；聚合子变量按地址读，调用者帧可用）；`$reg` 仍取**当前停点线程**寄存器（不映射调用者，见边界）。
- `visible_locals(frame)`：帧基取 `frames[frame-1]` 的 `rsp`/`rbp`，按 scope 的 `frame_base`（RSP/RBP）选基址；声明行/块结束隐藏/遮蔽规则同当前帧，`line` 取该帧的 PC 行（调用者=调用行）。

## 2. 开发中遇到的两点（已解决）

1. **未使用局部被优化掉**：`outer` 里 `let p = Pair(...)` 从未读 → 被 DCE，帧 2 Locals 没有 `p`。测试按既有做法 `let pp: *const Pair = (&p) as *const Pair` + `let k = pp as usize; ... + (k as i64) * 0i64` 强制物化（`pp` 也出现在 Locals，断言不排斥）。
2. **RBP 帧寄存器帧**：加上取址后 `outer` 变为 RBP 帧（`FrameRegister: RBP`, `FrameOffset: 0x80`, `SET_FPREG`；DWARF `DW_OP_reg6 RBP`），第一版只支持 RSP 帧 → 展开在 outer 处停住（只 2 帧）。改为跟踪 RBP（PUSH/SAVE 恢复 + SET_FPREG）后 3 帧正确、帧 2 `p.x/p.y` 与 `a/b` 可读。

## 3. 测试（`dap` 57→**59**）

- `dap_stack_trace_frames_and_caller_locals`：`inner(x) ← outer(a) ← main`（`outer` 含 `Pair p` 取址 → RBP 帧）：
  - `stackTrace`：`totalFrames=3`，名 `l.inner`/`l.outer`/`main`，行 = 当前行/调用行/调用行（动态从源码取行号）；
  - `scopes`：帧 1 → ref 2 + Registers 1；帧 2 → ref 102（无 Registers）；帧 3 → ref 103；帧 9 → 空；
  - `variables`：帧 1 `x=10`（`y` 未可见）；帧 2 `a=5`,`b=10`,`p` 带聚合 ref=**1000**；ref 1000 → `x=5`,`y=10`；帧 3 `v=5`；
  - `evaluate`：帧 1 `x`→10；帧 2 `a`→5、`a + b`→15、`p.x`→5；帧 3 `v + 1`→6；
  - `continue` → 正常退出 `exitCode=11`。
- `dap_stack_trace_recursive_frames`：`rec(0) ← rec(1) ← rec(2) ← rec(3) ← main`（bp 在 `return 0i64`）：
  - `totalFrames=5`、4 个 `l.rec` + `main`、行 = base/rec 调用行/main 调用行；
  - 帧 2/3/4 Locals `n`=1/2/3；帧 5（main）Locals 空（`r` 尚未可见）；帧 4 `evaluate n`→3；
  - `continue` → `exitCode=6`（0+1+2+3）。
- 全量 `cargo test -p lanc --test dap` → **59 passed; 0 failed; 19.96s**（旧 57 无回归）。

## 4. 验证

- 快照 `C:\tmp\man-origin-291` = `git archive HEAD`@`969ccc9`（R25 收口）+ 本轮 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R27 WIP（注：快照不含 R26 的 Box 代码；本轮 dap 改动不依赖它，提交后由 CI 在完整树（R26 代码 + 本轮 dap）复验）。
- `cargo test -p lanc --test dap` → 59/59；`cargo clippy -p lanc --tests -- -D warnings` → 0（修正：多余 `as usize` 强转；`chunks_exact` → 索引循环）；`cargo fmt --all --check` → 0（新代码/测试折行 → 快照 fmt 后回拷）。
- 手工 DAP 驱动（`C:\tmp\dbg292`）验证：stackFrames 3 帧；scopes 2/102/103；Locals x/a,b/v；evaluate 帧 1/2/3；聚合 p 字段；terminate。
- **计数**：R25 门 1438；R26 门 **1444**；本轮 +2 → **1446 预期**（待 R27 门确认）；`dap` **59**、bin 62、`test_cmd` 20/20。

## 5. 边界（诚实）

- 展开是 **PE `.pdata`/`.xdata` 启发式**（非 DWARF CFI）：`CHAININFO` 帧停止展开；无 `.pdata` 的叶子函数按 `[RSP]` 返回地址；内联帧/尾调不显示；CRT 帧不包含（到 Man 函数边界即停）；仅单线程目标验证。
- RBP/RSP 帧基均支持；其它帧基（非常规）返回空 Locals；`evaluate` 的 `$reg` 不映射调用者寄存器（仍为当前停点线程）；`frameId` 越界/无帧时 Locals 为空；调用者帧聚合子变量依赖地址可读（已验证 `Pair` 字段）。
- 仍没做（DAP）：DWARF CFI/内联帧、跨平台/裸机、行表回跳（273）、`jmp`/尾调、词法块单行边界、`pause` 于 `stepOut`/`stepIn` 运行中与多线程边角、运行中其它请求排队/永不停止时 terminate 需等停止。
