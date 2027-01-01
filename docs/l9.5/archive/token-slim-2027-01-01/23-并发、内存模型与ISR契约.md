# Archive — 23-并发、内存模型与ISR契约.md

> 来源：`设计文档/23-并发、内存模型与ISR契约.md`（D508 token 瘦身；原文未改，仅移出正文）
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/23-并发、内存模型与ISR契约.md`
> 说明：以下为移出的非规范/历史/证据/实现状态内容；正文保留指针。当前口径见 19 D505/D507/D508。

---

## 归档段：原 §7–§11（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 归档

## 7. 实现落点

| 项 | 落点 | 状态 | 证据 / 缺口 |
|---|---|---|---|
| 原子类型 `AtomicU32/U64`（布局、非 `Copy`） | `crates/l-types/src/lib.rs:172/268/509/563-569` | ✅ | 布局=同宽整数、自然对齐 |
| 原子/`fence` MIR 指令 | `crates/l-mir/src/mir.rs:295/301/309/354/493` | ✅ | `AtomicLoad/Store/Rmw/Cmpxchg/Fence` |
| 内存序校验（操作×序、编译期常量、范围） | `crates/l-hir/src/check.rs:891-995`；`fence` 校验 `:1612-1640` | ✅ | 负例测试见 §8 |
| LLVM 降级 | `crates/l-codegen-llvm/src/emit.rs:2904-2982`（原子）、`:2390-2399`（fence）、`:3506-3519`（映射） | ✅ | IR 输出；无指令级断言（§8.3） |
| `Send`/`Sync` 自动推导 | `l-types`：`TyData::is_send`/`is_sync`（第 147 轮）；强制点 `l-hir/src/resolve.rs`（不可变 static 必须 Sync） | ✅ 类型级 | `crates/l-types/tests/send_sync.rs`、`matrix.rs`；`checks.rs::immutable_static_must_be_sync`；仍缺线程/跨上下文 API |
| 执行上下文模型（`#[interrupt]`/`#[entry]` 上下文标记、调用图传播） | `l-mir` `verify.rs::check_isr_context` + `isr_static_usage` + `blocking_usage`/`critical_section_usage`（第 142–151 轮：ISR-1/2/3/4/5/6/7/8/9 + 目标） | 🟡 | ISR-1/2/3/4/5/6/7/8/9 已查（4=阻塞调用图、8=ISR 内 CS 令牌）；`'static` 取值/借用 context 维、可睡 Mutex/优先级/锁序未做 |
| ISR 桩目标约束 | `l-mir` `verify.rs`（第 149 轮） | ✅ | `#[interrupt]` 仅 x86（x86_64/i386）；非 x86 → `E-ISR-TARGET`；`checks.rs::interrupt_handlers_are_x86_only` |
| ISR 借用/跨上下文借用检查 | `l-borrow`（计划：`BorrowSet` 增加 context 维） | 🟡 | 签名含引用/切片 → `E-ISR-REF-SIGNATURE`（第 142 轮）；深层借用/`'static` 未做（GAP-02 已在第 138 轮关闭；仍需 context 维实现） |
| 同步原语 + 线程 API（`CriticalSection`/`Shared`/`SpinLock`/`Mutex`/`Once`；`thread::spawn`/`join`） | `l-types`（`CriticalSection` 令牌类型 + `TyData::Shared`）+ `l-hir`/`l-mir` 内建 `critical_section_enter`/`shared_new`/`shared_read`/`shared_write` + codegen（第 150/152 轮）；第 153 轮令牌类型可命名 + 防伪造 + 聚合 move 补齐；第 155 轮 Shared 支持 Copy 纯数据 T；第 156 轮临界区效果检查（`E-CS-EFFECT`，`l-mir` verify） | 🟡 | SYN-2 令牌/RAII ✅（第 150 轮；第 156 轮临界区效果检查）；SYN-3 `Shared<T>` 令牌门控 ✅（第 152 轮标量 T → 第 155 轮 Copy 纯数据 T；第 153 轮 helper 持 `&CriticalSection`）；`SpinLock`/`Mutex`/`Once`/线程 ⬜；第 148 轮 QEMU 验证原始 `irqsave` 模式 |
| SMP 启动（BSP→AP） | 12 章（桩）+ 24 章（平台契约） | ⬜ | BOOT-2/3；无 AP bring-up |
| `asm!` 内存 clobber | 12 章 §12.3.5-f（普通 asm 默认 `~{memory}`；`clobber("memory")` 接受） | ✅ | BAR-3（第 146 轮） |
| `E-RACE-*` 诊断码 | 18 章 §3 + `crates/l-frontend/src/diag.rs` | ⬜ | 计划码，未注册（§4.2） |

**与既有章的分工**：12 章已有原子/fence 的 LLVM 降级与 ISR 桩 ABI；13 章 §13.4.3 是"实现怎么发 IR"；**本章是语义规范**；17 章 §3.2.16 的 GL-04c 是出口；22 章 GAP-03 是台账。

## 8. 测试与验收

### 8.1 并发负例集（目标 ≥10；已 15 条 R-14 + ISR-1/2/3/6/7/9 负例 + R-16）

| 编号 | 测试名（建议） | 构造 | 期望 | 状态 |
|---|---|---|---|---|
| R-01 | `two_contexts_plain_counter_race` | 两上下文对同一 `static mut` 非原子自增 | 目标 `E-RACE-DATA` | ⬜ |
| R-02 | `shared_mut_across_contexts` | 把 `&mut` 交给另一上下文（目标 API） | 目标 `E-RACE-SHARED-MUT` | ⬜ |
| R-03 | `isr_writes_static_nonatomic` | ISR 裸写静态，主上下文读 | 实际 `E-ISR-STATIC-MUT` | ✅ `isr_handler_must_not_touch_non_atomic_static_mut`（第 143 轮；读写/间接都查） |
| R-04 | `isr_borrows_main_stack` | `#[interrupt]` handler 捕获/解引用主上下文引用 | 目标 `E-RACE-ISR-BORROW` | 🟡 签名含引用/切片报 `E-ISR-REF-SIGNATURE`（第 142 轮，`isr_handler_signature_must_not_contain_references`）；深层借用未查 |
| R-05 | `isr_allocates` | ISR 里 `alloc`/`Vec` 增长 | 实际 `E-ISR-ALLOC` | ✅ `isr_handler_must_not_allocate`（第 142 轮；直接 + 经 helper 间接） |
| R-06 | `isr_calls_blocking_lock` | ISR 里取可睡 `Mutex` | 目标 `E-RACE-ISR-BLOCK`（未注册） | ⬜ |
| R-07 | `isr_uses_float_before_context_save` | ISR 用 `f64`（x86_64 已安全；非 x86 目标未验） | 目标 `E-ISR-FLOAT`（未注册） | ⬜ |
| R-08 | `volatile_flag_is_not_sync` | 用 `Volatile<u32>` 当同步标志传数据 | 目标 `E-RACE-MISSING-SYNC` | ⬜ |
| R-09 | `atomic_unaligned_address` | `*mut AtomicU64` 指向 offset 4 | 运行时 panic（有定义失败） | ✅ 第 144 轮：`lower.rs` 对非"静态已知对齐"的原子指针生成 `ptr & (align-1) != 0 → panic`；静态全局免查；QEMU `misaligned_atomic_pointer_traps_at_runtime`（串口 `P`）；IR `atomics.rs::atomic_alignment_is_checked_only_for_pointer_arguments` |
| R-10 | `raw_pointer_crosses_context` | 裸指针经跨上下文 API 传递 | 目标 `E-SEND`（未注册） | ⬜ |
| R-11 | `cap_shared_across_contexts` | `Cap`/`Cap<Mmio>` 跨上下文共享 | 目标 `E-SYNC-CAP`（未注册） | ⬜ |
| R-12 | `atomic_load_with_release_order` | `atomic_load_u64(p, 2u32)` | `E-UNSUPPORTED` | ✅ `atomic_memory_order_rules_are_enforced` |
| R-13 | `fence_and_cmpxchg_arity_checks` | `fence(5u32)`/`fence(o)`；`cmpxchg` 少参数 | `E-UNSUPPORTED` / 报错 | ✅ `fence_order_rules_are_enforced`、`atomic_cmpxchg_arity_is_checked` |
| R-14 | `concurrency_rules_reject_negative_cases` | **15 条**并发规则负例：load/store 非法内存序（2/3）、非编译期常量序、`fence(5)`/非 const、`*mut u64`、`*const AtomicU64`、值宽度不符、`cmpxchg`/`xchg` 参数个数、`*mut AtomicU32` 当 U64 用、`fence(4i32)` | `E-UNSUPPORTED` / `E-TYPE-MISMATCH` / `E-CALL-ARITY` | ✅ 第 145 轮 `checks.rs::concurrency_rules_reject_negative_cases`（15/15 全部拒绝） |
| R-15 | `undersized_static_align` | `#[repr(align(4))] static mut A: AtomicU64` / `#[repr(align(4))] static X: u64` | `E-ATTR-VALUE` | ✅ 第 145 轮 `checks.rs::undersized_static_align_is_rejected`（align 4 < 自然 8；≥ 自然对齐的 align 4 的 AtomicU32 / align 16 的 AtomicU64 放行） |
| R-16 | `non_sync_immutable_static` | `static P: *mut u8 = 0` / `static V: Volatile<u32> = volatile_new(...)` / `static M: Mmio<u16> = mmio_new(...)` | `E-STATIC-NOT-SYNC`（第 147 轮） | ✅ `checks.rs::immutable_static_must_be_sync`（3 负例 + 标量/原子/数组/`static mut` 指针正例）；类型级矩阵 `l-types/tests/send_sync.rs` 9 条 |
| R-17 | `non_x86_interrupt_handler` | aarch64/riscv64/thumbv8m/wasm32 上写 `#[interrupt(0)]` | `E-ISR-TARGET`（第 149 轮） | ✅ `checks.rs::interrupt_handlers_are_x86_only`（4 个非 x86 目标拒绝 + x86_64/i386 放行 + aarch64 `--emit-ir` 不含 x86 桩） |
| R-18 | `isr_calls_blocking` | `#[blocking] fn wait_io()` 被 ISR 直接/经 helper 调用；`#[blocking]` 与 `#[interrupt]` 同用；`#[blocking]` 写 struct 上 | `E-ISR-BLOCKING`（第 151 轮）；`E-ATTR-VALUE`（冲突）/`E-ATTR-UNSUPPORTED`（位置） | ✅ `checks.rs::isr_must_not_call_blocking_functions`（直接 + 间接负例；主上下文/普通 helper 正例）；`checks.rs::blocking_attribute_rules` |
| R-19 | `isr_enters_critical_section` | ISR 内（或经 helper）`let _cs = critical_section_enter()` | `E-ISR-CS`（第 151 轮） | ✅ `checks.rs::isr_must_not_enter_critical_section`（直接 + 间接负例；主上下文/仅原子 正例；同时锁 CS 析构不误报 `E-ISR-ALLOC`、`#[no_alloc]` 可用令牌） |
| R-20 | `shared_without_token` / `shared_bad_shape` | `shared_read(s, 7u64)` / `shared_write(s, 42u64, 1u64)`（无令牌）；第一参不是 `Shared<T>`；写不可变地点；`let b = a; let c = a`（非 Copy）；`drop(shared)`；`static S: Shared<u64> = shared_new(...)` | `E-TYPE-MISMATCH`（无令牌/错参/不可变写）/`E-UNSUPPORTED`（static 初值）/`E-USE-AFTER-MOVE`/`E-DROP-CAP`（第 152 轮） | ✅ `checks.rs::shared_access_requires_critical_section_token`（IR volatile store/load + 令牌；helper 持 `&Shared<T>`/`&mut Shared<T>` 正例；4 负例）；`checks.rs::shared_is_noncopy_and_requires_copy_data`（move/drop/static/`#[no_alloc]` 正例/ISR `E-ISR-CS` 且不误报 `E-ISR-ALLOC`）；QEMU `shared.rs`（串口 `BLV`） |
| R-21 | `token_forgery` | 未初始化 `let cs: CriticalSection`；`const C: CriticalSection = critical_section_enter()`；`static mut S: CriticalSection = 0`；`fn get() &CriticalSection` 返回令牌引用 | `E-UNSUPPORTED`（未初始化/const/static）；`E-BORROW-ESCAPE`（返回引用）（第 153 轮） | ✅ `checks.rs::critical_section_token_is_raii_and_unforgeable`（显式标注正例；未初始化/const/static/返回引用 4 负例）；`checks.rs::critical_section_type_is_nameable_and_composable`（helper 持 `&CriticalSection`、返回令牌、结构体字段正例；ISR 接令牌引用 → `E-ISR-REF-SIGNATURE`）；QEMU `shared.rs`（helper 持令牌，`BLV`） |
| R-22 | `owned_value_moved_into_aggregate` | `[s, s]`（String）；`[cs, cs]`（令牌）；`H(cs, 1)` 后再用 `cs`；`vec_push(v, s)` 后再用/`drop(s)` | `E-USE-AFTER-MOVE` / `E-DOUBLE-DROP`（第 153 轮；旧行为：重复 move、双 free、复制令牌） | ✅ `checks.rs::owned_values_in_aggregates_are_moved`（String/令牌重复、结构体构造、vec_push 重复/再 drop 5 负例；不同 owned 值搬进数组/vec 正例）；`l-borrow`/`l-mir`/`checks` 全绿 |
| R-23 | `isr_indirect` / `no_alloc_indirect` | ISR（或 helper）经 fn 指针/`dyn`/闭包调分配函数或 `#[blocking]` 函数（旧行为 exit 0，绕过 ISR-3/ISR-4）；`#[no_alloc]` 函数经间接调用（旧行为 exit 0） | `E-ISR-INDIRECT`（第 154 轮）；`E-UNSUPPORTED`（`#[no_alloc]` 间接调用） | ✅ `checks.rs::isr_indirect_calls_are_rejected`（fn 指针→分配/阻塞、经 helper、`dyn Fn`、捕获闭包 4 负例 + 正例）；`checks.rs::no_alloc_rejects_indirect_calls`（fn 指针/helper/闭包 3 负例 + 正例）；`l-mir` verify 新增 `indirect_usage`/`no_alloc_indirect_violations` |
| R-24 | `shared_payload_type` | 第 155 轮放宽到 Copy 纯数据：`Shared<Pair>`（Copy 结构体）/`Shared<[u64; 2]>` 读写（整值 volatile load/store）；非 Copy/引用/令牌载荷 `shared_new(string_new())`、`Shared<&u64>`、`Shared<CriticalSection>`、含 String 的结构体；聚合无令牌读；写值类型不符 | `E-UNSUPPORTED`（非 Copy/引用/令牌载荷）/`E-TYPE-MISMATCH`（无令牌、写错类型）（第 155 轮） | ✅ `checks.rs::shared_is_noncopy_and_requires_copy_data`（String/含 String 结构体/`&u64`/令牌 4 负例）；`checks.rs::shared_aggregate_payloads_are_token_gated`（Pair/数组正例 + IR `load/store volatile %struct.0` 与 `[2 x i64]` + 无令牌/写错类型 2 负例）；QEMU `shared.rs`（Pair 读写，串口 `BLV`） |
| R-25 | `cs_effect` | CS 令牌持有期间：`format`、`drop(String)`（析构 free）、`vec_push`（可能分配）；直接/经 helper 调 `#[blocking]`；fn 指针间接调用；`print`；无函数体 extern；owned 令牌 param 的帮手里分配 | `E-CS-EFFECT`（第 156 轮） | ✅ `checks.rs::critical_section_forbids_alloc_blocking_and_unknown_calls`（正例：CS 内 Shared/helper/嵌套/显式 `drop(cs)` 后分配；负例：format、drop(String)、vec_push、blocking 直接/经 helper、间接、print、extern、owned 令牌帮手分配 8 条）；QEMU `isr_async.rs::critical_section_token_raii_guard` 仍过 |
| R-26 | `isr_extern` / `no_alloc_extern` | ISR 直接/经 helper 调无函数体 `extern "C"` 声明（旧行为 exit 0，ISR-3/4/7/9 全部失效）；`#[no_alloc]` 直接/经 helper 调 extern 声明（旧行为 exit 0，无法证明不分配）；库函数 `Callee::Lib` 同理 | `E-ISR-EXTERN`（第 158 轮）；`E-UNSUPPORTED`（`#[no_alloc]` 调外部调用） | ✅ `checks.rs::isr_and_no_alloc_reject_unknown_external_calls`（ISR 直接/经 helper 调 extern 2 负例 + ISR 调同文件 helper 正例；`#[no_alloc]` 直接/经 helper 调 extern 2 负例 + 同文件 helper 正例）；`l-mir` verify 新增 `unknown_external_usage`/`no_alloc_unknown_external_violations`；`E-ISR-EXTERN` 诊断码 99 |

### 8.2 ISR / QEMU 测试

| 编号 | 测试名（建议） | 断言 | 状态 |
|---|---|---|---|
| I-01 | `isr_sets_static_and_main_observes_after_acquire` | ISR 里 `atomic_store(A, Release)`，主上下文 acquire 读后看到配对数据；QEMU 串口输出校验 | ✅ `crates/lanc/tests/isr_shared.rs`（第 143 轮；软件 `int 0x80`，串口 `BLSOD`；**单核非 SMP**） |
| I-02 | `isr_nested_respects_priority_mask` | 高优先级 ISR 可抢占低优先级；临界区内不嵌套（串口标记序） | 🟡 第 148 轮：**定时器异步 IRQ0 + irqsave 临界区**（`cli` 冻结计数、嵌套恢复先前 IF=0、恢复后中断回来，`isr_async.rs` 串口 `BLSACNRD`）；**优先级屏蔽/PIC 优先级抢占仍未做** |
| I-03 | `isr_float_context_roundtrip` | 中断前后被中断代码的 x87/XMM 值不变 | ✅ `crates/lanc/tests/fp_context.rs`（第 141 轮，串口 `BLSHOD`） |
| I-04 | `divide_error_is_caught_and_prints_the_frame` | `#DE` 桩保存/恢复帧、QEMU 4 秒仍存活 | ✅ 已有（`tests/interrupts.rs`，只验帧，不验并发） |
| I-05 | `pit_timer_irq_and_irqsave_critical_section` | 真实 8259+PIT 1000Hz 异步 IRQ；`irq_save` 后计数冻结；嵌套 `irq_save` 恢复的 IF=0 不能提前开中断；外层恢复后计数继续 | ✅ 第 148 轮 `crates/lanc/tests/isr_async.rs`（串口 `BLSACNRD`；**单核，不是 SMP**） |
| I-06 | `nested_interrupts_preserve_gp_and_fpu_state` | `int 0x81` 嵌套在 `int 0x80` 的 ISR 内；外层 GP 局部与 `f64`/XMM 值不被内层破坏 | ✅ 第 148 轮 `crates/lanc/tests/isr_async.rs`（串口 `BLIOD`） |
| I-07 | `critical_section_token_raii_guard` | `critical_section_enter()` 令牌：作用域内冻结；Drop 恢复先前 IF；嵌套内层恢复 IF=0、外层恢复 IF=1 | ✅ 第 150 轮 `isr_async.rs`（串口 `BLSAFRNQD`）；`checks.rs::critical_section_token_is_raii_and_unforgeable`（非 Copy/IR `popfq`；第 153 轮起类型可命名但未初始化/const/static/返回引用均拒绝） |
| I-08 | `shared_access_under_critical_section_token` | `Shared<u64>`：令牌作用域内 `shared_write` 42 → `shared_read` 读回 42（第 153 轮改由 helper `write/read(s, &CriticalSection)` 持调用方令牌）；第 155 轮加 `Shared<Pair>`（Copy 结构体）整值 volatile 读写；令牌 Drop 后正常收尾 | ✅ 第 152 轮 `crates/lanc/tests/shared.rs`（QEMU，串口 `BLV`；IR 为 volatile store/load + `cli`/`popfq`）；第 153 轮 helper 持 `&CriticalSection`；第 155 轮 Pair 聚合；`checks.rs::shared_aggregate_payloads_are_token_gated`（IR `load/store volatile %struct.0`、`[2 x i64]`） |

### 8.3 原子 IR / 指令断言

| 编号 | 断言 | 状态 |
|---|---|---|
| A-01 | `--emit-ir` 含 `load atomic`/`store atomic`/`atomicrmw add`/`atomicrmw xchg`/`cmpxchg`/`fence seq_cst`（按源码各一处） | ✅ `crates/lanc/tests/atomics.rs::atomic_orders_have_ir_evidence`（第 142 轮） |
| A-02 | 5 个 order 数值 → 5 个 LLVM 后缀逐一断言；`cmpxchg` 双序映射（0..=4 五对）逐一断言 | ✅ 同上（load/store/rmw/cmpxchg + fence 全 5 档） |
| A-03 | x86 汇编断言：release store / acquire load **不含** `sfence`/`lfence`（钉住 §4.3 纠正） | ✅ `atomics.rs::atomic_orders_lower_to_x86_tso_instructions`（第 142 轮；整体无 lfence/sfence，fence(1/2/3) 只有 `#MEMBARRIER`，fence(4) 完整屏障） |
| A-04 | DCE 不删 `load volatile`/`store volatile`/`atomicrmw`/`fence` | ✅ 第 146 轮 `crates/lanc/tests/atomics.rs::dce_keeps_atomic_and_volatile_operations`（IR 仍含 `store/load volatile`、`store atomic`、`atomicrmw add`、`fence seq_cst`） |
| A-05 | `Send`/`Sync` 自动推导矩阵（§5.2 逐行） | ✅ 第 147 轮：`crates/l-types/tests/send_sync.rs`（9 条：标量/原子、裸指针/Cap、引用 SS-3、Mmio/Volatile、聚合、枚举、fn/闭包/dyn、切片、递归 coinductive）+ `matrix.rs` 每 `TyKind` 的 `is_send`/`is_sync` 列 |

### 8.4 litmus 测试（目标；x86 TSO 用 QEMU 双 vCPU，弱序用 aarch64 QEMU）

| 名字 | 形态 | x86 TSO 期望 | 说明 |
|---|---|---|---|
| **MP**（message passing） | P0: `x=1; y=1`; P1: `r1=y; r2=x` | `r1==1 && r2==0` **禁止** | 发布数据后置标志，TSO 上标志可见即数据可见 |
| **SB**（store buffering） | P0: `x=1; r1=y`; P1: `y=1; r2=x` | `r1==0 && r2==0` **允许** | + `mfence`/`SeqCst` 后禁止（`SeqCst` 成立性测试） |
| **LB**（load buffering） | P0: `r1=y; x=1`; P1: `r2=x; y=1` | `r1==1 && r2==1` **禁止** | 弱序目标（aarch64）上**允许**——目标形态用例 |

> 说明：litmus 的允许/禁止结论**按目标**列，不能跨目标复用；仓库**当前没有**多核 litmus harness（无 `-smp` 测试），登记为 GL-04c/§8.5 的关闭项。

### 8.5 验收门槛（GL-04c 退出条件）

| 判据 | 现状 | 关闭条件 |
|---|---|---|
| 原子序映射（x86 + ARM 目标形态） | 🟡 x86 IR 已验；ARM 未验 | §5.1 表 + A-02/A-03 + ARM QEMU 用例 |
| 并发负例 ≥10 | ✅ 16 条（R-14）+ ISR-1/2/3/6/7/9 负例 + R-16（第 145/147/148 轮）+ R-18/R-19（第 151 轮）+ R-20（第 152 轮：Shared 无令牌/非 Copy/drop/static）+ R-21/R-22（第 153 轮：令牌伪造、聚合/容器重复 move）+ R-23（第 154 轮：ISR/`#[no_alloc]` 间接调用）+ R-24（第 155 轮：Shared 非 Copy/引用/令牌载荷、聚合无令牌）+ R-25（第 156 轮：CS 内分配/阻塞/未知外部调用）+ R-26（第 158 轮：ISR/`#[no_alloc]` 调 extern/库函数） | §8.1 R-01..R-26 全绿（R-01/R-02/R-06/R-08/R-10/R-11 需锁/线程 API） |
| QEMU SMP/中断测试 ≥2 | ✅ 中断：`interrupts.rs`、`fp_context.rs`、`usermode`、`isr_shared.rs`（第 143 轮）、`isr_async.rs`（第 148 轮：PIT 异步 IRQ + 嵌套 ISR）、`shared.rs`（第 152 轮：Shared 令牌读写）；**SMP 仍 0**（无 `-smp 2`） | I-01/I-02 + 一次 `-smp 2` 原子计数测试 |
| ISR 借用/分配规则进实现 | 🟡 ISR-1/2/3/4/5/6/7/8/9 已检查（第 142–158 轮）；ISR-4/8 静态（`#[blocking]` 调用图、ISR 内 CS 令牌、**间接调用拒绝** `E-ISR-INDIRECT`、**外部调用拒绝** `E-ISR-EXTERN`）✅；可睡 `Mutex`/优先级/锁序 ⬜；`l-borrow` 的 context 维未做 | ISR-1..ISR-9 检查 + 负例 |
| `Send`/`Sync` 进类型系统 | 🟡 类型级自动推导 + 不可变 `static` 必须 `Sync` 已落地（第 147 轮）；`Shared<T>` 的 Send/Sync（⇒ `T: Send`）已测（第 152 轮）；线程/跨上下文 API 未做 | §5.2 矩阵 + R-10/R-11 负例 + `spawn`/`Shared`/`CriticalSection` |
| 同步原语 / 临界区令牌 | 🟡 `CriticalSection` 令牌 + RAII（第 150 轮：非 Copy/Send/Sync、析构恢复先前 IF、可嵌套；QEMU `BLSAFRNQD`）；`Shared<T>` 令牌门控（第 152 轮：非 Copy、volatile 读写、无令牌 `E-TYPE-MISMATCH`、ISR 访问 → `E-ISR-CS`；QEMU `BLV`）；**第 153 轮**：令牌类型可命名（helper 可接 `&CriticalSection`、可作返回/结构体字段；未初始化/const/static/返回引用 → 拒绝）；聚合/容器 move 补齐（`[s,s]`/`H(cs)`/`vec_push` 后源不可再用 → `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`）；**第 155 轮**：`Shared<T>` 放宽到 Copy 纯数据 T（标量/裸指针/Copy 结构体/数组/元组；整值 volatile load/store；QEMU `Pair`）；**第 156 轮**：临界区内效果检查（令牌持有期间禁止分配/释放、`print`/`kprint`、`#[blocking]`（含经调用链）、未知外部/间接调用 → `E-CS-EFFECT`；`drop(cs)` 后解除）；`SpinLock`/`Mutex`/`Once`/线程 ⬜；`Shared` 非 Copy/引用 T 不支持（有意） | SYN-2/SYN-3 已落（第 156 轮补临界区效果检查）；其余 SYN-4..7 |
| 对外表述 | 未宣称 | GAP-03 关闭前禁止"并发安全/多核可用" |

## 9. 现状与差距

> **一句话**：**原子、ISR 契约（含间接调用与外部调用拒绝）、临界区令牌（含临界区内效果检查）、`Shared<T>` 令牌门控（Copy 纯数据 T）与聚合 move 已落地，模型仍缺线程/锁与多核**——能发 `load atomic`/`store atomic`/`atomicrmw`/`cmpxchg`/`fence`，ISR-1/2/3/4/5/6/7/8/9 与 `Send`/`Sync` 类型分类/静态强制、`CriticalSection` 令牌/RAII（类型可命名但只能由 `critical_section_enter()` 产生；临界区内禁止分配/阻塞/未知外部调用 `E-CS-EFFECT`）、`Shared<T>`（Copy 纯数据 T：标量/裸指针/Copy 聚合，无令牌不可访问）与聚合/容器 move 已进编译器，ISR 调用图内间接调用一律拒绝（`E-ISR-INDIRECT`）、库函数/无函数体 extern 声明一律拒绝（`E-ISR-EXTERN`），PIT 异步中断/irqsave/嵌套 ISR 已 QEMU 验证；仍没有 happens-before 落到借用检查、没有 `SpinLock`/`Mutex`/`Once`/线程、没有 SMP/litmus；`Shared` 非 Copy/引用 T 不支持（有意）。

| 项 | 状态 | 证据 / 缺口 |
|---|---|---|
| `AtomicU32`/`AtomicU64` 类型 + 布局 + 非 `Copy` | ✅ | `l-types/src/lib.rs:172/268/509/563-569` |
| `atomic_load/store/fetch_add/xchg/cmpxchg` + `fence` 内建 | ✅ | MIR/codegen/运行测试（§8.1 R-12..R-13；§8.3 A-01..A-02） |
| 内存序校验（操作×序、编译期常量、范围） | ✅ | `check.rs:891-995/1612-1640` + 负例（R-14 第 145 轮） |
| LLVM 原子/fence 降级（x86 TSO 由 LLVM 保证） | ✅ IR 层 + 指令级 | `emit.rs`；`atomics.rs::atomic_orders_lower_to_x86_tso_instructions`（第 142 轮） |
| 并发负例集 / IR 指令断言 / litmus | 🟡 负例 ✅（15 + ISR + R-16）；IR/指令断言 ✅；**litmus/SMP ⬜** | §8.1/§8.3/§8.4 |
| 内存模型规范（HB/竞争/同步边） | 🟡 本章已写，实现未接 | 本章 §4.2 |
| `Send`/`Sync` 自动推导 + 不可变 static 强制 | 🟡 类型级 ✅（第 147 轮）；线程 API ⬜ | §4.4、SS-1..SS-9、SYN-7（GL-04c） |
| `CriticalSection`/`Shared`/`SpinLock`/`Mutex`/`Once` | 🟡 `CriticalSection` 令牌/RAII ✅（第 150 轮：`critical_section_enter()`，非 Copy/Send/Sync，析构恢复先前 IF；第 153 轮类型可命名 + 防伪造；第 156 轮临界区效果检查 `E-CS-EFFECT`）；`Shared<T>` 令牌门控 ✅（第 152 轮标量 T；第 153 轮 helper 持令牌；第 155 轮 Copy 纯数据 T）；`SpinLock`/`Mutex`/`Once` ⬜ | §4.6；13 章 §13.4.1 目标；第 148 轮 QEMU `irqsave` 证据 |
| ISR 借用/分配/浮点/阻塞检查 | 🟡 ISR-1/2/3/4/5/6/7/8/9 ✅（第 142–143/148–158 轮）；阻塞（`#[blocking]` 调用图）、CS-in-ISR、间接调用拒绝（`E-ISR-INDIRECT`）、外部调用拒绝（`E-ISR-EXTERN`；`#[no_alloc]` 同拒）静态 ✅；可睡 `Mutex`/锁/优先级 ⬜；第 148 轮 QEMU IRQ/irqsave 证据 | §4.5；10 §3.9；`isr_async.rs`；`checks.rs` |
| SMP 启动契约（BSP→AP） | ⬜ | §4.7；12 章无 AP bring-up |

**与 22 章的逐条对应**：

| 22 章条目 | 本章对应 | 关系 |
|---|---|---|
| **GAP-03**（内存模型/原子序/中断借用/Send-Sync） | §4.1–§4.8、§5、§8、§9 | 本章主体即 GAP-03 的规范侧；关闭条件见 §8.5 |
| **GAP-07**（Cap/域隔离与撤销） | SS-4/SS-5、BOOT-4、§6.4 | `Cap` 跨上下文转移、MMIO 解映射、在途 DMA 的顺序契约 |
| **GAP-18**（启动/中断上下文契约） | ISR-5/ISR-9、BOOT-1/BOOT-5、I-03 | ✅ 已关闭（第 141 轮）；启动状态与保存集细节见 12/24 章 |
| GAP-01/02（已关闭，第 133/138 轮）→ 剩余 GAP-03/07 | RACE-2、SS-2、§6.3 | 借用检查/优化假设是并发健全性的前提；当前剩余并发缺口见 GAP-03/07 |
| GAP-06（Drop/move） | SS-2/SS-8、SYN-7 | move/Drop 是跨上下文传递语义的前提 |
| GAP-13（性能证据） | §8.5 | 并发原语成本未测量；本章不承诺成本数字 |

## 10. 开放问题（OQ-23-*）

| 编号 | 问题 | 影响 | 建议 |
|---|---|---|---|
| **OQ-23-01** | `Atomic<T, Ordering>` 泛型形态 vs v1 的按宽度内建函数（`atomic_load_u64` 等） | API 冻结/单态化 | 1.0 内统一（D103）为 `Atomic<T>` 泛型，v1 内建保留为兼容层；先确认 06 章 `TyData::Atomic` 是否扩成泛型 |
| **OQ-23-02** | 数据竞争检查的判定边界（全数据流分析不可判定） | 能否关闭 GAP-03 的"安全子集无竞争" | 采用"显式共享"模型：跨上下文共享必须有 `Shared<T>`/原子/`unsafe` 标注；纯数据流只做保守提示 |
| **OQ-23-03** | ISR 浮点：保存 x87/XMM 还是语言禁止 ISR 用浮点 | GAP-18 二选一 | **已决**：保存上下文（第 140/141 轮落地；x86_64 ✅） |
| **OQ-23-04** | 单核 ISR 是否需要硬件屏障（x86 编译器屏障是否足够；ARM 上 `dmb` 要求） | 单核性能/正确性 | 按目标分别规定：x86 编译器屏障；弱序目标 `dmb ish`（需实测） |
| **OQ-23-05** | 线程 API 归属（`std` 层 `spawn/join` vs `core::task`）与最小面；与 24 章 OQ-24-03（1:1 OS 线程 vs green thread）对齐 | 编辑器/应用 1.0 内（D103）| 先做 `std` 层最小面；`'static` 语法是前置；结论同步 24 章 |
| **OQ-23-06** | `Cap` 跨上下文转移语义（`Endpoint` 转移 vs 一律禁止） | 驱动模型/能力安全 | 1.0 内只允许显式 `Endpoint` 转移；`Cap<Mmio>` 不跨上下文 |
| **OQ-23-07** | 死锁静态检测（锁序检查）与无锁算法内存回收（hazard pointer/epoch/RCU）是否进 1.0 内（D103）| 工具链/驱动数据结构 | 死锁不做语言语义（可选 lint）；回收 1.0 内（D103）只给 `unsafe` 契约，等 dogfood 需求 |

## 11. 交叉引用

| 方向 | 章 | 关系 |
|---|---|---|
| 上游 | **10** 章 §3.9 | 中断/并发借用整节空白 → 本章 §4.5 展开；`Cap`/域规则用于 §4.4 |
| 上游 | **13** 章 §13.4.3 | 原子/fence 实现现状与旧表技术纠正 → 本章 §4.3/§5.1 是规范侧 |
| 上游 | **12** 章 §12.3.5 | `#[interrupt]` 桩 ABI、启动桩、`asm!` clobber → 本章 §4.7/§4.8 |
| 上游 | **24** 章（平台契约） | CPU 启动状态、ISR 保存集、AP 启动序列 → 本章 BOOT-5/ISR-5 引用 |
| 同层 | **09/11** 章 | MIR/程序序（HB-1 的基础）、原子/`fence` 指令；失败三分类总表 |
| 下游 | **17** 章 §3.2.16 | GL-04c 是本章的实现出口；GL 关闭前不得宣称并发安全 |
| 下游 | **22/18** 章 | GAP-03/07/18 的关闭条件与对外承诺前置；`E-RACE-*` 计划码需先在 18 章 §3 注册 |
| 历史 | 02 章 §4.5 | "单核/SMP 目标一句话"的来源；本章把它展开成规则 |

---

