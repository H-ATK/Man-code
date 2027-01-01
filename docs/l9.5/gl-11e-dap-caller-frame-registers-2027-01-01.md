# GL-11e DAP 并行切片 2：调用者帧 `$reg` / Registers 恢复（2027-01-01）

> 角色：dap-debug（D515 并行车道；Lead 指派 GL-11e 的 DAP/调试器代码部分；切片 2）。
> 口径：D514 清单优先——轻量自检（编译+fmt+定向 dap 测试+diff 自审）→ commit+push；不跑全量门/性能/探针/CI 等待；不关 GL-11e/Gate/IR；不称 clean；不新增 P0；无付费；不删测试/证据。
> 写域：仅 `crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、本文件、`docs/l9.5/open-issues-2027-01-01.md`（追加 ISS-20270101-05）与切片 1 报告追加更新；**未改** `emit.rs`/前端/类型/MIR/`lanc/src/main.rs`/核心（b29 WIP 未触碰）；未覆盖 fixer 的 open-issues 修改。
> 状态：切片 2 实现并定向验证；**GL-11e 未关闭**（CFI/Linux/裸机等见 ISS-20270101-05 与 §5）；不称 clean。

## 1. 切片 1 后续（ISS-20270101-03 修复 + 断言收紧）

- fixer `3376fbaae` 已修 `ISS-20270101-03`（-g 下 panic/trap 冷块按触发检查表达式行归因）；Lead 复核 `panic_debug_loc` 1/1、open-issues 回填 FIXED。
- 本切片顺带按 Lead 邀请收紧切片 1 的 `dap_panic_fault_frame_and_exception_info`：panic 调用帧 `l.boom` 行号精确断言为 panic 表达式行（10，`return m + x`），`stopped` 文本 `l.boom:10`；`l.boom` Locals 恢复 `m=9223372036854775807` + `x=5` 断言；`evaluate frameId=2 m` 恢复断言。**未改 `emit.rs`**；不再保留 `[声明行, 表达式行]` 宽松区间。

## 2. 切片 2 目标与问题

切片 1 后多帧能力仍有一处明确缺口（`dap.rs` 头注释/旧测试记录）：
- `evaluate` 在调用者帧（frameId>1）只要表达式含 `$reg` 就报错「寄存器未恢复」；`scopes` 调用者帧只有 Locals（无 Registers）；`variables` 没有调用者帧寄存器引用。
- 目标（Lead 指定）：DAP-only 可独立部分——用现有 PE `.pdata`/`.xdata` 展开恢复调用者帧**非 volatile** 寄存器，提供调用者帧 Registers 与 `$reg` 求值；volatile 如实不可用，绝不静默返回当前帧值。

## 3. 实现（仅 `crates/lanc/src/dap.rs`）

1. **`FrameRegs` + `FrameInfo.regs`**：调用者帧存 `rip`（调用指令地址 `call_pc`，与该帧显示行一致）与 `[Option<u64>; 16]`（按 x64 编码：rax,rcx,rdx,rbx,rsp,rbp,rsi,rdi,r8..r15）；`None` = 不可恢复。top 帧 `regs: None`（直接用当前线程 Context）。
2. **`apply_unwind_codes()` 纯函数抽取**（`#[cfg(windows)]`，无进程 I/O，内存读取由闭包提供）：原 `unwind_step` 的 codes 循环抽成独立函数，既给真实展开用也给单测用。语义：
   - `PUSH_NONVOL`（op 0）：`[sp]` 读到对应寄存器（含 RBP 帧基）并 `sp += 8`；
   - `SAVE_NONVOL`/`SAVE_NONVOL_FAR`（op 4/5）：从 `sp + offset` 恢复对应寄存器（含 RBP）；offset 相对序言结束 RSP（codes 倒序：先 SAVE 后 ALLOC，现有顺序）；
   - `ALLOC_LARGE`/`ALLOC_SMALL`/`SET_FPREG`/`PUSH_MACHFRAME` 的 RSP 处理保持原语义；`SAVE_XMM128*` 跳过（同旧）；
   - 未执行（`off < CodeOffset`）的操作跳过；RBP 帧基读失败 → 返回 None（旧语义）；非 RBP 读失败只丢该寄存器恢复、不阻断展开；volatile 起点为 None 时保持 None（不编造）。
   - `unwind_step` 在成功返回前把 `regs[4]=caller_rsp`、`regs[5]=bp`，保持原返回 `(ret, caller_rsp, caller_rbp)`；`return_address`（stepOut）改用同一新签名（传空 regs）。
3. **`unwind_frames`**：用当前 Context 的非 volatile 集合（rbx,rsp,rbp,rsi,rdi,r12..r15）作为传播起点；每展开一步后 `FrameInfo.regs = Some(FrameRegs { rip: call_pc, regs })`；volatile（rax,rcx,rdx,r8..r11）不传播给调用者帧（被调函数可任意覆盖；只有 unwind 信息显式保存某 volatile 寄存器时才从栈恢复）。
4. **`frame_register_values(frame)` / `register_variables_for_frame(frame)`**：帧 1 = 当前上下文 17 寄存器（原输出不变）；帧 ≥2 = `rip`（`call_pc`）、`rsp`/`rbp`（展开结果）、`rbx/rsi/rdi/r12..r15`（恢复值，`0x…`/16 位）；`rax/rcx/rdx/r8..r11` 在 Registers 里显示「不可用（调用者帧 volatile 寄存器未恢复）」。`register_variables()` 委托 frame 1。
5. **`scopes`**：所有帧都给 `Registers`：帧 1 ref=1（不变）；调用者帧 N ref=**200+N**（Locals 仍 100+N）。Locals 存在条件不变。
6. **`variables`**：新增 ref=200+N → 调用者帧 N Registers；校验：`200+N` 要求 `N≥2 && N≤当前帧数`（否则 failure 越界或无效）；`100+N` 旧校验不变；`300..999` 仍报无效（不再落入旧 100+N 区间）；无效提示更新列出 200+N；ref=1/2/≥1000 语义不变。
7. **`evaluate`**：删除「frameId>1 且表达式含 `$` 一律报错」旧守卫；寄存器 map 按 `frame_register_values(frame)` 的 `Some` 值构造；`eval_expression_regs` 返回「未知寄存器：…」且 frameId>1 时补明「调用者帧只恢复非 volatile 寄存器（rip/rsp/rbp/rbx/rsi/rdi/r12..r15），volatile（rax/rcx/rdx/r8..r11）不随调用栈恢复，也不返回当前帧值」。当前帧错误文本不变。`'$'` char 字面量在调用者帧也可求值（旧守卫误伤，现走 char tokenizer）。
8. 头注释更新：GL-11e 切片 2 行为、volatile 边界、当前 Man 函数实测均为 RSP 帧（RBP 帧恢复路径沿用既有 unwind、单测覆盖、未在 Man RBP 帧样本端到端验证）；ISS-03 修复后 panic 帧行号说明同步更新。

**未新增 DAP 请求/能力位**：`Registers` scope、`variables` 引用、`evaluate` 均为既有协议元素。

## 4. 测试（`crates/lanc/tests/dap.rs` + `dap.rs` 单测）

更新（保留原测试意图，按新行为改断言，不删测试）：
1. **`dap_stack_trace_frames_and_caller_locals`**（原断言「帧 2 scopes 无 Registers」/旧 `$reg` 行为）：改为
   - frames 2/3 scopes 同时含 Locals ref=102/103 + Registers ref=202/203；
   - `variables ref=202`：rip/rsp/rbp/rbx/rsi/rdi/r12..r15 均为 18 字符 `0x…`；rax/rcx/rdx/r8..r11 值=「不可用（调用者帧 volatile 寄存器未恢复）」；
   - 调用者帧 RSP 逐层升高（帧1 < 帧2 < 帧3，数值解析）；RIP 帧间不同；
   - `evaluate` 帧 2/3 `$rip`/`$rbp`/`$rbx` 成功且为 `0x…`；帧 2 `$rip` ≠ 帧 1 `$rip`、帧 2 ≠ 帧 3；`$rsp` 逐层升高；帧 2 `$rax/$rcx/$rdx/$r8/$r9/$r10/$r11` 全部失败（消息含 调用者帧+volatile+不随调用栈恢复，无 `result`）。
2. **`dap_evaluate_frame_scope_errors`**：旧断言「帧 2 `$rip` 应失败（当前帧/调用者帧）」改为「帧 2 `$rip` 成功且 ≠ 帧 1 `$rip`；`$rsp` 成功；`$rax` 失败并解释 volatile 不随调用栈恢复且无 `result`」；其余（帧 1 `$rip` 可用、调用者帧 Locals/表达式、越界 frameId）不变。
3. **`dap_variables_invalid_reference_errors`**：追加 `200/201/203/299`（本停点 1 帧）→ failure 越界或无效、不返回列表；`300/999` → failure 无效；既有 0/3/50/99、100 断言不变。
4. **`dap_panic_fault_frame_and_exception_info`**（切片 1 收紧，见 §1）：精确行号 + `m` 可见/可求值。

新增单测（`dap.rs` `mod tests`，`#[cfg(windows)]`，无需进程/编译）：
1. `unwind_codes_restore_pushed_nonvol_registers`：PUSH_NONVOL 倒序（PUSH rbp code_off 2 → PUSH rbx code_off 1）恢复 RBP/RBX、sp 前进 0x10；volatile 起点 None 不编造。
2. `unwind_codes_restore_saved_nonvol_relative_to_frame_rsp`：SAVE_NONVOL rbx（offset 2*8，code_off 4）+ ALLOC_SMALL（info=3=0x20，code_off 3）倒序——SAVE 从 post-prologue RSP+16 读、随后 sp+=0x20。
3. `unwind_codes_restore_save_nonvol_far_and_set_fpreg`：SAVE_NONVOL_FAR rsi（offset 0x20，32 位）恢复；SET_FPREG `sp = bp - FrameOffset*16`。
4. `unwind_codes_skip_unexecuted_and_missing_reads`：off<CodeOffset 跳过；非 RBP 读失败保留当前值不中止且 sp+=8；RBP 读失败 → None。

验证命令与结果（本机 Windows x64；D514 轻量自检；不跑全量门/CI 等待）：
- `cargo check -p lanc` → Finished（增量 0.03s）。
- `cargo fmt --check -p lanc` → 无 diff。
- `cargo test -p lanc --bin lanc unwind_codes` → **4 passed; 0 failed**。
- `cargo test -p lanc --bin lanc` → **72 passed; 0 failed**（0.11s；含既有 dap/eval/parser 单测）。
- `cargo test -p lanc --test dap dap_panic_` → **3 passed; 0 failed**（3.58s；收紧后）。
- `cargo test -p lanc --test dap` → **110 passed; 0 failed; 0 ignored**（19.30s；全部 DAP 端到端）。
- `python scripts/doc_budget.py` → failures=0（warnings 为既有 AGENTS/HANDOFF/manifest 体量警告）。
- diff 自审：仅 `crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l9.5/gl-11e-dap-caller-frame-registers-2027-01-01.md`、`docs/l9.5/gl-11e-dap-panic-fault-frames-2027-01-01.md`（追加更新）、`docs/l9.5/open-issues-2027-01-01.md`（追加 ISS-20270101-05）；无 b29 WIP/核心/emit.rs；无 `git add -A`/reset/clean；只推 main。

## 5. 诚实边界（不称 clean / 不夸大）

1. **volatile 寄存器不可恢复**：RAX/RCX/RDX/R8..R11 被调函数可任意覆盖，PE unwind 信息不保存它们；调用者帧 Registers 如实显示「不可用」，`evaluate $rax` 等明确报错（不返回当前帧值）。已恢复的是 RIP/RSP/RBP + RBX/RSI/RDI/R12..R15（以及 unwind codes 若显式保存的其它寄存器）。
2. **`$rip`（调用者帧）= 调用指令地址（`call_pc`）**：与该帧显示源码行一致；不是返回地址（`ret` 指向下一条指令）。属显示口径选择，未声称等同硬件 RIP。
3. **RBP 帧**：当前 `-g`/`-g -O2` 实测 Man 函数均为 RSP 帧（`DW_AT_frame_base = DW_OP_reg7 RSP`）；RBP 帧恢复路径沿用既有 unwind（PUSH_NONVOL/SAVE_NONVOL info=5 + SET_FPREG），由新单测覆盖；未在 Man RBP 帧样本上端到端验证（旧测试注释「outer 取址大局部 → RBP 帧」与当前实测不符，未改历史注释）。
4. **多帧仍是 PE `.pdata`/`.xdata` 启发式，非 DWARF CFI**：CHAININFO 链式 unwind 停止展开；内联/尾调不显示；仅 Man 函数帧（到 CRT 停）；单线程目标验证（Man 尚无线程原语）。
5. **既有引用边界保留**：`100+1`（ref=101）沿用旧校验（frame=1 被允许，历史行为未动）；新 `200+N` 严格 N≥2；未停止仍空；聚合 ref≥1000 越界仍空（既有边界）。未新增能力位；DAP 客户端是否展示调用者帧 Registers 取决于其 UI。
6. **未做/需其它写域**（已登记 `ISS-20270101-05`，P2，非阻塞）：DWARF CFI/`.eh_frame`（当前 exe 无 FDE；PE `.pdata` 为平台 unwind 表，若验收按 CFI 字面口径需 codegen 发 CFI + DAP 解析或 Lead 裁定等价）；Linux/跨平台 DAP 后端；裸机/QEMU 串口故障帧；panic 文本/位置载荷（需 codegen/MIR/规范）。
7. **GL-11e 未关闭、Gate-L NOT_PASSED、GAP-24 未关、IR-83 OPEN**；本轮不称 clean/安全/1.0；无付费；triage task-148 flake 本轮未复现（不称 clean）。

## 6. 证据 / 关联

- 代码：`crates/lanc/src/dap.rs`（`FrameRegs`/`FrameInfo.regs`、`apply_unwind_codes`、`unwind_step`/`unwind_frames`、`frame_register_values`/`register_variables_for_frame`、scopes/variables/evaluate 分支、头注释）；测试：`crates/lanc/tests/dap.rs` 上述更新 + `crates/lanc/src/dap.rs` `mod tests` 4 个 `unwind_codes_*`。
- 切片 1：`docs/l9.5/gl-11e-dap-panic-fault-frames-2027-01-01.md`（含 §7 ISS-03 修复更新）；commit `4110fd85e`。
- ISS-03 修复：fixer `3376fbaae`；open-issues `ISS-20270101-03` FIXED（由 fixer/Lead 回填，本线未覆盖）。
- 剩余缺口：`docs/l9.5/open-issues-2027-01-01.md` **ISS-20270101-05**（交 Lead 排期）；`规划清单/Man三环Gate清单.md:179/207`；`dap.rs` 文件头「范围」「明确没做」。
- 本切片**不是** GL-11e 完成/验收/clean 声明；不关 Gate-L/GAP-24/IR-83；不新开 P0。
