# B14-R16（B14 第十六轮；task-147 GL-04c M1 第四刀）——`*g = v` 写 guard 内 payload（`let mut g`）+ 回读 + 本地/static；`let g` 写拒 E-ASSIGN-IMMUTABLE；B14 16/40——2026-12-28

> **状态（B14-R16，2026-12-28 02:5x）**：**B14 第十六轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9 类型、R10 构造器、R11 move/borrow、R14 spin_lock/guard 读+release、R16 `*g=` 写）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第四刀：`*g = v` 写）
- **checker** `place_mutability` 的 `Unary Deref` 加 `TyData::SpinGuard(_)` arm：仅 **`let mut g`** 的 guard 可写 → `PlaceMut::Yes`；`let g` 不可变 guard → `PlaceMut::No("这个变量没有用 `let mut` 声明")`（E-ASSIGN-IMMUTABLE）；非 Local base → 拒。**其余无需改**：lowering/emit 已把 place `g.*` 经 `place_addr`（SpinGuard deref → 锁地址 +8）得到 payload 地址 → store T 正确写 payload（不碰锁字）。
- **实测**（`%TEMP%\b14r16`）：`static L: SpinLock<u64> = spin_new(0u64)`；`let mut g = spin_lock(&*L); *g = 9u64; *g` → **9**（`--run` exit 0）；本地 `spin_new(5u64)` + `*g = 42u64` → **42**；`let g = spin_lock(&*L); *g = 9u64` → **E-ASSIGN-IMMUTABLE**（「这个变量没有用 `let mut` 声明」）；IR 含 `store i64 9, ptr ...`。
- **测试**：新 `const_static::gl04c_m1_spin_guard_write`（static 9 / local 42 写+回读、IR store、`--run` exit 0）；`gl04c_m1_spin_lock_acquire` 中旧 `*g =` 负例改为「不可变 guard 写拒 E-ASSIGN-IMMUTABLE」；`const_static` **11 passed**（5 个 M1 测试）；`l-types` **50 passed**；clippy **0**；`contract-bi -CheckOnly` **PASS**（0 fail/1 warn/2 info；block_sha256=06792994…）；tests 1974→**1975**；evidence OK（**129/1979/6/1973/1975**）。

## 2. 本轮**未做**（M1 仍进行中；不关闭 GL-04c）
- **SL-3 guard 内禁调用/分配/嵌套/CS**：未实现（当前 guard 存活期内仍可调用/分配/嵌套；**不可据此宣称锁语义完整/安全**）。
- **SL-6 静态同上下文重入禁令**：未实现（同一上下文两次 spin_lock 会真自旋死锁；单线程探针只做「先释放再获取」）。
- **`call_once`/`once_get`**（OC-1..7；S1 `FnRef`+`!is_decl`；S3 序；payload acquire 读）：未实现（Once 仅构造/静态/move 语义）。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现。
- **静态嵌套**：仅直接 `static L: SpinLock<T>`/`Once<T>` 发 `global`；含 SpinLock 字段的 static struct/数组仍 `constant`（若加锁会 fault；未支持/未测）。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9 → **4/4 success att1**；**R10 `32f2d220`、R11 `c462c129`、R12 `f2b9f61d` → Windows job step 13 failure（BI 单源漂移；其余 3 job success；保留，不追溯；见 R15 修复）**；**R13 `b2c29972`、R14 `503439bd` in_progress（R15 修复前，同因预计 failure，待回填）**；**R15 `e60d6bb9`（BI 同步修复）in_progress/queued（验证 Windows step 13；本轮待回填）**；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R16 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-hir/src/check.rs`（place_mutability SpinGuard arm）、`crates/lanc/tests/const_static.rs`（新 write 测试 + 改旧负例）、文档/状态；单次推送（含测试）；D363/D365（code 不 skip）；D367 public 免费无计费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 63/63 未变（未跑重）。
- **下一步（B14-R17+）**：回填 R15/R16 CI；SL-3 guard 内禁调用/分配/嵌套/CS（效果检查）+ SL-6 静态重入；`call_once`/`once_get`（S1+S3 序）；静态嵌套 global 修正；ISR/CS/`#[no_alloc]`；QEMU/4 O 级探针；锁窗口全量门。
