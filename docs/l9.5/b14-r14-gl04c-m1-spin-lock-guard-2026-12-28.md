# B14-R14（B14 第十四轮；task-147 GL-04c M1 第三刀）——`spin_lock(&lock) -> SpinGuard<T>`：CAS acquire 自旋 + guard `*g` 读 payload + drop→release store；static `SpinLock`/`Once` 改发可写 `internal global`；B14 14/40——2026-12-28

> **状态（B14-R14，2026-12-28 22:2x）**：**B14 第十四轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9 类型、R10 构造器、R11 move/borrow、R14 spin_lock/guard 读+release）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第三刀：spin_lock / SpinGuard / `*g` 读 / drop release）
- **类型**：`TyData::SpinGuard(TyId)` + `TyKind::SpinGuard`（ALL/kind/matrix/layout/display/ty_name）；**隐藏表示 = 锁地址 ptr**（8B/8）；**非 Copy**；`needs_drop=true`（drop→release）；**!Send/!Sync**（SL-4 绑上下文）；`llvm_ty="ptr"`、`is_aggregate=false`。
- **HIR**：`Callee::SpinLock`（名 `spin_lock`）；checker：1 参，须 **`&SpinLock<T>`（共享借用）** → `SpinGuard<T>`；`&*LOCK`（static）与 `&l`（本地）可；**`spin_lock(&L)` 不接受**（当前 `&L` 是 `&*const SpinLock<T>`）、`spin_lock(L)` 拒（E-UNSUPPORTED）；arity 错 E-CALL-ARITY；`*g` 读 → payload T（`Unary Deref` 加 `SpinGuard(inner) => inner`）。
- **MIR**：`Rvalue::SpinAcquire { ptr, ty }`（lower/dce/print/verify/l-borrow collect/move_check）。
- **codegen**：
  - `Rvalue::SpinAcquire` → **CAS acquire 自旋环**：`%r = cmpxchg ptr %p, i32 0, i32 1 acq_rel acquire, align 4` → `extractvalue {i32,i1}` → `br i1 ok, done, loop`；结果 guard = 锁地址 ptr；
  - `SpinGuard` drop helper（`emit_drop_helpers`）：`%g = load ptr, ptr %p` → **`store atomic i32 0, ptr %g release, align 4`** → ret；
  - `place_addr` 的 `Projection::Deref`：base 为 SpinGuard 时 → `load ptr` 得锁地址 → **+8**（payload 偏移）→ `*g` 读 payload；
  - **静态数据段修正**：`emit` 的 global 关键字 —— **`SpinLock<T>`/`Once<T>` 的 `static` 不再发 `internal constant`，改发 `internal global`（可写数据段）**；否则 CAS/release 写只读段 → 运行期 fault（实测：修复前 `--run` 返回 5/崩溃；修复后正常）。R10 测试的 IR 期望同步改为 `internal global`（R10 报告为历史记录）。
- **行为实测**（`%TEMP%\b14r14`）：`static L2: SpinLock<u64> = spin_new(7u64)`；`let g = spin_lock(&*L2); *g` → **7**；`let l = spin_new(5u64); spin_lock(&l); *gl` → **5**；`fn hold(){ let g = spin_lock(&*L); return 0 }` 连续调用两次（作用域末 drop release）**不死锁**、exit 0；IR：`cmpxchg ptr ... acq_rel acquire`、`store atomic i32 0, ptr ... release`、`@L = internal global { i64, i64 } { i64 0, i64 0 }`。
- **测试**：新 `crates/lanc/tests/const_static.rs::gl04c_m1_spin_lock_acquire`（IR global/CAS/release + run 值/不死锁 + 拒绝 &L/L/arity + guard move E-USE-AFTER-MOVE + `*g =` 写未开放 E-NOT-A-PLACE）；`const_static` **10 passed**；`l-types` **50 passed**；clippy **0**；tests 1973→**1974**；evidence OK（**129/1978/6/1972/1974**）。

## 2. 本轮**未做**（M1 仍进行中；不关闭 GL-04c）
- **`*g = v` 写**：尚未开放（实测 `E-NOT-A-PLACE`；下一刀：place_mutability/Deref 写 + store payload）。
- **SL-3 guard 内禁任何调用/分配/嵌套锁/CS**：未实现（当前 guard 存活期内仍可调用/分配/嵌套；**不可据此宣称锁语义完整/安全**）。
- **SL-6 静态同上下文重入禁令**：未实现（同一上下文两次 spin_lock 会真自旋死锁；单线程探针只做「先释放再获取」）。
- **OC/Once 操作**：`call_once`/`once_get`、state 机、payload acquire 读未实现（Once 仅构造/静态/读 move 语义）。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现。
- **静态值嵌套**：仅**直接** `static L: SpinLock<T>`/`Once<T>` 改发 `global`；含 SpinLock 字段的 `static struct`/数组仍按 `constant`（若对其加锁会 fault）——未支持/未测，须下一刀或文档化限制。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9 → **4/4 success att1**；**R10 `32f2d220` in_progress；R11 `c462c129` in_progress；R12 `f2b9f61d` in_progress；R13 `b2c29972` queued/in_progress（上轮）**；R14 本轮 push 触发（下轮回填）；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R14 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**（非 docs-only）；改动：`l-types`、`l-hir`（hir/resolve/check）、`l-mir`（mir/lower/dce/print/verify）、`l-borrow`（check/move_check）、`l-codegen-llvm`（ty/emit）、`l-types` 测试 matrix/layout、`lanc` const_static 测试；单次推送（含测试）；D363/D365（code 不 skip）；D367 public 免费无计费。
- 不动 IR-83（OPEN）；矩阵 129 行（Rust 差分矩阵不变）；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 63/63 未变（未跑重）。
- **下一步（B14-R15+）**：`*g = v` 写 + `let mut g` 检查 + SL-3 guard 内禁调用/分配/嵌套/CS（效果检查）+ SL-6 静态重入；然后 `call_once`/`once_get`（S1 `FnRef`+`!is_decl`、S3 序、payload acquire 读）；ISR/CS/`#[no_alloc]`；静态嵌套 global 修正；QEMU/4 O 级探针；锁窗口全量门；CI 回填 R10–R14。
