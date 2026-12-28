# GL-04c M1 验收状态矩阵 **v3**（B14-R37 盘点；R9–R36；`SL-1..9` / `OC-1..7`）——**非竞争/单线程/x86_64 切片：SL/OC 全条已落（once_get 已实现）；剩多核/QEMU 实测、OC-5 测试、SL-2 一般 borrow、性能数字；不关闭 GL-04c；不称 M1 完成/安全/多核；clean 0/37**

> **性质**：mainline 自盘点（B14-R37，2026-12-29）；**不是验收/不代签**；最终以 Lead/task-147 独立 verify 为准。**未跑全量门（`ai-write.lock` 句柄被占、mtime 2026-12-28 12:19 旧但无法打开；无 cargo/lanc/qemu 进程）→ B14 clean 0/37**。基线：B13 40/40 自停（`5697b1ba`；clean 0/40）；B14 37/40；tests **1990**；evidence OK（129/1994/6/1988/1990）；`miscompile_probes` 66/66；borrow 179；矩阵 129 行；R-12 11/11；BI block sha `58cd568f9d7941095e5550511c79bbdb0454f3003c2e8bc159e159f5a3cf5194`。**IR-83 [P0] OPEN**；GL-07 CLOSED（F1）；GL-04a/GL-04c 🟡。
> **与 v2（R31）相比的关键变化**：**`Option<T>` 是内建泛型枚举（v2「无 Option 语言类型」有误）**；**`once_get(&ONCE) -> Option<T>` 已实现（R33；聚合 T R34；OC-2/OC-4 收口）**；SL-3 禁 `&*g`/`&mut *g`（R31）；CS↔SpinLock 不嵌套（R30）；OC-3 负例补测（R27/R32）；OC-2 状态机 CAS 赢家（R29）。

## 1. SL（SpinLock）逐条
| 条 | 要求（v2 摘要） | 状态 | 证据/缺口 |
|---|---|---|---|
| SL-1 | `spin_new(v)` 拥有 v；非 Copy；move 后源不可用；T 白名单 | **已落** | R9/R10 类型+白名单（E-UNSUPPORTED）；R11 move 复用 E-USE-AFTER-MOVE；`gl04c_m1_constructors`/`_move_borrow_semantics` |
| SL-2 | `spin_lock(&lock)` 共享借用；guard 存活时 lock 不可 move/析构；guard 非 Copy；`drop(g)` 后不可再用 | **部分（本地 lock 已强制；一般边界仍在）** | guard 非 Copy（R9/R11）；**本地 lock** move/借用 while guard → E-BORROW-CONFLICT「SL-2」（R23；`gl04c_m1_sl2_borrow_move_boundaries`）；**缺口**：一般「借用后移动整本地」（String/Vec 等）仍不拦（P-384，交 Lead）；`drop(g)` 在 guard 期被 SL-3 拒（保守）；参数 `&SpinLock` 不记录 |
| SL-3 | 仅 `*g` copy 读/写（`let mut g` 才可写）；无 `&*g`/`&mut *g`、无引用/指针逃逸；guard 内禁任何调用/分配/嵌套锁/CS | **已落（第一版）** | 读 R14、写 R16、`let g` 写 E-ASSIGN-IMMUTABLE；**`&*g`/`&mut *g` 拒（R31；`gl04c_m1_sl3_guard_ref_escape_and_early_return`）**；guard 内禁调用/分配/嵌套/CS（R19；SL-3）；`Struct(..)` 放行；guard 仅按 `let` 绑定计、块作用域（近似）；`drop(g)` 被 SL-3 拒（保守） |
| SL-4 | guard drop/作用域结束/早返回→release store；guard move 同上下文；不 forget；panic/abort fail-stop | **已落（类型级/行为）** | drop release（R14）；循环/作用域（R20）；早返回（R31 两次获取不死锁）；guard !Copy !Send !Sync（R9 matrix）；panic/abort fail-stop 未单测；`forget` 无内建 |
| SL-5 | ISR 调用图禁 `spin_lock`（含 helper）；SpinLock 数据不与 ISR 共享；ISR 共享=原子/Shared+CS | **已落** | R28 `lock_once_usage` + E-ISR-BLOCKING（直接/helper）；间接/外部既有 E-ISR-INDIRECT/EXTERN；ISR 原子正例通过；「SpinLock 数据不与 ISR 共享」由 ISR-7/9 静态规则间接覆盖（未专门测） |
| SL-6 | 同上下文重入禁令：guard 存活期间禁任何 `spin_lock`/`critical_section_enter`；CS 令牌存活期间禁 `spin_lock`；无运行时死锁放行；owner 检测不做；unsafe/间接绕过=死锁（定义失败） | **已落** | guard 内嵌套 spin_lock/递归/跨块（R19/R20）；**CS→spin_lock/call_once（R30 `cs_depth`）**；guard→CS（R19 SL-3）；顺序 release 后获取合法（R18）；`gl04c_m1_cs_spinlock_nesting`、`_guard_loop_scope_and_sl6` |
| SL-7 | T 仅 §4.1 白名单；布局隐藏；安全 API 不暴露地址；unsafe 可绕过 | **已落** | R9 白名单；隐藏布局 `{ i64 头, payload }`；`&*g` 禁（R31）；`&SpinLock` 仅借用不暴露 payload；unsafe 可绕过（契约） |
| SL-8 | `SpinLock<T>` Send/Sync ⇔ T:Send；`SpinGuard<T>` !Copy !Send !Sync；static 须 Sync；&SpinLock Send ⇔ Sync；无线程 API→Send 强制仅类型级 | **已落（类型级）** | R9 `send_sync` 同 Shared（T:Send）；guard false/false（matrix）；static 检查沿用既有；`E-STATIC-NOT-SYNC` 专门负例未加（T 白名单要求 Send → 不可达） |
| SL-9 | 无隐藏锁/分配/调度/阻塞系统调用；成本可预测（CAS/load/release）；不保证公平/优先级/锁序 | **已落（设计/IR）** | SpinAcquire=`cmpxchg ptr 0,1 acq_rel acquire` + 自旋；guard drop=`store atomic 0 release`；无 alloc（IR）；**未做性能数字**；不保证公平 |

## 2. OC（Once）逐条
| 条 | 要求（v2 摘要） | 状态 | 证据/缺口 |
|---|---|---|---|
| OC-1 | `once_new()`；`Once<T>` 非 Copy；T §4.1；`static ONCE: Once<T> = once_new()`（零初始化）；无 static mut/unsafe；非 Copy 静态→M2 | **已落** | R10 `once_new` + `MakeHidden(None)`→zeroinitializer；static `internal global`（R14/R17）；非 Copy（R9）；T 白名单同 SpinLock |
| OC-2 | 状态机 Uninit→InProgress→Done；CAS 唯一赢家；release/acquire；输家自旋等 Done；`call_once` 返回 T 拷贝；**`once_get` 非阻塞 Option<T>**；无 once_is_done | **已落（M1 切片）** | R29：0/1/2；`cmpxchg ptr 0,1 acq_rel acquire` 赢家；输家/InProgress 自旋；store payload→release Done；R24 返回 T 拷贝；**R33 `once_get(&ONCE) -> Option<T>`**（state acquire → Some(payload)/None；标量 atomic load / 聚合 fence+load；R34 聚合 T）；once_is_done 未做（按 v2 删除）；**真竞争/多核/QEMU 未实测** |
| OC-3 | init=直接函数项 `fn()->T`；无 fn 指针/闭包/外部/间接；调用图无分配/阻塞/锁/CS/`call_once`/print/kprint；可读 immutable static/原子/纯直接 helper；防直接重入 | **已落（近似）** | R24 `FnRef`+`!is_decl`+签名；R25 `#[blocking]` 拒、extern 拒；R27 调用图（ISR 效果事实 + Rvalue allowlist）；R32 补负例：format/print/static mut/fn 指针间接；R32 正例：immutable static `*K`；纯 helper 链通过；**近似**：allowlist 外一律副作用（保守）；CS 单独负例未测（分类在 `critical_section_usage`）；once_get in init 被拒（R33） |
| OC-4 | `call_once` ISR 禁（blocking-effect）；**仅 `once_get` 可 ISR（acquire 读+Copy）**；无 once_is_done | **已落** | R28：ISR→spin_lock/call_once（直接/helper/传递）→ E-ISR-BLOCKING；**R33：ISR 内 `once_get` `--check` 通过**（`lock_once_usage` 不含 OnceGet；`gl04c_m1_once_get` 正例 4）；CS 内 once_get 允许 |
| OC-5 | init panic/abort→fail-stop；InProgress 卡住；不重试；不 UB（若 panic 不返回） | **未测（设计语义）** | 状态机有 InProgress（1）：init panic 不返回→等待者自旋（定义失败/死锁；非 UB）；**未单测**；无重试/恢复 |
| OC-6 | `Once<T>` Send/Sync ⇔ T:Send；静态须 Sync；非 Copy；无 guard/无引用返回 | **已落（类型级）** | R9 `send_sync`；非 Copy；`call_once` 返回 T 值、`once_get` 返回 `Option<T>` 值（无 guard/引用）；static 检查沿用既有；专门负例未加 |
| OC-7 | 无分配/无隐藏锁/无调度；一次状态字+payload；不承诺性能数字（GAP-13） | **已落（设计/IR）** | CallOnce/OnceGet IR 无 alloc；一次状态字（i32）+ payload（+8）；R24–R34 IR 证据；**未做性能数字** |

## 3. 未落 / 待决策 / 未验证（**不得据此称 M1 完成/安全/多核**）
- **待 Lead/task-147 决策**：SL-2 一般 borrow 修复（String/Vec 借用后移动整本地；P-384）；static `spin_lock(&LOCK)` 便利性（现须 `&*LOCK`）；是否把 `wrapping_*` 等列入后续（非 M1）。
- **未验证**：**真竞争/多核/QEMU 实测**（R29 状态机、R33 once_get 均单线程 x86_64）；**OC-5**（panic→InProgress 未测）；**性能数字**（SL-9/OC-7）；`E-STATIC-NOT-SYNC` 专门负例；SL-4 `forget`。
- **近似/限制**：SL-3 guard 仅按 `let` 绑定/块作用域（非 NLL）、`Struct(..)` 放行、`drop(g)` 被 SL-3 拒；SL-2 仅本地 lock；`cs_depth` 仅 `let` 绑定作用域（CS 转交 helper 保守）；OC-3 Rvalue allowlist 保守；`&p`→`&dyn T` 需显式 cast（语言既有）；`fn peek(g: &SpinGuard<u64>)` 触发既有 L8c 泛型类型未实现（guard 不能按引用传参）；`Option<T>` 其它形态/嵌套未测。
- **流程**：**全量门未跑（`ai-write.lock` 仍不可打开；无 cargo/lanc/qemu 进程；mtime 旧但句柄在）→ B14 clean 0/37**；**独立 verify / task-147 验收未做（非本线职责）**；CI R27–R37 待回填（R15–R26 success；R10–R14 failure 保留）。
- **建议 M1 验收口径（如 Lead 同意）**：M1 = 非竞争、单线程、x86_64 的 SpinLock/Once（SL-1..9 / OC-1..7，`call_once` + `once_get`）；**多核/真竞争实测、OC-5 测试、SL-2 一般修复、性能数字** 留 M2 或加时；**不写 1.0 就绪、不关闭 GL-04c**。

## 4. 证据索引（主要）
- 报告（`docs/l9.5/`）：`b14-r9-*`…`b14-r36-*`（M1 各刀：`b14-r10-*` 构造器/static、`b14-r11-*` move、`b14-r14-*` spin_lock、`b14-r16-*` `*g=v`、`b14-r17-*` static 可写、`b14-r18-*` SL-2 边界、`b14-r19-*` SL-3、`b14-r20-*` guard 循环/SL-6、`b14-r23-*` SL-2 本地强制、`b14-r24-*` call_once 第一版、`b14-r25-*` init 约束、`b14-r26-*` 聚合 T、`b14-r27-*` init 调用图 OC-2/3、`b14-r28-*` ISR SL-5/OC-4、`b14-r29-*` OC-2 状态机、`b14-r30-*` CS↔SpinLock、`b14-r31-*` SL-3 引用逃逸 + v2、`b14-r32-*` OC-3 负例、`b14-r33-*` once_get、`b14-r34-*` once_get 聚合 T）。
- 本矩阵历史：v2 `gl-04c-m1-acceptance-status-2026-12-29.md`（含 R33 更新节）；**本文件 v3**。
- 测试：`crates/lanc/tests/const_static.rs` 的 17 个 `gl04c_m1_*`（type_skeleton/constructors/move_borrow/spin_lock_acquire/spin_guard_write/static_nested_struct/sl2_borrow_move_boundaries/sl3_guard_no_call/guard_loop_scope_and_sl6/call_once/call_once_aggregate/call_once_init_effects/isr_sl5_oc4/cs_spinlock_nesting/sl3_guard_ref_escape_and_early_return/once_get/once_get_aggregate）；const_static 23 passed；tests 1990；evidence 129/1994/6/1988/1990；`miscompile_probes` 66/66；`isr_async` 3/`isr_shared` 1。
- 设计：`gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md`（v2 `eefb0cbb`）；spikes S1–S3（R5–R7）；R22/R31/R37 盘点。
- BI：`设计文档/18` §7 + `docs/l9.5/gl-07-bi-index-2026-12-27.json`（sha `58cd568f…`；once_get 引入时 R33 Sync）。

## B15-R1 更新（2026-12-29）——**OC-5 探测证据（非 cargo 测试）**
- `docs/l9.5/gl-04c-m1-oc5-probe-2026-12-29/`：`P0_control`（init=7 → exit 0）；`P1_init_divzero_panic`（init 除零 → panic → `on_panic loop {}` → `call_once` 永不返回；`lanc -O0 --run` 超 6s timeout → kill 本进程）。
- 结论：**OC-5 语义观测**——init panic → fail-stop/挂起（无重试/无恢复；不 UB）；state 留 1（InProgress）；对手自旋依 R29 状态机推得（**未做多核/多线程对手观测**）。**仍无 cargo 自动测试**（挂起不适合进 cargo test）；OC-5 状态更新为「**部分（探测证据；非自动测试）**」。
- 其余同 v3（未落：真竞争/多核/QEMU 实测、SL-2 一般 borrow、性能数字、E-STATIC-NOT-SYNC 负例、CS 单独负例、Option 其它形态）。

## B15-R7 更新（2026-12-29）——**QEMU 单核非竞争 4 O 运行补上（§9-2）**
- 新测试 `crates/lanc/tests/gl04c_m1_qemu.rs`：QEMU x86_64 单核（无 `-smp`）；`-O0/-O2/-O3/-Os` 四档串口 `BLK`（7 断言：once_get 前 None；spin_lock 读/写/早返回；call_once 标量 7；once_get Some(7)；call_once 聚合 (3,4)；once_get 聚合 7；t.0=3/t.1=4）。
- **未做**：asm 断言（x86_64；`lanc --emit-asm` 可用未断言）；verify+independent+全量门+CI 4/4。**M1 未达退出标准；不称 M1 完成/安全/多核；不关闭 GL-04c。**

## B15-R8 更新（2026-12-29）——**x86_64 asm 断言补上（§9-4）**
- 新测试 `crates/lanc/tests/gl04c_m1_asm.rs`：`--target x86_64-unknown-none --emit-asm` 4 O；断言 `lock cmpxchgl`（L/O/T CAS）、`#MEMBARRIER` ≥2、无 `lfence`/`sfence`、无 `malloc`/`calloc`/`pthread`、`movl $0, L(%rip)`（guard drop release）、`movl $2, O/T(%rip)`（Done）、`L+8(%rip)` payload；O0 走 GOT 仅通用断言。
- **仅剩 §9-7（verify+independent+全量门+CI 4/4）**；**M1 未达退出标准；不称 M1 完成/安全/多核；不关闭 GL-04c。**
