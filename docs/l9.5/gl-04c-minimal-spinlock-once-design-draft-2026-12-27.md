# GL-04c M1 实施规格 v2（D390/D392 回写；原 task-146 设计草案升版）——最小 `SpinLock<T>` / `Once<T>` + 静态借用契约（**不实现；不关闭 GL-04c；不宣称安全**）

> 角色/任务：并行 AI-1 `docs-delivery`（**task-152**；**task-157** 更新基线 R5→R9 + O8 日期笔误；夜间 docs；Lead D390/D392）。**本文件为 v2 实施规格**（由 task-146 `fad8b2ea` 草案按 independent task-150 `c7bdeca7` **O1–O10** 与 **D390 Q1–Q9 / D392** 回写；旧版见 git；自本版起以本文件为准）。**只 docs**：不实现/不改语言/核心/23 章/03/18/CI/门；**不新开 IR/P0**；**不关闭 GL-04c**；**不宣称安全/多核可用**；无付费；`[skip ci]`；不抢 B13 门；不预判 v57。
> **状态快照（2026-12-27 22:4x；task-157 更新）**：**GL-04c 🟡 未完成（不关闭）**；**GL-07 CLOSED（D385；F1；整体 1/3）**；**GL-05/06 0/2**；**Gate-L NOT_PASSED；1.0 未完成**；**B13 9/40（非 B9；R9 `5cb876a2` 已收口；R10 门运行中、不写 R10+ 结果；R5 `52120626222`、R6 `52121875270` CI success；R8 `52123196081` in_progress（D396 快照）；R9 CI 待回填；无 B13 clean）**；B10 28/40 停、B11 6/40 停、B12 1/40 停（保留、不混入）；**B13 R9 基线：tests 1939 / borrow 179 / 矩阵 129（FIXED 27）/ miscompile 32/32 / R-12 sha `AADCC60594F1B8FA`**；IR-83 [P0] OPEN；P0 不 waiver；L2；不发布。
> **本稿性质**：**实施规格/待 task-147 执行（task-147 blocked_by task-152 已解阻；D396：ready 但排 B13 当前序列；实现前置见 §6 spikes）**；不是实现、不是签核、不是安全证明；未注册诊断码/未改 23/03/18；**D390 Q8：不抢 B13 当前序列（D396：R10+ GL-11j/GL-04a 收尾 → GAP-07/GL-04d → GL-04c M1；M1 独立工作项 task-147，可在之后排 B13 余轮或 B14）**；**3 spikes S1–S3 未执行、task-147 未开始（截至 task-157）**。

## 1. D390/D392 决议与 O1–O10 回写对照（本 v2 已全部落实）

| 项 | 决议/回写（v2 状态） |
|---|---|
| **Q1 / O4** | **仅 `T: Send + Copy` 且属于 Shared R16 纯数据白名单**（§4.1；`&T` 虽 Copy 也排除；非 Copy/生命周期/MaybeUninit→M2）。**不再用“≈纯数据”模糊表述**。 |
| **Q2 / O2** | `spin_lock(&lock)` 共享借用 + 内置借用效应；静态可用、无需 `static mut`/`unsafe`；**SL-6 强制静态同上下文重入禁令**（同 guard 存活期间任何 `spin_lock` 静态拒绝；**无“运行时死锁放行”选项**；owner 检测不做；`unsafe`/间接绕过仍可能死锁=定义失败）。**删去“可用 SL-6 规避”的旧措辞**。 |
| **Q3 / O3** | guard 内**仅 `*g` copy 读/写**；**不提供 `&*g`/`&mut *g`**（M2）；**guard 内禁止任何函数调用（直接/间接）、分配/释放、`print`/`kprint`、嵌套 `spin_lock`、`critical_section_enter`、`#[blocking]`、闭包/函数指针/外部调用**；**M1 不保留“纯直接 helper 可调用”豁免**。 |
| **Q4 / O1** | `Once<T>` Copy-only；`call_once` 返回 T 拷贝；`once_get(&ONCE) -> Option<T>`；**`once_is_done`/`spin_try_lock` 自 M1 全部删除→M2**（API/测试/OC-4/§0 均无）。 |
| **Q5** | ISR 调用图**禁 `spin_lock` 与 `call_once`**；**仅 `once_get` 可在 ISR**（acquire load+Copy）；ISR 共享继续 CS+`Shared`/原子；`lock_irqsave`/ISR 共享→M2。 |
| **Q6 / O3** | `spin_lock`/`call_once` 按 **blocking-effect（可能自旋）** 复用 ISR/CS 效果检查；guard 内禁调用/分配/嵌套；CS 与 SpinLock **不嵌套**；**新诊断名留实现阶段由 Lead/主线定、不注册、不新开 IR/P0**。 |
| **Q7** | `static LOCK: SpinLock<Copy白名单> = spin_new(const)`、`static ONCE: Once<T> = once_new()`；无需 `static mut`/`unsafe`；非 Copy 静态→M2。 |
| **Q8 / D392** | **不抢 B13 当前序列**；M1 独立工作项 **task-147**（blocked_by task-152 已解阻；**截至 task-157 未开始**；D396：ready 但排 B13 当前序列）；可排 B13 余轮或 B14；多 crate；实现需 23/03/18 同步（经 Lead 批准范围）+ O0/O2/O3/Os + x86_64 单核 QEMU + IR/负例 + verify/independent/门/CI；**不自动关闭 GL-04c**。 |
| **Q9 / O5 / O7** | 不新开 IR/P0、不宣称安全/多核；**M1 验收仅 API/RAII/效果/IR/非竞争**（**无竞争路径**；互斥/HB/多核/弱序→M2；contention harness→M2）；M1 exit criteria 与基线见 §9；GL-04c 关闭仍按 23 §8.5 + 外部审计/verify/Lead 签核，**当前未关闭**。 |
| **O6** | **3 项 spike 为 M1 实现（task-147）先决步骤**（§6）；任一失败→停报 Lead，不静默降级/不绕过。 |
| **O8** | R7（`Box<i64>` `drop(*b); *b` → **E-DROP-COPY**；Rust 允；保守 FP；非不安全/非 P0；D391 接受文档化）已补入 **b11r4 README + b11-r4 report**（task-152 同批；见 §11）；**O8 日期笔误（task-157）**：R6 报告状态行 `24:3x`→`22:2x`（`aea72f2a` 22:20:14 提交；仅日期文本，不涉结论，见 §11）。 |
| **O10** | 全文口径一致：无旧“Q2/Q4/Q6 开放问”；无 `once_is_done`/`spin_try_lock` 的 M1 提及；无“纯直接 helper”例外；基线更新 B13 R9（1939/129）；SL-6 强制；D390 决议取代原“请 Lead 决策”。 |
| **O9** | 仅记录（D396 快照）：R5 `52120626222`、R6 `52121875270` CI success；R7 skip；R8 `52123196081` in_progress；R9 CI 待回填；**R10 门运行中（不写 R10+ 结果）**；task-149 42/42（A60–A66；A59 无专用 probe→verify 覆盖缺口）；task-156 verify 待；无 B13 clean；**不写成 verified/clean**；本 v2 不重跑/不查新 CI。 |

> **task-157 更新（2026-12-27 22:4x）**：基线 **R5→B13 R9**（§9 已改；O5）；**O8 日期笔误已修**（R6 报告 `24:3x`→`22:2x`）；**O1–O4/O7/O8/O10 仍闭环**（口径未变）；**3 spikes S1–S3 仍未执行；task-147 未开始**；不实现/不关闭 GL-04c/不宣称安全/不新开 IR/P0。

## 2. 范围（M1 做什么 / 不做什么）

**M1 仅语言层最小原语 + 静态契约**（task-147 才实现；本 v2 docs-only）：
- `SpinLock<T>`（`T` 白名单 Copy 纯数据；`spin_new`、`spin_lock(&lock)->SpinGuard<T>`、`*g` copy 读写、RAII release；静态常量初始化；主上下文使用；ISR 禁）。
- `Once<T>`（`T` 白名单 Copy 纯数据；`once_new`、`call_once(&ONCE, fn()->T)->T`、`once_get(&ONCE)->Option<T>`；Uninit→InProgress→Done；HB-5 release/acquire；ISR 仅 `once_get`；`call_once` ISR 禁）。
- 静态契约：SL-1..9 / OC-1..7（§4）；ISR/CS 交互（§5）；spikes（§6）；IR/代码生成需求（§7）；测试/QEMU/IR（§8）；M1 退出与基线（§9）。
- **M1 不做（M2+）**：`once_is_done`、`spin_try_lock`/超时/公平/owner 检测/锁序；`&*g`/`&mut *g` 引用返回；非 Copy T/生命周期/`MaybeUninit`；`Mutex` 阻塞/线程 API/`Send` 强制；`lock_irqsave`/ISR 共享原语；`Cell`/`RefCell`；HB 接入借用检查；`-smp 2`/litmus/ARM QEMU；**contention harness/竞争验证**；性能数字（GAP-13）；关闭 GL-04c。
- **M1 不宣称**：互斥正确性、HB 证明、多核/弱序可用、无数据竞争、安全；**M1 完成≠GL-04c 关闭**。
- **不做**：新语法/关键字/Ordering/新 IR/P0/新诊断注册/改 23/03/18/CI/门；不抢 B13 门/构建。

## 3. API 草案（**示意；未实现；不作为可运行代码**；名称/签名待实现阶段定）

### 3.1 `SpinLock<T>`（M1）

```text
SpinLock<T>          // 非 Copy；内部：锁字（U32）+ 隐藏 payload；T 必须满足 §4.1 白名单
SpinGuard<T>         // 非 Copy、非 Send、非 Sync；RAII；不可伪造；只能由 spin_lock 产生

spin_new(v: T) -> SpinLock<T>
static LOCK: SpinLock<u64> = spin_new(0u64)       // M1：仅 Copy 白名单 T 常量初始化
let mut g = spin_lock(&LOCK)                       // 共享借用；CAS(acquire) 自旋；返回 guard
let x: u64 = *g                                    // 读 copy
*g = x + 1u64                                      // 写 copy（需 let mut g）
drop(g)                                            // 显式释放（release）；或作用域结束 RAII
```

- **仅 `spin_new` / `spin_lock`**；**无 `spin_try_lock`**（M2）。`spin_lock` 取 `&SpinLock<T>`（共享借用；静态可用；无需 `static mut`/`unsafe`）；内部 CAS(acquire) 获取，竞争时 load(acquire)/重试；不自旋中关中断；不调用用户函数/不分配。
- **guard 访问仅 `*g` copy 读/写**；**无 `&*g`/`&mut *g`、无字段引用、无指针逃逸**；**guard 内禁止任何函数调用（直接/间接）、分配/释放、`print`/`kprint`、嵌套锁、CS、`#[blocking]`、闭包/fn 指针/外部调用**；只允许 `*g` copy 读写、局部标量运算/`let`/控制流、drop/返回；**无纯 helper 豁免**（O3）。
- **RAII**：guard drop/作用域结束 → release store；早返回同；`drop(g)` 后不可再用；guard 非 Copy；guard move 仅同上下文（非 Send），移动后借用效应随行；不提供 `forget`；panic/abort 不展开 → 锁可不释放（进程终止/有定义失败；不承诺 unwind 安全）。
- **SL-6 强制同上下文重入禁令**：guard 存活期间**任何 `spin_lock`（同一或不同锁）静态拒绝**；`critical_section_enter` 同时禁止；**不提供“运行时自旋死锁放行”选项**；无 owner 检测；`unsafe`/间接绕过仍可能死锁（定义失败，非 UB）；`spin_lock` 在 guard 外才可再取。
- **静态初始化**：`static LOCK: SpinLock<u64> = spin_new(0u64)`；仅 Copy 白名单常量；非 Copy 静态→M2。
- **ISR/CS**：见 §5（ISR 禁；不与 CS 嵌套；M1 无 irqsave）。

### 3.2 `Once<T>`（M1）

```text
Once<T>                              // 非 Copy；状态 0/1/2 + 隐藏 payload；T 同 §4.1 白名单
once_new() -> Once<T>                // static ONCE: Once<u64> = once_new()；无需 T 初值
call_once(&ONCE, init: fn() -> T) -> T   // 恰一次；返回 T 拷贝（已初始化则读存值）
once_get(&ONCE) -> Option<T>         // 非阻塞：Done→Some(拷贝)；Uninit/InProgress→None
```

- **无 `once_is_done`**（M2）；**无 `spin_try_lock`**。
- **状态机**：`Uninit(0) → InProgress(1) → Done(2)`；`call_once`：load(acquire) Done→拷贝；CAS(0→1, AcqRel) 唯一赢家：`init()`→payload 写→release store Done→拷贝；输家/后来者：自旋 load(acquire) 至 Done→acquire 后读 payload→拷贝。
- **init 约束（M1 硬规则，O3 同口径）**：必须是**直接函数项** `fn() -> T`（**不接受 fn 指针/闭包/`extern`/库函数/间接调用**）；**init 调用图禁止任何函数调用之外的副作用**：无分配/释放、无 `print`/`kprint`、无 `#[blocking]`、无 `critical_section_enter`/`spin_lock`、无 `call_once`（任何 Once，防重入）、无未知外部/间接调用、无闭包/fn 指针；**可读 immutable static/原子/纯直接 helper（仅 init 调用图可；guard 内不行）**——按 CS/ISR 效果不动点口径；**实现时复用现有 `#[no_alloc]`/效果检查**。
- **不可重入**：直接调用图规则静态拒绝 `init → call_once`（任意 Once）；经 `unsafe`/间接绕过 = 自旋死锁（定义失败，非 UB）；不承诺检测。
- **ISR**：**`call_once` 禁止**（blocking-effect）；**仅 `once_get` 允许 ISR**（acquire load + Copy；无自旋/无锁/无分配）；`once_is_done` 已删。
- **失败语义**：init panic/abort → fail-stop；状态留 InProgress；等待者自旋死锁；不重试/不恢复；不 UB（若 panic 不返回）；**不写“可恢复”**。
- **不返回引用**；`call_once`/`once_get` 只返 `T` 拷贝；非 Copy T→M2。

## 4. 静态契约（M1 目标；均未实现）

### 4.1 T 白名单（O4；**强制谓词**）

`T` 必须同时满足：**`T: Send` + `T: Copy` + Shared R16 纯数据白名单**（与 `Shared<T>` 同一纯数据集合；**不能只检查 Send+Copy**）：

| 允许（M1） | 不允许（M1 拒绝；负例） |
|---|---|
| 标量（`i64`/`u64`/`u32`/`f64`/`bool`/`char` 等）；**仅含允许项的 Copy struct/tuple/array**；**纯数据枚举**（`Color`/`Msg(i64)`/`Option<i64>`/`Result`/嵌套枚举；R16 整值 load/store） | **引用**（`&T`、`&mut T`、`&'static T`——`&T` 虽 Copy，但非纯数据，**排除**）；`String`/`Vec<T>`/`Box<T>`/`Shared<T>`/`Cell`/`RefCell`/`Atomic*`/`CriticalSection`/`Cap`/`Mmio`/`Volatile`；**函数指针**（虽 Copy+Send+Sync，SS-8，但非纯数据）；闭包/`dyn`/切片；**裸指针**（非 Send，且非白名单）；含引用/fn 指针/String/Vec/Atomic 的聚合或枚举；`Option<&i64>`、`(i64, &i64)`、带引用 struct；`SpinLock`/`Once` 自身（非 Copy→不得嵌套）。 |

- **实现要求**：`is_copy_pure_data_send(T)` = Shared R16 纯数据判定 ∧ `is_copy(T)` ∧ `is_send(T)`；不得用 `Send+Copy` 单独放行。**负例必须含 `&i64`、`&'static i64`、`fn()`、`(i64, &i64)`、`Option<&i64>`、带引用 struct、裸指针、`String`、`Vec<i64>`、`AtomicU64`、`Token`、`Box<i64>`、`Cell`、`Shared<T>`**（详见 §8）。

### 4.2 规则表

| 规则 | 内容（M1 强制） | 失败（目标；名称待实现定，不注册） |
|---|---|---|
| **SL-1** | `spin_new(v)` 拥有 v；`SpinLock<T>` 非 Copy；move 后源不可用；`T` 满足 §4.1 | `E-USE-AFTER-MOVE`/`E-UNSUPPORTED` |
| **SL-2** | `spin_lock(&lock)` 借用 lock（共享）；guard 存活时 lock 不可移动/析构；guard 非 Copy；`drop(g)` 后不可再用 | 借用错误/`E-USE-AFTER-MOVE` |
| **SL-3** | 仅 `*g` copy 读/写（`let mut g` 才可写）；**无 `&*g`/`&mut *g`、无引用/指针逃逸**；**guard 内禁任何调用/分配/嵌套锁/CS** | 拟 `E-SPINLOCK-EFFECT`（未注册） |
| **SL-4** | guard drop/作用域结束/早返回 → release store；guard move 仅同上下文；不 forget；panic/abort fail-stop（锁可不释放；非 UB） | RAII；无 unwind 承诺 |
| **SL-5** | **ISR 调用图禁 `spin_lock`**（含 helper；间接/外部已由 `E-ISR-INDIRECT`/`E-ISR-EXTERN` 拒）；SpinLock 数据不与 ISR 共享；ISR 共享=原子/`Shared`+CS；`spin_lock` 按 blocking-effect 复用 ISR-4 | 拟 `E-ISR-BLOCKING`（复用）/`E-ISR-SPINLOCK`（未注册） |
| **SL-6（强制）** | **同上下文重入禁令**：guard 存活期间禁止任何 `spin_lock`（同/不同锁）、`critical_section_enter`；CS 令牌存活期间禁止 `spin_lock`（CS↔SpinLock 不嵌套）；**无“运行时死锁放行”**；无 owner 检测；unsafe/间接绕过=死锁（定义失败）；**guard 内无任何函数调用/分配/`print`/`kprint`/`#[blocking]`/嵌套/CS/闭包/fn 指针/外部**；仅 `*g` copy 读写 + 局部标量/let/控制流/drop | 拟 `E-SPINLOCK-NESTED`/`E-SPINLOCK-EFFECT`（未注册） |
| **SL-7** | `T` 仅 §4.1 白名单；布局隐藏；安全 API 不暴露地址；`unsafe` 可绕过（契约责任） | `E-UNSUPPORTED`/`E-TYPE-MISMATCH` |
| **SL-8** | `SpinLock<T>`：Send/Sync ⇔ `T: Send`；`SpinGuard<T>`：**!Copy !Send !Sync**；`static` 经 `E-STATIC-NOT-SYNC`（须 T: Send）；`&SpinLock<T>` Send ⇔ Sync；无用户生命周期；无线程 API→跨上下文 `Send` 强制**未启用**（仅类型级） | `E-STATIC-NOT-SYNC`（现成） |
| **SL-9** | 无隐藏锁/无分配/无调度/无阻塞系统调用；成本可预测（CAS/load/release）；不保证公平/优先级/锁序 | 设计约束 |
| **OC-1** | `once_new()`；`Once<T>` 非 Copy；`T` §4.1；`static ONCE: Once<T> = once_new()`（零初始化，无需 T 初值）；无 static mut/unsafe；非 Copy 静态→M2 | `E-STATIC-NOT-SYNC`/`E-UNSUPPORTED` |
| **OC-2** | 状态机 Uninit→InProgress→Done；CAS 唯一赢家；release/acquire（HB-5）；输家自旋等 Done；`call_once` 返回 T 拷贝；`once_get` 非阻塞 Option<T>；**无 once_is_done** | 运行时；不注册码 |
| **OC-3** | init=直接函数项 `fn()->T`；无 fn 指针/闭包/外部/间接；调用图无分配/阻塞/锁/CS/`call_once`/print/kprint；可读 immutable static/原子/纯直接 helper；防直接重入 | 拟 `E-ONCE-INIT-EFFECT`/`E-ONCE-INIT-INDIRECT`（未注册） |
| **OC-4** | `call_once` ISR 禁（blocking-effect）；**仅 `once_get` 可 ISR**（acquire 读+Copy）；无 once_is_done | 拟 `E-ISR-BLOCKING`/`E-ISR-ONCE`（未注册） |
| **OC-5** | init panic/abort→fail-stop；InProgress 卡住；不重试；不 UB（若 panic 不返回） | 定义失败/死锁 |
| **OC-6** | `Once<T>`：Send/Sync ⇔ `T: Send`；静态须 Sync；非 Copy；无 guard/无引用返回 | `E-STATIC-NOT-SYNC` |
| **OC-7** | 无分配/无隐藏锁/无调度；一次状态字+payload；不承诺性能数字（GAP-13） | 设计约束 |

## 5. ISR / CriticalSection 交互（M1 明确边界；强制）

1. **ISR 不拿 SpinLock、不 `call_once`**：`spin_lock`/`call_once` 按 **blocking-effect（可能自旋）** 复用 ISR-4 检查（`E-ISR-BLOCKING` 或专用）；间接/外部已由 `E-ISR-INDIRECT`/`E-ISR-EXTERN` 拒；**ISR 仅 `once_get` 可用**。
2. **ISR 共享状态仍用现有契约**：原子（显式 Ordering）或 `CriticalSection` + `Shared<T>`（纯数据、令牌、RAII、`E-CS-EFFECT` 不变）；**不改现有测试/语义**。
3. **CS 与 SpinLock 不嵌套（M1 强制）**：持 `&CriticalSection` 时禁 `spin_lock`；guard 存活时禁 `critical_section_enter`；**无 `lock_irqsave`**（M2）；`spin_lock` 在 CS 内/guard 内由效果检查拒绝。
4. **误用**：主上下文用 SpinLock 保护数据而 ISR 经 `unsafe` 绕过访问 → **不在安全子集，不算支持**；M1 不替代 CS+Shared；不写“ISR 可用 SpinLock”。
5. **`#[blocking]`/效果**：`spin_lock`/`call_once` 拟按“可能自旋”blocking-effect；故 ISR 拒绝、CS 内拒绝（`E-CS-EFFECT` 机制）；guard 内禁任何调用（O3）；具体复用属性 vs 新 effect 由实现/Lead 定。
6. **不做（M2）**：`Mutex` 阻塞/线程/宿主；`lock_irqsave`/ISR 共享；优先级/锁序/owner/公平；`-smp 2`/litmus/ARM QEMU。

## 6. O6：3 项 spike（**M1 实现 task-147 的强制先决步骤**；task-152 只规格，不做 spike/不写代码）

| Spike | 问题 | 通过标准（证据） | 失败处理 |
|---|---|---|---|
| **S1：直接函数项 vs fn 指针（23 SS-8）** | HIR 能否区分 `call_once(&ONCE, init)` 的“直接函数项”与 fn 指针/闭包/`dyn`/间接？SS-8 无捕获 fn 指针 Send+Sync；`let f: fn()->T = init; call_once(&ONCE, f)` 必须拒；`call_once(&ONCE, (|| ...))` 拒；外部/库函数拒 | 正例（直接函数项）通过；负例：fn 指针 var、`let f: fn()->T = init`、闭包、`extern`、间接调用 → 明确拒绝；HIR/类型表示证据；测试草案（实现时落） | 若不能区分→**停报 Lead**；不实现、不放宽为“接受 fn 指针”（否则 init 调用图不可分析/ISR/效果契约失效） |
| **S2：static const eval + 隐藏布局** | `static LOCK: SpinLock<u64> = spin_new(0u64)` 与 `static ONCE: Once<u64> = once_new()` 能否常量求值/静态初始化？隐藏布局（锁字+payload；Once payload 未初始化由状态门控；不暴露 `MaybeUninit`；无用户可见 ABI）；对齐/零初始化/无 `static mut`/无 unsafe | const eval 测试 2 例；`static` + Sync 检查；布局/对齐/大小诊断；负例：非白名单/非 const 拒；`--emit-ir`/MIR 证据；无需 static mut | 若 const eval 不支持→**停报 Lead**（不得改用 `static mut`/运行时 lazy static/隐藏分配绕过）；未获批不实现 |
| **S3：LLVM CAS 序 / payload 非投机读 / 不优化掉原子** | 现有 `atomic_cmpxchg_u32` 单序→LLVM 双序：**success=AcqRel、failure 必须 Acquire（不得弱于需求）**；SpinLock 自旋 load(acquire) 的失败路径；Once state store(release)/load(acquire)；**不得在 Done acquire 前投机/提前读未初始化 payload**；**原子状态不得被优化掉/消除/提升**；x86_64 TSO 降级（lock cmpxchg/mov）；IR/指令断言 | 生成 IR/asm 证据：CAS 循环、success/failure 序均满足、release/acquire、payload 读仅在 acquire 后、无被优化掉的原子；`-O0/-O2/-O3/-Os` 的 IR/运行值一致；x86_64 单核 QEMU；**ARM 不验（M2）** | 若 LLVM/现有 lowering 不能保证→**停报 Lead**；不写“弱序安全/ARM 可用”；不绕过失败路径/不加 Relaxed |

- **执行顺序（task-147）**：S1 → S2 → S3 → 通过后展开 M1 实现（类型/检查/lowering/测试）；**spike 本身不先大改核心**；spike 结果/证据写入 task-147 报告；**任一失败→停报 Lead 决策，不静默降级、不新开 IR/P0**。
- 本 v2 仅定义 spike 的验收/失败处理；**未执行任何 spike/未写代码**。

## 7. 降级 / 代码生成需求（提议；未实现）

1. **类型/HIR**：内置泛型 `SpinLock<T>`/`SpinGuard<T>`/`Once<T>`（具体 T；复用 `Shared<T>`/`Box<T>` 的内建泛型机制；不要求用户泛型 GL-04b）；`is_copy_pure_data_send`（§4.1）；`is_send/is_sync`（SL-8/OC-6）；非 Copy；静态常量初始化（S2）；隐藏布局（锁字/状态字+payload；Once payload 未初始化但状态门控，不暴露 `MaybeUninit`）。
2. **MIR/效果检查**：`spin_lock`/`call_once` 标 blocking-effect（复用 ISR-4/`E-CS-EFFECT`）；guard 作用域内**禁任何调用/分配/嵌套/CS**（SL-6/§3.1）；init 调用图检查（OC-3）；嵌套锁/CS 检查（SL-6）；`E-STATIC-NOT-SYNC` 复用；guard `!Copy !Send !Sync`；**同上下文重入强制静态拒绝（无运行时放行）**。
3. **Lowering（复用现有 atomic 路径；不改 Ordering 语义）**：
   - Shell：`spin_lock`：`loop { old = cmpxchg(lock,u32, 0,1, AcqRel); if old==0 break; load(lock, Acquire) 自旋; }`（现有 `atomic_cmpxchg_u32` 返回旧值；0 未锁/1 已锁）；**failure 序须 Acquire**（S3 验证）；`SpinGuard` drop：`store(lock, 0, Release)`；早返回同 drop 路径；panic=abort/fail-stop。
   - Once：状态 0/1/2；`call_once`：load(Acquire) Done→拷贝；cmpxchg(0→1, AcqRel) 赢家：`call init`→payload 写→store(2, Release)→拷贝；输家 load(Acquire) 自旋至 2→拷贝；`once_get`：load(Acquire)==2→Some(payload 拷贝) else None；**payload 不得在 Acquire 前投机读**；不额外 fence（Acquire/Release 足够；HB-5）。
   - 不得优化掉原子状态；不引入 malloc/隐藏锁/隐藏分配；T 白名单 Copy 纯数据→直接 load/store 拷贝。
4. **静态初始化**：`static LOCK: SpinLock<u64> = spin_new(0u64)`；`static ONCE: Once<u64> = once_new()`；仅 Copy 白名单常量；`static` 不可变+Sync 检查；**无需 static mut/unsafe**；非 Copy 静态→M2。
5. **诊断（仅提议；未注册；不新开 IR/P0）**：优先复用 `E-ISR-BLOCKING`/`E-ISR-INDIRECT`/`E-ISR-EXTERN`/`E-CS-EFFECT`/`E-STATIC-NOT-SYNC`/`E-USE-AFTER-MOVE`/`E-DROP-COPY`；新增候选 `E-SPINLOCK-NESTED`、`E-SPINLOCK-EFFECT`、`E-SPINLOCK-ISR`、`E-ONCE-INIT-EFFECT`、`E-ONCE-INIT-INDIRECT`、`E-ISR-ONCE`（**草案名；实现阶段由 Lead/主线定；本稿不注册、不改 18/03**）。
6. **文档/BI**：若批准实现，同步 23 章（SYN-4/SYN-6/§9 等）+ 03/18/教程/手册（经 Lead 批准范围）；**本线不改 23/03/18/教程/HTML/CI**。
7. **不新增**：关键字/语法/Ordering/内存模型/IR/P0/线程/调度器/隐藏锁/隐藏分配。

## 8. 测试 / QEMU / IR 清单（提议；未实现；**M1 验收范围见 §9**）

| 类别 | 用例（草案） | 预期 | 阶段 |
|---|---|---|---|
| 类型/白名单/Send-Sync | `l-types`：`SpinLock/Once` Send+Sync ⇔ T: Send；`SpinGuard` !Send !Sync !Copy；**T 白名单正/负例（§4.1）**：`&i64`、`&'static i64`、`&mut i64`、`fn()`、`(i64, &i64)`、`Option<&i64>`、带引用 struct、裸指针、String、Vec、Atomic、Token、Box、Cell、Shared → 拒；标量/Copy 聚合/数组/纯数据枚举 → 允；static/Once 非 Sync 情形 | 静态通过/拒绝 | M1 |
| 编译正例/非竞争运行 | `spin_new`/`spin_lock`/`*g` 读写/`drop(g)`/作用域退出/早返回；static LOCK；`call_once`+`once_get`（前后）；二次 call 不重跑；4 O 级运行值 | `--check`/`--run`；x86_64 单核 QEMU | M1 |
| 借用/RAII 负例 | guard 存活移动/析构 lock；复制 guard；`drop(g)` 后用；`&*g`/`&mut *g`（M1 无此 API）；移出 `*g`（非 Copy 已在 T 白名单外）；guard 传跨上下文（!Send）；`drop` 两次；static 非白名单 | 明确拒绝（码待定） | M1 |
| **SL-6 强制重入/嵌套负例** | guard 存活时再次 `spin_lock(&LOCK)`/`spin_lock(&other)`；guard 内 `critical_section_enter`；持 CS 时 `spin_lock`；**必须静态拒绝（不得只是运行时死锁）**；无 `spin_try_lock`/`once_is_done` 可解析 | 拒绝（拟 `E-SPINLOCK-NESTED`/效果） | M1 |
| **guard 内禁止调用（O3）** | guard 内直接调用任意用户函数（含纯 helper）、间接/fn 指针/闭包、`print`/`kprint`、alloc/free、`#[blocking]`、`spin_lock`、CS、外部/lib | 全部拒绝；**M1 无“纯 helper 允许”例外** | M1 |
| ISR 负例 | `spin_lock` 在 ISR/经 helper；`call_once` 在 ISR；`once_get` 在 ISR（应允）；`spin_lock` 持 CS/guard 内等 | 拒绝/允许按 §5 | M1 |
| init 约束负例 | init 为 fn 指针/闭包/外部/间接；init 内 alloc/print/blocking/CS/spin_lock/`call_once`（重入）/未知调用 | 拒绝（拟 `E-ONCE-INIT-*`） | M1 |
| 运行时/QEMU（x86_64 TCG；**单核**） | 非竞争路径：static SpinLock 获取/释放/读写/早返回；Once 初始化一次（计数=1）/`once_get` 前后；4 O 级；**无竞争/无并发** | 运行值/串口；**不称互斥/HB/多核** | M1（若批准实现） |
| IR/指令（O6 S3） | CAS success/failure 序（Acquire/AcqRel）、acquire load/release store、Once release/acquire；payload 非投机读；不优化掉原子；`-O0/-O2/-O3/-Os` | IR/asm 证据 | M1 |
| **后置（M2）** | **contention harness**（x86_64 `-smp 2`、host 并发或专用测试——需 Lead 定；**M1 不含**）；互斥/HB/自旋路径验证；litmus；ARM QEMU；线程 spawn/join+`Send` 强制；`Mutex` 阻塞；`Cell`/`RefCell`；HB 接入借用；非 Copy/`MaybeUninit`/生命周期；`lock_irqsave`/ISR 共享；`once_is_done`/`spin_try_lock`；锁序/优先级/公平；性能（GAP-13） | 未做 | M2+ |

## 9. O7：M1 退出标准（exit criteria）与基线（**B13 R9：1939 / 129**）

**基线（task-157 更新；B13 R9 快照；R10 门运行中、不写 R10+ 结果）**：**B13 9/40**（R1–R9；R9 `5cb876a2`；R10 门运行中、**不写 R10+ 结果**；R5 `52120626222` success、R6 `52121875270` success、R8 `52123196081` in_progress（D396 快照）、R9 CI 待回填、R7 skip；**无 B13 clean**）；**tests 1939**；**borrow 179**；**矩阵 129 行**（CLOSED 91 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3）；**miscompile 32/32**；**R-12 11/11**（sha `AADCC60594F1B8FA`）；B10 28/40 停、B11 6/40 停、B12 1/40 停（保留、不混入）；**B9 40/40 收口、clean 36/40（D355）不变**；非 B9；IR-83 OPEN。

**M1（task-147）完成/退出必须全部满足**（缺一不算；**不自动关闭 GL-04c**）：
1. **O6 spikes S1/S2/S3 通过**（证据入 task-147 报告；任一失败→停报 Lead，未通过不得展开实现）。
2. **API/RAII/非竞争行为**：`SpinLock<T>`（`spin_new`/`spin_lock`/`*g` copy 读写/drop/早返回/static）与 `Once<T>`（`once_new`/`call_once`/`once_get`）按 §3 工作；**无 `spin_try_lock`/`once_is_done`**；**白名单内 T**（§4.1）；4 O 级（O0/O2/O3/Os）x86_64 QEMU 单核非竞争运行值一致；**不宣称互斥/HB/多核**。
3. **静态契约全部有测试**：SL-1..9 / OC-1..7（§4.2）：白名单正负例（含 `&i64`/`&'static`/`fn()`/带引用元组等）；guard !Copy/!Send/!Sync；static Sync；借用/移动/RAII/早返回；**SL-6 强制静态重入/嵌套（无运行时放行）**；**guard 内禁任何调用/分配/嵌套/CS（O3，无纯 helper 例外）**；ISR 禁 `spin_lock`/`call_once`、仅 `once_get`；init 直接函数项/效果/不可重入；CS 不嵌套；**负例必须证明“拒绝”而不是运行挂起**。
4. **IR/代码生成**：S3 的 CAS 序/payload 非投机读/不优化原子证据；`--emit-ir`/asm 断言（x86_64）；不引入 malloc/隐藏锁/隐藏分配。
5. **回归**：既有 **1939 tests / borrow 179 / 矩阵 129 / miscompile 32/32 / R-12** 不回归（以实际基线为准；如有新基线按当时 manifest/证据）；无新 IR/P0；IR-83 OPEN 不变。
6. **文档/BI**：23 章（SYN-4/SYN-6/§9 等）与 03/18/教程/手册按 **Lead 批准范围**同步（本线不擅改）；本 v2 与实现一致；**R7/O8 已补**（§11）；诊断/BI 名称经 Lead/主线确认（本稿不注册）。
7. **验收链**：`verify` + `independent` + 全量门 + CI（4/4 success；代码/fix 绝不 `[skip ci]`）按 B13 口径；clean 以成功 attempt/head 为准（不预判）；**M1 不自动关闭 GL-04c**（GL-04c 关闭仍按 23 §8.5 + 外部审计/verify/Lead 签核）。
8. **明确不能验证/不宣称（O5）**：**M1 无竞争路径**（单核 + 无线程 + ISR 禁 spin_lock/call_once + SL-6 禁同上下文重入）→ **不能验证互斥、HB、自旋竞争、多核/弱序**；“锁可用/正确性”证据需 **contention harness（M2；`-smp 2`/host 并发/专用测试，需 Lead 定）**；**M1 完成≠锁正确性/安全/GL-04c 关闭**。

## 10. 风险、分期与排期（D390 Q8 不变）

| 风险 | M1 缓解 | 后置 |
|---|---|---|
| 同上下文重入/嵌套锁死锁 | **SL-6 强制静态拒绝**（任何 lock；无运行时放行）；owner 检测不做；unsafe/间接绕过=定义失败 | M2 锁序/owner/超时 |
| ISR 抢占/优先级反转/误共享 | **M1 ISR 禁 spin_lock/call_once**；ISR 共享仅 CS+Shared/原子；无 irqsave | M2 `lock_irqsave`/ISR 共享 |
| 无竞争路径→无法证明互斥/HB/多核 | **M1 验收仅 API/RAII/效果/IR/非竞争**；不称锁正确性/安全；不写多核可用 | M2 contention harness/SMP/litmus/ARM |
| 无线程 API→`Send` 强制未启用 | Send/Sync 类型级；不宣称跨上下文 API | M2 线程 + `Send` 强制 |
| 非 Copy/生命周期/MaybeUninit 未决 | M1 Copy 白名单（§4.1）；明确不做 | M2 |
| 静态初始化/隐藏布局/const eval | S2 spike 前置；仅 Copy 白名单常量；失败停报 | M2 |
| LLVM CAS 序/payload 投机读/优化掉原子 | S3 spike 前置；IR/asm 断言；失败停报 | ARM/弱序（M2） |
| 效果检查过严（guard 内禁一切调用） | M1 可预测/安全优先；文档明确；无纯 helper 例外（O3） | M2 重设计 |
| init panic→InProgress 卡死 | fail-stop、不重试、定义失败 | M2 失败策略 |
| 新诊断/名称/BI 扩散 | 仅草案；不注册；复用现有 effects；Lead/主线确认 | 实现时 |
| 误读“M1=安全/关闭” | 本 v2/报告/测试边界明示；verify/independent；不自动关闭 GL-04c | Gate-L 全量 |

**分期/排期（D390 Q8；不改）**：**Phase 0（现在）**：task-152 v2 已交 → task-157 基线更新（R9）→ Lead 验收；**task-147 blocked_by task-152 已解阻，但截至 task-157 未开始**；**3 spikes S1–S3 未执行**。**Phase 1 / M1**：task-147 按 §6 spikes→§3/§4 实现→§8 测试→§9 exit；**不抢 B13 当前序列**（D396：R10+ GL-11j/GL-04a 收尾 → GAP-07/GL-04d → GL-04c M1；可排 B13 余轮或 B14）；多 crate；实现同步 23/03/18（经 Lead 批准范围）；verify/independent/门/CI；**不自动关闭 GL-04c**。**Phase 2 / M2**：非 Copy/生命周期/MaybeUninit；`lock_irqsave`/ISR 共享；`Mutex` 阻塞（线程/宿主）；线程 API+`Send` 强制；`Cell`/`RefCell`；HB 接入借用；SMP `-smp 2`/litmus/ARM QEMU；`once_is_done`/`spin_try_lock`；锁序/公平/优先级；contention harness；性能/审计。**GL-04c 关闭**：23 §8.5 全项+外部/独立/verify+Lead 签核；**当前未关闭**。

## 11. O8：R7 文档补（b11r4 README + b11-r4 report；本批同改）

- **R7（D391 裁定；D392 接受）**：`Box<i64>` 内型为 **Copy** 时 `drop(*b); *b` → Man **`E-DROP-COPY` 拒**、Rust **允**；**保守 FP（非不安全/非 P0），接受文档化；不新开 IR/P0；不写成已验证/安全**。
- 与 B11-R4（R72）边界：B11-R4 仅放开 **`Box<Q>` 非 Copy 内型**的 `drop(*b)`（D1–D3 允）；**`Box<i64>` 等 Copy 内型仍按 Copy 规则拒 E-DROP-COPY**（保守；Rust 允）；旧 `b11r2/R3` 按 A63 已允许（README 已注）。
- 已补入 `docs/l9.5/p36-rust-diff-probes/b11r4/README.md` 与 `docs/l9.5/b11-r4-gl04a-box-deref-drop-2026-12-27.md`（补注；不改原代码/探针/结论；不写成安全/已验证）；D391/D392 记录为准；无独立新探针（如 verify 需可另加 `Box<i64>` 用例）。
- **O8 日期笔误（task-157）**：`docs/l9.5/b13-r6-tuple-never-coercion-2026-12-27.md` 状态行 `2026-12-27 24:3x` → `2026-12-27 22:2x`（依据 commit `aea72f2a` 22:20:14；R7/R8 日期为 `22:2x`/`22:3x` 无需改；仅日期文本，不改结论/代码/探针）。
- 未做：不改 B11 台账/矩阵/代码；不重跑；不写“已验证”。

## 12. 不宣称 / 证据索引

- **不宣称**：安全/并发安全/多核可用/无数据竞争/互斥或 HB 证明；GL-04c 关闭；Gate-L 通过；1.0 完成；已发布；v57 预测；**不新开 IR/P0**；GL-07 重开（已 CLOSED）；GL-05/06 关闭；B13 R10+ 结果/clean（R9 为最新已写；R10 门运行中）；`once_is_done`/`spin_try_lock` 已存在（已删→M2）。
- **未做**：实现/代码/测试/QEMU/IR spike/诊断注册/BI/23/03/18/教程/HTML/CI/门；未跑构建；未改 B13 当前序列。
- **证据索引**：本文件（v2）；task-146 草案（`fad8b2ea`；git 历史）；`independent-review-task-150-b13r3-r5-gl04c-design-2026-12-27.md`（O1–O10）；`independent-review-task-155-b13r6-r8-task148-149-152-143-2026-12-27.md`（O5/O8）；`设计文档/19` D390/D392/D396；`docs/l9.5/mainline-40-rounds-2026-12-27-b13.md`（R9）；`docs/l9.5/gl-04c-language-layer-assessment-2026-12-27.md`；`设计文档/23-并发、内存模型与ISR契约.md` §4.2/4.4/4.5/4.6/5.1/5.2/6.2/6.3/8.2/8.3/8.4/8.5/9/10；`crates/lanc/tests/atomics.rs`、`crates/l-types/tests/send_sync.rs`、`crates/lanc/tests/isr_async.rs`/`isr_shared.rs`/`shared.rs`、`crates/lanc/tests/drop_frontend.rs`（只读）；`docs/l9.5/parallel-docs-requests-2026-12-22.md` §82；`docs/l9.5/p36-rust-diff-probes/b11r4/README.md`；`docs/l9.5/b11-r4-gl04a-box-deref-drop-2026-12-27.md`。
