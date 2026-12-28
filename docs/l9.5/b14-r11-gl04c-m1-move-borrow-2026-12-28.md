# B14-R11（B14 第十一轮；task-147 GL-04c M1）——SL-1/SL-2 部分：`SpinLock<T>`/`Once<T>` 的 move/borrow 语义 + static 共享借用形式（`&*LOCK`）——**test-only**；钉住 `&L` 当前为 `&*const SpinLock<T>`；B14 11/40——2026-12-28

> **状态（B14-R11，2026-12-28 14:0x）**：**B14 第十一轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9 类型、R10 构造器；R11 move/borrow 语义验证）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（test-only：SL-1/SL-2 部分 + 实现前关键发现）
- **新测试** `crates/lanc/tests/const_static.rs::gl04c_m1_move_borrow_semantics`：
  - **允**：`let a = spin_new(1u64); let b = a; take(b)`（move 后新绑定可用）；`peek(&c)` 两次共享借用；`take_once(o)`；`&*L`/`&*O` 得 `&SpinLock<u64>`/`&Once<u64>`（static 共享借用）；本地 `&l`；`--run` 成功。
  - **拒**：move 后复用（`let c = a` / `take(a); take(a)` / Once 同理）→ `E-USE-AFTER-MOVE`（含变量名）；`&mut *L`（不可变 static）→ `E-ASSIGN-IMMUTABLE`。
  - **记录（实现关键发现）**：**`&L`（static 名）当前类型为 `&*const SpinLock<u64>`，不是 `&SpinLock<u64>`**（测试断言 E-TYPE-MISMATCH 且诊断显示 `&*const SpinLock<u64>`）；共享借用 static 需写 **`&*LOCK`**；本地 `&l` 得 `&SpinLock<u64>`。→ `spin_lock`/`once_get` 签名与 static 用法需 handle 此点（交 task-147/Lead；v2 文字 `spin_lock(&lock)` 对 static 的字面写法需对齐为 `spin_lock(&*LOCK)` 或 builtin 额外接受 `&*const SpinLock<T>`）。
- **验证**：`const_static` **9 passed**（含 3 个 M1 测试）；`l-types` 未改（保持 50 passed 上轮）；clippy **0**；tests 1970→**1971**；evidence OK（**129/1975/6/1969/1971**）。
- **不改核心**：本轮 **test-only**（无 `src` 改动；无新 Rvalue/类型）；`miscompile_probes` 61/61 未变；矩阵 129 不变；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。

## 2. 本轮**未做**（M1 仍进行中；不关闭 GL-04c）
- **`spin_lock(&lock) -> SpinGuard<T>` / guard / `*g` copy 读写 / RAII release / SL-1..9 其余**：未实现（下一刀；需新 `SpinGuard<T>` 类型 + CAS acquire 循环 + guard deref 读写 + drop→release store + guard 非 Copy/借用规则 + guard 内禁调用/分配/嵌套/CS + SL-6 静态重入）。
- **`call_once(&ONCE, init)` / `once_get(&ONCE) -> Option<T>`**：未实现（OC-1..7；S1 `FnRef`+`!is_decl`；S3 序；payload atomic acquire 读）。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现。
- 枚举白名单歧义（R9）仍待 Lead/task-147；本轮未放宽。
- 不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1 `ac5ed915`、R2 `bb44c460`、R3 `0388b557`、R4 `98671d47`、R8 `5a86e690` → **4/4 success att1**；**R9 `6744b442` in_progress（上轮）；R10 `32f2d220` queued（上轮）**；R11 本轮 push 触发（test-only，含测试，不 skip）；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R11 不称 clean**。
- **并行 Lead**：task-174 independent（B14 R1–R8 审计：34/34；无新 FN/P0/IR；M1 就绪=仅条件通过）；task-173 verify（R1–R8 探针 34/34；CI R1–R4 att1 4/4）；本线未改写其结论。
- 边界：test-only 轮；单次推送（含测试）；D363/D365；D367 public 免费无计费；不动 IR-83/矩阵/borrow/R-12。

## 4. 下一步（B14-R12+）
- **`spin_lock`/guard 第一刀**（按本轮发现：本地 `&l` 可直接传；static 用 `&*LOCK`——先实现 `spin_lock(&SpinLock<T>) -> SpinGuard<T>`）：
  - `TyData::SpinGuard(TyId)`（8B ptr；非 Copy；needs_drop=true→drop 时 release store(0,release)；!Send/!Sync）；matrix/layout/display/ty；
  - checker：`spin_lock` 1 参 `&SpinLock<T>` → `SpinGuard<T>`；`*g` 读/写（写须 `let mut g`；Place deref 特殊处理）；SL-3 guard 内禁调用/分配/嵌套（效果检查）；SL-6 静态重入；
  - MIR/emit：`SpinAcquire { ptr }`（CAS 循环：`cmpxchg ptr, 0, 1 acq_rel acquire` 直到成功；返回 guard=ptr）；guard deref → payload 偏移 8 读/写；guard drop → `store atomic i32 0, release`；
  - 测试/IR/4 O 级/QEMU；`call_once`/`once_get` 随后；锁窗口全量门；CI 回填 R9–R11。
