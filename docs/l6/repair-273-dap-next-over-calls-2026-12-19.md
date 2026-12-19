# 待修专项第 273 轮：DAP `next` 越过调用（直接/间接，含 REX）+ 调试行表新发现（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度按惯例 130→160）。
> 轮次：第 273 轮 = 项目 **131/160**（续期窗口第 1 轮）；修复 AI 目标：续期窗口 30 轮。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 “`lanc dap` 当前剩余边界 → `next` 间接调用识别（REX/复杂寻址可能退化成 `stepIn`）”。
> **隔离说明**：主线 AI R7/40 WIP 期间（`l-frontend/src/diag.rs`、`l-hir/src/resolve.rs`、`l-mir/src/lower.rs`、`lanc/tests/const_assert.rs`、docs）；本轮只改 `crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`（+ 证据/待修镜像），不碰主线文件。

## 1. 问题（实测复现）

`next` 只有在**断点正好落在 `call` 指令上**时才走 `call_return` 跳过调用；若从行首指令开始（如 `let a = f(5i64)` 行首是加载指针的 `mov`），`next` 用 TF 逐指令单步，单步执行 `call` 后 RIP 已在被调函数内（`new_fn != from_fn`）→ **直接 stepIn**。实测第 273 轮前：

| 调用形式 | 断点行 | `next` 落点（修复前） | 期望 |
|---|---|---|---|
| `let a = f(5i64)`（fn 指针） | 行首 | 行 3（误入 panic/callee 行表） | 下一行 |
| `let b = d.run(4i64)`（`&dyn Trait` 方法） | 行首 | 行 13（`impl run` 体内） | 下一行 |
| `let c = g(2i64)`（闭包） | 行首 | 行 24（闭包定义行） | 下一行 |
| `let e = h(3i64)`（`&dyn Fn`） | 行首 | 行 23（见 §4 行表异常） | 下一行 |
| `let z = double(3i64)`（直接调用） | 行首 | 同样 stepIn（无断点在 call 上） | 下一行 |

## 2. 修复（`crates/lanc/src/dap.rs`）

1. **纯函数 `call_return_offset(bytes) -> Option<usize>`**（`#[cfg(any(windows, test))]`，非 Windows 可单测）：
   - 直接调用 `E8 rel32` → 5；
   - 间接调用 `FF /2`（`call r/m64`）、`FF /3`（far call）→ ModRM + SIB + disp8/disp32（`x86_call_len(bytes, pos)`，`pos` 指向 `0xFF`）；
   - **前缀**：REX（`0x40..=0x4F`，如 `41 FF D0`=`call r8`、`41 FF 50 10`=`call [r8+0x10]`、`41 FF 54 24 08`=`call [r12+8]`）、操作数/地址大小（`66`/`67`）、段前缀（`26/2E/36/3E/64/65`）；
   - 非调用（`FF /4`=`jmp`、`FF /0`、`ret`、`nop`、普通指令、缺字节）→ `None`；
2. `Debugger::call_return`：读 12 字节（失败退回 8 字节，仍失败返回 `None`）→ `call_return_offset` 得长度 → 返回地址 = `addr + len`；
3. `on_single_step`：StepState 单步时若当前 RIP 是调用指令 → **不执行它再进 callee**，改为在返回地址下临时断点（若返回地址已有用户断点则不重复下）；保留 `StepState`；TF 关、继续；
4. 同一源码行续步：`call` 后返回地址仍落在**同一源码行**（call 后还有本行指令，如 `let x = f(1) + g(2)`/参数物化）时——`on_breakpoint` 命中临时断点若 `line(addr) == step.from_line` → 不报停，TF 开继续单步，直到行变化（`next` 的“下一行”语义）；
5. `resume` 两处 `Next` 分支（断点在 call 上 / 非断点单步遇到 call）：设置 `StepState{from_line, from_rip}` 再下临时断点（配合 4）；返回地址已有用户断点则不重复下临时断点；
6. `on_breakpoint` 临时断点命中：先比对 `StepState` 同行续步，否则清 `step`、按 `step` 报停。

## 3. 回归（dap 41→**42**；bin 单测 59→**60**；全仓 1379→**1381** 预期）

- 单测 `dap::tests::decodes_call_instruction_lengths`（22 断言）：`E8`；`FF D0`/`FF 50 10`/`FF 15 disp32`；SIB `FF 54 24 08`/`FF 14 24`；REX `41 FF D0`/`41 FF 50 10`/`49 FF D2`/`48 FF 10`；多前缀 `67 41 FF 50 10`；非调用 `FF E0`(jmp)/`FF C0`/`C3`/`90`/`48 89 E5`；缺字节；
- 端到端 `crates/lanc/tests/dap.rs::dap_next_steps_over_indirect_calls`：
  - 程序：`double`、`trait Op/Add`、`f: fn(i64)->i64 = double`、`d: &dyn Op = &o as &dyn Op`、闭包 `g`、`h: &dyn Fn(i64)->i64 = &g as &dyn Fn(i64)->i64`；
  - 断点：`let a = f(5i64)`、`let b = d.run(4i64)`、`let c = g(2i64)`、`let e = h(4i64)`；
  - 流程：`next` 依次停在下一行（`let q = double(2i64)` → `let o = Add(3i64)` → `let n = 7i64` → `let h = ...` → `return ...`），`reason=step`；并在每步后 `evaluate` 验证调用已执行：`a`=10、`q`=4、`b`=7、`c`=9、`e`=11；运行期 `exitCode` 41（10+7+9+11+4）；
  - 说明：`e = h(4i64)` 用 4 而非 3——避免与 `Add(3i64)` 同字面量触发 §4 的 LLVM 行表回跳（见下）；该异常另记待修，不写进 DAP 断言（DAP 不做错误补偿）。
- 既有 DAP 41 测试全过 → **42**；bin 单测 59 → **60**；`cargo test -p lanc --test dap` 42/42、`--bin lanc` 60/60、`fmt --check` 0、`cargo clippy -p lanc --all-targets -- -D warnings` 0。

## 4. 新发现（非 DAP 逻辑；记入待修，留主线/后续）

**同一函数内“结构体字面量字段用过的整数字面量”再次作为调用实参时，LLVM 把实参物化指令的调试行归到首次出现行 → DWARF 行表回跳，`next` 会跳到旧行。**

- 复现（最小）：`struct Add { k: i64 }` + `fn take(x: i64) i64 { return x }` + `let o = Add(3i64)`（行 10）+ `let z = take(3i64)`（行 11）；
  - IR 正确：`store i64 3, ptr %t1, !dbg !900003`（line 10）、`%t3 = call i64 @l.take(i64 3), !dbg !900004`（line 11）；
  - DWARF 行表：`0x…104a:10`，`0x…1058:11`，**`0x…105c:10`（`movl $0x3, %ecx` = `take(3)` 的实参物化）**，`0x…1061:11`（`call l.take`）→ 行表 11→10→11 回跳；
  - 原 DAP 复现：`Add(3i64)`（行 23）+ `h(3i64)`（行 33）→ 行表 `0x…1287:23` 夹在 33 之间；`next` 从行 33 跳到行 23。
- 触发矩阵（实测）：**仅当同值字面量先出现在结构体字面量字段**（如 `Add(3i64)`/`Add(4i64)`）后，又在后续调用实参出现（`take(3)`、`h(3)`、`d.run(4)`、`g(4)` 等）；若先前只是调用实参（`double(4)` 后再 `h(4)`）、局部变量字面量（`let k=5` 后 `h(5)`）、或值不同（`Add(9)`+`h(3)`、`Add(3)`+`h(4)`）则**不触发**；
- 影响：`next`/步进在命中该行表回跳时会跳到旧行（语义上仍停在同一语句的实参物化处，未执行错代码）；`-g` 调试信息质量（GAP-24 调试信息）问题，**非 DAP 逻辑缺陷**（行表本身回跳，任何调试器都会跳）；
- 根因层：IR 的 `!dbg` 正确，异常发生在 LLVM 后端常量物化机器指令的调试位置（`movl $0x3, %ecx` 继承更早 `store i64 3` 的行）；修需改代码生成/IR 物化策略（核心区，修复 AI 不碰），留主线/后续；DAP 不做“回跳补偿”；用户规避：实参用变量或不同字面量。
- 待修清单已加“已知调试信息限制（第 273 轮发现）”条目（含复现/矩阵/规避）。

## 5. 验证 / 提交 / 协作纪律

- 未并发跑全量 `scripts\check.cmd`（协作规则；主线/Lead 收口；CI 全量覆盖）；
- 协作：写待修清单前抢 `ai-write.lock` → 重读最新 → 改 → 原子写 → 释放；只 `git add` 自己文件（`dap.rs`、`tests/dap.rs`、本证据、待修镜像）；不运行 `github-sync.ps1`/`sync-workspace.ps1`；不碰主线 WIP；
- 提交/CI：见收口报告（如实记录；`19f95f7` 之后新提交）。

## 6. 仍待修（下一轮起，待修清单 §3.2）

- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`*p.f()` 方法调用、函数调用（观察用求值；不执行任意调用）；fn 指针/闭包 DWARF 类型（需 `l-codegen-llvm`）；payload 不可表示边界；**已知调试信息限制（同字面量行表回跳，§4）**；`next` 不越过尾调用/`jmp` 链；行内多调用逐个停在该行；
- `lanc test`：`String`/聚合断言（设计门，OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
