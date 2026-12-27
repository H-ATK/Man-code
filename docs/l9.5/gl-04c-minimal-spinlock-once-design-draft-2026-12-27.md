# GL-04c 语言层设计草案（Lead 审阅稿）：最小 `SpinLock<T>` / `Once<T>` + 静态借用契约（**不实现；不关闭 GL-04c；不宣称安全**）

> 角色/任务：并行 AI-1 `docs-delivery`（**task-146**；夜间窗口；Lead D389：GL-04c 暂不由 B13 core 直接实现，先由 docs 起草最小 `SpinLock<T>`/`Once<T>` 设计稿供 Lead 审）。**只 docs**：无代码/测试/23 章/门/03/18/CI 改动；**不新开 IR/P0**；**不关闭 GL-04c**；**不宣称安全/多核可用**；无付费；`[skip ci]`；不抢 B13 门；不预判 v57。
> **状态快照（2026-12-27 夜间）**：**GL-04c 🟡 未完成（不关闭）**；**GL-07 CLOSED（D385；F1 限定；1/3）**；**GL-05/06 仍 0/2**；整体 **1/3**；**Gate-L NOT_PASSED；1.0 未完成**；**B13 4/40（非 B9；R4 已收口）**；B10 28/40 停、B11 6/40 停、B12 1/40 停（保留、不混入）；IR-83 [P0] OPEN；P0 不 waiver；L2；不发布。
> **本稿性质**：**设计草案/待 Lead 决策**（不是规范冻结、不是实现承诺、不是安全证明）。所有 API/诊断名/代码生成仅为**提议**；未注册任何诊断码、未新增 IR/P0、未改 23 章；未做 SMP/litmus/ARM QEMU/线程/HB；**GL-04c 关闭条件仍按 23 章 §8.5，未满足**。

## 0. 一句话方案

在 **不新增关键字/语法、不引入线程或调度器、不隐藏分配** 的前提下，先提议两个**内置泛型类型**（与现有 `Shared<T>`/`Box<T>` 同级的语言层原语；不是用户泛型/用户 trait）：

1. **`SpinLock<T>`（M1 最小）**：`T` 限 **`Send` + `Copy` 纯数据**（与 `Shared<T>` 现有纯数据面同构：标量 / Copy 聚合 / 纯数据枚举；不含引用、String、Vec、Atomic、令牌、裸指针——裸指针非 Send）。`spin_new(v)` / `spin_lock(&lock) -> SpinGuard<T>`；guard 为 **RAII**（作用域结束/`drop` → release），**非 Copy、非 Send、非 Sync**；`*g` 读写（copy-in/copy-out；不返回引用、不逃逸）。**仅主上下文（非 ISR）使用**；**ISR 调用图禁止 `spin_lock`**；**M1 不提供 `lock_irqsave`**——与 ISR 共享仍走 **`CriticalSection` + `Shared<T>` / 原子**。
2. **`Once<T>`（M1 最小）**：`T` 同上（`Send` + `Copy` 纯数据）；`once_new()`（静态可零初始化）/ `call_once(&ONCE, init) -> T` / `once_get(&ONCE) -> Option<T>`；状态机 **Uninit(0)→InProgress(1)→Done(2)**；恰一次初始化（HB-5：payload 写 → release store Done；acquire load Done → payload 读）；初始化函数必须是**直接函数项** `fn() -> T`，调用图**无分配/无阻塞/无锁/无 CS/无 `call_once`/无间接或外部调用**；`call_once` **ISR 禁止**；`once_get`（非阻塞读）可在 ISR。
3. **后置（M2+，不进 M1）**：非 Copy `T`/guard 引用与生命周期、`MaybeUninit`、`lock_irqsave`/ISR 共享、`Mutex<T>` 阻塞（仅线程/宿主）、线程 API + `Send` 强制、`Cell`/`RefCell`、HB 接入借用检查、SMP `-smp 2`、litmus、ARM QEMU、锁序/公平/优先级、Once 的 ISR 快路径/非 Copy。

> 选择 Copy 纯数据的理由：Man v1 **无生命周期语法**、`Shared<T>` 已有“copy-in/out、不返引用”的成熟形态；M1 不引入 guard 引用返回/`'a`/`MaybeUninit` 的未决设计，**先把“锁原语 + 静态契约 + RAII + ISR 边界”定清**；非 Copy 锁留给 M2 的借用/生命周期设计（见 §7/§8）。

## 1. 对照 23 章与现有契约（只读；不改 23）

| 现有（已落/类型级） | 本稿如何对齐/复用 | 23 章依据 |
|---|---|---|
| `AtomicU32/U64` + 6 内建 + `Ordering` 0–4；`cmpxchg` 单序→LLVM 双序；x86 TSO / ARM 目标形态 | SpinLock 内部锁字（U32）用 **CAS AcqRel + Acquire 自旋 + Release 解锁**；Once 状态用 Acquire load / AcqRel CAS / Release store；不新增 Ordering；不把 Relaxed 用于同步点 | §4.3、§5.1、§8.3、§9 |
| `CriticalSection`（SYN-2）：非 Copy/Send/Sync、RAII 恢复 IF、可嵌套、仅 `critical_section_enter()` 产生；`E-CS-EFFECT` 禁止临界区内分配/`print`/`kprint`/`#[blocking]`/未知外部/间接 | **M1 不允许 SpinLock 与 CS 嵌套**（任一顺序都禁止；避免锁序/ISR 交互）；与 ISR 共享仍用 **CS+Shared/atomics**；`spin_lock`/`call_once` 拟按 **“可能自旋（blocking-effect）”** 复用既有 ISR/CS 效果检查（见 §3/§5） | §4.6 SYN-1/2、§4.5 ISR-4/8、§9 |
| `Shared<T>`（SYN-3）：只能凭 `&CriticalSection` 访问；Copy 纯数据 T；copy-in/out；不返引用；非 Copy；`Send/Sync` 需 `T: Send` | 与 SpinLock **并存、不替代**；ISR 共享路径保持 Shared；M1 SpinLock 不用令牌（`spin_lock(&lock)` 自身即令牌/锁）；T 面与 Shared 同构（纯数据） | §4.6 SYN-3、§5.2、§9 |
| `Send`/`Sync` 类型级（SS-1..9）：`is_send/is_sync`；聚合=字段全；`&T`/`&mut T` 规则；原子 Send+Sync；不可变 `static` 必须 Sync（`E-STATIC-NOT-SYNC`） | `SpinLock<T>`/`Once<T>`：**Send ⇔ T: Send；Sync ⇔ T: Send**（非 Copy）；`SpinGuard<T>`：**非 Copy、非 Send、非 Sync**；静态 `SpinLock<T>`/`Once<T>` 经既有 Sync 检查（T: Send）；**不新增 auto trait/不改变现有矩阵** | §4.4、§5.2、§8.5、§9 |
| ISR-3/4/7/8/9：ISR 禁分配/阻塞/令牌；间接→`E-ISR-INDIRECT`；外部/库→`E-ISR-EXTERN`；ISR 共享状态=原子或 irqsave 临界区；CS-in-ISR→`E-ISR-CS` | **M1：ISR 调用图禁止 `spin_lock` 与 `call_once`**（含经 helper；间接/外部已被现有规则拒）；`once_get` 纯 acquire 读 + Copy，允许 ISR；`SpinLock` 保护的数据**不得与 ISR 共享**；ISR 共享仍用原子/`Shared`+CS；不新增 ISR 共享原语 | §4.5 ISR-3/4/7/8/9、§4.6 SYN-4/6、§8.5 |
| HB-2/HB-3/HB-4/HB-5；死锁非语言错误；无锁算法仅 unsafe；CONC-2 不隐藏锁 | SpinLock 给 HB-4（unlock release→lock acquire）；Once 给 HB-5；自旋/同上下文重入死锁**是定义失败（死锁），不是 UB/语言错误**（§6.2）；不加隐藏锁/不隐式加锁；无锁算法仍须 `unsafe`+理由（§6.3） | §4.2、§6.2、§6.3、§4.6 SYN-1 |
| 线程/TLS/`Send` 强制、`Cell`/`RefCell`、HB 接入借用、SMP/litmus/ARM、`Mutex` | **全部后置（M2+）**；M1 无线程 API → `Send` 仅类型级、**跨上下文强制未启用**；不宣称多核/弱序可用 | §4.4、§4.6 SYN-5/7、§8.4、§8.5、§9、OQ-23-01/02/05/07 |

**GL-04c 退出条件（§8.5）未因本稿改变**：ARM QEMU 未验、SMP 0、并发负例/线程 API 缺、`Send` 强制未做、`SpinLock`/`Mutex`/`Once` 未实现、HB 未接借用、外部审计/verify 未做 → **GL-04c 🟡 未完成、不关闭**。

## 2. API 草案（**示意；未实现；不作为可运行代码**；名称/签名供 Lead 审）

### 2.1 `SpinLock<T>`（M1）

```text
// 类型（内置泛型；T: Send + Copy 纯数据）—— 示意，未实现
SpinLock<T>          // 非 Copy；内部：锁字（U32）+ 隐藏 payload（T）；不暴露布局
SpinGuard<T>         // 非 Copy、非 Send、非 Sync；持有锁借用 + RAII；内部不可伪造

// 构造/静态初始化
spin_new(v: T) -> SpinLock<T>          // 本地；T 为 Copy 纯数据
static LOCK: SpinLock<u64> = spin_new(0u64)   // M1：T 限 Copy 纯数据常量初始化；无需 static mut / unsafe

// 获取/访问/释放（示意）
let mut g = spin_lock(&LOCK)   // 共享借用 &SpinLock<T>；CAS(acquire) 自旋；返回 guard
let x: u64 = *g                // 读 copy（T: Copy）
*g = x + 1u64                  // 写 copy（需 let mut g）
drop(g)                        // 显式释放（release）；或作用域结束 RAII
```

- **`spin_lock(&lock: &SpinLock<T>) -> SpinGuard<T>`**：取 `&SpinLock<T>`（**共享借用**，静态可用、无需 `static mut`）；内部用 CAS(acquire) 获取；竞争时循环 load(acquire)/重试（**不自旋中关中断**）；不调用任何用户函数、不分配、不阻塞系统调用。
- **guard 访问**：仅 `*g` 读/写（copy-in/out）；**不返回 `&T`/`&mut T`，不提供指针逃逸**。`T: Copy` 使 `*g` 读写安全（读为值拷贝；写为整值替换），无“移出非 Copy 后留下未初始化”问题。
- **RAII**：`SpinGuard<T>` 的 drop/作用域结束 → release store 解锁；早返回/普通作用域退出执行；`drop(g)` 后不可再用（`E-USE-AFTER-MOVE`）；`SpinGuard` 非 Copy，不可复制。
- **借用**：guard 持有对 `lock` 的借用（内置借用效应，同 `Box`/`Shared` 的模型）：guard 存活时 `lock` 不可移动/析构；`drop(g)` 后恢复。**同一上下文再次 `spin_lock(&lock)` 允许通过借用检查**（共享借用），但会运行时自旋死锁（M1 不做 owner 检测；§6.2 死锁非语言错误）；可用 **M1 嵌套锁静态规则**规避（§3 SL-6：guard 存活期间禁止任何 `spin_lock` 调用）。
- **ISR**：`spin_lock` 在 ISR 调用图**禁止**（§3 SL-5）；静态 `SpinLock` 在 ISR 中无安全访问路径（字段不公开；无令牌）。**M1 不支持“SpinLock 保护 ISR 共享数据”**；该场景继续用 `Shared<T>`+`CriticalSection` 或原子。
- **不做（M1）**：`try_lock`/超时/公平/优先级/owner 追踪/lock 序检查/`lock_irqsave`/非 Copy T/`&mut T` 引用返回/`*g` 移动非 Copy。
- **可选（请 Lead 定）**：是否额外提供 `spin_try_lock(&lock) -> Option<SpinGuard<T>>`（M1 可先不做；`Option` 已有）。

### 2.2 `Once<T>`（M1）

```text
// 类型：Once<T>（非 Copy；状态 0/1/2 + 隐藏 payload；T: Send + Copy 纯数据）
once_new() -> Once<T>                          // 静态：static ONCE: Once<u64> = once_new()；无需 T 初值
call_once(&ONCE, init: fn() -> T) -> T         // 恰一次初始化；返回 T 拷贝（已初始化则读存值）
once_get(&ONCE) -> Option<T>                   // 非阻塞读：Done→Some(拷贝)，Uninit/InProgress→None
once_is_done(&ONCE) -> bool                    // 可选；acquire/relaxed load
```

- **状态机**：`Uninit(0) → InProgress(1) → Done(2)`；`call_once`：load(acquire) 若 Done → 返回存值拷贝；否则 CAS(0→1, **AcqRel**) 仅一个赢家：执行 `init()` → 写 payload → **release store Done** → 返回拷贝；输家/后来者：自旋 load(acquire) 直到 Done → 读 payload（acquire 之后）→ 返回拷贝。
- **`init` 约束（M1 硬规则）**：必须是**直接函数项** `fn() -> T`（**不接受闭包/fn 指针/`extern`/库函数/间接调用**——保证调用图可分析）；调用图必须 **无分配/释放、无 `print`/`kprint`、无 `#[blocking]`、无 `critical_section_enter`/`spin_lock`、无 `call_once`（任何 Once，防重入）、无未知外部/间接调用**；可读不可变 `static`/原子/纯 helper。建议实现时复用现有 `#[no_alloc]`/ISR 调用图/`E-CS-EFFECT` 风格的不动点分析（**仅为需求；未实现**）。
- **不可重入**：直接调用图规则已静态拒绝 `init → call_once`（任意 Once）；经 `unsafe`/间接绕过 = 自旋死锁（定义失败，非 UB）；不承诺检测。
- **ISR**：**`call_once` 在 ISR 调用图禁止**（可能自旋/执行 init；M1 保守）；**`once_get` 允许 ISR**（仅 acquire load + Copy，无自旋/无分配/无锁）。23 SYN-6 目标提到“含 ISR 调用”，M1 收紧为“仅 `once_get` 可 ISR；`call_once` 待 M2 证明 Done 快路径/无锁 init 后再议”（Lead 决策 Q5）。
- **失败语义**：`init` 内 `panic`/abort = fail-stop（不展开）；状态留在 InProgress（host 若 panic 可终止；freestanding panic handler 决定）；等待者自旋 → 死锁/有定义失败；**不写“可恢复”**；无 `Drop`（T Copy 纯数据）。
- **不返回引用**：`call_once`/`once_get` 只返回 `T` 拷贝；非 Copy T 的 Once 留 M2（生命周期/借用/`MaybeUninit`）。
- **不做（M1）**：非 Copy T、`&T`/`&mut T` 返回、`Once` 的 ISR `call_once`、可重置/多值、带参数 init（需闭包/上下文）、`Once` 动态分配。

### 2.3 名称/BI（仅请求，不改 03/18）

`SpinLock`、`SpinGuard`、`spin_new`、`spin_lock`、`Once`、`once_new`、`call_once`、`once_get`（+可选 `spin_try_lock`、`once_is_done`）为**暂定名**；是否进 BI/03/18 由 Lead/主线条在**批准实现时**决定；本稿不改 03/18、不新增关键字/语法、不新增诊断码/IR/P0。

## 3. 静态借用/令牌/RAII 规则（M1 目标契约；均未实现）

| 规则 | 内容 | 失败类别（目标） | 现状 |
|---|---|---|---|
| **SL-1 创建/所有权** | `spin_new(v)` 拥有 `v`；`SpinLock<T>` **非 Copy**；move 后源不可用；`T: Send + Copy 纯数据`（纯数据≈Shared R16 集合：标量/Copy 聚合/纯数据枚举；无引用/String/Vec/Atomic/令牌/裸指针） | `E-USE-AFTER-MOVE`/`E-UNSUPPORTED` 等（实现时定） | 未实现 |
| **SL-2 借用** | `spin_lock(&lock)` 借用 `lock`（共享）；guard 存活期间 `lock` 不可移动/析构；guard 非 Copy；`drop(g)` 后不可再用；同上下文**嵌套 `spin_lock` 静态禁止**（SL-6；否则运行时死锁） | `E-USE-AFTER-MOVE`；嵌套：拟 `E-SPINLOCK-NESTED`（未注册） | 未实现 |
| **SL-3 访问** | 仅 `*g` 读/写（Copy in/out）；**不返回 `&T`/`&mut T`**、无指针逃逸、无字段引用/投影返回；`let mut g` 才可写；`&*g`/`&mut *g` 不在 M1 公开 API | `E-ASSIGN-IMMUTABLE`/借用错误；无引用 API | 未实现 |
| **SL-4 RAII/释放** | guard 作用域结束/`drop(g)` → **release store**；早返回同样释放；guard move 仅同上下文（非 Send）；不提供 `forget`；panic/abort 不展开 → 锁可不释放（进程终止/有定义失败；不承诺 unwind 安全） | 正常 RAII；无 unlock 表 | 未实现 |
| **SL-5 ISR 边界** | **ISR 调用图禁止 `spin_lock`（含 helper；间接/外部已被 `E-ISR-INDIRECT`/`E-ISR-EXTERN` 拒）**；`SpinLock` 数据不与 ISR 共享；ISR 共享仍用原子/`Shared`+CS；`spin_lock` 拟按 **blocking-effect（可能自旋）** 复用 ISR-4 检查 | 拟 `E-ISR-BLOCKING`（复用）或 `E-ISR-SPINLOCK`；**未注册** | 未实现 |
| **SL-6 效果/嵌套（CriticalSection 交互）** | **CS 与 SpinLock 不嵌套**（持 `&CriticalSection` 时禁止 `spin_lock`；持 guard 时禁止 `critical_section_enter`）；**guard 存活期间禁止：** 再 `spin_lock`（任何锁）、分配/释放、`print`/`kprint`、`#[blocking]`、`critical_section_enter`、未知外部/间接调用、闭包/函数指针调用（可复用 CS/ISR 效果不动点）；可 copy 读写/局部标量/纯直接 helper；**M1 不含 `lock_irqsave`**（M2） | 拟 `E-SPINLOCK-EFFECT`/`E-CS-EFFECT`（复用/未注册） | 未实现 |
| **SL-7 T 约束** | `T: Send + Copy` 纯数据；无析构/内部指针/内部可变性；布局隐藏；安全 API 不暴露地址；`unsafe` 可绕过（契约责任） | `E-UNSUPPORTED`/`E-TYPE-MISMATCH` 等（实现时定） | 未实现 |
| **SL-8 Send/Sync/lifetime** | `SpinLock<T>`：Send/Sync ⇔ `T: Send`；`SpinGuard<T>`：**!Copy !Send !Sync**；`static SpinLock<T>` 经不可变 static 的 Sync 检查（须 `T: Send`）；`&SpinLock<T>` Send ⇔ SpinLock<T>: Sync；无用户生命周期语法；guard 借用/不可逃逸由内置借用效应 + NLL；无线程 API → 跨上下文 `Send` 强制**未启用**（仅类型级） | `E-STATIC-NOT-SYNC`（现成）；其余按借用规则 | 部分（类型级可扩展） |
| **SL-9 无隐藏** | 不隐式加锁/不嵌套隐藏锁、不分配、不调用调度/阻塞系统调用；自旋成本可预测（CAS/load/release）；不保证公平/优先级/锁序 | —（设计约束） | 未实现 |
| **OC-1 创建/静态** | `once_new()`；`Once<T>` 非 Copy；`T: Send + Copy 纯数据`；`static ONCE: Once<T> = once_new()`（零初始化，无需 T 初值）；无需 `static mut`/`unsafe`；非 Copy T/动态 init 留 M2 | `E-STATIC-NOT-SYNC`/`E-UNSUPPORTED` | 未实现 |
| **OC-2 状态机/恰一次** | Uninit→InProgress→Done；CAS 赢家唯一执行 init；release/acquire（HB-5）；输家自旋等待 Done；`call_once` 返回 T 拷贝；`once_get` 非阻塞 `Option<T>`；`once_is_done` 可选 | 运行时；无 `E-ONCE-*` 注册 | 未实现 |
| **OC-3 init 约束** | 直接函数项 `fn() -> T`；调用图无分配/阻塞/锁/CS/`call_once`/外部/间接；可读 immutable static/原子/纯 helper；**防直接重入** | 拟 `E-ONCE-INIT-EFFECT`/`E-ONCE-INIT-INDIRECT`（未注册） | 未实现 |
| **OC-4 ISR** | `call_once` ISR 禁止（拟复用 blocking-effect）；`once_get`/`once_is_done` 允许 ISR（纯 acquire 读+Copy，无自旋）；不宣称 ISR 初始化 | 拟 `E-ISR-BLOCKING`/`E-ISR-ONCE` | 未实现 |
| **OC-5 初始化失败** | init panic/abort → fail-stop；状态留 InProgress；等待者自旋死锁；不重试/不恢复；不 UB（若 panic 不返回） | 定义失败/死锁（§6.2） | 设计 |
| **OC-6 Send/Sync/lifetime** | `Once<T>`：Send/Sync ⇔ `T: Send`；静态须 Sync（T: Send）；非 Copy；无 guard/无引用返回；无生命周期参数 | `E-STATIC-NOT-SYNC` | 部分 |
| **OC-7 无隐藏** | 无分配、无隐藏锁、无调度；一次状态字+payload；不承诺性能数字（GAP-13） | —（设计约束） | 未实现 |

## 4. 与 ISR / CriticalSection 的交互（M1 明确边界）

1. **ISR 不拿 SpinLock、不 `call_once`**：ISR-4/7/8/9 的现状（禁分配/阻塞/CS/未知外调）继续；新增静态规则复用 **blocking-effect**（`spin_lock`/`call_once` 标“可能自旋”）→ ISR 调用图拒绝；不新增 ISR 共享原语。
2. **ISR 共享状态仍用现有契约**：原子（`AtomicU32/U64` + 显式 Ordering）或 `CriticalSection` 令牌 + `Shared<T>`；`Shared<T>` 的纯数据/令牌/RAII/`E-CS-EFFECT` 不变；不改现有测试/语义。
3. **CS 与 SpinLock 不嵌套（M1）**：`critical_section_enter` 持有期间不得 `spin_lock`；guard 持有期间不得 `critical_section_enter`；避免“IRQ 关闭后又自旋等另一上下文/CS 令牌生命周期”类死锁；M2 再设计 `lock_irqsave(&cs)`（主上下文：先禁本核 IRQ 再取锁；ISR 是否可取锁需另定规则/可能专用类型）。
4. **主+ISR 共享若误用 SpinLock**：M1 静态拒绝 ISR 内 `spin_lock`；若主上下文用 SpinLock 保护数据且 ISR 通过 `unsafe` 绕过访问 → **不在安全子集，不算支持**；文档明确“M1 SpinLock 不替代 CS+Shared”。
5. **`#[blocking]`**：`spin_lock`/`call_once` 拟按“可能自旋”的 blocking-effect 处理（不是睡眠；但可无限等待）；故 ISR 拒绝、CS 内拒绝（`E-CS-EFFECT` 现有机制）——具体是复用属性还是新增 effect 分类由实现/Lead 定（Q6）。
6. **不做**：可睡 `Mutex`（SYN-5，仅线程/宿主；M2）；优先级/锁序/死锁静态检测；ISR 锁优先级屏蔽；`SpinLock` 的 `irqsave` 变体；SMP 自旋公平性。

## 5. 降级 / 代码生成需求（提议；未实现）

1. **类型/HIR**：新内置泛型类型 `SpinLock<T>`/`SpinGuard<T>`/`Once<T>`（`T` 具体，复用现有 `TyData`/泛型内建机制，如 `Shared<T>`；不要求用户泛型 GL-04b）；`is_send/is_sync` 规则（SL-8/OC-6）；`Copy` 否（非 Copy）；静态初始化支持（`spin_new(const)`/`once_new()`；仅 Copy 纯数据常量面）；隐藏布局（锁字/状态字 + payload；对齐；`Once` payload 未初始化但由状态门控，**不暴露 `MaybeUninit`**；不引入用户可见 `Option` 表示）。
2. **MIR/效果检查**：`spin_lock`/`call_once` 标记“可能自旋/blocking-effect”；ISR 调用图与 CS 效果检查复用/扩展；`spin_lock` guard 作用域内效果检查（SL-6）；`init` 调用图检查（OC-3）；嵌套锁/CS 检查（SL-6）；`E-STATIC-NOT-SYNC` 复用；guard 非 Send/Sync/Copy 类型级。
3. **Lowering（LLVM IR；复用现有 atomic 路径）**：
   - `spin_lock`：`loop { old = cmpxchg(lock,u32, 0,1, AcqRel); if old==0 break; load(lock, Acquire) 自旋; }`（现有 `atomic_cmpxchg_u32` 返回旧值语义；0=未锁/1=已锁；不新增 Ordering；x86 `lock cmpxchg` + 普通 mov/编译器屏障；ARM 目标形态 `ldaxr/stlxr`/`ldar` 未验）。
   - `SpinGuard` drop：`store(lock, 0, Release)`（或 `xchg` Release；统一 Release）；早返回同一 drop 路径；无 unwind 假设（panic=abort/fail-stop）。
   - `Once`：状态 `0/1/2`；`call_once`：`load(Acquire)` Done→拷贝；`cmpxchg(0→1, AcqRel)` 赢家：`call init`→payload 写→`store(2, Release)`→拷贝；输家：`load(Acquire)` 自旋到 2→拷贝；`once_get`：`load(Acquire)`==2→Some(payload 拷贝) else None；payload 拷贝在 acquire 之后；无 fence 额外需求（Acquire/Release 足够；HB-5）。
   - **不得优化掉原子状态/不得重排 payload 与 release store**；不引入 malloc/隐藏锁；不生成 `memcpy` 以外隐藏分配；T 为 Copy 纯数据 → 直接 load/store 拷贝。
4. **静态初始化**：`static LOCK: SpinLock<u64> = spin_new(0u64)` / `static ONCE: Once<u64> = once_new()` 需要在 `static`/`const` 求值中识别 `spin_new(const)`/`once_new()`；仅 Copy 纯数据常量；`static` 不可变 + Sync 检查；**不需要 `static mut`/`unsafe`**（这是相对现有原子例子的改进，但未实现）。
5. **诊断（仅提议；未注册；不新开 IR/P0）**：优先复用 `E-ISR-BLOCKING`/`E-ISR-INDIRECT`/`E-ISR-EXTERN`/`E-CS-EFFECT`/`E-STATIC-NOT-SYNC`/`E-USE-AFTER-MOVE`；新增候选：`E-SPINLOCK-NESTED`、`E-SPINLOCK-EFFECT`、`E-SPINLOCK-ISR`、`E-ONCE-INIT-EFFECT`、`E-ONCE-INIT-INDIRECT`、`E-ISR-ONCE`（均**草案名称**；由 Lead/主线条决定是否/何时注册；**本稿不注册、不改 18/03**）。
6. **文档/BI**：若批准实现，才考虑 23 章（SYN-4/SYN-6 状态、§9）、03/18、教程/手册更新；**本线不改 23/03/18/教程/HTML/CI**。
7. **不新增**：关键字/语法/新 Ordering/新内存模型/新 IR/P0/线程/调度器/隐藏锁/隐藏分配。

## 6. 测试 / QEMU 用例清单（提议；未实现；不作“已通过”）

| 类别 | 用例（草案） | 预期 | 阶段 |
|---|---|---|---|
| 类型/Send-Sync | `l-types/tests/send_sync.rs` 扩展：`SpinLock<T>`/`Once<T>` Send+Sync ⇔ T: Send；`SpinGuard<T>` !Send !Sync !Copy；T=String/Vec/Atomic/&T/裸指针/令牌 → 拒绝/不支持；static guard/static Once 非 Sync 情形 | 静态通过/拒绝 | M1 |
| 编译正例 | `spin_new`/`spin_lock`/`*g` 读写/`drop(g)`/作用域退出；static LOCK 共享借用；早返回释放；`call_once` 后 `once_get`；`once_is_done`；`Once` 二次 call 不重跑 | `--check`/`--run`；测试可断言 | M1 |
| 编译负例（借用/RAII） | guard 存活时移动/析构 lock；复制 guard；`drop(g)` 后使用/再 drop；移出 `*g`；`spin_new` 非 Copy T；`static` 初始化非 Copy 面；`once_get` 当 `&T` 用 | 明确错误（E-USE-AFTER-MOVE/E-UNSUPPORTED/借用错误等；码待定） | M1 |
| 编译负例（效果/ISR/CS） | `spin_lock` 在 ISR/经 helper；`call_once` 在 ISR；`once_get` 在 ISR（应允）；guard 内 `spin_lock`（嵌套）、`critical_section_enter`、分配/`print`/`#[blocking]`/未知外部/间接；CS 内 `spin_lock`；init 内分配/阻塞/锁/CS/`call_once`/间接/外部 | 拒绝（复用/新增诊断；码待定） | M1 |
| 运行时/QEMU（x86_64 TCG；单核） | 静态 SpinLock 获取/释放/读写；早返回 RAII；Once 初始化一次（计数=1）、并发语义不可测（单核）；`once_get` 前后；4 O 级（-O0/-O2/-O3/-Os）运行值一致；复用 `scripts`/`isr_async.rs` QEMU 模式（单核，不称 SMP） | 运行值/串口证据；**不称多核/弱序/安全** | M1（若批准实现） |
| IR/指令断言 | 锁字 CAS 循环、acquire load/release store；Once release/acquire 顺序；不优化掉状态；`--emit-ir`/指令检查（沿用 `atomics.rs` 形态） | IR/指令证据 | M1 |
| 死锁/重入（不跑挂起） | 同上下文二次 `spin_lock`：**静态禁止（SL-6）**；CS/锁嵌套静态禁止；init 重入静态拒绝（直接调用图）；`unsafe`/间接绕过 = 文档记录，不跑挂起测试 | 静态拒绝/文档 | M1 |
| 后置（M2+） | `-smp 2` 原子计数/锁竞争、x86 TSO litmus、aarch64 QEMU、ARM 内存序；线程 spawn/join + `Send` 强制；`Mutex` 阻塞；`Cell`/`RefCell`；HB 接入借用；非 Copy T/`MaybeUninit`/生命周期；`lock_irqsave`/ISR 共享；锁序/优先级/公平；性能（GAP-13） | 未做 | M2+ |

**回归约束**：若批准实现，必须保持现有 1935 tests/borrow 179/矩阵 125 行（B13 快照）不回归（以实际基线为准）；**本稿未运行任何测试/构建/QEMU**；不写“已通过”。

## 7. 风险与分期（建议；非承诺；待 Lead 定）

| 风险 | 影响 | M1 缓解 | 后置 |
|---|---|---|---|
| 同上下文重入/重复加锁 → 自旋死锁（无法 owner 检测） | 高（死锁，有定义失败） | SL-6 嵌套锁静态禁止；文档；init 重入静态拒绝；不做“可重入锁” | M2 锁序/owner/超时（若需要） |
| ISR 抢占/优先级反转/误与 ISR 共享 | 高（死锁/竞争） | **M1 ISR 禁用 SpinLock/call_once**；ISR 共享仅 CS+Shared/原子；不提供 irqsave | M2 `lock_irqsave`/ISR 规则；优先级/锁序 |
| SMP 自旋/弱序未验证（SMP 0；ARM QEMU 未验；litmus 无） | 高（正确性/性能） | 只 x86_64 单核 QEMU；**不宣称多核/弱序/安全**；不当作 SMP 锁交付 | M2 `-smp 2`/litmus/ARM QEMU |
| 无线程 API → `Send` 强制/跨上下文未启用 | 中–高 | `SpinLock/Once` Send/Sync 类型级；不宣称跨上下文 API；跨上下文仍 unsafe/无 | M2 线程 + `Send` 强制 |
| 非 Copy T/生命周期/MaybeUninit 未决 | 中（能力受限） | M1 限 Copy 纯数据（同 Shared 面）；明确不做非 Copy | M2 借用/生命周期/`MaybeUninit` |
| 静态初始化限制/隐藏布局 | 中 | 仅常量 Copy 纯数据 + `once_new()`；隐藏布局不入 ABI | M2 扩展/const 设计 |
| 效果检查过严（guard 内禁调用）影响可用性 | 低–中（可用性） | M1 先安全/可预测；纯 helper/拷贝允许；后续放宽有设计 | M2 锁序/可重入/无锁算法（unsafe） |
| init panic/abort → InProgress 卡死 | 中（fail-stop） | 定义失败、不重试；文档；不 UB（若 panic 不返回） | M2 失败策略/恢复 |
| 代码生成/优化重排/LLVM 原子降级 | 中 | 复用现有 order/IR 路径；IR/指令断言；x86 验证 | ARM/弱序 litmus（M2） |
| 新诊断/名称/BI 扩散；与现有契约冲突 | 中 | 复用现有 effects/错误；候选诊断仅草案；不注册；不改 23/03/18 | Lead/主线批准后统一 |
| 性能/公平/优先级无证据（GAP-13） | 中 | 不承诺性能数字；无隐藏分配；单核基本路径可测 | M2 基准/公平/优先级 |
| GL-04c 被误读为可关闭/可安全 | 高（口径） | 本稿明确不关闭/不宣称安全；8.5 未满足；外部审计/verify 未做 | 按 Gate-L 全量 |

**分期（提议）**：
- **Phase 0（当前）**：本设计稿 → Lead 审阅/决策（Q1–Q9）；**不实现、不排期、不关闭 GL-04c、不新开 IR/P0**；B13 继续主线计划（GL-04a 收尾/GL-11j/GAP-25 → GAP-03 → GAP-07/GL-04d）。
- **Phase 1 / M1（若 Lead 批准）**：仅 `SpinLock<T>` + `Once<T>`（Copy 纯数据；主上下文；ISR 禁止；无 CS 嵌套；效果清洁；静态常量初始化；x86_64 单核 QEMU/IR/负例）；实现范围/多 crate（l-types/l-hir/l-mir/l-codegen/lanc tests）与排期由 Lead/主线定；23 章/03/18 待批准后同步；**实现后仍需 verify/independent/门/CI；不自动关闭 GL-04c**。
- **Phase 2（M2，后置）**：非 Copy/guard 引用/生命周期/`MaybeUninit`；`lock_irqsave`/ISR 共享；`Mutex` 阻塞（仅线程/宿主）；线程 API + `Send` 强制；`Cell`/`RefCell`；HB 接入借用；SMP `-smp 2`/litmus/ARM QEMU；锁序/公平/优先级；Once 的 ISR 快路径/非 Copy；性能/审计。
- **GL-04c 关闭**：不因 M1 完成自动关闭；按 23 §8.5 全项 + 外部/独立/verify + Lead 签核；**当前不关闭**。

## 8. 请 Lead 决策（供审阅；本线不自行定）

- **Q1 范围**：M1 是否接受 `SpinLock<T>`/`Once<T>` **仅 Copy 纯数据 T**（与 Shared 同构）、非 Copy 留 M2？还是等生命周期/`MaybeUninit` 一次设计到位？
- **Q2 SpinLock 获取/借用**：`spin_lock(&lock)` 共享借用 + 内置借用效应（静态可用、无需 `static mut`/`unsafe`）是否可接受？同上下文二次加锁**仅运行时死锁**（不做 owner 检测）还是要求先加嵌套静态禁令（本稿 SL-6）？
- **Q3 guard 访问模型**：M1 `*g` copy 读写（不返引用）是否够用？是否要求同时提供 `&*g`/`&mut *g` 受限借用（需额外借用设计）？
- **Q4 `Once<T>`**：M1 限 Copy 纯数据 + `call_once` 返 T 拷贝 + `once_get` Option 是否接受？非 Copy/`&T` 留 M2？是否要 `once_is_done`/`spin_try_lock`？
- **Q5 ISR 边界**：M1 是否同意 **ISR 禁 `spin_lock` 与 `call_once`、仅 `once_get` 可 ISR**（比 23 SYN-6 “含 ISR 调用”更保守）？`lock_irqsave`/ISR 共享是否明确排 M2？
- **Q6 效果/诊断**：`spin_lock`/`call_once` 按 **blocking-effect（可能自旋）** 复用 ISR/CS 检查；guard 内禁止调用/分配/嵌套；CS 不嵌套——是否同意？新增诊断名是否留待实现阶段由 Lead/主线定（本稿不注册）？
- **Q7 静态初始化**：M1 是否允许 `static LOCK: SpinLock<Copy纯数据> = spin_new(const)` 与 `static ONCE: Once<T> = once_new()`（无需 `static mut`/`unsafe`）？非 Copy 静态后置？
- **Q8 排期/归属**：若批准，实现放 B13+ 哪个阶段/由主线还是另起任务？需要改哪些 crate/是否等 GL-04a/GAP-03？本线只设计，不实现。
- **Q9 关闭口径**：确认本稿/后续实现均**不关闭 GL-04c**、不新开 IR/P0、不宣称安全；GL-04c 关闭仍按 23 §8.5 + 外部审计/verify。

## 9. 对照结论与边界（不宣称）

- **对照 23 章**：本稿遵循 §4.4（SS-1..9）、§4.6（SYN-1/2/3/4/6；SYN-5 Mutex/7 线程后置）、§4.5（ISR-3/4/7/8/9）、§5.1/§5.2、§8.5、§9；**未改 23 章**；不新增 Ordering/语法/关键字/隐藏锁/分配。
- **未做/未验证**：任何实现/测试/QEMU/代码生成/诊断注册/BI/03/18/23 章修改；SMP/litmus/ARM QEMU/线程/`Send` 强制/HB 接入/`Cell`/`RefCell`/`Mutex` 阻塞/非 Copy/`MaybeUninit`/生命周期/外部审计/verify；**不写“已通过/已安全/多核可用/GL-04c 关闭”**。
- **不宣称**：安全/并发安全/多核可用/无数据竞争证明；GL-04c 关闭；Gate-L 通过；1.0 完成；已发布；v57 预测；**不新开 IR/P0**；**GL-07 CLOSED（D385；F1）不重开**；GL-05/06 仍 0/2；IR-83 OPEN；P0 不 waiver；L2。
- **证据索引**：本文件；`docs/l9.5/gl-04c-language-layer-assessment-2026-12-27.md`（B13-R3 评估）；`设计文档/23-并发、内存模型与ISR契约.md` §4.2/4.4/4.5/4.6/5.1/5.2/6.2/6.3/8.2/8.3/8.4/8.5/9/10；`crates/lanc/tests/atomics.rs`、`crates/l-types/tests/send_sync.rs`、`crates/lanc/tests/isr_async.rs`/`isr_shared.rs`/`shared.rs`（只读）；`docs/l9.5/parallel-docs-requests-2026-12-22.md` §81。
