# Open Issues 队列（D514；2027-01-01 清单优先模式）

> 用途：实现阶段中，b29 自查发现**既有代码问题/超范围 bug/需要独立修复的问题**时写入本队列，由 Lead 派另一个 AI（fixer）修复；b29 继续写下一项。
> 规则：① 当前项新写代码自查没过，由 b29 当场改到能编译/通过，不进本队列；② 本队列的问题不删失败测试、不掩盖、不 waiver P0；③ fixer 修复前确认写作用域，避免与 b29 当前切片冲突；修完回填 commit/验证，未验证不得标 FIXED；④ Lead 只登记/分派/验收，不写 Man 代码。

## 队列

- **ISS-20270101-01**｜2027-01-01 / 来源：b29 GL-04b S1 相关回归（`cargo test -p l-frontend`）｜严重度 P1（既有契约测试与 D508 瘦身后文档漂移）｜状态 **FIXED**（fixer `add72c116`；Lead 复核通过：`cargo test -p l-frontend --test grammar_contract` 5/5；归档逐字断言保留）
  - 现象：`cargo test -p l-frontend --test grammar_contract` 的 `grammar_doc_copy_is_in_sync_with_machine_readable_copy` 失败：`05 文档缺少 BEGIN 标记：(* === BEGIN man-grammar.ebnf === *)`（其余 4 项通过）。
  - 复现：`cargo test -p l-frontend --test grammar_contract grammar_doc_copy_is_in_sync_with_machine_readable_copy`。
  - 期望：05 正文仍含 BEGIN/END 机器可读 EBNF 块且与 `docs/spec/man-grammar.ebnf` 逐字一致；或契约测试改为读取 D508 归档副本/新位置（契约与瘦身口径二选一并同步）。
  - 实际：D508 瘦身（`5aaf57830`，12:26）把 05 §4.1.1 移入 `docs/l9.5/archive/token-slim-2027-01-01/`（`设计文档/05-语法完整文法.md:870` 注明“权威 EBNF 见 §4.1 与 docs/spec/man-grammar.ebnf”），契约测试仍强制 05 正文含 BEGIN/END 标记。
  - 疑似文件/行：`crates/l-frontend/tests/grammar_contract.rs:386-414`；`设计文档/05-语法完整文法.md:870`；`docs/spec/man-grammar.ebnf`。
  - 是否阻塞当前切片：**否**（与 GL-04b 泛型实现无关；S1 定向 `generics` 3/3 通过）。
  - fixer 修复 commit/验证：`add72c11`。修法（最小、不弱化契约）：不恢复 05 正文块（避免与 D508 瘦身口径冲突/重新膨胀）；契约测试改为「05 正文若含 BEGIN/END 则直接校验正文；否则强制 05 正文保留 D508 归档指针（`docs/l9.5/archive/token-slim-2027-01-01/05-语法完整文法.md`），读取归档副本的 §4.1.1 块并与 `docs/spec/man-grammar.ebnf` 逐字比对（`trim` 首尾空白，与原契约同）」。归档块实测与机器可读文件逐字一致（5937 字节）。验证：`cargo test -p l-frontend --test grammar_contract` → 5 passed / 0 failed；`cargo fmt -p l-frontend -- --check` → exit 0。未改 `crates/l-frontend/src/**`、05 正文、归档与 `docs/spec/man-grammar.ebnf`。剩余风险：无；归档指针脱链或回填块漂移均会被该测试捕获。

- **ISS-20270101-02**｜2027-01-01 / 来源：std-host GL-08 新文件基础（G8-0 分片 1 + G8-1 分片 2 + G8-5 前置分片 3 + G8-0 Pool 分片 4，非 bug）｜严重度 P2（非阻塞；需 compiler core / 根 Cargo 接入协调）｜状态 OPEN（待 Lead 排期/交 core writer；Lead 已记录：待 b29 GL-04b 稳定后由 core writer 接 `std/` 进 `lanc`/根工作区；本线独立运行时切片已告一段落，停等接入）
  - 现象：独立运行时基础 `std/`（`man-core`/`man-alloc`/`man-platform`/`man-std`；G8-0 31（含 Pool 5）+ G8-1 16 + G8-5 前置 8 = 55 tests）可独立构建测试，但尚未被 `lanc` 与根工作区消费：无 Man 可见 `std` 模块（`use std`、`::` 限定路径、`std` 包声明/解析未实现）；`PlatformSpec`/`E-PLATFORM-*` 仅有独立运行时参考，未进 compiler `codes::ALL`/TargetSpec/诊断发射；`String`/`Vec`/`alloc` 内建仍直连 `malloc`+`l.panic`，未接 `try_*`/`AllocError`/分配器抽象；`#[global_allocator]` 与 freestanding 分配器注入未实现；`Pool<T,N>` 仅 Rust 运行时参考、Man 可见泛型池/`Cap<Region>` 未做；根 `Cargo.toml`/`Cargo.lock` 未包含 `std/`（本线未改，避免与 b29 WIP 抢写）。G8-1 host API、G8-5 PlatformSpec 参考与 Pool 仅在独立 Rust 运行时层（本机 Windows 实跑；Linux 仅编译检查），非 Man 端到端；G8-2 thread/time/stdio 仍等 GL-04b/c 未做。
  - 复现：`cargo test --manifest-path std/Cargo.toml`（独立 55/55 pass，Windows；Linux musl 目标 `cargo check` 通过但未实跑）；`lanc` 侧仍无 `std` 可用路径（24 章 §5.1 全 ⬜）。
  - 期望：① Lead 决定何时把 `std/` 接入根工作区/CI（或保持独立 job）；② core writer 后续在 `lanc` 暴露 Man 层 `std`、`PlatformSpec`/`E-PLATFORM-*`、内建 helper 的 `try_*`/OOM 注入接线；③ 当前独立切片不阻塞 GL-04b/GL-08 后续规划。
  - 实际：G8-0 运行时不变量（含 `Pool<T,N>`/`Slot<T>` 固定池）、G8-1 运行时参考（Path/io::Error/fs/File/process/env/String 文本）与 G8-5 前置（PlatformSpec 能力矩阵/E-PLATFORM 计划码/能力门/来源规则）已独立落地并自测；Man 端到端与编译器诊断/目标解析未做。证据：`std/README.md`、`docs/l9.5/gl-08-host-std-slice{1,2,3,4}-2027-01-01.md`、`std/crates/*/tests/*.rs`。
  - 疑似文件/行：`crates/l-codegen-llvm/src/emit.rs`（malloc/l.panic helper；未改）；compiler 诊断码表（未改）；根 `Cargo.toml`（未改）；`std/crates/**`（本线新文件）。
  - 是否阻塞当前切片：**否**（独立切片已完成并自测通过；GL-08 仍未关闭）。
  - fixer 修复 commit/验证：不适用（非 bug；待 Lead/core writer 接入）。本线独立运行时切片（55 tests）已告一段落，无更多不依赖 compiler 的独立运行时项，停等接入；G8-2 需 GL-04b/c、G8-4 需 compiler 支持。
  - **回填（2027-01-01，主线 AI 接手后 G8-5a）**：编译器侧已接第一刀——`PlatformSpec`（`l-types`；由有效目标 triple + `--freestanding` 决定）+ `resolve_with_platform` + `use std` 能力门（`has_os=false` → `E-PLATFORM-STD-UNAVAILABLE`，已进 `codes::ALL` 104→105；host 仍 `E-LIB-NOT-FOUND`）；证据 `l-types/tests/platform.rs` 7、`lanc/tests/platform.rs` 8；报告 `docs/l9.5/gl-08-platform-spec-wiring-2027-01-01.md`。**仍 OPEN**：Man 可见 `std` 模块、其余 8 个 `E-PLATFORM-*`、`try_*`/`AllocError`/`#[global_allocator]` 注入、`lanc env --json` 的 `std`/doctor D3、`std/` 进根工作区/CI（仍待 Lead 决：可保持独立 job）、G8-2/G8-4；GL-08/GAP-17/GAP-20 未关。

- **ISS-20270101-03**｜2027-01-01 / 来源：dap-debug GL-11e panic 故障帧（DAP 实测；非 DAP 代码 bug）｜严重度 P2（调试信息行号/局部可见性质量；非 P0）｜状态 **FIXED**（fixer `3376fbaae`；Lead 复核 `cargo test -p l-codegen-llvm --test panic_debug_loc` 1/1 通过；fixer 报 `dap_panic_` 3/3 + DAP 实测 boom:10/m 可见）
  - 现象：Man panic 的冷路径 `call @l.panic` 在 DWARF 行表（`llvm-dwarfdump --debug-line`）里归到**函数声明行**，不是溢出/越界表达式所在行。DAP panic 故障帧因此把 panic 调用者帧显示为声明行（实测 `l.boom` 第 8 行 `fn boom(x: i64) i64 {`，而不是第 10 行 `return m + x`）；按源码块可见性启发式，声明行之前的局部（`m`，声明行 9）在该帧 Locals/`evaluate` 不可见（只列参数 `x`）；`l.mid`/`main` 调用帧行号正常（14/19）。越界 panic 同样把 `call @l.panic` 归到函数声明行（实测 `l.boom` 第 8 行）。
  - 复现：源 `fn boom(x: i64) i64 { let m = 9223372036854775807i64; return m + x }` + exit(9) panic handler；`target/debug/lanc -g -o t.exe t.man`；`llvm-dwarfdump --debug-line t.exe` 见 `0x...1038 line 10` 后 `0x...1070 line 8`、`0x...1075 line 10`；`llvm-objdump -d t.exe` 见 `callq l.panic` 在 `0x...1070`（映射 line 8）。现成测试：`cargo test -p lanc --test dap dap_panic_` 的 `dap_panic_fault_frame_and_exception_info`（帧行号断言允许 [声明行, panic 表达式行] 区间）；`dap_panic_hidden_breakpoint_is_restored_on_detach` 不依赖行号。
  - 期望：`call @l.panic` 冷块/陷阱块带 panic 表达式所在源码行的 debug location（`--debug-line` 该地址映射 `return m + x` 行；越界场景映射 `a[i]` 行），使 DAP 调用者帧行号指向 panic 发生行、此前声明的局部可见。
  - 实际：行表/冷块归到函数声明行；DAP 如实报 DWARF 行表（不伪造）。帧名/多帧栈/Locals（参数与之前可见局部）/`evaluate`/`exceptionInfo`/`continue`/`detach` 均工作（`cargo test -p lanc --test dap`：109 passed）。
  - 疑似文件/行：`crates/l-codegen-llvm/src/emit.rs`（`Rvalue::OverflowFlag` 约 7637+ 的 trap/panic 冷块；`call void @l.panic()` 处；越界/除零/分配失败同类）；或 MIR→LLVM 的 debug location 传递。DAP 侧未改。
  - 是否阻塞当前切片：**否**（panic 故障帧主功能已实现并定向测试；仅行号精度与声明行前局部可见性受限；本项 open-issue 跟踪，不关闭）。
  - fixer 修复 commit/验证：`3376fbaa`（fix，仅 `crates/l-codegen-llvm/src/emit.rs` + 新回归测试 `crates/l-codegen-llvm/tests/panic_debug_loc.rs`）。根因：`lower.rs` 把溢出/越界/除零等检查分支到**函数级共享 trap 块**（`[Panic] + unreachable`），其唯一 `call @l.panic` 的 span 落回函数声明行。修法（emit 写域内最小、非 `-g` IR 不变、语义不变）：`-g` 下为每个指向纯 panic 块的前驱分支发一个局部冷桩（`call void @l.panic()` + `unreachable`），指令沿用该前驱块末条语句的 `; @dbg`（即触发检查的表达式行）；原共享 trap 块已无入边则跳过，避免行表残留“声明行 → call @l.panic”。验证：`cargo test -p l-codegen-llvm` 40 passed（含新 1）；`cargo test -p l-codegen-llvm --test panic_debug_loc` 1 passed（boom 溢出→`return m + x` 行、mid 同行两检查→该行、pick 越界→`return a[i]` 行）；`cargo test -p lanc --test dap dap_panic_` 3/3；相关子集 `dap_hits_a_line_breakpoint_and_reports_the_frame`、`dap_exception_stop_and_exception_info` 通过；`cargo fmt -p l-codegen-llvm -- --check` exit 0。DAP 实测（`lanc dap` 真实协议 + repro 源）：`stopped` 文本 `l.boom:10`；stackTrace `l.panic:4 / l.boom:10 / l.mid:14 / main:19`；`l.boom` Locals `m=9223372036854775807, x=5`；`evaluate m` 成功；continue 后 `exited exitCode=9`。DWARF 行表复核：原 `0x...1070 line 8` 行消失，`callq l.panic` 地址落入 `...1038 line 10` 行区间。未改 `crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`crates/l-mir/src/**`；既有 `dap_panic_fault_frame_and_exception_info` 的宽松区间断言未收紧（dap-debug 写域），由新代码生成回归测试锁定行号。


- **ISS-20270101-04**｜2027-01-01 / 来源：manual-writer GL-05 文档对照（`scripts/contract-bi.ps1 -CheckOnly`）｜严重度 P2（文档-源码不一致；非阻塞）｜状态 **OPEN**（待 Lead/GL-07 归类；本线未改 03/18/源码）
  - 现象：`contract-bi.ps1 -CheckOnly` 报 `[WARN] source_only_types: source builtin types not in 03 BI table: Once, SpinLock`。源码内建类型 `Once`/`SpinLock` 已实现并由 resolver 识别（另有 `spin_new`/`spin_lock`/`once_new`/`once_get`/`call_once` 等 source-only 函数名），但 03 §5 BI 表（32 条）与 18 §7 BI-INDEX 未收录它们；用户只读 03/18 或 `19` §3 时不会看到这两个类型（`19` §3 只注明 source-only WARN，未列语义/签名）。
  - 复现：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -CheckOnly`（2027-01-01：`0 fail, 1 warn, 2 info`；03 32/85；18 §7 32/85；source funcs 131/types 33）。
  - 期望：① Lead/GL-07 决定：把 `Once`/`SpinLock` 归为 planned/未承诺（不进 BI，但在 03/18/教程明确“不得当用户可用”），或补入 BI 概念索引（需改 03/18，属 Lead/GL-07 写域）；② 若它们已用户可用，教程/参考手册（`09`/`12` 章）应补最小可用说明；当前文档按“部分源码内建名存在、非本教程用户可用承诺”保守处理。
  - 实际：`Once`/`SpinLock` 等存在；03 BI 表未列；`19` §3 只注明 WARN；本线不改 03/18/源码。GL-07 仍为 CLOSED（D385；F1 限定下 BI 仅生成化、source-only 列明）；不新开 IR、不阻塞 GL-05/GL-04b。
  - 疑似文件/行：`设计文档/03-关键词、属性、内建名与语法总表.md` §5；`设计文档/18-附录：诊断码、属性、关键字、CLI总表.md` §7；`crates/l-hir/src/resolve.rs`（`Once`/`SpinLock`/`spin_*`/`once_*`）；`docs/manual/19-complete-list.md` §3。
  - 是否阻塞当前切片：**否**。
  - fixer 修复 commit/验证：不适用（非代码 bug；文档/BI 归类需 Lead/GL-07 决定；本线只记录）。

- **ISS-20270101-05**｜2027-01-01 / 来源：dap-debug GL-11e DAP 切片 2 盘点（非 DAP 代码 bug；GL-11e/GAP-24 剩余需求缺口，需 codegen/平台/裸机写域）｜严重度 P2（非 P0；不阻塞当前 DAP 切片）｜状态 OPEN（交 Lead 排期/裁定）
  - 现象/缺口（GL-11e 中 DAP-only 无法独立完成的部分；DAP 车道 1/2 切片已做 PE 展开多帧/调用者帧 Locals+`$reg`/Registers 非 volatile 恢复/panic 故障帧）：
    1. **CFI**：`crates/lanc/src/dap.rs` 多帧只用 PE `.pdata`/`.xdata` 启发式（Windows x64）：`-g` 产物 `llvm-dwarfdump --debug-frame` 无 FDE（仅头）；`.pdata` 有 RUNTIME_FUNCTION、`.xdata` 为 unwind codes；无 DWARF `.debug_frame`/`.eh_frame` 解析；CHAININFO 链式 unwind 停止，内联/尾调不显示。Gate 清单 GL-11e 写「CFI」：若验收按 DWARF CFI 字面口径，需 codegen 发 CFI + DAP 解析（或 Lead/验收确认 Windows PE `.pdata`/`.xdata` 是否可作平台等价证据）。
    2. **跨平台/Linux DAP**：`dap.rs` 为 `#[cfg(windows)]` 后端；非 Windows `serve()` 不支持；Linux 需另写调试后端（ptrace/`waitpid`/寄存器/断点/展开）+ 端口 DAP 协议层（当前协议/求值/变量格式化大量依赖 Windows 结构；不是小改）。
    3. **裸机/QEMU/串口 panic 故障帧**：无串口/半主机故障帧协议、无 QEMU gdbstub 接入；当前 panic 故障帧仅 Windows x64 本地进程。
    4. **panic 消息/位置**：`#[panic_handler] fn on_panic() !` 无参；DAP 只能报 `panic 故障帧` + 调用者帧/行号/可见局部（ISS-03 修复后行号=panic 表达式行）；要显示 panic 文本/表达式值需 codegen/MIR 传载荷或规范扩展（DAP 写域外）。
  - 复现/核对：`grep -n "fn serve\\|cfg(windows)\\|unwind_step" crates/lanc/src/dap.rs`；`llvm-readobj --sections <exe>` 仅 `.pdata`/`.debug_info`/`.debug_line`（无 `.debug_frame`/`.eh_frame`）；`llvm-dwarfdump --debug-frame <exe>` 无 FDE；`cargo test -p lanc --test dap` 110 passed（本机 Windows x64；不代表 CFI/跨平台）。
  - 期望：Lead 裁定/排期：① GL-11e「CFI」验收口径（DWARF CFI 真做 vs PE unwind 等价证据）；② Linux DAP 后端（平台/codegen 写域，可与 DAP-only 切片并行立项）；③ 裸机串口 panic 帧协议；④ panic 载荷传参（MIR/codegen/规范）；DAP 车道继续做不依赖它们的 DAP-only 项。
  - 实际：DAP 切片 1（panic 故障帧）+ 切片 2（调用者帧非 volatile `$reg`/Registers，含 `apply_unwind_codes` 单测）已完成并验证；本项不阻塞；DAP 车道未改 `emit.rs`/前端/核心。
  - 疑似文件/行：`crates/lanc/src/dap.rs`（`serve()`、`#[cfg(windows)]`、`unwind_step`/`apply_unwind_codes`）；`crates/l-codegen-llvm/src/emit.rs`（CFI/panic 载荷；未改）；`规划清单/Man三环Gate清单.md:179/207`。
  - 是否阻塞当前切片：**否**（GL-11e 未关闭；需 Lead 裁定口径与排期，不新开 IR/P0、不 waiver）。
  - fixer 修复 commit/验证：不适用（需求缺口，非既有 bug；fixer 若接 CFI/平台项需 Lead 先定写域/验收口径，勿与 b29 WIP 抢写）。

- **ISS-20270101-06**｜2027-01-01 / 来源：dap-debug GL-11e DAP 切片 3「完整变量」盘点（非 DAP 代码 bug；DWARF 变量覆盖缺口，需 codegen/MIR 写域）｜严重度 P2（调试信息质量；GL-11e/GAP-24 完整变量剩余；非 P0）｜状态 **OPEN（子项 2 全局/静态变量 emit DWARF DIE + DAP Globals/evaluate 端到端已完成；全局 decl_line 已完成（2027-01-01：DWARF `DW_AT_decl_line`/`file`；DAP 尚未读取/暴露声明行）；子项 1 Box/HashMap、子项 3 print 行仍待）**
  - 现象（DAP 只能显示 DWARF 发出的 DIE；以下变量当前 `-g` 产物**没有** DIE，DAP Locals/evaluate 看不到，非 DAP 可独立修）：
    1. **`Box<T>` / `HashMap<K,V>` 局部变量无 DWARF 变量/类型 DIE**：实测源 `let b: Box<i64> = box_new(42i64); let bv = *b; let mut m: HashMap<i64,i64> = hashmap_new(); hashmap_insert(m,7i64,70i64); let mv = hashmap_get(m,7i64); ...` → `llvm-dwarfdump --debug-info` 只有 `bv/mv/o/ov/r/rv/z`，**没有 `b`/`m`**（`emit.rs` 的 DWARF 变量发射只覆盖其支持类型）；DAP `variables ref=2` 不列 `b`/`m`、`evaluate b/m` 报「未知变量」（实测 probe4/probe b2）。
    2. **全局/静态变量无 DWARF DIE**：实测 `const C: i64 = 7i64; static mut G: i64 = 5i64` → `--debug-info` 只有 main 内 `y`，无 `G`；`llvm-readobj --symbols`/`llvm-nm` 有符号 `G`（@0x140075000 .data）。DAP 无 Globals 作用域/不能 evaluate 全局（`Box`/`HashMap` 之外，`static` 的 `#[no_mangle]`/可变访问语义也未在 DWARF 表达）。
    3. **`print(...)` 等运行时调用行在 `-g` 行表无独立行**：实测 `print("in=@{used}")`（第 9 行）无行表行，调用归到前一行 8 → 断点设在该行不解析（本轮测试改在 `let used = ...` 第 8 行；与 DAP 无关）。
    - 反面（已正常，无需改）：结构体字段里的数组 `[[i64;2];2]`/`[Inner;2]`/`[i64;5]`、`Vec<i64>`/`Vec<Inner>`、`String`、带载荷枚举、嵌套结构体、`&[i64]`/`&[Point]`/`&[String]`/`&[&str]` 切片、`Option/Result` 局部（使用后）均能显示/展开/evaluate（探针 `dap-probe` 实测；无代码改动）。
  - 复现：`crates/lanc/src/dap.rs` 头「明确没做」；临时源见本报告 §盘点（`Box`/`HashMap` 与 `static mut G`）；`target/debug/lanc -g -o <exe> <src>`；`llvm-dwarfdump --debug-info <exe>` 核对 DW_TAG_variable 列表；DAP `variables`（ref=2）/`evaluate` 实测缺变量。
  - 期望：codegen/MIR 为 `Box<T>`/`HashMap<K,V>` 等内建泛型及 `static`/全局变量发 DWARF `DW_TAG_variable`（+ 类型 DIE / `DW_OP_addr` 位置）→ DAP 再按 DWARF 显示 Globals/变量（DAP 侧可后续加 Globals scope/`evaluate` 全局名；无需 source/symbol 启发式）。`print` 调用行保留源码行以支持行断点。
  - 实际：DAP 侧如实不显示无 DIE 变量；本轮未改 `emit.rs`/MIR；DAP-only 切片 3 改为修词法块位置隐藏（见 `docs/l9.5/gl-11e-dap-scope-fix-and-variable-inventory-2027-01-01.md`）。
  - 疑似文件/行：`crates/l-codegen-llvm/src/emit.rs`（DWARF 变量/类型 DIE 发射、runtime 调用 dbg 位置）；`crates/l-mir`/`l-types`（内建泛型类型信息）；DAP 侧后续 `crates/lanc/src/dap.rs`（Globals scope/parse 未做）。**勿与 core-2 当前 OQ-U-05 位域 WIP 抢写**。
  - 是否阻塞当前切片：**否**（GL-11e 完整变量剩余；非 DAP 单线可独立；不新开 P0/IR）。
  - fixer 修复 commit/验证：待定（需 Lead 排期；core-2 或 fixer 写域；修后可让 DAP 加 Globals/Box/HashMap 回归测试）。
  - **2027-01-01 更新（dap-debug emit-only 切片；Lead 指派）**：**子项 2（全局/静态变量 DWARF DIE）已修 emit 侧**——`crates/l-codegen-llvm/src/emit.rs`：`-g` 下为 `mir.globals` 发 `DIGlobalVariableExpression`+`DIGlobalVariable`+类型 DIE，`@G` 挂 `!dbg`，`DICompileUnit.globals` 列出 expr；类型不可用 DWARF 表示时不挂（旧行为）；非 `-g` IR 不变。实测 `-g` 产物 `llvm-dwarfdump --debug-info` 出现 `G`/`COUNT`/`P` 三个 `DW_TAG_variable`（`DW_AT_location (DW_OP_addr …)`；`P` 类型 `Point` 结构体 DIE）；新测试 `crates/l-codegen-llvm/tests/global_debug_info.rs` 3 passed（IR 元数据 + `llvm-as` + `llc`/`llvm-dwarfdump` 端到端）；`cargo test -p l-codegen-llvm` 43 passed；`cargo test -p lanc --test dap` 111 passed。报告：`docs/l9.5/gl-11e-global-dwarf-dies-2027-01-01.md`。
    - **仍未做/待后续**：① DAP 侧 Globals scope、`variables` ref、`evaluate` 全局名（`crates/lanc/src/dap.rs`，本切片写域外；需另行 DAP-only 切片，依赖本次 DWARF DIE 已就绪）；② 全局变量无 `DW_AT_decl_line`（`MirGlobal` 无 span、`DebugSource` 无全局行表；需 MIR/main.rs 补 span，本切片未改）；③ 子项 1 `Box<T>`/`HashMap<K,V>` 局部仍无 DWARF DIE（需 MIR/类型信息/emit 扩展；未做）；④ 子项 3 `print(...)` 行表归因未做（需 MIR/lowering dbg 位置；未做）。子项 2 的 DAP 端到端显示验收仍待 DAP 后续切片；ISS-06 不关闭。
  - **2027-01-01 更新 2（dap-debug DAP Globals 切片；Lead 指派）**：**子项 2 的 DAP 端到端已完成**——`crates/lanc/src/dap.rs`：`parse_globals`（CU 级 `DW_TAG_variable`+`DW_OP_addr`）、`load_globals`/`Adapter.globals`、`format_global_entry`/`global_entries`/`global_variables`；`scopes` 所有帧加 `Globals` ref=3；`variables` ref=3 列表（聚合/载荷枚举带子 ref）；`evaluate` 合并全局名（本地/参数优先遮蔽全局；`P.x` 等路径可用）。实测（`lanc -g` 端到端）：`dap_globals_scope_variables_and_evaluate` 1 passed（G=bump 后 6、COUNT=7、P=Pair{3,4} 可展开；evaluate G=6/G+1=7/COUNT=7/P.x=3；`let G=100` 后 evaluate G=100 而 Globals 仍 6；exit 101）；`cargo test -p lanc --test dap` **112 passed**；`cargo test -p lanc --bin lanc` **75 passed**；`cargo fmt --check -p lanc` 无 diff。报告：`docs/l9.5/gl-11e-dap-globals-2027-01-01.md`。
    - 更新 1 的 ① **已完成**；② 全局无 `DW_AT_decl_line` **已完成（见更新 3）**；仍待：②b DAP 读取/暴露全局声明行（`GlobalVar`，使 Globals 可跳声明行/`::G` 限定）；③ 子项 1 `Box<T>`/`HashMap<K,V>` 局部仍无 DWARF DIE（需 MIR/类型/emit；未做）；④ 子项 3 `print(...)` 行归因（需 MIR/lowering；未做）。ISS-06 仍 OPEN（子项 1/3/声明行 DAP 暴露），不关闭。
    - **2027-01-01 更新 3（core-writer 全局 decl_line 切片）**：**DWARF 全局/静态变量 `DW_AT_decl_line` 已修**——`HirStatic.span`（resolve 记录）→ `MirGlobal.span` → `DebugSource.global_files/global_lines`（`crates/lanc/src/main.rs` 与测试构造器）；`emit.rs` 的 `DIGlobalVariable` 发 `file: !<file_meta>, line: <decl_line>`（多文件 `1000+file_id`；行号 0 时省略 `line`）。测试：`crates/l-codegen-llvm/tests/global_debug_info.rs` **4 tests**（IR 元数据 + `llvm-dwarfdump` 端到端 G/COUNT/P decl_line 6/7/8；新增库文件 `file: !1001, line:` 用例）；`panic_debug_loc.rs` 1；`l-codegen-llvm` **44 passed**；`lanc --test dap` **112**、`--bin lanc` **75**；`lanc -g` 实测 G=5/COUNT=6/y=8（DWARF `DW_AT_decl_line`）。**DAP 侧 `GlobalVar` 尚未读取/暴露声明行**（仍不能从 Globals 跳声明行）；子项 1/3 仍待；ISS-06 仍 OPEN。

- **ISS-20270101-07**｜2027-01-01 / 来源：core-2 OQ-U-05 S5 顺带发现（**非位域引入**；代码生成既有缺陷，自 `6744b442e` GL-04c M1 起）｜严重度 **P1**（静默错值：含 volatile/mmio 字段的结构体）｜状态 **FIXED（Lead/fixer 复核）**（core-2 修复 `b06e31aaa`；fixer 独立复核通过，报告 `docs/l9.5/iss-20270101-07-verification-2027-01-01.md`）
  - 现象：`crates/l-codegen-llvm/src/ty.rs` 的 `llvm_ty` 把 `TyData::Volatile(inner) | TyData::Mmio(inner)` 与 `SpinLock/Once` 并进同一分支 `format!("{{ i64, {} }}", ...)`；而 `layout_of(Volatile<T>/Mmio<T>) = layout_of(T)`。结构体字段偏移按 layout 走字节 GEP，`%struct.N` 却按 `{ i64, T }` 算大小/对齐 → 含 `Volatile<T>`/`Mmio<T>` 字段的**结构体**（含嵌套/数组元素）字段错位，`volatile_read`/`mmio_read` 读不到构造值。裸局部 `let v: Volatile<u32>` 因 alloca 与 load/store 恰好同用错误类型而侥幸通过（既有测试只覆盖局部）。
  - 复现：`struct Mix { a: u8, ctrl: Volatile<u32> }` + `let mut m: Mix = Mix(5u8, volatile_new(7u32)); unsafe { c = volatile_read(m.ctrl) }` → 旧实现 `%struct.0 = type { i8, { i64, i32 } }`（layout 应为 8B），读值不是 7。新测试 `crates/lanc/tests/volatile_field.rs`（2 tests：结构体/嵌套/数组 + 邻居字段不被踩）。
  - 期望/修复：`TyData::Volatile(inner) | TyData::Mmio(inner) => llvm_ty(types, *inner)`；`SpinLock<T>`/`Once<T>` 保持 `{ i64, T }` 隐藏布局不变。
  - 实际：core-2 在 S5 内最小修复（同 `ty.rs`，属 OQ-U-05 代码生成写域；未碰他人 WIP/未改 emit.rs 逻辑）+ 回归。验证：`bitfields` 13/13、`volatile_field` 2/2、`atomics` 6、`shared` 1、`gl04c_m1_asm` 1、`cap_lifecycle` 3、`target32_layout` 3、`l-codegen-llvm` 43、`checks volatile` 2、`checks mmio` 3 全过。
  - 疑似文件/行：`crates/l-codegen-llvm/src/ty.rs:89-93`；回归 `crates/lanc/tests/volatile_field.rs`；相关既有测试 `crates/lanc/tests/atomics.rs`/`checks.rs`（volatile/mmio）。
  - 是否阻塞当前切片：**否**（已修；不新开 IR/P0、不关 GL/Gate）。
  - fixer 修复 commit/验证：独立复核（fixer，2027-01-01）**通过**。审阅：`git show b06e31aaa -- crates/l-codegen-llvm/src/ty.rs` 确认修复把 `Volatile/Mmio` 从 `SpinLock/Once` 的 `{ i64, T }` 分支拆回 `llvm_ty(inner)`，与 `layout_of`（`l-types/src/lib.rs:1132-1135` 透明）一致；`6744b442e` 的 diff 确认回归来源；`is_aggregate`/`VolatileRead/Write`/`llvm_typedefs`/`global_init_text` 同链核对无其它 `{ i64, T }` 误合并。新增独立复核回归 `crates/lanc/tests/volatile_layout_review.rs`（3 tests，仅测试未改 `ty.rs`）：真实 MMIO 寄存器块 `RegBank`、寄存器数组 `Bank{regs:[Volatile<u32>;4]}`（含运行期下标）、按值 ABI（`Volatile<u32>` 标量参数/返回、`Volatile<Word>` 聚合参数/返回）、`Reg{ctrl:Volatile<Word>}`/`ArrReg{data:Mmio<[u8;4]>}`/`Pair` 聚合载荷、元组/枚举载荷，全部 `--run` exit 0 + `size_of`/`align_of`/`offset_of` 校验。验证：`volatile_field` 2 passed；`l-codegen-llvm` 43 passed；`bitfields` 13、`atomics` 6、`shared` 1、`gl04c_m1_asm` 1、`cap_lifecycle` 3、`target32_layout` 3、`const_static` 23、`checks volatile` 2、`checks mmio` 3 全过；`volatile_layout_review` 3 passed；`rustfmt --check` 新测试 exit 0。IR 抽查：`%struct.0 = type { i32, i32, i8, [3 x i8], i16, i16 }`、`%struct.1 = type { [4 x i32], i8 }`、`%struct.2 = type { i8, i32, i16 }`；`make_vol`/`read_vol` 为 `i32`、`make_word_vol`/`read_word_vol` 为 `%struct.0`。残余风险（均非本 ISS-07 P1，详见报告 §4）：① static/global `volatile_new` 初值被 const-eval 显式 `E-UNSUPPORTED`（非静默）；② `-g` 下含 Volatile/Mmio 字段结构体的 DWARF 仅 size 无 member DIE（调试质量，运行期正确）；③ `#[repr(packed)]`+Volatile 在 x86_64 O0/O2 实测正确，但 volatile load/store 未显式 `align 1`，建议 S5/packed 后续切片复核对齐语义。未跑全量门/探针/性能；不关 GL/Gate/IR。

- **ISS-20270101-08**｜2027-01-01 / 来源：`verify-runtime` COMMON-01-2 有界运行态观察（Lead 派发；**非代码 bug**，运行态证据缺口更新）｜严重度 P2（非阻塞；运行态证据仍不完整）｜状态 **OPEN（部分补齐：已补 Windows 本机有界套接字轮询子证据；抓包/断网/发布物/依赖树/第三方审计仍缺）**
  - 本轮已做：2027-01-01 14:37:47.898–14:38:12.392 +08:00，在 Windows 11 本机（非管理员、在线、共享宿主、非 clean VM）对 `target/debug/lanc.exe`（debug；SHA256 `31294cfe…`；观察时 HEAD `2725a829d`；`--version` commit unknown）执行 12 个本地命令（`--version`/`--check`/`--run`/`test`/`lsp` no-op/`dap` no-op/`doctor`/`env`/`new`/`build`/`run`/`fmt --check`），全部 exit 0；用自编 `NetObserver`（Toolhelp32 + `GetExtendedTcpTable`/`GetExtendedUdpTable` 轮询；965 次、平均 25.34ms、最大 140ms；非抓包）按 PID 树跟踪 lanc+子进程（`clang`/`lld-link`/`ld.lld`/`llvm-as`/运行产物等；54 个进程实例、命令窗口 535 次采样），**目标 TCP 监听/外连/UDP 绑定记录均为 0**；正例（独立 Python：loopback TCP、外部 TCP `223.5.5.5:443`、UDP 绑定）全部检出；观察前后 binary SHA 与 `git status` 未变。
  - 仍缺/不声称：无管理员，`pktmon` exit 5；无 tshark/tcpdump/Wireshark/防火墙日志；无全包捕获/载荷/DNS 内容；轮询可能漏检短于 ~25–140ms 的连接与短命 UDP；本机在线且有 87 行系统噪声、其他车道 63 个 lanc + 248 个工具链 PID（已排除归因）；仅 debug CLI、Windows x64、12 命令/24.5s；未覆盖安装器/IDE/LSP 客户端/发布物/依赖树/SBOM/第三方审计/断开网络/长时运行；**不写“运行态无遥测已证/绝对零外连/clean”，不签核 COMMON-01-2、不关闭 COMMON-01；COMMON-01-4 仍 ⬜**。
  - 期望/后续（发布前，Lead/最终验证阶段排期）：clean VM/断网或 egress-deny 下补全包捕获（安装器/IDE/LSP 客户端/发布物）；发布物/安装器审计、依赖树/SBOM、第三方/外部审计；再把本有界观察作为 COMMON-01-2 子证据统一判定。本轮未改源码/许可/CI/Gate/状态/HANDOFF/manifest。
  - 附带发现（非网络结论）：`examples/hello.man` 等旧样例用 `#` 注释，当前词法 `E-LEX-CHAR`；顶层 `print` 报 `E-PARSE-ITEM`；`examples/fn.man` 也失败；本轮改用 `docs/manual/examples/01-hello.man`/`16-tests.man`（通过），未改样例，交 Lead/docs 线决定是否另开条目。
  - 证据：`docs/l9.5/common-01-runtime-network-observation-2027-01-01.md` + `.json`；raw（未入库、保留）`C:\Users\20823\Desktop\Man大文件\common-01-runtime-2027-01-01\logs\`（`observer-summary.json` SHA256 `3a97a1c8…`、`run-summary.json` `6f7cae74…`）。
  - 是否阻塞当前切片：**否**（非 P0；不新开 IR/P0；不影响 Gl 清单/其他车道 WIP）。
  - fixer 修复 commit/验证：不适用（证据缺口非 bug；本轮只写证据报告/JSON + 本条目，未改源码/许可/CI/Gate/状态）。

- **ISS-20270101-09**｜2027-01-01 / 来源：mainline GL-05 手册同步切片（`scripts/manual-fragments-check.ps1`）｜严重度 P2（脚本默认证据路径过期；非阻塞、非 P0）｜状态 **OPEN**（未改脚本/证据；待 GL-05/verify 线取最新 JSON 或修默认）
  - 现象：默认运行 `scripts\manual-fragments-check.ps1` 报 `[FAIL] complete_main_count_equals_tutorial_json: complete-main=15; tutorial-json blocks=11 passed=11`（其余不变量 OK）；当前教程 `docs/manual/00-零基础教程.md` 有 15 个完整 `fn main() i64` 块，而默认 `-TutorialJson docs\l9.5\gl-05-tutorial-blocks-2026-12-22.json` 仍是旧 11 块证据。
  - 复现：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-check.ps1 -JsonOut <temp>`；改用当前证据 `-TutorialJson docs\l9.5\gl-05-tutorial-blocks-2027-01-01-v036.json`（或本轮临时生成 JSON）→ 15/15、0 failed invariant（PASS）。
  - 期望：脚本默认指向最新教程块证据（或自动发现最新 `gl-05-tutorial-blocks-*.json`），避免误报；或 README/CI 明确传参。
  - 实际：默认仍指向 `2026-12-22` 文件；本轮手册同步未改脚本/证据 JSON（未新增教程代码块；66 块/132 fence 计数不变）。
  - 疑似文件/行：`scripts/manual-fragments-check.ps1`（`-TutorialJson` 默认值）；`docs/l9.5/gl-05-tutorial-blocks-2026-12-22.json`（11）；`docs/l9.5/gl-05-tutorial-blocks-2027-01-01-v036.json`（15）。
  - 是否阻塞当前切片：**否**（预存漂移；非本次改动引入；不阻塞 GL-05 手册同步）。
  - fixer 修复 commit/验证：待定（脚本默认/证据路径；本轮不写）。

> 新条目格式：
> - **ISS-YYYYMMDD-NN**｜发现时间 / 来源（b29 切片）｜严重度（P0/P1/P2/阻塞/非阻塞）｜状态（OPEN / FIXING / FIXED-待复核 / WONTFIX-用户决定）
>   - 现象：
>   - 复现：
>   - 期望：
>   - 实际：
>   - 疑似文件/行：
>   - 是否阻塞当前切片：
>   - fixer 修复 commit/验证：
