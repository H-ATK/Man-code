# GL-04c M1 spike S2 报告（B14-R6，2026-12-28）——static const eval + 隐藏布局：**S2 条件通过**（const fn/聚合静态初始化可；static 须 Sync；用户泛型未实现 → `SpinLock<T>`/`Once<T>` 须内置泛型类型；static 无无初值形式 → Once payload 须隐藏布局零初始化+状态门控）

> **性质**：**只读 spike 调查**（B14-R6；task-147 前置 S2；不改核心/不实现 `SpinLock`/`Once`/不注册诊断/不新开 IR/P0）；**不关闭 GL-04c**；**不宣称安全/多核/无数据竞争**；**不预判 v57**；无付费；`docs-only [skip ci]`。
> **状态**：B14 6/40（连续制 D413）；B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）；B10 28/B11 6/B12 1 停；B9 clean 36/40 不变；**GL-04c 🟡 未完成**；**GL-07 CLOSED（F1）**；IR-83 OPEN；Gate-L NOT_PASSED；1.0 未完成；L2；P0 不 waiver；不发布。
> **依据**：`gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md` §6（S2 通过标准/失败处理）；binary sha `AADCC60594F1B8FA` 沿用（B13 终稿构建，无核心改动）。

## 1. 问题（S2）
`static LOCK: SpinLock<u64> = spin_new(0u64)` 与 `static ONCE: Once<u64> = once_new()` 能否**常量求值/静态初始化**？隐藏布局（锁字+payload；Once payload 未初始化由状态门控；不暴露 `MaybeUninit`；无用户可见 ABI）；对齐/零初始化/无 `static mut`/无 unsafe。

## 2. 结论（S2：**条件通过**——现有 const eval / static 机制可支撑，但 `SpinLock<T>`/`Once<T>` 必须是**内置泛型类型**（用户自定义泛型不可用），并需 builtin 常量初始化器与 Sync 分类）
| 子问题 | 结论 | 证据 |
|---|---|---|
| const eval 静态初始化（聚合/const fn） | ✅ 可行：`static P: Pair = mk(7,9)`（`const fn mk`）→ `let p: Pair = *P; p.a` **7**；`--emit-ir` `@P = internal constant %struct.0 { i64 7, i64 9 }` | S2a2、S2l；`const_static.rs`（static 聚合初始化）、`const_fn.rs`（static 初值可调用 const fn） |
| 非 const fn 拒 | ✅ `static P: Pair = mk_rt(7,9)`（非 const fn）→ **E-UNSUPPORTED**「`static P` 的初值必须是常量（函数调用不是常量（`mk_rt` 不是 `const fn`））」 | S2m |
| static 类型须 Sync | ✅ `static PTR: *mut u8 = 0` → **E-STATIC-NOT-SYNC**（`static PTR` 的类型不是 Sync：不可被 static 共享）；`static A: AtomicU64 = 0`（非 mut）OK（run 0） | S2d、S2k |
| 用户自定义泛型 struct | ❌ 未实现：`struct Wrap<T> { v: T }` → **E-UNSUPPORTED**「用户自定义泛型 `Wrap<T>` 还没实现」+ `E-TYPE-UNKNOWN` | S2e |
| static 无初值形式 | ❌ 不存在：`static X: i64` / `static mut Y: i64` → **E-PARSE-TOKEN**（必须 `=`） | S2h、S2i（首轮探测） |
| static mut 访问 | 需 `unsafe`：`*M`（static mut）→ **E-UNSAFE-REQUIRED**；现有 Atomic 静态用 `static mut A: AtomicU64 = 0` + `unsafe { atomic_load_u64(A,0u32) }`（atomics.rs） | S2g；`atomics.rs` |
| 布局/对齐/大小 | ✅ `size_of::<Pair>()`=**16**、`align_of::<Pair>()`=**8**（run 3）；`layout_of` 机制存在 | S2j |
| 零初始化 | ✅ `const_static.rs` 已有 `[0u8; N]`/`[0; N]`/`static mut ZERO` 等；静态聚合常量初始化走 `.data`/常量 | `const_static.rs` |

## 3. 对 M1 实现的要求（S2 结论的落地推论；仅提案，未写代码）
1. **类型**：`SpinLock<T>` / `Once<T>` 不能写成用户泛型 struct（S2e 未实现）→ 需像 `Shared(T)`/`Box<T>`/`Vec<T>` 那样成为**编译器内置泛型类型**（`TyData` 新 variant + 白名单 `T: Send + Copy` + Copy/非 Copy 性质 + Send/Sync 分类：`Sync` 以通过 `static` 的 E-STATIC-NOT-SYNC 检查（S2d/S2k 路径））。隐藏布局由编译器/布局模块定义（例：`SpinLock<T>` = 锁字（u32/AtomicU32）+ 对齐 payload；`Once<T>` = 状态字（Uninit/InProgress/Done）+ 对齐 payload；**无用户可见 ABI/字段**；大小/对齐走 `layout_of`，`size_of`/`align_of` 可用（S2j））。
2. **常量初始化器**：`spin_new(0u64)`/`once_new()` 必须是**常量可求值的内建构造**（类似 `volatile_new`/`mmio_new` 的 builtin 静态初值路径；`const fn` 用户函数无法构造隐藏布局）。要么内置 const-eval 分支，要么内置 `const fn`；`static LOCK = spin_new(0u64)` / `static ONCE = once_new()` 求值为常量初始化器（S2a2/S2l 证明 static struct/const fn 路径可用）。
3. **Once payload "未初始化由状态门控"**：Man 无 `MaybeUninit`、无 static 无初值（S2h）→ payload 只能**零初始化占位**（`T` 白名单 Copy 标量，零值合法占位），由隐藏状态字门控：`once_get`/`call_once` 只在 acquire load 见 `Done` 后读 payload；`call_once` 发布用 release store；不暴露 `MaybeUninit`；**需要在 S3 证 "不得在 Done acquire 前投机/提前读未初始化 payload"**（LLVM 层面）。
4. **无 `static mut` / 无 unsafe**：`spin_lock(&LOCK)`/`call_once(&ONCE, init)`/`once_get(&ONCE)` 以**共享借用 `&`** 接受 static 地点（内置的 interior mutability 语义，类似 `Shared`/原子但无需用户 `unsafe`/`static mut`）；`static` 声明为不可变（S2g/atomics.rs 现有 static mut 路线不采用）。检查器需要放宽/特殊处理：对 `SpinLock/Once` 接收者允许共享借用，并施加 SL/OC 静态规则（guard 内仅 `*g` copy 读写、禁调用/分配/嵌套等，属 task-147 实现细节）。

## 4. 对 S2 通过标准的对照
| 标准 | 结果 |
|---|---|
| const eval 测试 2 例 | ✅ `static P: Pair = mk(7,9)`（const fn）run 7；`static ARR: [i64;2] = [5,20]`（`*ARR`）run 5；`static N: i64 = 7`（`*N`）run 7 |
| `static` + Sync 检查 | ✅ `static PTR: *mut u8` → E-STATIC-NOT-SYNC；`static A: AtomicU64 = 0` OK |
| 布局/对齐/大小诊断 | ✅ `size_of::<Pair>()`=16、`align_of::<Pair>()`=8（run 3）；`--emit-ir` 常量初始化器 |
| 负例：非白名单/非 const 拒 | ✅ 非 const fn → E-UNSUPPORTED；`*mut` static → E-STATIC-NOT-SYNC；用户泛型 → E-UNSUPPORTED（需内置类型） |
| `--emit-ir`/MIR 证据 | ✅ `@P = internal constant %struct.0 { i64 7, i64 9 }` |
| 无需 static mut | 设计可行：static 不可变 + builtin `&lock`/`&ONCE`（需实现期 special-case；现有 atomic 用 static mut+unsafe 不采用） |

## 5. 限制 / 未决（交 task-147 / Lead）
- **未实现** `SpinLock<T>`/`Once<T>`/`spin_new`/`once_new`/`spin_lock`/`call_once`/`once_get`；**未改**语言/核心/诊断/CI/门；**未验证**隐藏布局实现后的 size/align/IR（仅证现有机制可支撑）。
- `SpinLock<T>`/`Once<T>` 的 Send/Sync 自动分类、与 `#![no_alloc]`/ISR/CS 的交互、guard 的 RAII release 降级、静态重入 SL-6 等属实现期；**S3 未做**（LLVM CAS 序/payload 非投机读/不被优化掉）。
- 风险/工作量：新增 builtin 泛型类型 + 常量初始化 + 检查/降级/测试 = 多轮（task-147）；不改 23/03/18/CI/门；不新开 IR/P0；不关闭 GL-04c；不称安全/多核；不预判 v57。
- 计数：**无测试新增**（tests 1967；miscompile 60/60；矩阵 129；borrow 179 均不变）；docs-only `[skip ci]`。

## 6. 下一步
- **S3**（LLVM CAS 序 success=AcqRel/failure=Acquire、SpinLock 自旋 load(acquire)、Once release/acquire、payload 非投机读、原子不被优化掉、x86_64 IR/asm 证据）→ 通过后 task-147 展开 M1 实现；锁窗口全量门；CI 回填 B14-R3/R4；B14-R7+ 继续。
