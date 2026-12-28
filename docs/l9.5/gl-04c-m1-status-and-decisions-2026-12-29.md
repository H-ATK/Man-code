# B14-R22（B14 第二十二轮）——GL-04c M1 阶段盘点与待 Lead 决策（docs-only）：已落 R9–R11/R14/R16–R20 的部分；**未落：SL-2 强制、`call_once`/`once_get`（缺 Option 语言类型）、OC-1..7、ISR/CS、blocking-effect、`#[no_alloc]`**；B14 22/40——2026-12-29

> **状态（B14-R22，2026-12-29 14:1x）**：**B14 第二十二轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；本报告为阶段盘点 + 待决策；不关闭 GL-04c）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. M1 已落（R9–R20；证据在各轮报告/台账）
| 项 | 轮 | 状态 | 证据（摘要） |
|---|---|---|---|
| `SpinLock<T>`/`Once<T>` 类型、隐藏布局 `{ i64 头, payload }`（size 对齐；非 Copy；needs_drop）、T 白名单 R16∧Copy∧Send（`E-UNSUPPORTED`） | R9 | 已落 | l-types 50 passed；matrix/layout 测试；`const_static::gl04c_m1_spinlock_once_type_skeleton` |
| `spin_new(v)`/`once_new()` 构造器；MIR `MakeHidden`；static/const 初值；IR `{ i64 0, v }`/zeroinitializer | R10 | 已落 | `@L = internal global { i64, i64 } { i64 0, i64 42 }`；`@O = ... zeroinitializer`；4 O run 0；`gl04c_m1_constructors`（IR 期望注意：R14 起 static 发 `global` 非 `constant`） |
| SL-1/SL-2 部分：move 后新绑定可用 / take / 共享借用；`&*L`/`&*O` 静态借用；`&mut *L` 拒；`&L`=`&*const SpinLock<T>`（static 须 `&*LOCK`） | R11 | 已落 | `gl04c_m1_move_borrow_semantics` |
| `spin_lock(&SpinLock<T>) -> SpinGuard<T>`：CAS acquire 自旋 `cmpxchg ptr, 0, 1 acq_rel acquire` + 重试环；guard=`ptr`；drop→`store atomic i32 0, release`；`*g` 读 payload（+8）；static `SpinLock/Once` 改发可写 `internal global` | R14 | 已落 | `@L = internal global`；`*g`=7/5；两次经函数获取不死锁；`gl04c_m1_spin_lock_acquire` |
| `*g = v` 写（`let mut g`；`let g` 写 `E-ASSIGN-IMMUTABLE`）；写 payload 不动锁字 | R16 | 已落 | static `*g=9`→9；local `*g=42`→42；IR `store i64 9`；`gl04c_m1_spin_guard_write` |
| 聚合 static（struct/tuple/array/enum/Box 递归含 SpinLock/Once）→ `internal global`；`let h: &Holder = &*H; spin_lock(&h.lock)` 读 3 | R17 | 已落 | `@H = internal global %struct.0 { { i64, i64 } { i64 0, i64 3 }, i64 11 }`；`gl04c_m1_spin_static_nested_struct` |
| SL-3（第一版）：guard 存活期间禁调用/分配/嵌套锁/CS（`Call`/`MethodCall`，`Callee::Struct` 除外）→ `E-UNSUPPORTED`；guard 作用域=所在块（`let` 绑定→块结束） | R19 | 已落 | 负例 4 拒（`hold()`/嵌套 spin_lock/`box_new`/`spin_new`）；正例 guard 限函数/if 块；`gl04c_m1_sl3_guard_no_call` |
| guard 循环体作用域：`while`/`for` 每轮 acquire→release 不死锁；**SL-6 由 SL-3 覆盖**（递归/跨块调用被拒；嵌套 spin_lock 被拒；顺序 release 后再获取合法） | R20 | 已落 | while 3 轮 exit 0；for acc=3；递归/嵌套调用 E-UNSUPPORTED；`gl04c_m1_guard_loop_scope_and_sl6` |
| 内置 API 变更后的 **BI 单源同步**（03 §5 → 18 §7 + JSON；`contract-bi -Sync`） | R15 | 已落（CI 4/4 success 确认） | R10–R14 Windows step13 failure 根因；R15 `e60d6bb9` 4/4 success；本地四步 PASS |

## 2. M1 未落（**不称 M1 完成/安全；不关闭 GL-04c**）
1. **SL-2 强制**（guard 存活期 lock 不可 move/重新初始化）：**未强制**。已知缺口 P-384：`let g = spin_lock(&l); let l2 = l;` 当前 `--check` 通过；一般「借用后移动整个本地」`let r: &T = &x; let y = x;` 同样通过（String/Vec/SpinLock 同形）→ **v1 借用检查器不拦整本地 move 后借用**，非 SpinLock 专属。修复需动一般 borrow 规则（影响既有 NLL 风格测试）；**待 Lead 决策**：作为 borrow 专项修，还是 M1 记录为已知未强制（则 M1 仅条件通过/不得称完整）。
2. **`call_once(&ONCE, init) -> T`**：**未实现**。需：HIR 检查 `init` 为直接函数项（S1：`FnRef(FnId)` + `!is_decl` 拒 extern；拒闭包/fn 指针/间接/Lib；`#[blocking]`/`#[no_alloc]` 约束按 v2）；MIR `CallOnce { once: ptr, init: FnId, ty }`；emit：state acquire load → Done? 读 payload（**S3：payload 读用 atomic acquire 或等价、不得投机**）: 否则 `call init()` → store payload → release store Done；**仅非竞争 M1**；仍需 OC-1..7 的静态/效果规则。
3. **`once_get(&ONCE) -> Option<T>`**：**未实现；前置阻塞——Man 当前无 `Option<T>` 语言类型**（v2 设计签名用 Option）。→ **待 Lead/task-147 决策**（选项：(a) 先实现 Option 类型/枚举通用内建（大）；(b) 改 M1 `once_get` 返回形态，如 `once_get_or(&ONCE, default)` / 返回 `T` + 单独 `once_is_done`（但 Q4 自 M1 删除 is_done） / `once_try_get` 两函数；(c) 暂缓 once_get 只做 call_once）。
4. **OC-1..7**（Once 语义/序/规则；S1/S3 条件）：未实现。
5. **ISR/CS 交互、blocking-effect（spin_lock/call_once 可能自旋）、`#[no_alloc]` 拦截**：未实现。Q5：ISR 调用图禁 `spin_lock`/`call_once`、仅 `once_get` 可在 ISR；当前**无 CS/ISR 内建或效果检查体系**可供接入（需先有 `critical_enter`/ISR 标注等）。
6. **SL-3 近似边界**：guard 仅按 `let` 绑定（init 类型 `SpinGuard<T>`）追踪；非 `let` 的 guard 表达式不追踪；guard 作用域=所在块（非 NLL）；`Callee::Struct` 构造器放行；`assert*`/`drop` 按调用拒。
7. **多核/contention/ARM/QEMU**：未测；仅单线程 x86_64 非竞争。
8. 小项：`spin_lock(&L)`（static 直接写）当前不接受（须 `&*LOCK` 或 `(*L)` 形式）；`H.lock` 直接字段访问不支持（须 `(*H).lock`/`&*H`）；数组 static 加锁探针未加（`&ARR[1]` 语法不支持；`(*ARR)[1]` 未测）；`SpinGuard<T>` 的 T 目前仅继承构造器白名单，guard 类型本身未做独立校验（由构造来源保证）。

## 3. 待 Lead / task-147 决策（建议）
- **D-M1-A（Option）**：`once_get` 返回形态（见 §2.3）；若选 (a)/(b) 需明确语法与范围，避免把 Option 当 M1 隐藏大块。
- **D-M1-B（SL-2）**：是否立项 borrow 专项修「借用后移动整本地」（影响面评估：既有测试/误伤）；或 M1 文档标 SL-2 未强制（不关闭 GL-04c、不称安全）。
- **D-M1-C（ISR/CS/effects）**：M1 是否要求先有 CS/ISR 内建与效果体系（当前没有）→ 若无，M1 验收范围需相应限定「仅非竞争、无 ISR/CS 交互」。
- **D-M1-D（API 便利性）**：static 是否接受 `spin_lock(&LOCK)`/`call_once(&ONCE, f)`（当前 `&L`=`&*const` 需改写 `&*LOCK`）；或维持 `&*LOCK` 文档写法。
- **建议 M1 验收口径（如 Lead 同意）**：R9–R20 为 **M1 第一里程碑（非竞争、单线程、x86_64）**；`call_once`/`once_get`/OC/ISR/CS 留 M2（或 M1 加时）；**不写 1.0 就绪、不关闭 GL-04c**。

## 4. 测试/计数/CI（本轮）
- **docs-only**（无代码/测试改动）：tests **1980**；evidence OK（129/1984/6/1978/1980）；const_static 15 passed（上轮）；miscompile 64/64（上轮）；borrow 179；矩阵 129 行；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **CI 回填（本轮查询）**：B14-R1–R4、R8、R9、R15、R16 → **4/4 success/ success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯）**；**R17 `e3221cf6`、R18 `177a3da8`、R19 `4a9184ed`、R20 `d77c80d6`、R21 `93670eb9` 仍 in_progress（Windows runner 队列慢；下轮继续回填）**；R22 本轮 docs-only `[skip ci]`；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14 不称 clean（clean 0/40）**。
- **边界**：本轮 docs-only `[skip ci]`（D363/D365）；D367 public 免费；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不预判 v57；不代签。

## 5. 下一步（B14-R23+）
- 等 Lead 决策 D-M1-A/B/C/D；继续回填 R17–R21 CI。
- 若 Option/SL-2 未决：可先做 **`call_once` HIR 检查层**（S1 `FnRef`+`!is_decl`；拒闭包/fn 指针/extern/间接；OC 部分静态规则）或转 GL-11j 批 49；**不自行放宽/改 v2 语义**。
- 锁窗口全量门（锁可用时）；每改内置 API 跑 `contract-bi`。
