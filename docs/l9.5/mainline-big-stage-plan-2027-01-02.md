# Man Gate-L 第二轮 40 轮工作安排（D531；2027-01-02 14:15）

> 用户指令：交接；再开 40 轮，每轮结束自动下一轮；Lead 安排工作；每轮跑大归类长任务；检查文件膨胀浪费 token。
> 依据：D528（每轮大环节）、D529（省流）、D530（边界换新会话）、D531（纠正虚标收口 + 本安排）。旧 40 阶段计划（66KB）已归档：`docs/l9.5/archive/round-logs/mainline-big-stage-plan-2027-01-02-r40.md`；旧“阶段收口/核验收口”全部作废。真实未完成清单见 `docs/l9.5/mainline-handoff-2027-01-02.md`（只按需查行，不整读）。**Gate-L NOT_PASSED；1.0 未完成；不称 clean；不发布；P0 不 waiver。**

## 怎么读/怎么记（省 token）

- 必读：`AGENTS.md`、本计划、`docs/l9.5/mainline-handoff-2027-01-02-round2.md`；再 `git log -3` / `git status --short`。
- **不要读**：旧 66KB 计划、旧夜巡/交接流程、整本 `19`/`21`/`17`/`22`、`status/manifest.json`（30KB 且为 01-01 21:35 旧基线）、旧 `mainline-handoff` 全文。需要具体缺口时按行查；`open-issues` 只按 ID 查。
- 每轮只在计划末尾更新**一行**状态（当前轮/下一项/未完成项）；详细落点写进 commit message，禁止把长日志堆进计划文件。按 D524：每完成一个 GL 项才写一次 ≤30 行总结，更新 HANDOFF/manifest 可留到该项真实收口时。

## 规则（强制）

1. **一轮 = 一个大归类长任务**：按下面 R1–R40 顺序推进。一个大归类未真正完成，下一轮继续同一大类；不得只因一个功能点/一个 commit/一次轻量核验就换题，也不得拆成小节浪费轮次。**D532 硬出口例外**：某个 GL/大类连续多轮收益递减或卡住时，按 Lead 指令把剩余项记入 backlog 并立即切下一类，不得让单一 GL 吃掉整期；不得把 backlog 当完成。
2. **什么才算完成**：该归类要求的实现 + 正负测试 + 必要规范/诊断 + 提交/推送 + 证据齐全；未达到就写“未完成”。**现状核查、文档同步、轻量回归、阶段核验收口 ≠ 完成**；不得把未完成项“移交最终验证”后当已收口。GL 关闭仍须 Lead/验收确认，不自行关 Gate/GL/IR。
3. **最终验证是条件段**：只有 R1–R35 的真实清单（所有强制 GL/GAP、P0 GAP-03/07/25、文档/契约/dogfood/证据）全部真实完成，才能启动 R36–R40。否则 R36–R40 顺延继续实现/修复；40 轮用尽仍未完成就如实交接，**不假称清单完成/clean/Gate-L 通过**。
4. **D514 仍有效**：实现阶段只做编译 + fmt + 定向/相关回归；全量门/conformance/QEMU/probes/CI/性能/真机放最终验证，不提前跑、不把全量输出当进度。D517 只提交自有文件；既有非主线 WIP 不 reset/clean/不提交。D525 教程最后补（R33，需主体真实完成后）。
5. 文件/成本：不改无关大文件；不重复整读；不让计划/日志膨胀。真实硬件不可得或需用户决策的项，记录阻塞与证据缺口，不伪造通过。

## 加速纠偏（D532；用户 2027-01-02 17:44“怎么快怎么来”）

- **现状**：R2/GL-04b 已吃掉两期 46 轮；自 14:20 的 48 个提交中 45 个 GL-04b、1 个 GL-04f、1 个 GL-04e，R3+ 未开始。用户要求最快推进。
- **GL-04b 硬出口**：当前 Round 7 收尾/提交后，不再新开 GL-04b 边角；下一轮直接进入 R3。剩余项（HashMap<K,V> 全泛型依赖 GL-11c、未实例化泛型体完整语义检查、coherence 更完整规则、Vec/Map dogfood 等）记入 backlog，后续在 GL-11c 后/补缺轮（R32/R34）处理；**不关闭 GL-04b，不假称完成**。
- **速度优先**：每轮优先覆盖多个清单项、优先大块/解锁项；不为单一 GL 的边角打磨耗掉整轮或整期；可合并小类、可在同一轮收尾多个相关项；未完成项必须写 backlog，不得当完成。每个大归类不再无限顺延。
- 保持当前 goal 与轮次，不重置、不新开会话；R3 从 GL-04e/04f 余项开始，随后按 R4…推进；R36–R40 仍仅在所有强制项真实完成后才启动。质量/测试/证据不降级；不关 Gate/GL/IR。

## 40 轮路线（每轮一个大归类；可连续多轮做同一类）

1. **R1 基线对账 + GL-04b/GL-04e 核实**：用代码/测试核实真实状态，修正清单陈旧项。仓库已有 GL-04b S1–S6、GL-04e S1–S4 代码/测试；先核实缺口，不按旧 handoff 的“未完成”盲目重做。
2. **R2 GL-04b 用户泛型收口**：单态化/去重/预算/mangling/约束与泛型 trait 边界等真实缺口；测试+06/22 状态。
3. **R3 GL-04e 包可见性 + GL-04f 语法余项**：跨包 internal 正负例、语法人体工程学剩余实现、测试与 05/07。
4. **R4 GL-11a 编译期/const 泛型/const 求值余项**：位域、布局、static、编译期断言、泛型 const 剩余；测试+规范。
5. **R5 GL-11b NLL/借用精度 + GL-04a/GL-11i Drop/RAII/panic=abort 余项**：实现缺口与证据；不把轻量回归当完成。
6. **R6 GL-08 host std 基础 API**：env/fs/io/time/process 等真实缺口 + PlatformSpec 完整契约。
7. **R7 GL-08 allocator/Region/OOM/ISS-02/E-PLATFORM-***：分配契约、错误、全能力门与测试。
8. **R8 GL-11c 核心容器/字符串/alloc/io/fs/env/process**：Box/HashMap/Vec/String 与 std API 完整化。
9. **R9 GL-11c threads/join/Mutex/Once/TLS**：真实线程/同步/线程本地与测试。
10. **R10 GL-11c async/事件循环 + std 集成验收**：事件循环库、与 host std 集成。
11. **R11 GL-11h FFI/C ABI**：extern C、回调、repr(C)、C 库链接与双向测试。
12. **R12 GL-11h allocator/GlobalAlloc/Region/错误/TLS/host std 集成**：FFI/平台契约收尾。
13. **R13 GL-11f 静态契约**：原子/fence/Send/Sync/CriticalSection/Shared/SpinLock/Once/ISR 静态契约完整化。
14. **R14 GL-11f SMP/内存模型**：双核/litmus/HB 借用/优先级/锁序/irqsave 的真实实现与证据。
15. **R15 GL-11f DMA/IOMMU + GL-04c 语言层 + OQ-U-08**：并发/线程/TLS/HB 集成；P0 **GAP-03** 关闭证据。
16. **R16 GL-11g Cap/UserPtr**：拷贝校验、审计、revoke；P0 **GAP-07** 关闭证据。
17. **R17 GL-11g/GL-04d 地址空间**：页表/CR3/validate/TOCTOU/MMIO/syscall 边界；需 OS/硬件/Lead 设计的按真实阻塞记录，不伪造。
18. **R18 GL-11e 调试与测试**：lanc test、DAP 多帧/CFI/变量/panic 帧、LLDB/GDB 契约余项。
19. **R19 GL-11e 工具链/GL-01**：Linux/Windows CI、full 安装包、干净 VM、glibc/工具链边界。
20. **R20 GL-11d 真实目标**：x86_64/UEFI/Cortex-M/SBC 构建与 QEMU/真机证据。
21. **R21 GL-11d 性能与独立验证**：真实负载性能/内存/启动，保留可复现证据。
22. **R22 GL-11j conformance 全量**：15 项完整 conformance 与 Man↔C 差分，不用单 smoke 代替。
23. **R23 GL-11j probes/差分**：miscompile probes 991、fuzz、多优化级；P0 **GAP-25** 关闭证据。
24. **R24 GL-11j 多目标与可复现**：跨目标 QEMU、优化级矩阵、脚本化/源码内 CI。
25. **R25 GL-11k + GL-10 稳定性**：edition/ABI/破坏性变更/迁移/回滚/供应链，稳定性门槛证据。
26. **R26 GL-05 参考手册**：全量手册-代码一致性/示例/负例/文档契约；教程留 R33（D525）。
27. **R27 GL-06 dogfood**：编辑器核心 D1/D4、双端、DAP/fmt/pkg、10k 行级性能/内存/最终报告。
28. **R28 GL-07 契约生成**：contract-all/BI/诊断漂移；修 ISS-20270102-01（18 章缺 4 码，18 章由 Lead 协作）。
29. **R29 GL-09 + GAP-21/22**：计划清单/证据审查；Gate-E 入口硬条件 GAP-21/22 的真实关闭（非声明）。
30. **R30 COMMON-01 内部证据**：license/SBOM/构建/运行态观察/审计准备；外部审计/试用按 D519 留到最终验证。
31. **R31 全清单真实完成审计**：逐 GL/GAP 对照实现/测试/证据；输出真实未完成清单；未完成项继续做，不宣完成。
32. **R32 补缺/回归修复**：对账发现的跨项缺口与回归；仍不跑全量。
33. **R33 教程/教学示例**：D525 最后一块（R1–R32 真完成后）；HTML/新手回归等按 GL-05 要求。
34. **R34 剩余实现/证据补齐**：R1–R33 的超时项；不跳过强制项。
35. **R35 清单收口与 Lead 验收材料**：证据对齐/状态修正；不称 clean，不自行关 Gate/GL/IR。
36. **R36 D91 全量门**：构建/自包含工具链/clippy/全量测试/契约/manual/QEMU/fuzz（仅 R1–R35 真完成后）。
37. **R37 完整 conformance/差分/probes**：全量运行（不再只 smoke）；失败进入修复。
38. **R38 全量 QEMU/跨目标/真机/性能/可复现**：真实运行与证据。
39. **R39 CI/独立复核/verify/L2/文档验收**：修复复验；P0 不 waiver。
40. **R40 外部审计/试用/用户决策 + 真实交接**：外部依赖如未到则如实列出；不假完成；40 轮边界按 D530 交班。

- **状态（2027-01-02，新一期 goal-4fbaaa14-e42f-428c-a4b0-13150641ea96 Round 40/40，R8，40 轮边界交接）**：按 D530 停止并如实交接；R1–R35 强制项未全部完成，故不启动 R36–R40 条件性最终验证。本会话 28–39 轮集中推进 GL-08/GL-11c host std 错误面：OpenMode/双参数 open、io::ErrorKind/Error/error_from_code、fs 的 open/read/write/metadata/remove/rename/copy/create_dir/remove_dir/read_dir/append_string/file_size 的 Result 版本与 io::error_from_last；另落 std::alloc::Region v1（bump/绝对地址对齐/reset、no_alloc 与 64 位 freestanding 放行）。证据：std_runtime 37/37，std_module 2/2、platform 19/19、env_platform 2/2、target_capabilities 5/5；未跑全量门/完整 conformance/QEMU/CI/性能。HEAD/origin `e35fd85ea`（Round 39）；工作区仅有既有非主线 WIP（gl-05 QEMU JSON、教程、未跟踪 fragments/dist 等），未 reset/clean/提交。余项：File RAII、io::Write trait、操作全量 Result 化、threads、平台原生 Path、GlobalAlloc/Allocator/Pool/Result<_,AllocError>、32 位 Region、Unicode 迭代器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED；不关 Gate/GL/IR、不称 clean、不发布。新会话按 D530 精简交接（D533 已取消）。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 1/40，R8）**：补齐 host std 剩余 Result 面——`fs::{read_some_result,write_some_result,flush_file_result,close_file_result}`、`io::{read_some_result,write_all_result,flush_result,flush_file_result,print_result,eprint_result}`、`env::{set_var_result,remove_var_result,current_dir_result,set_current_dir_result}`；定向证据：`host_std_remaining_result_surface` 1/1、`host_std_runtime_platform_gates_and_type_errors` 1/1（含 10 新增负例）；未跑全量门/完整 conformance/QEMU/CI。R8 仍未完成：File RAII、io::Write trait、平台原生 Path、GlobalAlloc/Allocator/Pool/Result<_,AllocError>、32 位 Region、Unicode 迭代器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R8（Unicode 迭代器等）→ R9。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 2/40，R8）**：32 位 Region 落地——`Region` 家族在 32 位 freestanding 放行，helper 按 `usize` 位宽（`{ptr,i32,i32}`、偏移 4/8）读写 len/cursor，地址对齐/余量仍以 i64 计算；定向证据：`std_runtime` region 4/4（含新 `region_available_on_32bit_freestanding_ir`），riscv32 IR 经本机 `llvm-as` 汇成 `.bc`，未跑 QEMU；R8 仍未完成：File RAII、io::Write trait、平台原生 Path、GlobalAlloc/Allocator/Pool/Result<_,AllocError>、Unicode 迭代器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R8（Unicode 迭代器等）→ R9。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 3/40，R8）**：`std::str::{chars,char_indices,bytes}` 以 v1 Vec 快照落地（`Vec<char>`/`Vec<(usize,char)>`/`Vec<u8>`，UTF-8 解码，空串空 Vec，受 has_alloc/注入门约束；按 usize 布局写 char_indices）；定向证据：`std_runtime` 新正例 `host_std_str_unicode_snapshots` 1/1 与负例套件 1/1（新增 3 负例）；明确未达 R-24.3-f 的借用式零分配迭代器，仍列 R8 余项；File RAII、io::Write trait、平台原生 Path、GlobalAlloc/Allocator/Pool/Result<_,AllocError> 仍未完成；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R8（借用式迭代器/File RAII 等）→ R9。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 4/40，R8）**：allocator Result 面落地——`std::alloc::{alloc,alloc_zeroed} -> Result<*mut u8, AllocError>`（`AllocError` 零尺寸类型）与 `dealloc(ptr,size,align)`；保留编译期对齐门（字面量 2 的幂 ≤16）与 has_alloc/注入门；定向证据：`host_std_alloc_result_api` 1/1、负例套件 1/1（新增 5 负例）、`oom_injection_alloc_result_returns_err` 1/1；GlobalAlloc/Allocator/Pool/realloc 仍未完成；R8 余项仍含 File RAII、io::Write trait、平台原生 Path、借用式 Unicode 迭代器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R8（File RAII 等）→ R9。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 5/40，R8）**：`File` RAII 落地——内建 `std::fs::File { handle: i64 }` 非 Copy、needs_drop；文件 API 改 `&mut File`（stdin/stdout/stderr 仍 i64 过渡句柄），显式 close 后 handle 置 0，作用域退出 drop 自动 fclose；空句柄 read/write/flush/close 安全失败；定向证据：5 个既有 File/句柄回归通过，新 `host_std_file_raii_closes_on_scope_exit` 1/1、负例套件 1/1（新增 `file_raii_requires_mut_ref`）；R8 余项：io::Write trait、平台原生 Path、GlobalAlloc/Allocator/Pool/realloc、借用式零分配 Unicode 迭代器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R8 余项 → R9。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 6/40，R8）**：`std::alloc::realloc(ptr,old_size,align,new_size) -> Result<*mut u8, AllocError>` 落地——成功保留 min(old,new) 字节并释放旧块，malloc 失败时返回 Err 且原块不变，新大小 0 返回 Err；保留编译期对齐门（字面量 2 的幂 ≤16）与 has_alloc/注入门；定向证据：`host_std_alloc_realloc_preserves_prefix` 1/1、负例套件 1/1（新增 4 个 realloc 负例）、`oom_injection_realloc_keeps_old_block_on_err` 1/1；R8 余项：io::Write trait、平台原生 Path、GlobalAlloc/Allocator/Pool、借用式零分配 Unicode 迭代器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R8 余项 → R9。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 7/40，R8）**：固定槽 `std::alloc::Pool` v1 落地（64 位，含 64 位 freestanding）——`pool_new(base,len,slot_size) -> Option<Pool>`、`pool_alloc(&mut Pool) -> Option<*mut u8>`、`pool_free(&mut Pool,ptr)->bool`；空闲链表复用槽、耗尽 None、重复释放/非槽地址 false；不拥有/不释放底层内存；定向证据：`host_std_alloc_pool_reuses_slots_and_rejects_bad_free` 1/1（含 freestanding IR 断言）、负例套件 1/1（新增 3 负例）、freestanding IR 经 `llvm-as` 汇成 .bc；R8 余项：io::Write trait、平台原生 Path、GlobalAlloc/Allocator、泛型 Pool<T,N>、借用式零分配 Unicode 迭代器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R8 余项 → R9。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 8/40，R8→R9）**：R8 余项记 backlog（io::Write trait/缓冲语义、平台原生 Path、GlobalAlloc/Allocator、泛型 Pool<T,N>、借用式零分配 Unicode 迭代器），切 R9 threads v1——`std::thread::spawn(f: fn()) -> Option<Thread>` 与 `join(Thread) -> bool`（64 位 host；Windows CreateThread/WaitForSingleObject/CloseHandle，Linux pthread_create/pthread_join）；`Thread`=i64 句柄；无参无返回值工作函数；定向证据：`host_std_thread_spawn_and_join` 1/1、负例套件 1/1（新增 4 个 thread 负例）；未做线程返回值/取消/分离、Mutex/条件变量/TLS；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R9（Mutex/TLS/Once 集成等）。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 9/40，R9）**：TLS v1 落地（64 位 host）——`std::thread::{tls_alloc -> Option<i64>, tls_set(i64,i64) -> bool, tls_get(i64) -> Option<i64>, tls_free(i64) -> bool}`；Windows TlsAlloc/TlsSetValue/TlsGetValue/TlsFree，Linux pthread_key_create/pthread_setspecific/pthread_getspecific/pthread_key_delete；值+1 存指针以区分未设置与值 0；定向证据：`host_std_thread_tls_isolated_per_thread` 1/1（工作线程设 7 并读回、join 后主线程 None、主线程设 0 可读回、释放 key）、负例套件 1/1（新增 4 个 TLS 负例）；未做 TLS 析构器、线程返回值/取消/分离、Mutex/条件变量；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R9（Mutex/线程返回值等）。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 10/40，R9）**：`std::sync` Mutex v1 落地（64 位 host）——`mutex_new() -> Option<Mutex>`、`mutex_lock/mutex_unlock/mutex_free(Mutex) -> bool`；`Mutex`=i64 句柄（手动 free）；Windows CriticalSection，Linux pthread_mutex；无效/0 句柄返回 false；定向证据：`host_std_sync_mutex_serializes_two_threads` 1/1（两线程各 5000 次加锁自增，join 后计数 10000）、负例套件 1/1（新增 3 个 sync 负例）；未做 RAII/毒化/递归语义/条件变量、线程返回值/取消/分离、TLS 析构器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R9（线程返回值/条件变量等）。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 11/40，R9）**：`std::sync` Condvar v1 落地（64 位 host）——`condvar_new() -> Option<Condvar>`、`condvar_wait(Condvar,Mutex) -> bool`、`condvar_signal/condvar_broadcast/condvar_free(Condvar) -> bool`；`Condvar`=i64 句柄（手动 free）；Windows ConditionVariable，Linux pthread_cond；无效/0 句柄返回 false；定向证据：`host_std_sync_condvar_wakes_waiter` 1/1（worker 持锁等待、main 置 READY 后 signal、join 无死锁）、负例套件 1/1（新增 3 个 condvar 负例）；未做 Mutex RAII/毒化/递归语义、线程返回值/取消/分离、TLS 析构器；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R9/R10。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 12/40，R9）**：线程返回值/分离 v1 落地（64 位 host）——`std::thread::spawn_value(fn() -> i64) -> Option<i64>`、`join_value(handle) -> Option<i64>`（i64 返回值；堆块保存原生句柄/参数块，join 读取结果并释放；句柄与普通 Thread 不可混用）、`detach(Thread) -> bool`（Windows CloseHandle / Linux pthread_detach）；定向证据：`host_std_thread_value_and_detach` 1/1（返回值 123、分离线程完成后主线程观察到静态标志、无效句柄 detach false）、负例套件 1/1（新增 4 个负例）；普通 spawn/join 仍只支持无参无返回值；线程取消、Mutex RAII/毒化、TLS 析构器仍待续；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮 R9 收尾/R10。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 13/40，R10）**：事件循环 v1 落地（64 位 host）——`std::event::{loop_new,loop_post,loop_poll,loop_try_poll,loop_close,loop_free}`；16 槽 i64 事件环形队列 + Mutex/Condvar；post 满/关闭 false、try_poll 非阻塞、poll 空队列阻塞且关闭返回 None、close 广播唤醒、free 销毁；定向证据：`host_std_event_loop_post_poll_close` 1/1（单线程 post/try_poll、跨线程 post 后阻塞 poll 唤醒、关闭拒绝 post、free/无效句柄）、负例套件 1/1（新增 4 个 event 负例）；边界：不是 async/await 或 I/O readiness 多路复用，无 Future/Executor、文件/网络事件源、超时事件；GL-08/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R10（超时/事件源或 R9 余项收尾）。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 14/40，R11）**：FFI v1 落地（C 类型别名 + C 字符串）——`std::ffi::{c_char,c_int,c_void,size_t,ssize_t}`（c_char=i8、c_int=i32、c_void=()、size_t=usize、ssize_t=isize；未提供平台相关 c_long）、`std::ffi::cstr_len(*const u8)->usize`（null→0）与 `cstr_to_string(*const u8)->Option<String>`（NUL 扫描、UTF-8 校验、复制；null/非法/分配失败 None，受 has_alloc/注入门）；定向证据：`host_std_ffi_cstr_helpers` 1/1（c_int/size_t、合法 C 字符串、null、非法 UTF-8）、负例套件 1/1（新增 4 个 ffi 负例）；仍未完成 ABI 版本化结构体、通用回调 ABI、可变参数 C 函数、显式 C 库链接、c_long 平台差异、Man↔C 完整双向互测与独立复核；GAP-10/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R11/R12。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 15/40，R11）**：C 类型表补齐——Target 增 `long_bits`（Windows LLP64=32、LP64/ILP32=指针宽度），新增 `c_schar/c_uchar/c_uint/c_long/c_ulong/c_longlong/c_ulonglong/c_float/c_double/intptr_t/uintptr_t`；`c_long`/`c_ulong` 随目标选择 32/64 位；定向证据：`host_std_ffi_c_type_sizes` 1/1（Windows host 上 c_long/c_ulong 4B，其余 C 标量固定宽度），`--check --target x86_64-unknown-linux-gnu` 验证 c_long/c_ulong 8B 编译通过；未做 ABI 版本化结构体、通用回调 ABI、可变参数 C 函数、显式 C 库链接、Man↔C 完整双向互测与独立复核；GAP-10/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R11/R12。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 16/40，R11）**：显式 C 库链接落地（host）——`#[link(name = "库名")]` 仅允许无函数体 `extern "C"` 声明（定义/const/static/freestanding/缺参数/非法库名报错，接受一个安全 ASCII 库名），语义层去重；宿主链接阶段传 `-l<name>`，显式库存在时把 `LIBRARY_PATH` 逐项转 `-L`（覆盖 Windows lld-link 不自动转换）；定向证据：`ffi_c_abi` 4/4（clang 编译 + llvm-ar 归档自建 C 静态库，Man→C `man_ffi_apply`→Man `extern "C"` 回调往返 exit 0；显式链接校验 5 个负例）、`host_std_runtime_platform_gates_and_type_errors` 1/1、`function_only_attr` 2/2；仍未完成 ABI 版本化结构体、通用回调 ABI、可变参数 C 函数、errno 约定、Man↔C 全表面双向互测与独立复核；GAP-10/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R11/R12。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 17/40，R11）**：ABI 版本化结构体 v1 落地——`#[abi_versioned]` 仅允许 struct 且必须显式 `#[repr(C)]`（禁 packed）、首字段必须为普通 `abi_version: u32`（缺字段/空结构体/改名/改类型/位域报 `E-ATTR-VALUE`；enum/函数/const/static 报 `E-ATTR-UNSUPPORTED`）；`std::ffi::{AbiError::UnsupportedVersion,abi_check(version:u32,supported:u32)->Result<(),AbiError>}` 已接（version<=supported 为 Ok，否则 Err(UnsupportedVersion)）；定向证据：`ffi_c_abi` 6/6（`abi_versioned_struct_matches_c_and_rejects_newer_version`：C `sizeof`/`offsetof` 与 Man 一致、C 对 abi_version>1 拒绝、Man `abi_check(2,1)` 匹配 UnsupportedVersion；9 个属性负例）、`host_std_runtime_platform_gates_and_type_errors` 1/1（新增 abi_check arity/type 2 负例）、既有 ffi helper 2/2、`function_only_attr` 2/2；边界：编译器不做跨版本源码 diff，“新字段只追加、旧字段不变、改语义=新接口+新版本号”仍是协议约定，由接收端版本分支与 C 布局测试保证；仍未完成通用回调 ABI、可变参数 C 函数、Man↔C 全表面双向互测与独立复核；GAP-10/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮继续 R11/R12。
- **状态（2027-01-02，第三轮 `goal-5186f70f-59fd-45a5-a593-a2878d178933` Round 18/40，R11）**：FFI errno 约定 v1 落地（host）——`std::ffi::errno() -> i32` 与 `std::ffi::set_errno(code: i32)` 读写 C 线程局部 errno（Windows `_errno()` / Linux `__errno_location()`）；无 OS/freestanding 报 `E-PLATFORM-STD-UNAVAILABLE`（导入与调用同门）；规范明确 errno 只在失败调用后立即读取有意义，Man 自身错误面仍用显式返回码/Result/Error；定向证据：`ffi_c_abi` 7/7（`ffi_errno_roundtrips_through_c_runtime`：自建 C 库设置 errno=42、Man 立即读到、Man set_errno(7) 后 C 读到 7）、`host_std_runtime_platform_gates_and_type_errors` 1/1（新增 errno arity/type/freestanding 3 负例）、既有 io 错误面 5/5；仍未完成通用回调 ABI、可变参数 C 函数、Man↔C 全表面双向互测与独立复核；GAP-10/GAP-17/GAP-20 与 Gate-L 仍未关闭/NOT_PASSED，不关 Gate/GL/IR、不称 clean、不发布。下一轮转 R12 allocator/GlobalAlloc/Region 或 R11 遗留项。
