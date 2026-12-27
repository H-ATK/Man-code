# GL-04c 语言层评估（B13-R3；docs/research；不改实现）——并发/内存模型：已落静态契约清单、剩余差距与 B13+ core 可行性分级；**GL-04c 未完成、不关闭**——2026-12-27

> **状态（B13-R3，2026-12-27 23:5x）**：B13 第三轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）**；**本轮为评估轮（无编译器/测试代码改动；docs/state-only → `[skip ci]`，D363）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 已 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04c 🟡 未完成（本评估不改变状态、不关闭、不新开 IR/P0 族）**；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 0. 一句话结论
**GL-04c 的语言层静态契约已落一大半（原子/内存序校验、ISR-1..9、`CriticalSection` 令牌+RAII+效果检查、`Shared<T>` 令牌门控、`Send`/`Sync` 类型级推导 + 不可变 static 强制），但缺线程/锁原语（`SpinLock`/`Mutex`/`Once`）、跨上下文 `Send` 强制、SMP/litmus、happens-before 接入借用检查与 ARM QEMU 验证 → GL-04c 未完成，且剩余项均需 Lead/多 crate 设计或硬件/QEMU 波次，不是 B13 core 单轮可收口项。** 本轮只交付评估与证据索引（不改实现、不关闭 GL-04c、零新 IR/P0）。

## 1. 已落地的语言层静态契约（证据索引；以本仓测试/23 章为准）
| 项 | 状态 | 证据（文件/测试） |
|---|---|---|
| `AtomicU32`/`AtomicU64` 类型、布局、非 Copy；`atomic_load/store/fetch_add/xchg/cmpxchg`/`fence` 内建；内存序校验 | ✅ | 23 章 §9；`crates/lanc/tests/atomics.rs`（6 测试）：`atomic_orders_have_ir_evidence`、`atomic_orders_lower_to_x86_tso_instructions`、`atomic_orders_lower_to_arm_and_riscv_instructions`、`atomic_alignment_is_checked_only_for_pointer_arguments`、`dce_keeps_atomic_and_volatile_operations`、`volatile_read_local_initial_value_survives_dce` |
| ISR 借用/分配/阻塞/浮点规则 ISR-1..9；间接调用 `E-ISR-INDIRECT`；外部/库调用 `E-ISR-EXTERN` | 🟡（静态已检；见 23 章 §8.5/§9） | `crates/lanc/tests/checks.rs`（E-ISR-INDIRECT 5、E-ISR-EXTERN 2 等）；`isr_async.rs`（3 测试：PIT 定时器 IRQ+irqsave 临界区、嵌套中断保存 GP/FPU、令牌 RAII）；`isr_shared.rs`（1：ISR 与 main 用原子共享状态） |
| `CriticalSection` 令牌（非 Copy/Send/Sync；RAII 恢复先前 IF；可嵌套；类型可命名但只能 `critical_section_enter()` 产生；防伪造）；临界区内效果检查 `E-CS-EFFECT` | ✅ | 23 章 §4.6 SYN-2/§9；`checks.rs`（E-CS-EFFECT 27 处断言）；`shared.rs`（1 测试：令牌下 Shared 访问）；`isr_async.rs`（CRITICAL_KERNEL） |
| `Shared<T>` 令牌门控（Copy 纯数据 T：标量/裸指针/结构体/数组/元组 + R16 纯数据枚举；无令牌不可访问；非 Copy；`T: Send`） | ✅（有意不含引用/String/Vec/Atomic/令牌载荷） | 23 章 §4.6 SYN-3/§9；`shared.rs`；`shared_enum.rs`（3：纯数据枚举编译+volatile IR、非纯载荷拒、QEMU 往返） |
| `Send`/`Sync` 类型级自动推导（SS-1..SS-9；`TyData::is_send/is_sync`）+ 不可变 `static` 必须 Sync（`E-STATIC-NOT-SYNC`） | 🟡 类型级 ✅；**线程/跨上下文强制 ⬜** | `crates/l-types/tests/send_sync.rs`（10 测试：scalars/atomics、raw ptr/caps 非 Send/Sync、refs SS-3、mmio/volatile Send 非 Sync、aggregates、enums、fn pointers vs closures/dyn、slice、recursive coinductive、`Shared` iff inner Send）；`matrix.rs`（4 处 is_send/is_sync）；`l-hir/src/resolve.rs`（E-STATIC-NOT-SYNC）；`checks.rs`/`conformance.rs` |
| 并发负例集（R-01..R-26 中已落部分）、IR/指令断言 | 🟡 负例/IR ✅（约 15+ 与 ISR/CS/Shared 相关）；见 §8.5 | 23 章 §8.1/§8.3；`checks.rs`、`conformance.rs`、`atomics.rs` |

## 2. 未落/差距（23 章 §4.4/§4.6/§8.5/§9 明示；代码中无对应类型/内建）
| 缺口 | 现状（23 章） | 需要的层面 |
|---|---|---|
| `SpinLock`/`Mutex`/`Once`（SYN-3..6 等原语） | **⬜**（23 章 §4.6 表；`isr_async.rs` 文档注释亦记「`Shared<T>`/`SpinLock` 仍未做」；代码中无相关类型） | 语言层新类型 + 借用/令牌 API 设计 + codegen；需 Lead 设计（可能多 crate），非单轮 core |
| 线程 API（`thread::spawn`/`join`/TLS）与跨上下文 `Send` 约束 | **⬜**（`Send`/`Sync` 仅类型级；`thread` 无 std 层） | std/OS/运行时（GL-11c / 多 crate）；非 core 单轮 |
| `Cell`/`RefCell` | **⬜**（23 章 §4.4 列未做） | 类型系统/库设计；非 core 单轮 |
| SMP（`-smp 2` 原子计数） | **SMP 仍 0**（23 章 §8.5：无 `-smp 2`） | QEMU 多 vCPU 测试/目标配置（validate/硬/工具链波次），非 core 单轮 |
| litmus（x86 TSO 双 vCPU / 弱序 aarch64） | **⬜**（23 章 §8.4 目标） | QEMU/硬件验证波次；非 core 单轮 |
| happens-before / 数据竞争接入借用检查 | **🟡 规范已写、实现未接**（23 章 §9） | 借用/并发模型大改；需 Lead 设计 |
| ARM QEMU 内存序验证 | **🟡 x86 IR/指令已验；ARM 未验**（23 章 §8.5；`atomics.rs` 有 ARM/riscv 指令断言但无 ARM QEMU） | QEMU/目标验证波次 |
| 跨上下文共享（除 Shared/CriticalSection/unsafe 外） | 仍只能 `unsafe` + 理由（23 章 §4.4） | 依赖上述原语/线程/模型 |

## 3. B13+ core 可行性分级（建议，非承诺）
- **可作 core 单轮（无需新设计/多 crate）**：GL-04a 剩余边界；GL-11j/GAP-25 错编译检测；GAP-03 残余；既有静态检查的边界用例（如 `Shared`/`CriticalSection`/ISR 负例与 QEMU 既有用例的 4 O 级/回归增补）——风险低、可独立验证。
- **需 Lead 决策/设计（B13 core 不自行开）**：`SpinLock`/`Mutex`/`Once` 语言层原语（新类型/API/借用规则/代码生成）；线程 API 与 `Send` 强制；happens-before 接入借用检查；`Cell`/`RefCell`。
- **需硬件/QEMU/多 crate 波次（本批不做）**：SMP `-smp 2`；x86 TSO/aarch64 litmus；ARM QEMU 内存序。
- **结论**：**GL-04c 未完成、不关闭**；B13 后续优先 GL-04a 收尾与 GL-11j/GAP-25，GL-04c 待 Lead 设计裁定（若要立项，建议先 `SpinLock`/`Once` 最小 API + 静态借用契约设计稿，再谈实现）。

## 4. 本轮边界与验证
- **docs/research only**：无编译器/测试代码改动；测试数不变 **1934**（`miscompile_probes` 27/27、borrow 179 不变，来自 B13-R2）；R-12 11/11（sha `F06F183293A64A27`，沿用）；矩阵 **125 行不变**（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r78` 记录本评估；探针无新增。
- **CI**：本提交为 docs/state-only → commit 带 **`[skip ci]`**（D363；不触发 4-job）。CI 回填（本轮前查询）：R1–R19、R21 4/4；R20 skip；R22–R27 4/4 success；**R28 4/4、B11-R1/R2/R3 4/4**；**B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720`、B12-R1 `2e43089e`、B13-R1 `34efe10e`、B13-R2 `8653e167` in_progress**；`241cd7dd`（非主线）failure 如实。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；GL-04c/B13 clean 待全量门+CI+verify（不预判）。
- **不**关闭 GL-04c；**不**新开 IR/P0 族；IR-83 OPEN；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不预判 v57。
- **后续（B13-R4+）**：回 GL-04a 收尾 / GL-11j/GAP-25；GL-04c 待 Lead 设计裁定；全量门锁窗口；CI 回填。
