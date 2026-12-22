# 23 并发、内存模型与 ISR 契约

> 性质：规范正文
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次新增：2026-12-14（用户要求：安全+性能为主，补齐编辑器/Pure 共同前置的并发语义）

> **本章位置**：L9.5 **GL-04c（并发）** 的规范正文。它把 02 章 §4.5、10 章 §3.9、13 章 §13.4.3 的"目标一句话"展开成可判定规则，并给 22 章 GAP-03/GAP-18 提供关闭依据。
> **本章不是现状**：内存模型检查、happens-before 进借用、线程、其余同步原语（`Shared`/`SpinLock`/`Mutex`/`Once`）、SMP 启动契约**仍未实现**；已落地的部分（原子/`fence` 内建、ISR-1/2/3/5/6/7/9、`Send`/`Sync` 类型级、`CriticalSection` 令牌、PIT 异步中断/嵌套 ISR 证据、R-09 对齐等，第 142–150 轮）逐条标 ✅/🟡/⬜（口径见 §1）。

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 规范正文已写；实现只有原子类型/原子指令/`fence`（✅，仅 x86_64 运行级）；内存模型/happens-before/`Send`/`Sync`/线程/原语/ISR 检查 ⬜（GL-04c ⬜，22 章 GAP-03） |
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
| **CONC-3** | **共享即显式**：跨上下文共享只能是 `AtomicU*`、`Cap`/`Shared<T>`、或 `unsafe`+理由；不默认共享 | 错值/UB | §4.2 RACE-2、§4.4 | 🟡 第 152 轮：`Shared<T>` 令牌门控已落（第 155 轮起支持 Copy 纯数据 T；`E-TYPE-MISMATCH` 无令牌）；线程/锁/跨上下文 API ⬜ |
| **CONC-4** | **中断安全**：ISR 只碰 `'static`、不借用主栈、不分配、不阻塞 | 错值/UB/死锁 | §4.5 ISR-1..ISR-9 | 🟡 第 142–158 轮：ISR-1/2/3/4/5/6/7/8/9 静态检查已落（ISR-4 阻塞=`#[blocking]` 调用图，ISR-8 嵌套 CS=`E-ISR-CS`；**第 158 轮**：ISR/`#[no_alloc]` 调库函数或无函数体 extern 声明 → `E-ISR-EXTERN`/`E-UNSUPPORTED`）；可睡 `Mutex`/优先级/锁序 ⬜ |
| **CONC-5** | **单核/SMP 同一套模型**：单核是"核数=1"的实例；不得把"单核所以不用同步"写进语义 | 换核即错值 | §4.2 定义、§4.7 启动 | ⬜ |
| **CONC-6** | **`no_std` 前提**：原子/`fence` 是编译器内建、不依赖 libc；锁/线程不得进入内核必需路径 | 裸机不可链接 | 13 §13.3.3 边界、§4.6 分层 | 🟡 原子/fence 内建 ✅；锁/线程 ⬜ |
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
| **ATO-1** | v1 原子类型只有 `AtomicU32`/`AtomicU64`（布局=同宽整数，自然对齐、非 `Copy`）；`AtomicU8/U16/Usize/AtomicPtr`、`Atomic<T, Ordering>` 泛型是**目标（L9.5）** | 报错（未知类型） | 🟡 两种宽度 ✅；泛型 ⬜ |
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

> **状态（2026-12-14 第 150 轮）**：类型级自动推导**已落地**——`l-types` 的 `TyData::is_send`/`is_sync` 按 SS-1..SS-8 推导（矩阵测试 `crates/l-types/tests/send_sync.rs` + 类型矩阵 `matrix.rs`）；**强制点**：不可变 `static` 的类型必须 `Sync`（否则 `E-STATIC-NOT-SYNC`，`l-hir/src/resolve.rs`；`static mut` 不强制，访问本就要 `unsafe` + 理由并由 ISR-7 检查，与 Rust 一致）。**未做**：`thread::spawn`/`join`、跨上下文 API 的 `Send` 约束、`Shared`/`SpinLock`/`Mutex`/`Once`（SYN-3..6）、`Cell`/`RefCell`；**`CriticalSection` 令牌已落（第 150 轮：非 Copy/非 Send/非 Sync + RAII 恢复先前 IF）**；跨上下文共享仍只能 `unsafe` + 理由。名称与自动推导规则按 OQ-23-01；**线程/TLS/共享/锁进当前 1.0（GL-11c/GL-04c，D88）**，不再等 1.0 内（D103）。

| 编号 | 规则（目标） | 说明 |
|---|---|---|
| **SS-1** | `T: Send` = `T` 的值可安全**转移**到另一上下文；`T: Sync` = `&T` 可安全**共享**给另一上下文 | 两者独立 |
| **SS-2** | 自动推导：struct/enum/array/tuple 的 `Send`/`Sync` = 所有字段/元素同时满足；用户手写 impl/泛型 trait 按 GL-04b 当前 1.0 收口 | 与 06 章 `is_copy` 推导同构 |
| **SS-3** | 引用：`&T: Send` ⇔ `T: Sync`；`&T: Sync` ⇔ `T: Sync`；`&mut T: Send` ⇔ `T: Send`；`&mut T: Sync` ⇔ `T: Sync` | `&mut` 的独占性随值走 |
| **SS-4** | 裸指针 `*mut T`/`*const T`：**既非 `Send` 也非 `Sync`**（目标）；跨上下文传递裸指针必须 `unsafe` | 反例 R-10 |
| **SS-5** | `Cap<T>`/`Cap<Mmio<T>>`：**默认既非 `Send` 也非 `Sync`**——能力绑定授权上下文；跨上下文转移只能走显式能力转移 API（`Endpoint`，**当前 1.0 GL-11g/GL-04d**；撤销/在途 DMA 见 GAP-07） | 撤销/在途 DMA 见 GAP-07 |
| **SS-6** | `Mmio<T>`：`Send`（可转移所有权），**非 `Sync`**；`&Mmio<T>` 只在同上下文内共享，跨上下文访问寄存器由设备契约（`unsafe`）规定 | GAP-07/18 |
| **SS-7** | `AtomicU32`/`AtomicU64`：`Send + Sync`；`Cell<T>`/`RefCell<T>`：`T: Send` 时 `Send`、**非 `Sync`**（13 R-13.3.4-i）；`Volatile<T>` 非 `Sync` | 原子是安全共享的唯一安全基元 |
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

### 4.6 同步原语目标形态（L9.5/1.0 内（D103）；SYN-2/SYN-3 已落（第 156 轮补临界区效果检查），其余 ⬜）

| 编号 | 原语（暂定名） | 语义（目标） | 禁止 |
|---|---|---|---|
| **SYN-1** | 通用 | 所有锁/令牌**显式**；获取/释放成本可预测；不得隐藏锁（CONC-2） | 在 ISR 用可睡原语 |
| **SYN-2** | `CriticalSection`（✅ 第 150 轮：`critical_section_enter()` 返回 RAII 令牌；第 152 轮 `Shared<T>` 令牌门控第一刀；第 153 轮令牌类型可命名 `&CriticalSection` 参数/返回/字段，但仍只能由 `critical_section_enter()` 产生；**第 156 轮：临界区内效果检查**——令牌持有期间禁止分配/释放、`print`/`kprint`、`#[blocking]` 调用（含经调用链）、未知外部/间接调用 → `E-CS-EFFECT`） | 单核关中断令牌：`enter()` 关本核中断并返回令牌；令牌**非 `Copy` 非 `Send` 非 `Sync`**；退出恢复**先前 IF**（不是无条件 `sti`）；可嵌套（每层令牌各自存 flags）；临界区内禁止分配/阻塞/未知外部调用 | 跨上下文传递令牌；在临界区内调用可能重入的代码；伪造令牌（未初始化 `let`、`const`、`static`、返回 `&CriticalSection` → 拒绝）；临界区内分配/阻塞/未知外部调用（`E-CS-EFFECT`，第 156 轮） |
| **SYN-3** | `Shared<T>`（✅ 第 152 轮第一刀：`shared_new(v)`；`shared_read(shared, &token)` / `shared_write(shared, &token, v)`；**第 155 轮起 T = 纯数据**（标量/裸指针/结构体/数组/元组）；**R16（2026-12-19）起纯数据枚举也可**（`Color`/`Msg(i64)`/`Option<i64>`/`Result`/嵌套枚举；整值 volatile load/store `%enum.N`）；含引用/String/Vec/Atomic/令牌载荷（结构体或枚举）仍拒绝；第 153 轮 helper 可接 `&CriticalSection`） | 只能凭 `&CriticalSection` 令牌访问；无令牌无法取得 `&T`/`&mut T`（安全访问的编译期证明）。v1 形态：读是 `T` 的**拷贝**、写是**整值替换**（不返回引用 → 不会把 `&mut T` 带出令牌生命周期；聚合是整值 volatile load/store）；`Shared<T>` 非 Copy（move 后源不可用）；`Send`/`Sync` 都要求 `T: Send`；可命名类型（`&Shared<T>` 参数/返回）；令牌类型可命名（第 153 轮），但只能由 `critical_section_enter()` 产生 | 无令牌访问（`E-TYPE-MISMATCH`）；把 `&mut T` 带出令牌生命周期（v1 结构上不可能：不返回引用）；`Shared<含引用/String/Vec/Atomic/令牌的 T>`（`E-UNSUPPORTED`；纯数据枚举 R16 起允许）；`drop(shared)`（`E-DROP-CAP`）；`static` 初始化（`E-UNSUPPORTED`）；复制令牌（`[cs, cs]`/`H(cs)` 后再用源 → `E-USE-AFTER-MOVE`，第 153 轮补齐） |
| **SYN-4** | `SpinLock<T>` | SMP 自旋锁：CAS(acquire) 获取、release 释放；guard **非 `Send`**；自旋期间不关中断 → 与 ISR 共享的锁必须 `lock_irqsave(&cs)`；单核优先用 `CriticalSection` | 在 ISR 用裸 `SpinLock` |
| **SYN-5** | `Mutex<T>` | 可睡锁：**仅线程/宿主层可用**，内核 v1 不承诺（无调度器）；被中断上下文可抢占时持有 = 死锁风险 | ISR、持有 `SpinLock`/CS 时使用 |
| **SYN-6** | `Once<T>` | 状态机 `Uninit→InProgress→Done`；`call_once` 可多上下文并发；初始化函数必须不分配/不阻塞（含 ISR 调用）；**不可重入** | 递归 `call_once` |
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
| `Cell<T>` / `RefCell<T>` | `T: Send` | ⛔ | SS-7；类型未实现（1.0 内（D103）） |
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
