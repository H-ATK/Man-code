# GL-04c M1 验收状态矩阵（B14-R31 盘点；R9–R31；`SL-1..9` / `OC-1..7`）——**非竞争/单线程/x86_64 切片基本就位（除 once_get/Option）；不关闭 GL-04c；不称 M1 完成/安全/多核；clean 0/31**

> **性质**：mainline 自盘点（B14-R31，2026-12-29）；**不是验收/不代签**；最终以 Lead/task-147 独立 verify 为准。**未跑全量门（锁 busy）→ B14 clean 0/31**。基线：B13 40/40 自停（`5697b1ba`；clean 0/40）；B14 31/40；tests **1986**；evidence OK（129/1990/6/1984/1986）；borrow 179；矩阵 129 行；R-12 11/11。**IR-83 [P0] OPEN**；GL-07 CLOSED（F1）；GL-04a/GL-04c 🟡。

## 1. SL（SpinLock）逐条
| 条 | 要求（v2 摘要） | 状态 | 证据/缺口 |
|---|---|---|---|
| SL-1 | `spin_new(v)` 拥有 v；非 Copy；move 后源不可用；T 白名单 | **已落** | R9/R10 类型+白名单（E-UNSUPPORTED）；R11 move 复用 E-USE-AFTER-MOVE；`gl04c_m1_move_borrow_semantics`/`gl04c_m1_constructors` |
| SL-2 | `spin_lock(&lock)` 共享借用；guard 存活时 lock 不可 move/析构；guard 非 Copy；`drop(g)` 后不可再用 | **部分（本地 lock 已强制；一般边界仍在）** | guard 非 Copy（R9/R11）；**本地 lock** move/借用 while guard → E-BORROW-CONFLICT「SL-2」（R23；`gl04c_m1_sl2_borrow_move_boundaries`）；**缺口**：一般「借用后移动整本地」（String/Vec 等）仍不拦（P-384，交 Lead）；`drop(g)` 在 guard 期被 SL-3 拒（保守，未专门实现 SL-2 drop 语义）；参数 `&SpinLock` 不记录（本身不可 move） |
| SL-3 | 仅 `*g` copy 读/写（`let mut g` 才可写）；无 `&*g`/`&mut *g`、无引用/指针逃逸；guard 内禁任何调用/分配/嵌套锁/CS | **已落（第一版）** | 读 R14、写 R16（`let g` 写 E-ASSIGN-IMMUTABLE）、守卫 `*g` 仅 copy；**`&*g`/`&mut *g` 拒**（R31）；guard 内禁调用/分配/嵌套/CS（R19；`E-UNSUPPORTED` SL-3）；`Struct(..)` 构造器放行；guard 仅按 `let` 绑定计、作用域=块（近似） |
| SL-4 | guard drop/作用域结束/早返回→release store；guard move 仅同上下文；不 forget；panic/abort fail-stop | **已落（类型级/行为）** | drop release（R14 `store atomic i32 0 release`）；循环/作用域（R20 while/for）；早返回（R31 两次获取不死锁）；guard !Copy !Send !Sync（R9 matrix）；**panic/abort fail-stop 未单测**；`forget` 无内建（未测） |
| SL-5 | ISR 调用图禁 `spin_lock`（含 helper；间接/外部由 ISR-INDIRECT/EXTERN 拒）；SpinLock 数据不与 ISR 共享；ISR 共享=原子/Shared+CS | **已落** | R28 `lock_once_usage` + `E-ISR-BLOCKING`（直接/helper）；间接/外部既有 E-ISR-INDIRECT/EXTERN；ISR 原子正例通过；「SpinLock 数据不与 ISR 共享」由 ISR-7/9 静态规则间接覆盖（未专门测） |
| SL-6 | 同上下文重入禁令：guard 存活期间禁任何 `spin_lock`/`critical_section_enter`；CS 令牌存活期间禁 `spin_lock`；无运行时死锁放行；owner 检测不做；unsafe/间接绕过=死锁（定义失败） | **已落** | guard 内嵌套 spin_lock/递归/跨块调用（R19/R20）；CS→spin_lock（R30 `cs_depth`）；guard→CS（R19 SL-3）；顺序 release 后再获取合法（R18）；unsafe/间接绕过=定义失败（文档） |
| SL-7 | T 仅 §4.1 白名单；布局隐藏；安全 API 不暴露地址；unsafe 可绕过 | **已落** | R9 白名单（E-UNSUPPORTED）；隐藏布局 `{ i64 头, payload }`；`&*g` 禁（R31）；`&SpinLock` 仅借用不暴露 payload；unsafe 可绕过（契约） |
| SL-8 | `SpinLock<T>` Send/Sync ⇔ T:Send；`SpinGuard<T>` !Copy !Send !Sync；static 须 Sync（E-STATIC-NOT-SYNC）；&SpinLock Send ⇔ Sync；无线程 API→Send 强制未启用（仅类型级） | **已落（类型级）** | R9 `send_sync` 同 Shared（T:Send）；guard false/false（matrix）；static 检查沿用既有（SpinLock<T> Send ⇒ Sync）；无线程 API→无强制；`E-STATIC-NOT-SYNC` 专门负例未加 |
| SL-9 | 无隐藏锁/分配/调度/阻塞系统调用；成本可预测（CAS/load/release）；不保证公平/优先级/锁序 | **已落（设计/IR）** | SpinAcquire=`cmpxchg ptr 0,1 acq_rel acquire` + 自旋；guard drop=`store atomic 0 release`；无 alloc（IR）；**未做性能数字**；不保证公平 |

## 2. OC（Once）逐条
| 条 | 要求（v2 摘要） | 状态 | 证据/缺口 |
|---|---|---|---|
| OC-1 | `once_new()`；`Once<T>` 非 Copy；T §4.1；`static ONCE: Once<T> = once_new()`（零初始化，无 T 初值；无 static mut/unsafe）；非 Copy 静态→M2 | **已落** | R10 `once_new` + `MakeHidden(None)`→zeroinitializer；static 可写 `internal global`（R14/R17）；非 Copy（R9）；T 白名单同 SpinLock |
| OC-2 | 状态机 Uninit→InProgress→Done；CAS 唯一赢家；release/acquire（HB-5）；输家自旋等 Done；`call_once` 返回 T 拷贝；`once_get` 非阻塞 Option<T>；无 once_is_done | **部分（状态机已落；once_get 缺）** | R29：0/1/2；`cmpxchg ptr 0,1 acq_rel acquire` 赢家；输家/InProgress 自旋回 chk；store payload→release Done；R24 返回 T 拷贝；**`once_get` 未实现（缺 Option 语言类型；待 Lead/task-147 决策）**；once_is_done 未做（按 v2 删除） |
| OC-3 | init=直接函数项 `fn()->T`；无 fn 指针/闭包/外部/间接；调用图无分配/阻塞/锁/CS/`call_once`/print/kprint；可读 immutable static/原子/纯直接 helper；防直接重入 | **已落（近似）** | R24 `FnRef`+`!is_decl`+签名；R25 `#[blocking]` 拒、extern 拒；R27 调用图（ISR 效果事实 + Rvalue allowlist）→ `E-UNSUPPORTED` OC-2/OC-3：spin_lock/alloc/blocking/传递/call_once 拒，纯 helper 链通过；**近似**：allowlist 外一律副作用（保守）；print/format/CS/static mut/间接单独负例未测（分类在代码）；exact §4.1 可读 immutable static 正例未单测；原子正例通过（R24 runs-once） |
| OC-4 | `call_once` ISR 禁（blocking-effect）；仅 `once_get` 可 ISR（acquire 读+Copy）；无 once_is_done | **部分** | R28：ISR→spin_lock/call_once（直接/helper/传递）→ E-ISR-BLOCKING；**once_get 未实现→「ISR 仅 once_get 允许」路径不存在**；ISR 原子正例过 |
| OC-5 | init panic/abort→fail-stop；InProgress 卡住；不重试；不 UB（若 panic 不返回） | **未测（设计语义）** | 状态机有 InProgress（1）：init panic 不返回→等待者自旋（定义失败/死锁；非 UB）；**未单测**；无重试/恢复 |
| OC-6 | `Once<T>` Send/Sync ⇔ T:Send；静态须 Sync；非 Copy；无 guard/无引用返回 | **已落（类型级）** | R9 `send_sync`；非 Copy；`call_once` 返回 T 值（无 guard/引用）；static 检查沿用既有；专门负例未加 |
| OC-7 | 无分配/无隐藏锁/无调度；一次状态字+payload；不承诺性能数字（GAP-13） | **已落（设计/IR）** | CallOnce IR 无 alloc；一次状态字（i32）+ payload（+8）；R24–R29 IR 证据；**未做性能数字** |

## 3. 未落 / 待决策 / 未验证（**不得据此称 M1 完成/安全/多核**）
- **待 Lead/task-147 决策**：`once_get` 的 Option 形态（当前无 Option 语言类型）；SL-2 一般 borrow 修复（String/Vec 借用后移动整本地）；static `spin_lock(&LOCK)` 便利性（现须 `&*LOCK`）。
- **未验证**：真竞争/多核/QEMU 实测（R29 状态机按 OC-2 设计；仅单线程 x86_64）；OC-5 panic 语义；性能数字（SL-9/OC-7）；`E-STATIC-NOT-SYNC` 专门负例；SL-4 `forget`。
- **近似/限制**：SL-3 guard 仅按 `let` 绑定追踪、作用域=块（非 NLL）、`Struct(..)` 放行；SL-2 仅本地 lock；`cs_depth` 仅按 `let` 绑定作用域（CS 转交 helper 保守）；OC-3 Rvalue allowlist 保守；`fn peek(g: &SpinGuard<u64>)` 触发既有 L8c 泛型类型未实现（guard 不能按引用传参）；`drop(g)` 在 guard 期被 SL-3 拒。
- **流程**：**全量门未跑（`ai-write.lock` busy；Lead 并行 verify 占锁）→ B14 clean 0/31**；**独立 verify / task-147 验收未做（非本线职责）**；CI R27–R31 待回填（R15–R26 success；R10–R14 failure 保留）。
- **建议 M1 验收口径（如 Lead 同意）**：M1 = 非竞争、单线程、x86_64 的 SpinLock/Once（含 call_once、SL-1..9 / OC-1..7 除 once_get）；`once_get`/Option、多核实测、OC-5 测试、SL-2 一般修复、ISR 共享 once_get 留 M2 或加时；**不写 1.0 就绪、不关闭 GL-04c**。

## 4. 证据索引（主要）
- 报告：`b14-r9-*`、`b14-r10-*`、`b14-r11-*`、`b14-r14-*`、`b14-r16-*`、`b14-r17-*`、`b14-r18-*`、`b14-r19-*`、`b14-r20-*`、`b14-r23-*`、`b14-r24-*`、`b14-r25-*`、`b14-r26-*`、`b14-r27-*`、`b14-r28-*`、`b14-r29-*`、`b14-r30-*`、`b14-r31-*`（docs/l9.5/，前缀 `b14-r` 或 `gl-04c-m1-`）。
- 测试：`crates/lanc/tests/const_static.rs` 的 `gl04c_m1_*`（15 个：type_skeleton/constructors/move_borrow/spin_lock_acquire/spin_guard_write/static_nested_struct/sl2_borrow_move/sl3_guard_no_call/guard_loop_scope_and_sl6/call_once/call_once_aggregate/call_once_init_effects/isr_sl5_oc4/cs_spinlock_nesting/sl3_guard_ref_escape_and_early_return）；l-types matrix/layout；`isr_async`/`isr_shared`；const_static 21 passed；tests 1986；evidence 129/1990/6/1984/1986。
- 设计：`gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md`（v2）；spikes S1–S3（R5–R7）；R22/R31 盘点。

## R33 更新（B14-R33，2026-12-29）——**`once_get` 已落；OC-2/OC-4 收口**
- **更正**：`Option<T>` 是内建泛型枚举（`Option::Some(x)` / `Option::None`；`Option<i64>` 等既有；此前「无 Option 语言类型」判断有误）。
- **已落**：`once_get(&ONCE) -> Option<T>`（R33；HIR `Callee::OnceGet` + `option_ty_for` 复用 `Option<T>` 同一 TyId；MIR `Rvalue::OnceGet`；emit state acquire → Some(payload)/None；标量 atomic load、聚合 fence+load）；**OC-2 once_get 项 → 已落**；**OC-4「ISR 仅 once_get 允许」→ 已落**（ISR 内 once_get `--check` 通过；call_once 仍 E-ISR-BLOCKING）；负例：init 内 once_get → OC-2/OC-3；`&O` → E-UNSUPPORTED；guard 内 → SL-3；CS 内允许。
- **仍剩**：真竞争/多核/QEMU 实测（不称多核安全）；OC-5（panic→InProgress 未测）；SL-2 一般 borrow（P-384）；聚合 T 的 once_get 未单测（emit 有 fence 分支）；`E-STATIC-NOT-SYNC` 专门负例；性能数字；CS 单独负例。
- **证据**：`b14-r33-gl04c-m1-once-get-2026-12-28.md`；`const_static::gl04c_m1_once_get`（5 正例/3 负例）；const_static 22 passed；tests 1987；evidence OK（129/1991/6/1985/1987）；BI Sync sha `58cd568f…`；**仍不关闭 GL-04c、不称 M1 完成/安全/多核；clean 0/33**。
