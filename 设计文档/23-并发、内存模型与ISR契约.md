# 23 并发、内存模型与 ISR 契约


> **当前口径（D505/D507/D508）**：除 Pure 外全部 MITNC-1.0；Pure/Man-App 私有；路线/门况见 19 与 `status`。**省 token**：非规范/历史/证据已归档（见文末/节内指针），正文只留规范；默认按任务 grep，不整读。
> 性质：规范正文
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次新增：2026-12-14（用户要求：安全+性能为主，补齐编辑器/Pure 共同前置的并发语义）

> **本章位置**：L9.5 **GL-04c（并发）** 的规范正文。它把 02 章 §4.5、10 章 §3.9、13 章 §13.4.3 的"目标一句话"展开成可判定规则，并给 22 章 GAP-03/GAP-18 提供关闭依据。
> **本章不是现状**：数据竞争/happens-before 静态检查、happens-before 进借用、线程 API、`Mutex`、SMP 启动契约**仍未实现**；已落地（✅/🟡 逐条标）：原子/`fence` 内建、`Send`/`Sync` 类型级、`CriticalSection` 令牌+效果检查、`Shared<T>`、`SpinLock<T>`/`SpinGuard<T>`/`Once<T>`/`once_get`（GL-04c M1）、ISR-1..9 静态检查、ISR 禁 `spin_lock`/`call_once`、CS↔SpinLock 不嵌套、PIT 异步中断/嵌套 ISR 证据、`isr_async`/`shared`/`shared_enum`/`const_static`/`atomics`/`gl04c_m1_asm` 测试；**不关闭 GL-04c**（余项见 §2/§3）。

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 规范正文已写；语言层静态契约（原子/`fence`、`Send`/`Sync`、`CriticalSection`/`Shared`/`SpinLock`/`Once`/`Guard`、ISR-1..9、CS/Guard/Once 效果检查）✅ 已落（2027-01-02，GL-04c M1）；线程 API/`Mutex`/TLS（GL-11c/OQ-U-08）、SMP/litmus/ARM QEMU（最终验证）、happens-before 进借用（OQ-U-08）、`Cell`/`RefCell` 未落（GL-04c 仍不关闭，22 章 GAP-03） |
| 事实基线 | `crates/l-mir/src/mir.rs:295/301/309/354/493`（原子与 `fence` 的 MIR 指令）、`crates/l-hir/src/check.rs:891-995`（内存序校验）、`crates/l-codegen-llvm/src/emit.rs:2390-2399/2904-2982/3506-3519`（LLVM 原子/fence 降级）；测试清单见 §8。测试数/阶段以 `status/manifest.json` 为准 |
| 上游 | 01 §4.2/§4.3/§6、02 §4.3/§4.5、10 §3.9、13 §13.4.3、22 章 GAP-03/07/18 |
| 下游 | 12（`#[interrupt]`/启动桩）、13（`core` 原语落地）、17 §3.2.16（GL-04c）、24 章（平台契约） |
| 依赖章 | 09（MIR/程序序）、11（失败分类）、18（诊断码注册） |

## 1. 本章约定与术语（读法）

**状态标记**（与全部规范章一致）：

| 标记 | 含义 |
|---|---|
| ✅ | 有测试或 IR/指令证据，且与实现一致 |
| 🟡 | 部分实现，或规则已写但只有间接证据；缺口编号附在单元格里 |
| ⬜ | 未实现（规范可先写死，但**不得**当作能力对外承诺） |
| **目标（L9.5/1.0 内（D103））** | 规范先写死的目标形态；实现未做，必须能追到 22 章 GAP 编号 |

**规则 ID**：`CONC-*` 不变量、`CTX-*` 执行上下文、`HB-*` happens-before、`RACE-*` 数据竞争、`ATO-*` 原子/内存序、`SS-*` Send/Sync、`ISR-*` 中断、`SYN-*` 同步原语、`BOOT-*` 启动、`BAR-*` 屏障。**失败类别**沿用 01 章 §6：报错 / 有定义 / 错值 / UB；**错值一律禁止**（INV-09）。

**术语**：

| 术语 | 定义 |
|---|---|
| 执行上下文 | 一个可被独立调度/抢占的指令流：主上下文、线程、ISR、启动上下文、AP 上下文（§4.1） |
| 位置（location） | 一个可读写的 RAM 对象：标量、struct 字段、数组元素、`AtomicU*`；访问分原子（只由 `atomic_*` 产生）与非原子（含 `volatile`）；MMIO 寄存器不算（§6.4） |
| 冲突访问 | 同一位置上的两次访问，至少一次是写，且两次不全为原子访问（定义见 §4.2） |
| happens-before（HB） | 程序序 + 同步边的传递闭包；数据竞争判定的唯一依据 |
| 同步边 | release→acquire、fence 对、锁 unlock→lock、Once、上下文创建/join 等（§4.2） |
| 数据竞争 | 两个冲突访问来自不同上下文且无 HB；安全子集禁止，`unsafe` 契约内为 UB |
| 临界区 / 关中断令牌 | 由 `CriticalSection` 令牌或锁保护的、与他上下文互斥的代码区间；令牌 = `enter()` 返回的不可复制证明（§4.6，目标） |

## 2. 范围与目标

### 2.1 本章管什么

1. **执行上下文**：主上下文/线程/ISR/启动上下文/AP 的定义、初始化顺序、上下文之间的切换点（§4.1）。
2. **数据竞争与 happens-before**：位置/冲突访问/同步边的定义、安全子集禁止数据竞争、`unsafe` 契约内 UB、目标诊断码 `E-RACE-*`（§4.2）。
3. **原子与内存序**：`Ordering` 语义、允许的 "操作×序" 组合、LLVM/目标映射（x86 TSO、ARM 目标形态）、`fence` 语义；**纠正**"Release=sfence / Acquire=lfence"（§4.3、§5.1）。
4. **`Send`/`Sync`**：自动推导、指针/`Cap`/MMIO 规则、负例（§4.4，目标）。
5. **ISR 契约与同步原语目标形态**：ISR 只访问 `'static`、禁止借用主栈/分配/阻塞、优先级与嵌套、irqsave 临界区、ISR-safe 原子、`#[interrupt]` 约束；`CriticalSection`/`Shared<T>`/`SpinLock<T>`/`Mutex<T>`/`Once<T>` 的语义边界与"不承诺 async 线程调度"（§4.5/§4.6）。
6. **启动与屏障**：BSP→AP 的 release/acquire 发布、页表/栈可见性；`volatile`/atomic/`fence`/`asm!` 的优化约束（§4.7/§4.8）。

### 2.2 本章不管什么

| 不管 | 归谁 | 理由 |
|---|---|---|
| 具体原子指令的编码/寄存器分配 | 12 章、LLVM | 本章的契约是 LLVM IR 层语义，不是机器码写法 |
| `core`/`std` 的 API 形状与分层 | 13 章 | 本章给语义约束，13 章落地类型/函数 |
| CPU 启动状态（DF/A20/FPU/栈对齐）、ISR 保存集 | 24 章（平台契约）+ 12 章 §12.3.5 | 本章只规定内存序/可见性；GAP-18 的细节不在本章重复 |
| 诊断码编号与注册 | 18 章 | 本章只给**计划码**并注明未注册（INV-10：先登记再实现） |
| 借用路径/冲突判定算法 | 10 章 | 本章只增加"跨上下文"这一维（目标） |
| async/await、协程、调度器 | 17 章（不做 async 语法） | **不做 async 语法/关键字；async/事件循环库进当前 1.0 GL-11c（D88）；线程/TLS 进 GL-11c**；调度器/协程语法不纳入当前系统核心 |
| 设备寄存器/DMA 的设备侧顺序 | 驱动/24 章 | 语言只保证 CPU 侧屏障，设备侧由手册契约规定 |

### 2.3 依赖与出口

| 依赖 | 提供什么 | 本章怎么用 |
|---|---|---|
| **01** | 四条要求、INV-04/09、失败三分类 | 数据竞争=UB（`unsafe`）或报错（安全）的裁决依据 |
| **10** | 借用/`Cap`/域规则 | ISR 借用、`Cap` 跨上下文（§4.4/§4.5） |
| **13** | 原子/`fence` 实现现状、`Volatile`/`Mmio` | §4.3/§5.1 只引用其证据，不重抄"实现怎么发 IR" |
| **22** | GAP-03/07/18、对外承诺前置表 | 关闭条件、不得宣称项 |

**出口**：本章是 GL-04c 的规范侧；GL-04c 关闭 = §4 规则进实现检查（§7）+ §8 测试全绿 + 22 章 GAP-03 关闭条件全过。关闭前**不得**对外宣称"并发安全/内存模型已定/可以写多核驱动"。

## 3. 约束与不变量

| 编号 | 不变量 | 违反后果 | 强制方式 | 状态 |
|---|---|---|---|---|
| **CONC-1** | 安全子集**无数据竞争**（目标）：跨上下文共享的可变状态必须原子或锁/CS 保护 | UB（数据竞争） | §4.2/§4.4/§4.5 检查（目标）；当前无检查 | ⬜ GAP-03 |
| **CONC-2** | **无隐藏锁、无隐藏线程**：语言不插入锁/不隐式创建线程/不隐式原子化（INV-04） | 不可预测成本 | 语法层无此类构造；原语必须显式调用 | ✅（原语都未实现，因此也未被隐藏） |
| **CONC-3** | **共享即显式**：跨上下文共享只能是 `AtomicU*`、`Cap`/`Shared<T>`、或 `unsafe`+理由；不默认共享 | 错值/UB | §4.2 RACE-2、§4.4 | 🟡 第 152 轮：`Shared<T>` 令牌门控已落（第 155 轮起支持 Copy 纯数据 T；`E-TYPE-MISMATCH` 无令牌）；线程/跨上下文 API ⬜；**✅ 2027-01-02：`Shared<T>`、`CriticalSection`、`SpinLock<T>`、`Once<T>`、`SpinGuard<T>` 已落（GL-04c M1）** |
| **CONC-4** | **中断安全**：ISR 只碰 `'static`、不借用主栈、不分配、不阻塞 | 错值/UB/死锁 | §4.5 ISR-1..ISR-9 | 🟡 第 142–158 轮：ISR-1/2/3/4/5/6/7/8/9 静态检查已落（ISR-4 阻塞=`#[blocking]` 调用图，ISR-8 嵌套 CS=`E-ISR-CS`；**第 158 轮**：ISR/`#[no_alloc]` 调库函数或无函数体 extern 声明 → `E-ISR-EXTERN`/`E-UNSUPPORTED`）；**✅ 2027-01-02：ISR 禁 `spin_lock`/`call_once`（SL-5/OC-4）、CS 内禁 `spin_lock`/`call_once`（SL-6/OC-4）、guard 内禁调用（SL-3）已落**；可睡 `Mutex`/优先级/锁序 ⬜ |
| **CONC-5** | **单核/SMP 同一套模型**：单核是"核数=1"的实例；不得把"单核所以不用同步"写进语义 | 换核即错值 | §4.2 定义、§4.7 启动 | ⬜ |
| **CONC-6** | **`no_std` 前提**：原子/`fence` 是编译器内建、不依赖 libc；锁/线程不得进入内核必需路径 | 裸机不可链接 | 13 §13.3.3 边界、§4.6 分层 | 🟡 原子/fence 内建 ✅；`SpinLock`/`Once`（无隐藏分配）✅；线程 API/`Mutex`/TLS ⬜（OQ-U-08/GL-11c） |
| **CONC-7** | **原子序显式**：所有原子操作必须给 `Ordering`（无默认值），`SeqCst` 不是默认（13 R-13.3.4-d） | 性能/同步二选一错 | §4.3 ATO-3；checker 已强制 | ✅（内存序规则测试） |
| **CONC-8** | **`volatile` ≠ 同步**：volatile 不提供原子性、不提供 happens-before（13 R-13.3.4-g） | UB（伪同步） | §4.8 BAR-1 | 🟡 volatile 已内建；规则未进检查 |
| **CONC-9** | **缺口未关不得宣称**：GAP-03 关闭前，对外不得写"内存模型已定/并发安全/多核可用" | 误导 | 22 章 §1 承诺表 | ✅（文档侧已约束） |

## 4. 规范正文

### 4.1 执行上下文

| 上下文 | 进入方式 | 可被谁抢占 | v1 现状 |
|---|---|---|---|
| **主上下文（main）** | `#[entry]`/`main` 进入；单核只有一个 | ISR、线程调度（1.0 内（D103）） | ✅ 有入口；无"上下文"类型概念 |
| **线程（1.0 内（D103））** | `thread::spawn`（暂定，`std` 层，1.0 内（D103）） | 调度器 | ⬜ 无线程 API |
| **ISR** | `#[interrupt(N)]` 生成的 `<name>_isr` 桩调用 handler | 更高优先级 ISR（若未屏蔽） | 🟡 桩已实现；**无任何语义检查**（10 §3.9） |
| **启动上下文（BSP boot）** | `_start` 桩 → `#[entry]`，早于主循环 | 中断（首次 `enable()` 后） | ✅ 桩/入口已有；启动状态契约见 12 §12.3.5.1 / 24 章（GAP-18 已关闭） |
| **AP 上下文（SMP，目标）** | BSP 发 INIT-SIPI → AP 入口 | 本核 ISR/调度 | ⬜ 未实现（无 AP 启动） |

| 编号 | 规则（MUST） | 失败类别（违规时） | 状态 |
|---|---|---|---|
| **CTX-1** | 每个函数属于一个**上下文类别**（上表 5 类）；类别由入口属性 + 调用图确定，不靠运行期判断 | 报错（目标） | ⬜ 无上下文模型 |
| **CTX-2** | 上下文切换只允许发生在：中断进入/返回、线程调度、`_start→#[entry]`、显式同步 API；语言不提供隐藏切换（CONC-2） | 报错（目标） | ⬜ |
| **CTX-3** | ISR 不返回值、不调用可阻塞 API、不分配（§4.5） | 报错（目标） | 🟡 第 151 轮：ISR-4 阻塞调用（`#[blocking]` 调用图 → `E-ISR-BLOCKING`）与 ISR-8 CS 嵌套（`E-ISR-CS`）已静态检查；可睡 `Mutex`/优先级/锁序 ⬜ |
| **CTX-4** | 单核初始化顺序固定：`_start` → `#[entry]` → 平台初始化（24 章）→ **所有 ISR 可达的静态状态初始化完成** → 首次 `Interrupts::enable()` → 主循环；`enable()` 之前禁止任何可能触发中断/分配/阻塞的调用 | UB（启动序违规） | ⬜ 无检查；计划 QEMU 测试（§8.2） |
| **CTX-5** | SMP 初始化顺序：BSP 完成页表/IDT/APIC 后再启动 AP；AP 在发布 ready 前不得读写任何共享状态（BOOT-2/3） | UB（目标） | ⬜ |
| **CTX-6** | 线程/TLS 进当前 1.0（GL-11c；D88）；**v1 内核只有主上下文 + ISR**（AP idle 属目标）；**不做 async 语法，不承诺 async 调度器** | 报错（目标） | ⬜ |
| **CTX-7** | 中断可嵌套；嵌套层数与优先级屏蔽由 24 章平台契约规定，本章只规定内存序与共享状态规则 | 报错（目标） | ⬜ |

### 4.2 数据竞争与 happens-before

**定义**：`happens-before`（HB）是下列边的**传递闭包**（a→b、b→c 则 a→c）；两个冲突访问之间没有 HB 就是数据竞争。

| 编号 | HB 边（MUST 之一才算同步） | 说明 |
|---|---|---|
| **HB-1** | 程序序：同一上下文内按 09 章语句/控制流序 | 编译器不得破坏可观察序 |
| **HB-2** | release 原子写/释放序 RMW → acquire 原子读（同一原子对象，且读到释放序列中的值） | 最强、最常用 |
| **HB-3** | fence 对：写数据 → `fence(Release)` → 原子写 flag(Relaxed)；读侧：原子读 flag(Relaxed) 读到该写 → `fence(Acquire)` → 读数据 | 发布大量非原子字段时用 |
| **HB-4** | 锁：同一锁 `unlock`（release）→ 之后的 `lock`（acquire）；同一 `CriticalSection` 退出→再进入（同核） | 互斥 + 同步 |
| **HB-5** | `Once<T>`：初始化完成（release）→ 其他上下文 `call_once` 返回（acquire） | 一次性初始化 |
| **HB-6** | 上下文创建/结束：创建前的操作 → 新上下文启动；线程结束/`join` 前的操作 → `join` 返回；**BSP→AP 只能走 HB-2/HB-3，不走启动边** | HB-6 不适用于跨核"看起来先后" |

| 编号 | 规则（MUST/MUST NOT） | 失败类别 | 状态 |
|---|---|---|---|
| **RACE-1** | **冲突访问**：同一位置、至少一次写、两次不全为原子访问。非原子冲突访问若来自不同上下文且无 HB，即**数据竞争** | —（定义） | — |
| **RACE-2** | 安全子集**禁止**数据竞争；目标编译期报 `E-RACE-*`（码见下） | 报错（目标） | ⬜ 无检查（GAP-03） |
| **RACE-3** | `unsafe` 契约内的数据竞争 = **UB**；理由文本必须写"谁保证不并发访问"（10 §3.9 MUST 的并发版） | UB（契约违反） | 🟡 审计只查有无理由 |
| **RACE-4** | **MUST NOT** 用 `cli/sti`、`volatile`、MMIO、时间、循环次数、"看起来顺序对"代替同步边 | 报错/UB | ⬜ |
| **RACE-5** | 单核主上下文与 ISR 也按**不同上下文**处理：不得因"同一核/关了中断"豁免；只有 `CriticalSection` 覆盖的窗口内互斥 | 报错（目标） | ⬜ |
| **RACE-6** | 同一位置**不得混用**原子访问与非原子访问（要么全原子，要么全程受锁保护） | 报错（目标） | ⬜ |

**目标诊断码（计划，均未注册）**：下表码**不在** `crates/l-frontend/src/diag.rs` 的 `codes::ALL`、18 章 §3 也未收录；按 INV-10，先登记 18 章再加入实现，**不得**在实现前引用为"已有错误码"。

| 计划码 | 触发 | 归属规则 |
|---|---|---|
| `E-RACE-DATA` | 安全代码存在无 HB 的冲突访问（保守可判定场景） | RACE-2 |
| `E-RACE-NONATOMIC` | 跨上下文共享位置的非原子访问（原子/非原子混用） | RACE-6 |
| `E-RACE-SHARED-MUT` | `&mut`/`static mut` 跨上下文共享 | RACE-2、SS-9 |
| `E-RACE-ISR-BORROW` | ISR 借用非 `'static`/主上下文栈 | ISR-2 |
| `E-RACE-MISSING-SYNC` | 用 volatile/MMIO/普通读写当同步（无同步边） | RACE-4、BAR-1 |

### 4.3 原子与内存序

| 编号 | 规则（MUST/MUST NOT） | 失败类别 | 状态 |
|---|---|---|---|
| **ATO-1** | v1 原子类型支持 `AtomicU8`/`AtomicU16`/`AtomicU32`/`AtomicU64`/`AtomicUsize`/`AtomicPtr<T>`（布局=同宽原子存储，自然对齐、非 `Copy`；`AtomicUsize`/`AtomicPtr<T>` 按目标指针位宽映射；`AtomicPtr<T>` 的值类型 `*mut T` 在 load/store/xchg/cmpxchg 调用点校验；2027-01-03 GL-11c R13 新增 8/16 位、`AtomicUsize` 与 `AtomicPtr<T>`）；`Atomic<T, Ordering>` 泛型是**目标（L9.5）** | 报错（未知类型） | 🟡 4 种宽度 + `AtomicUsize` ✅（load/store/fetch_add/xchg/cmpxchg）；`AtomicPtr<T>` v1 ✅（load/store/xchg/cmpxchg_ptr，类型层与同宽 AtomicU* 同一）；Ordering 枚举 ✅（`std::sync::Ordering`，兼容 u32 常量）；`Atomic<T,Ordering>` 泛型/指针 fetch_add ⬜ |
| **ATO-2** | 操作集：`atomic_load/store/fetch_add/xchg/cmpxchg` + `fence`；`fetch_add`/`xchg`/`cmpxchg` 返回**旧值**，`cmpxchg` 成功 ⇔ 旧值 == expected | —（语义） | ✅ 运行测试 |
| **ATO-3** | 内存序必须是**编译期整数字面量** `0..=4`（0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst）；`load` 只允许 {0,1,4}，`store` 只允许 {0,2,4}，RMW/cmpxchg 允许 0..=4 | 报错 | ✅ checker 强制（负例测试） |
| **ATO-4** | `Relaxed` 只保证原子性，**不保证任何序**；需要同步必须用 Acquire/Release（或更强）配对；不得用一组 Relaxed 操作"传数据" | 报错/UB（目标） | ⬜ 无数据流检查 |
| **ATO-5** | 原子对象必须**自然对齐**、且实参 `*mut AtomicU*` 必须有效、确实指向原子对象；原子内建本身不额外要求 `unsafe`，但取得 `static mut` 地址仍要 `unsafe` | 报错（目标）/UB（契约） | ⬜ 无对齐检查（GAP-03 子项） |
| **ATO-6** | `fence(order)` 同时约束**两侧**访问；`fence(Relaxed)` 是 no-op；`fence` 不提供原子性；order 只允许 0..=4 编译期常量 | 报错 | ✅（IR 断言 `fence seq_cst` + 负例） |
| **ATO-7** | `cmpxchg` 的失败序不得是 Release/AcqRel（C++ 限制）；v1 用单 order 参数按 §5.1 表映射为 LLVM 成功/失败两序 | 报错（目标） | 🟡 映射已实现；单序参数无失败序检查 |
| **ATO-8** | 内存序数值 `0..=4` 是 **ABI 的一部分**，不得重排；目标改为枚举 `Ordering`（语法层），数值兼容保留 | 报错 | 🟡 v1 就是 u32 常量 |

**五个序的语义（MUST；具体指令映射见 §5.1）**：

- `Relaxed`：只保证该次访问的原子性，**不向任何方向提供顺序保证**；不得用于传数据（ATO-4）。
- `Acquire` / `Release`（load 或 store/RMW）：读**之后**的访问不得提到该读之前，写**之前**的访问不得沉到该写之后（获取/释放语义；可单独用于 load/store）。
- `AcqRel`（RMW）：同时具备 Acquire 与 Release 语义（读改写一次完成）。
- `SeqCst`：在 Acquire/Release 之上再加**单一全局总序**（所有 SeqCst 操作以同一顺序被所有上下文观察到）。

**`fence` 语义**：`fence(order)` 只排**两侧**访问的序，不保证原子性；`fence` 不与另一个 `fence` 直接配对，而是经原子对象上的写/读构成 HB-3 的 fence 对；`fence(Acquire)`/`fence(Release)`/`fence(SeqCst)` 的硬件代价按 §5.1 目标列。

> **技术纠正（必须写进对外材料）**：**`Release` ≠ `sfence`、`Acquire` ≠ `lfence`**（13 章 §13.4.3 已修正旧表）。x86 是 TSO：release store / acquire load **就是普通 `mov` + 编译器屏障**；`sfence` 只排 store（用于非临时存储/QoS），`lfence` 不是 acquire load 的屏障。独立 `SeqCst` fence 才用 `mfence`。实现把内存序交给 LLVM：`load atomic`/`store atomic`/`atomicrmw`/`cmpxchg`/`fence` 由 x86 后端按 TSO 正确降级；**契约是 IR，不是手写指令**。

### 4.4 `Send`/`Sync` 规则（目标形态，v1 未做）

> **状态（2026-12-14 第 150 轮）**：类型级自动推导**已落地**——`l-types` 的 `TyData::is_send`/`is_sync` 按 SS-1..SS-8 推导（矩阵测试 `crates/l-types/tests/send_sync.rs` + 类型矩阵 `matrix.rs`）；**强制点**：不可变 `static` 的类型必须 `Sync`（否则 `E-STATIC-NOT-SYNC`，`l-hir/src/resolve.rs`；`static mut` 不强制，访问本就要 `unsafe` + 理由并由 ISR-7 检查，与 Rust 一致）。**未做**：`thread::spawn`/`join`、跨上下文 API 的 `Send` 约束、`Shared`/`SpinLock`/`Mutex`/`Once`（SYN-3..6）；`Cell`/`RefCell` 已落 v1（2027-01-03 GL-11c R13）；**`CriticalSection` 令牌已落（第 150 轮：非 Copy/非 Send/非 Sync + RAII 恢复先前 IF）**；跨上下文共享仍只能 `unsafe` + 理由。名称与自动推导规则按 OQ-23-01；**线程/TLS/共享/锁进当前 1.0（GL-11c/GL-04c，D88）**，不再等 1.0 内（D103）。

| 编号 | 规则（目标） | 说明 |
|---|---|---|
| **SS-1** | `T: Send` = `T` 的值可安全**转移**到另一上下文；`T: Sync` = `&T` 可安全**共享**给另一上下文 | 两者独立 |
| **SS-2** | 自动推导：struct/enum/array/tuple 的 `Send`/`Sync` = 所有字段/元素同时满足；用户手写 impl/泛型 trait 按 GL-04b 当前 1.0 收口 | 与 06 章 `is_copy` 推导同构 |
| **SS-3** | 引用：`&T: Send` ⇔ `T: Sync`；`&T: Sync` ⇔ `T: Sync`；`&mut T: Send` ⇔ `T: Send`；`&mut T: Sync` ⇔ `T: Sync` | `&mut` 的独占性随值走 |
| **SS-4** | 裸指针 `*mut T`/`*const T`：**既非 `Send` 也非 `Sync`**（目标）；跨上下文传递裸指针必须 `unsafe` | 反例 R-10 |
| **SS-5** | `Cap<T>`/`Cap<Mmio<T>>`：**默认既非 `Send` 也非 `Sync`**——能力绑定授权上下文；跨上下文转移只能走显式能力转移 API（`Endpoint`，**当前 1.0 GL-11g/GL-04d**；撤销/在途 DMA 见 GAP-07） | 撤销/在途 DMA 见 GAP-07 |
| **SS-6** | `Mmio<T>`：`Send`（可转移所有权），**非 `Sync`**；`&Mmio<T>` 只在同上下文内共享，跨上下文访问寄存器由设备契约（`unsafe`）规定 | GAP-07/18 |
| **SS-7** | `AtomicU8`/`AtomicU16`/`AtomicU32`/`AtomicU64`：`Send + Sync`；`Cell<T>`/`RefCell<T>`：`T: Send` 时 `Send`、**非 `Sync`**（13 R-13.3.4-i）；`Volatile<T>` 非 `Sync` | 原子是安全共享的唯一安全基元 |
| **SS-8** | 无捕获函数指针：`Send + Sync`；闭包/`dyn Trait`：默认不自动，需 `+ Send`/`+ Sync` 约束语法（1.0 内目标（D103），尚无） | — |
| **SS-9** | 负例（目标要拒绝）：`static mut` 跨上下文共享、`&mut` 跨上下文、裸指针跨线程、`Cap` 共享、`RefCell` 跨线程 | 🟡 不可变 `static` 非 `Sync` → `E-STATIC-NOT-SYNC` ✅（第 147 轮）；ISR 碰非原子 `static mut` → `E-ISR-STATIC-MUT` ✅（第 143 轮）；线程/`&mut` 跨上下文/`RefCell` 无 API，未实现 |

### 4.5 中断/ISR 契约

| 编号 | 规则（MUST/MUST NOT） | 失败类别 | 状态 |
|---|---|---|---|
| **ISR-1** | ISR 只能访问 **`'static` 状态**（全局/静态分配）；ISR 函数参数/返回不得含引用或切片（v1 靠 `#[interrupt]` 桩只传帧指针约束） | 报错（目标） | 🟡 签名含引用/切片报 `E-ISR-REF-SIGNATURE`（第 142 轮，含数组/tuple 递归；`l-mir` verify + `isr_handler_signature_must_not_contain_references`）；`'static` 取值约束未做 |
| **ISR-2** | **禁止借用主上下文栈**：任何指向非 `'static` 对象的 `&`/`&mut` 不得进入 ISR（含藏在 `Cap`/结构体里的引用）；目标用 `'static` 约束检查 | 报错（目标） | 🟡 签名层拒绝引用（同 ISR-1）；v1 无生命周期，借用主栈的深层路径仍靠"签名无引用"间接约束（10 §3.9） |
| **ISR-3** | **禁止分配**：ISR 调用图内不得出现 `alloc`/`free`/`Vec` 增长/`String`；实现可复用 `#[no_alloc]`（已实现）的调用图检查 | 报错（目标） | ✅ `E-ISR-ALLOC`（第 142 轮）：复用 `alloc_usage` 不动点，直接 + 经 helper 间接分配都报；回归 `isr_handler_must_not_allocate`；**第 154 轮**：间接调用（fn 指针/`dyn`/闭包）让调用图失效 → `E-ISR-INDIRECT` 一律拒绝；**第 158 轮**：无函数体 extern 声明/库函数（静态不可分析）→ `E-ISR-EXTERN`；`#[no_alloc]` 同样拒绝（`E-UNSUPPORTED`） |
| **ISR-4** | **禁止阻塞/可无限等待**：不得获取"被本核 ISR 抢占时仍持有"的锁，不得调用可睡 `Mutex`；共享锁必须 `irqsave` 获取（§4.6 SYN-4） | 报错（目标） | 🟡 第 148 轮：QEMU 实跑 **PIT 异步 IRQ0 + irqsave 临界区**（`cli` 冻结计数、嵌套 `irq_save` 恢复先前 IF=0、外层恢复后中断回来；`isr_async.rs`，串口 `BLSACNRD`）；第 150 轮 **`CriticalSection` 令牌/RAII 进语言**（`critical_section_enter()`，隔离测试 `BLSAFRNQD`）；第 151 轮 **`#[blocking]` 属性 + ISR-4 静态检查**：ISR 调用图（直接/经 helper）调到 `#[blocking]` 函数 → `E-ISR-BLOCKING`；`#[blocking]` 不能与 `#[interrupt]` 同用（`E-ATTR-VALUE`）；**第 154 轮**：ISR 调用图内**间接调用（fn 指针/`dyn`/闭包）→ `E-ISR-INDIRECT`**（ISR-3/4/7/8/9 只追直接调用，间接调用会让它们全部失效——实测旧行为 ISR 经 fn 指针调分配函数/`#[blocking]` 函数 exit 0）；**第 158 轮**：ISR 调用图内调**库函数（`Callee::Lib`）或无函数体 `extern "C"` 声明** → `E-ISR-EXTERN`（旧行为直接/经 helper 调 `extern "C" fn ext_io()` 均 exit 0——外部实现不可见，无法证明不分配/不阻塞/不碰静态状态；`#[no_alloc]` 同样拒绝）；仍 ⬜：可睡 `Mutex`/等 I/O 自动标注（未来 `Mutex::lock` 自带 `#[blocking]`）、优先级/锁序死锁 |
| **ISR-5** | **浮点/向量**：x86_64 的 ISR 保存集**已含 x87/XMM**（GAP-18 第 141 轮关闭，QEMU 往返 `fp_context.rs`），i386 桩也发 `fxsave/fxrstor`；因此 x86 的 ISR 里用 `f32`/`f64` **不破坏**被中断上下文。**非 x86 目标（aarch64/riscv/thumb/wasm）的 ISR 直接拒绝**（`E-ISR-TARGET`，第 149 轮）——不再需要单独的 `E-ISR-FLOAT` 诊断 | 报错（目标） | ✅ 第 149 轮：`#[interrupt]` 仅 x86（x86_64/i386）；非 x86 → `E-ISR-TARGET`（以前会静默发 x86 桩）；回归 `checks.rs::interrupt_handlers_are_x86_only`（4 个非 x86 目标 + x86_64/i386 正例 + aarch64 `--emit-ir` 不含 `pushq/iretq`）；第 148 轮嵌套 ISR GP/XMM 保持（`isr_async.rs`，串口 `BLIOD`） |
| **ISR-6** | ISR 返回类型只能是 `()` 或 `!`；不得返回错误码（错误处理走标志/队列） | 报错（目标） | ✅ `E-ISR-RET`（第 142 轮，`l-mir` verify；回归 `isr_handler_return_type_must_be_unit_or_never`） |
| **ISR-7** | ISR 与主上下文共享状态：**原子**（ISR-safe：目标上 lock-free 的 load/store/RMW）或 **irqsave 临界区**；plain `static mut` 裸访问在安全代码中禁止 | 报错（目标） | ✅ `E-ISR-STATIC-MUT`（第 143 轮）：ISR 调用图内访问**非原子** `static mut`（读写都查、含经 helper 间接）报错；`AtomicU32/U64` 与只读 `static` 放行；**显式豁免**：直接访问的函数带 `#[unsafe(reason = "...")]`（理由可审计，`lanc audit unsafe` 列出）；`CriticalSection` 已落地（第 150 轮，可把临界区写成 `let _cs = critical_section_enter()`） |
| **ISR-8** | 嵌套中断允许，但（a）共享状态操作必须单原子或持令牌；（b）**MUST NOT** 获取"低优先级已持有且未被本优先级屏蔽"的锁（死锁）；目标 `CriticalSection` 携带屏蔽优先级 | 有定义（死锁）/报错 | 🟡 第 148 轮：**嵌套软件中断**（`int 0x81` 在 `int 0x80` 的 ISR 内）QEMU 验证外层 GP 局部与 `f64`/XMM 现场原样可用（`isr_async.rs`，串口 `BLIOD`）；(a) 的共享状态仍靠 ISR-7/ISR-9；**第 151 轮 ISR-8 静态检查**：ISR 调用图（直接/经 helper）内创建 `CriticalSection` 令牌（`critical_section_enter()` 或等价 `pushfq; pop; cli`）→ `E-ISR-CS`；**第 154 轮**：ISR 调用图内间接调用 → `E-ISR-INDIRECT`（无法证明不建令牌/不加锁）；优先级屏蔽/锁序/死锁检查仍 ⬜ |
| **ISR-9** | `#[interrupt(N)]` 目前**只是 codegen 桩**（ABI 见 12 §12.3.5-c，保存集见 12 §12.3.5.1），**无语义检查**；函数体仍受域/`unsafe` 规则。每个 ISR 修改的静态状态必须在 `#[unsafe(reason)]` 写明"谁保证不并发访问"（单核关中断/优先级/原子） | 报错（目标/工具级） | ✅ 第 148 轮：ISR 调用图（含经 helper）碰**任何可变静态状态**（`static mut` + `AtomicU32/U64`）而 handler 没有 `#[unsafe(reason = "...")]` → `E-ISR-REASON`；只读 `static`、不碰静态状态的 ISR 不要求；理由可被 `lanc audit unsafe` 列出。ISR-1/2/3/6/7 已由 `l-mir` verify 检查（第 142–143 轮） |

### 4.6 同步原语目标形态（L9.5/1.0 内（D103）；SYN-2/3/4/6 已落（`CriticalSection`/`Shared<T>`/`SpinLock<T>`+`SpinGuard<T>`/`Once<T>`+`call_once`+`once_get`，GL-04c M1），SYN-5 `Mutex`/SYN-7 线程 API 未落（OQ-U-08/GL-11c））

| 编号 | 原语（暂定名） | 语义（目标） | 禁止 |
|---|---|---|---|
| **SYN-1** | 通用 | 所有锁/令牌**显式**；获取/释放成本可预测；不得隐藏锁（CONC-2） | 在 ISR 用可睡原语 |
| **SYN-2** | `CriticalSection`（✅ 第 150 轮：`critical_section_enter()` 返回 RAII 令牌；第 152 轮 `Shared<T>` 令牌门控第一刀；第 153 轮令牌类型可命名 `&CriticalSection` 参数/返回/字段，但仍只能由 `critical_section_enter()` 产生；**第 156 轮：临界区内效果检查**——令牌持有期间禁止分配/释放、`print`/`kprint`、`#[blocking]` 调用（含经调用链）、未知外部/间接调用 → `E-CS-EFFECT`） | 单核关中断令牌：`enter()` 关本核中断并返回令牌；令牌**非 `Copy` 非 `Send` 非 `Sync`**；退出恢复**先前 IF**（不是无条件 `sti`）；可嵌套（每层令牌各自存 flags）；临界区内禁止分配/阻塞/未知外部调用 | 跨上下文传递令牌；在临界区内调用可能重入的代码；伪造令牌（未初始化 `let`、`const`、`static`、返回 `&CriticalSection` → 拒绝）；临界区内分配/阻塞/未知外部调用（`E-CS-EFFECT`，第 156 轮） |
| **SYN-3** | `Shared<T>`（✅ 第 152 轮第一刀：`shared_new(v)`；`shared_read(shared, &token)` / `shared_write(shared, &token, v)`；**第 155 轮起 T = 纯数据**（标量/裸指针/结构体/数组/元组）；**R16（2026-12-19）起纯数据枚举也可**（`Color`/`Msg(i64)`/`Option<i64>`/`Result`/嵌套枚举；整值 volatile load/store `%enum.N`）；含引用/String/Vec/Atomic/令牌载荷（结构体或枚举）仍拒绝；第 153 轮 helper 可接 `&CriticalSection`） | 只能凭 `&CriticalSection` 令牌访问；无令牌无法取得 `&T`/`&mut T`（安全访问的编译期证明）。v1 形态：读是 `T` 的**拷贝**、写是**整值替换**（不返回引用 → 不会把 `&mut T` 带出令牌生命周期；聚合是整值 volatile load/store）；`Shared<T>` 非 Copy（move 后源不可用）；`Send`/`Sync` 都要求 `T: Send`；可命名类型（`&Shared<T>` 参数/返回）；令牌类型可命名（第 153 轮），但只能由 `critical_section_enter()` 产生 | 无令牌访问（`E-TYPE-MISMATCH`）；把 `&mut T` 带出令牌生命周期（v1 结构上不可能：不返回引用）；`Shared<含引用/String/Vec/Atomic/令牌的 T>`（`E-UNSUPPORTED`；纯数据枚举 R16 起允许）；`drop(shared)`（`E-DROP-CAP`）；`static` 初始化（`E-UNSUPPORTED`）；复制令牌（`[cs, cs]`/`H(cs)` 后再用源 → `E-USE-AFTER-MOVE`，第 153 轮补齐） |
| **SYN-4** | `SpinLock<T>` | SMP 自旋锁：CAS(acquire) 获取、release 释放；guard **非 `Send`**；自旋期间不关中断 → 与 ISR 共享的锁必须 `lock_irqsave(&cs)`（组合 API 未落；当前规则禁 CS↔SpinLock 嵌套）；单核优先用 `CriticalSection`；**✅ 2027-01-02 GL-04c M1 已落：`spin_new`/`spin_lock(&lock)->SpinGuard<T>`（CAS acq_rel acquire 自旋、guard drop release store、guard 非 Send、SL-2/3/6 与 ISR-SL-5 静态规则、x86_64 asm 4 O 级证据）** | 在 ISR 用裸 `SpinLock` |
| **SYN-5** | `Mutex<T>` | 可睡锁：**仅线程/宿主层可用**，内核 v1 不承诺（无调度器）；被中断上下文可抢占时持有 = 死锁风险 | ISR、持有 `SpinLock`/CS 时使用 |
| **SYN-6** | `Once<T>` | 状态机 `Uninit→InProgress→Done`；`call_once` 可多上下文并发；初始化函数必须不分配/不阻塞（含 ISR 调用）；**不可重入**；**✅ 2027-01-02 GL-04c M1 已落：`once_new`/`call_once(&once, init)`/`once_get(&once) -> Option<T>`（标量+聚合；OC-2..4 效果/调用图检查；ISR 仅 `once_get` 放行）** | 递归 `call_once` |
| **SYN-7** | 线程 API（**当前 1.0 GL-11c；D88**；暂定 `thread::spawn`/`join`；`has_threads`/API 形状见 24 章）**与 async 边界** | `spawn` 要求 `F: Send + 'static`；`join` 建立 HB；**不承诺 async 语法/调度器**——不做 async/await 语法、无隐藏线程/隐藏锁；async/事件循环为库（GL-11c），驱动可用线程/事件循环（02 §4.5） | `spawn` 缺 `Send`/`'static`；把 async 语法当 1.0 能力 |

> **R18 OQ（2026-12-19，主线）**：SYN-4..7 的 API 形状/前置/验收 → **OQ-U-08**（线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/HB 借用/优先级/锁序；依赖用户泛型 GL-04b 与调度器/线程层，GL-04b 前不写半成品 API）；`Shared<&T>`/引用 T → **OQ-U-07**（需生命周期/NLL；`Shared<*mut T>` 为 v1 逃生口）；`Vec` owned 元素 move/消费式 for-each/条件分支流敏感 move → **OQ-U-09**（tombstone/drop flags + 路径敏感 move_check；D63 修订）。详见 19 §4.11、`docs/l9.5/gap-03-remaining-oq-2026-12-19.md`、P-34。**OQ 不是实现**：GAP-03 仍 🟡。

### 4.7 启动与内存序

| 编号 | 规则（MUST/MUST NOT） | 失败类别 | 状态 |
|---|---|---|---|
| **BOOT-1** | 单核启动序见 CTX-4；**开中断本身不是通用同步边**——`Interrupts::enable()` 构成"启动边"：它之前完成初始化 → 之后进入的 ISR 可见；此边**单向**，不得反过来用 | UB（误用） | ⬜ 无此 API |
| **BOOT-2** | BSP→AP 发布：BSP 写 AP 启动参数（页表/栈/入口）→ `fence(Release)` 或 release store 到 `AP_START[i]` → INIT-SIPI；AP 入口 acquire 读参数 → 初始化自身 → release store `AP_READY[i]=1` → idle/调度 | UB（目标） | ⬜ 无 SMP 启动 |
| **BOOT-3** | BSP **只能**在 acquire 读到 `AP_READY[i]==1` 后才向 AP 发布工作；**MUST NOT** 用延时循环/计数观察/`volatile` 轮询替代同步边 | 错值/UB | ⬜ |
| **BOOT-4** | 页表可见性：新页表在别的核使用前必须完成写入 + 目标特定序列（x86 写 CR3 隐含序列化；其他目标见 24 章）；语言层要求 release/acquire 配对或 `fence` | UB（目标） | ⬜ |
| **BOOT-5** | 启动边与 HB 边**不可混用**：初始化完成只对"之后启动的上下文"有序，对已在运行的核必须走 HB-2/3。与 24 章分工：24 章规定 CPU 启动状态（DF/A20/FPU/栈对齐/`-mno-red-zone`/ISR 保存集），本章只规定**内存序与上下文可见性** | UB（目标） | ⬜ 内存序侧未实现（CPU 启动状态见 12/24，GAP-18 已关闭） |
| **BOOT-6** | 违规后果：初始化未完成即开中断/启动 AP = UB（启动序违规）；静态不可判定 → 审计 + QEMU 回归（§8.2） | UB / 错值 | ⬜ |

### 4.8 编译器与硬件屏障

| 编号 | 规则（MUST/MUST NOT） | 失败类别 | 状态 |
|---|---|---|---|
| **BAR-1** | `volatile` 语义：每次访问都真的发生、同上下文内顺序保持、不合并/不删除（13 R-13.3.4-g）；**不提供原子性、不提供 HB**；**MUST NOT** 用 volatile 做跨上下文同步 | 报错（目标）/UB | 🟡 volatile 已内建；规则未检查 |
| **BAR-2** | 优化器不得删除/合并/跨越 `atomic`/`fence`/`volatile` 重排内存访问（13 R-13.3.4-f），也不得把非原子访问改写成原子或反之（目标：IR 层契约测试） | 错值/UB | 🟡 内建已发 IR；Man MIR DCE 不删原子/volatile（A-04 第 146 轮 IR 回归）；LLVM 跨块重排未断言 |
| **BAR-3** | `asm!` 与内存 clobber：v1 默认发 `asm sideeffect`，但**没有 `~{memory}`**，`clobber(...)` 明确报 `E-UNSUPPORTED`（12 §12.3.5-f）；因此**不得把普通 `asm!` 当编译器内存屏障**，需要屏障用 `fence` | 错值（伪屏障） | ✅ 第 146 轮：普通 `asm!` 默认追加 `~{memory}`（编译器屏障）；`options(pure)`/`options(nomem)` 不加；`clobber("memory")` 接受（与 pure/nomem 冲突 → `E-ASM-OPTION`）；其它 clobber 仍 `E-UNSUPPORTED`；回归 `asm_defaults_to_memory_clobber`、`asm_input_shows_in_ir`/`asm_output_constraint_is_eq_r`（约束含 `~{memory}`） |
| **BAR-4** | 单核 ISR 的同步成本：只需编译器屏障时可降级。x86 TSO 上 acquire/release = `mov` + 编译器屏障；弱序目标（aarch64/riscv）按 §5.1 表发 `dmb`/`ldar`/`stlr`（**目标，未验证**） | —（性能/正确性） | 🟡 x86 由 LLVM 降级；ARM 未验 |
| **BAR-5** | `fence` 的语义是"排两侧的序"，不是"刷 cache"；不得用 `sfence`/`lfence` 的直觉替代（见 §4.3 纠正） | 错值 | ✅ 规范已纠正；实现走 LLVM |

## 5. 表格与矩阵

### 5.1 `Ordering` × 目标矩阵

> 契约层是 LLVM IR（实现已发）；x86 列是"由 LLVM 后端按 TSO 降级的实际语义"（IR 层 ✅，**指令级反汇编断言待补**，§8.3 A-03）；ARM 列是**目标形态**（仓库无 ARM 原子测试，GAP-03）。

| `Ordering`（v1 数值） | 允许的操作（v1 校验） | LLVM IR（实现发射） | x86 TSO 实际语义 | ARM 目标形态（未验证） |
|---|---|---|---|---|
| `Relaxed`（0） | load/store/RMW/cmpxchg（全部） | `monotonic`；`fence(0)` 是 no-op | 普通 `mov`（原子性由宽度/对齐保证） | 普通 `ldr`/`str` |
| `Acquire`（1） | load、RMW/cmpxchg | `acquire` | load = 普通 `mov` + 编译器屏障（**不需要 `lfence`**） | `ldar`（ARMv8）/ `ldr`+`dmb ish` |
| `Release`（2） | store、RMW/cmpxchg | `release` | store = 普通 `mov` + 编译器屏障（**不需要 `sfence`**） | `stlr`（ARMv8）/ `dmb ish`+`str` |
| `AcqRel`（3） | RMW/cmpxchg | `acq_rel`（RMW） | RMW 由 `lock` 前缀（或目标等价物）保证 | `ldaxr`/`stlxr` 或 `dmb ish`+RMW |
| `SeqCst`（4） | load/store/RMW/cmpxchg | `seq_cst`；`fence(4)` → `fence seq_cst` | RMW 用 `lock` 前缀；独立 fence 用 `mfence` | `dmb ish`（fence）/ 更强的 RMW |

**cmpxchg 单序 → LLVM 双序映射**（实现 `emit.rs:3506-3514`，✅；负例测试只覆盖 arity/order 范围）：0→`monotonic monotonic`；1→`acquire acquire`；2→`release monotonic`；3→`acq_rel acquire`；4→`seq_cst seq_cst`。

### 5.2 `Send`/`Sync` 矩阵（目标形态；v1 无此类型系统）

| 类型 | `Send` | `Sync` | 说明/状态 |
|---|---|---|---|
| 标量 / struct/enum/array/tuple | 标量恒 ✅；聚合=字段全 `Send` | 标量恒 ✅；聚合=字段全 `Sync` | 自动推导（SS-2）；✅ 第 147 轮 `is_send`/`is_sync`（`send_sync.rs`、`matrix.rs`） |
| `&T` | `T: Sync` | `T: Sync` | SS-3；✅ 第 147 轮 |
| `&mut T` | `T: Send` | `T: Sync` | SS-3；✅ 第 147 轮 |
| `*mut T` / `*const T` | ⛔ | ⛔ | SS-4；✅ 第 147 轮（类型级）；强制点：不可变 `static` 拒绝 |
| `Cap<T>` / `Cap<Mmio<T>>` | ⛔ | ⛔ | SS-5；✅ 第 147 轮（类型级）；`Cap` 转移 API 未做 |
| `Mmio<T>` | ✅ | ⛔ | SS-6；✅ 第 147 轮 |
| `Volatile<T>` | 随 `T` | ⛔ | SS-7；✅ 第 147 轮 |
| `AtomicU32` / `AtomicU64` | ✅ | ✅ | SS-7；✅ 第 147 轮（`Send+Sync`） |
| `Cell<T>` / `RefCell<T>` | `T: Send` | ⛔ | SS-7；✅ 2027-01-03 GL-11c R13 v1（Round 10 安全修正：`std::cell` 注入；`Cell<T: Copy>` get/set/replace，`RefCell` borrow/borrow_mut 作用域回调；!Sync/非 Copy） |
| `String` / `Vec<T>` | `String` ✅；`Vec<T>` 随 `T` | `String` ✅；`Vec<T>` 随 `T` | 实现补充（沿用 Rust 语义）；✅ 第 147 轮 |
| `fn(T) -> R`（无捕获） | ✅ | ✅ | SS-8；✅ 第 147 轮 |
| 闭包 / `dyn Trait` / `dyn Fn` | ⛔ | ⛔ | SS-8；✅ 第 147 轮（默认不自动）；`+ Send + Sync` 语法 1.0 内（D103）|
| `Shared<T>` | ✅ | ✅ | SYN-3；✅ 第 152 轮第一刀：只能凭 `&CriticalSection` 令牌访问（`shared_read`/`shared_write`；无令牌 `E-TYPE-MISMATCH`）；Send/Sync ⇒ `T: Send`；第 155 轮起 T = Copy 纯数据（标量/裸指针/Copy 结构体/数组/元组） |
| `CriticalSection` 令牌 | ⛔ | ⛔ | SYN-2；✅ 第 150 轮类型已落（隐藏 `$CriticalSection` 令牌；非 Copy/Send/Sync） |

图例：✅ = 是该 auto trait；⛔ = 不是。**类型分类已落地（第 147 轮，`l-types`）**；`CriticalSection` 令牌已落地（第 150 轮）；跨上下文 API / `Shared` / 其余同步原语仍是目标；v1 跨上下文共享只能 `unsafe` + 理由。列表外类型（`str`/`Slice` 等）按元素/内层推导；`Format` 不是运行期值（非 Send/Sync）。

### 5.3 ISR 允许/禁止操作表

| 操作 | 主上下文 | ISR | 依据/状态 |
|---|---|---|---|
| 读写局部 / 只读 `static` | ✅ | ✅（仅 ISR 自己的局部与只读静态） | ISR-1 |
| 写 `static mut`（非原子） | 需 `unsafe` | ⛔（编译器报 `E-ISR-STATIC-MUT`） | ISR-7；第 143 轮进 `l-mir` verify（含调用图；只读 static/Atomic 放行） |
| 原子 load/store/RMW | ✅ | ✅（目标：lock-free 实现） | ISR-7 |
| `fence` | ✅ | ✅ | §4.3 ATO-6 |
| volatile/MMIO 读写 | 需 `unsafe` | 需 `unsafe` + 设备契约 | §4.8 BAR-1、24 章 |
| 分配 / 调用可能分配或未知的 API | ✅ | ⛔ | ISR-3；`#[no_alloc]` 可复用 |
| 借用主上下文栈 / 非 `'static` 引用 | ✅ | ⛔ | ISR-2 |
| 浮点/向量（`f32`/`f64`） | ✅ | ✅ x86_64（GAP-18 已关闭；其他目标未验） | ISR-5；12 §12.3.5.1 保存集 |
| 可睡 `Mutex` / `join` / 阻塞 I/O / 忙等 | ✅（线程） | ⛔ | ISR-4；第 151 轮：ISR 调用图调到 `#[blocking]` 函数 → `E-ISR-BLOCKING`（静态）；可睡 `Mutex`/优先级/锁序 ⬜ |
| 裸 `SpinLock` 自旋（未关中断） | ✅ | ⛔ | SYN-4；会死锁 |
| irqsave 临界区（`CriticalSection`） | ✅ | ⛔（ISR 内不嵌套同 CS） | SYN-2/ISR-8；✅ 第 150 轮 `critical_section_enter()` 令牌/RAII（非 Copy/非 Send/非 Sync；析构 `popfq` 恢复先前 IF；嵌套安全；QEMU `BLSAFRNQD`）；✅ 第 151 轮 "ISR 内不嵌套同 CS" 检查（`E-ISR-CS`） |
| 访问 `Shared<T>`（令牌门控） | ✅（需 `&CriticalSection` 令牌） | ⛔（ISR 无法取得令牌；ISR 内建令牌 → `E-ISR-CS`） | SYN-3；✅ 第 152 轮（第 155 轮起 Copy 纯数据 T：标量/裸指针/Copy 聚合；`shared_read`/`shared_write` 必须 `&CriticalSection` 第二参） |
| 嵌套中断 | — | ✅ 有条件 | ISR-8 |
| `panic`/`kprint`/日志 | ✅ | 🟡 平台定；不得分配（24 章） | ISR-3 |
| `#[interrupt]` 生成桩 | — | ✅ | 12 §12.3.5-c；保存集含 x87/XMM（x86_64） |

## 6. 语义细则与边界

### 6.1 每个构造的失败三分类

| 构造 | 报错 | 有定义 | 错值 | UB | 现状 |
|---|---|---|---|---|---|
| 原子 load/store 合法序 | — | 原子读/写结果 | ⛔ | — | ✅ `atomic_store_load_runs` |
| 非法/非编译期内存序（如 load+Release） | `E-UNSUPPORTED`（v1 现状；目标专用码未注册） | — | — | — | ✅ `atomic_memory_order_rules_are_enforced` |
| `cmpxchg` 参数不足 | `E-WRONG-ARITY` | — | — | — | ✅ `atomic_cmpxchg_arity_is_checked` |
| 未对齐/无效原子指针 | 目标报错 | — | — | UB（LLVM 原子要求对齐） | ✅ 运行期 panic（R-09，第 144 轮）；静态弱对齐 `repr(align)` → `E-ATTR-VALUE`（第 145 轮） |
| 同一位置混用原子/非原子 | 目标 `E-RACE-NONATOMIC` | — | ⛔ | UB（`unsafe`） | ⬜ 无检查 |
| 安全代码数据竞争 | 目标 `E-RACE-DATA` | — | ⛔（禁止静默错值） | — | ⬜ 无检查（GAP-03） |
| `unsafe` 内数据竞争 | — | — | — | UB（契约违反） | 🟡 仅理由审计 |
| `volatile` 当同步 | 目标 `E-RACE-MISSING-SYNC` | — | ⛔ | UB（`unsafe`） | ⬜ |
| ISR 分配 | 实际 `E-ISR-ALLOC`（第 142 轮） | — | — | —（若真分配可能重入/失败） | ✅ `isr_handler_must_not_allocate`（直接 + 经 helper） |
| ISR 借用主栈 | 目标 `E-RACE-ISR-BORROW` | — | ⛔ | UB | 🟡 签名含引用/切片 → `E-ISR-REF-SIGNATURE`（第 142 轮）；深层借用（`'static` 约束）未查 |
| ISR 用浮点（上下文已保存，检查未做） | 目标 `E-ISR-FLOAT`（未注册） | 目标：非 x86 目标破坏被中断上下文 | ⛔ | — | ⬜ 无检查 |
| 锁重入 / 两锁逆序 / `Once` 重入 | 目标 `E-ONCE-REENTRANT`（未注册） | 死锁（永久等待） | ⛔ | — | 目标 1.0 内不检查 |
| 启动序违规（未初始化就开中断/启 AP） | 静态不可判定 | — | ⛔ | UB | ⬜ 审计 + QEMU（§8.2） |
| 无锁算法 ABA/回收错误 | — | — | ⛔ | UB（`unsafe` 契约） | `unsafe` 责任（§6.3） |

### 6.2 死锁不是语言错误

**MUST**：把死锁定义为【有定义】：相关上下文永久等待（或由平台 watchdog 复位），**不是 UB、不是错值**。语言**不做**运行期死锁检测；静态锁序检查是可选工具（OQ-23-07）。**MUST NOT** 依赖"死锁=UB"来省同步。

### 6.3 无锁算法只能 `unsafe`

**MUST**：lock-free/wait-free 代码（手写 `cmpxchg` 循环、无锁队列、RCU 风格回收）**必须** `unsafe` + `#[unsafe(reason)]`，理由写清 ABA/回收/初始化三件事。安全子集**不承诺**任何无锁数据结构 API；`AtomicU*` 只保证单个原子操作语义，不保证算法正确。内存回收（hazard pointer/epoch）是 1.0 内目标（D103）（OQ-23-07）。

### 6.4 边界

- **MMIO/设备寄存器不在 §4.2 的数据竞争定义内**（位置=RAM 对象）；并发访问设备寄存器由设备手册 + volatile + 目标屏障约束（24 章/驱动契约）。
- **本章管语义，不管实现**：锁/原子的具体 API 归 13 章；CPU 启动状态与 ISR 保存集归 24 章；诊断码注册归 18 章。
- **v1 强制边界**：无 `Send`/`Sync`、无 ISR 借用检查、无数据竞争检查 ⇒ 跨上下文共享**只能** `unsafe` + `#[unsafe(reason)]`（10 §3.9 MUST），并在理由中写明"单核关中断 / 优先级 / 原子"是哪一种。


> **阶段 14（GL-11f / GAP-03）主线收口（2027-01-02，goal 第 21 轮）**：本轮按 D514 只跑轻量定向回归（`atomics` 6/6：原子/`fence` 内建）；`isr_async`（3 项，QEMU 定时/嵌套中断）在本环境失败、`isr_shared` 未跑，属 QEMU/环境项，未据此改代码也不声称通过。已落（GL-04c M1，2027-01-02）：原子/`fence`、`Send`/`Sync` 类型级、`CriticalSection` 令牌+效果、`Shared<T>`、`SpinLock`/`Once`/`SpinGuard`、ISR-1..9 静态检查。**未做（明确移交，不关闭 GAP-03/GL-11f）**：数据竞争/happens-before 静态检查与 HB 进借用（CONC-1/CONC-5）、线程 API/`Mutex`/TLS（OQ-U-08 → 阶段 29）、SMP/litmus/QEMU 双核证据、DMA/IOMMU/优先级/锁序与真机验证（→ GL-11g/最终验证阶段 32–34）；本章不是现状，实现口径以 13/22/24 与既有证据为准。

> **阶段 20（GAP-03）主线收口（2027-01-02，goal 第 27 轮）**：轻量回归 `checks` `isr_` 10/10、`critical_section` 5/5（沿用阶段 14 的 `atomics` 6/6）；数据竞争/HB 静态检查与 HB 进借用、线程/Mutex/TLS（OQ-U-08 → 阶段 29）、SMP/litmus/QEMU 双核证据、优先级/锁序/真机验证 → 阶段 29/最终验证阶段 32–34；**GAP-03 未闭（仍是 P0）**。

> **阶段 29（OQ-U-08 线程/同步原语/HB）主线收口（2027-01-02，Round 35/40）**：按 D514 只跑轻量回归 `lanc` `atomics` 6/6、`l-types` `send_sync` 10/10；现状：GL-04c M1 静态契约（原子/fence、Send/Sync、CriticalSection/Shared/SpinLock/Once/Guard、ISR-1..9、CS/Guard/Once 效果检查）已落；**Mutex/线程 API/TLS、数据竞争/HB 静态检查与 HB 进借用（CONC-1/CONC-5）、SMP/litmus、优先级/锁序/irqsave 组合、QEMU 双核/真机未做**；未做/移交：需 OS/调度器/硬件与 Lead 设计，以及线程/Mutex/TLS 的 std/运行时实现 → 最终验证阶段 32–34 与后续系统实现；**OQ-U-08/GAP-03/GL-11c 不关闭（GAP-03 仍 P0）**。

> **2027-01-02 GL-11c R13 MutexGuard RAII v1**：host `std::sync::MutexGuard` 已落地——`mutex_lock_guard(mutex: Mutex) -> Option<MutexGuard>` 成功获取后返回 `{handle:i64}` 守卫；守卫非 Copy、非 Send、非 Sync、`needs_drop=true`，作用域退出 drop glue 调 `mutex_unlock` 自动释放；无效/0 句柄返回 None。证据：`host_std_sync_mutex_guard_drop_unlocks_for_other_thread`（跨线程竞争者证明 drop 真正释放锁）、`l-types` `send_sync` 11/11、既有 mutex/condvar/spawn 回归、3 个负例（arity/type/非 Copy）。**未改边界**：Mutex 仍为 i64 非泛型句柄，毒化/递归语义未承诺；数据竞争/HB/优先级/锁序/SMP 仍未做，GAP-03 不关闭。
>
> **D508 省 token 归档（非规范，默认不读）**：原 §7–§11（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 原文见 [archive/token-slim-2027-01-01/23-并发、内存模型与ISR契约.md](../docs/l9.5/archive/token-slim-2027-01-01/23-并发、内存模型与ISR契约.md)。规范正文见上文；当前口径见 19 D505/D507/D508。
