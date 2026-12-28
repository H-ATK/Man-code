# B14-R10（B14 第十轮；task-147 GL-04c M1 第二刀）——`spin_new` / `once_new` 常量构造器：MIR `MakeHidden` + 隐藏布局初始化 + static/const 初值与 IR（`{ i64 0, v }` / zeroinitializer）；B14 10/40——2026-12-28

> **状态（B14-R10，2026-12-28 13:4x）**：**B14 第十轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；S1–S3 前置完成；R9 类型骨架；R10 构造器）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第二刀：常量构造器 spin_new/once_new）
- **HIR**：`Callee::SpinNew` / `Callee::OnceNew`（`l-hir/hir.rs`）；resolve 名字 `spin_new`/`once_new`；checker：
  - `spin_new(v)`：1 参（否则 `E-CALL-ARITY`）；推断 v 的类型 T；**T 白名单 R16∧Copy∧Send**（同 R9；违约 `E-UNSUPPORTED`）；返回 `SpinLock<T>`；
  - `once_new()`：0 参（否则 `E-CALL-ARITY`）；T 由**期望类型** `Once<T>` 得（无上下文 → `E-INFER-AMBIGUOUS`「无法推断 Once<T> 的 T：需要类型上下文」）；返回 `Once<T>`；
- **MIR**：新 `Rvalue::MakeHidden { payload: Option<Operand>, ty }`（`l-mir/mir.rs`）——隐藏布局构造：`payload=Some(v)` → `{ i64 0, v }`（SpinLock<T>）；`payload=None` → 全零（Once<T>）；lower 两个 builtin → 该 Rvalue；dce（mark_rvalue / is_pure）、print、verify（rvalue_ty / used_locals）、l-borrow（collect_operands / collect_refs / move_check）补齐 arm；
- **codegen**（`l-codegen-llvm/emit.rs`）：`emit_rvalue` MakeHidden → `insertvalue { i64, T } zeroinitializer, <T> v, 1` 或 `zeroinitializer`；`global_init_text` 的 Aggregate 加 `SpinLock/Once` arm → `{ i64 0, <T> <payload> }`（嵌套 struct 常量带类型前缀：`{ i64, %struct.0 } { i64 0, %struct.0 { i64 7, i64 9 } }`）；
- **static/const 初值**（`l-mir/lower.rs::eval_static_init`）：`SpinLock<T> = spin_new(v)` → `GlobalInit::Aggregate([Int(0), payload])`（payload 经 eval_static_init 递归：标量/struct/数组等）；`Once<T> = once_new()` → `GlobalInit::Zero`（状态字 0=Uninit + payload 零占位）。
- **实测**（`%TEMP%\b14r10`；lanc `--check/--emit-ir/--run`）：
  - `static L: SpinLock<u64> = spin_new(42u64)` → `@L = internal constant { i64, i64 } { i64 0, i64 42 }`；
  - `static O: Once<u64> = once_new()` → `@O = internal constant { i64, i64 } zeroinitializer`；
  - `static LP: SpinLock<Pt> = spin_new(Pt(7i64, 9i64))` → `@LP = internal constant { i64, %struct.0 } { i64 0, %struct.0 { i64 7, i64 9 } }`；
  - 运行期 `let l: SpinLock<u64> = spin_new(42u64); let o: Once<u64> = once_new(); let lp: SpinLock<Pt> = spin_new(Pt(7,9)); let b: SpinLock<bool> = spin_new(true)` → **-O0/-O2/-O3/-Os run 0**（含局部析构路径）；
  - 错误：`spin_new(&x)`/`spin_new(*mut u8)` → `E-UNSUPPORTED` T 白名单（含 `&i64`/`*mut u8`）；`spin_new(1u64,2u64)` → `E-CALL-ARITY`；`once_new(1u64)` → `E-CALL-ARITY`；`let o = once_new()` → `E-INFER-AMBIGUOUS`；`let l: SpinLock<u64> = spin_new(true)` → `E-TYPE-MISMATCH`（bool 是合法 T，类型不符）；`SpinLock<bool>`/`SpinLock<u32>` 合法。
- **测试**：`crates/lanc/tests/const_static.rs::gl04c_m1_constructors`（新；static/IR/run/白名单/arity/无上下文）；`const_static` **8 passed**；`l-types` **50 passed**；clippy **0**；tests 1969→**1970**；evidence OK（**129/1974/6/1968/1970**）。

## 2. 未做（M1 仍进行中；不关闭 GL-04c）
- **`spin_lock(&lock) -> SpinGuard<T>` / guard / `*g` copy 读写 / RAII release / move/borrow 规则（SL-1..9）**：未实现（下一刀）。
- **`call_once(&ONCE, init) -> T` / `once_get(&ONCE) -> Option<T>`**：未实现；HIR `FnRef`+`!is_decl`（S1）检查、release/acquire、payload atomic acquire 读（S3）待实现。
- **OC-1..7 / SL 效果规则 / ISR/CS 交互 / blocking-effect / `#[no_alloc]`**：未实现。
- **hidden 值读取**：`SpinLock`/`Once` 目前只能构造/存储（static/local/drop），无 payload 读取或锁操作；**不写“已可用/安全”**。
- 枚举白名单歧义（R9 记）仍待 Lead/task-147；本轮未放宽。
- 不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1 `ac5ed915`、R2 `bb44c460`、R3 `0388b557`、R4 `98671d47` → **4/4 success att1**；R8 `5a86e690` in_progress（上轮）；R9 `6744b442` queued（上轮）；R10 本轮 push 触发（下轮回填）；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；R35 att1 infra 保留；R9 att1 P-18 候选）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R10 不称 clean**。
- **并行 Lead**：D421 task-174 independent（B14 R1–R8：34/34；无新 FN/P0/IR；M1 就绪=仅条件通过）；D422 task-173 verify（R1–R8 探针 34/34；CI R1–R4 att1 4/4；R8 windows in_progress）；本线未改写其结论。
- 边界：code 轮；单次推送（含测试）；D363/D365；D367 public 免费无计费；不动 IR-83/矩阵/borrow/R-12。

## 4. 下一步（B14-R11+）
- **`spin_lock`/guard/RAII**：`spin_lock(&lock)` 共享借用（静态/局部）；返回 `SpinGuard<T>`（隐藏 pointer+token；非 Copy；Drop → release store(0, release)）；`*g` copy 读/写（写须 `let mut g`）；guard 内禁调用/分配/嵌套/CS（SL-3）；SL-6 静态重入禁令；静态/借用检查；lowering（CAS acquire 循环 cmpxchg(order=3)）+ emit；测试（4 O 级运行值/IR/负例）。
- 然后 `call_once`/`once_get`（S1 `FnRef` 检查 + S3 序）；SL/OC/ISR/CS 全规则；QEMU/verify；锁窗口全量门；CI 回填 R8–R10。
