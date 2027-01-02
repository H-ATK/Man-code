# L2 诊断码（名字解析）

> **单一源**：与 `crates/l-frontend/src/diag.rs` 的 `codes` 双向一致，
> 由 `crates/l-frontend/tests/contract.rs` 强制。

| 码 | 级别 | 含义 |
|---|---|---|
| E-RESOLVE-DUPLICATE | error | 同名项重复定义（函数/常量/局部变量） |
| E-RESOLVE-UNDEFINED | error | 找不到名字（变量/常量/函数） |
| E-RESOLVE-USE | error | `use` 路径不合法（少于两段） |
| E-RESOLVE-NOT-CALLABLE | error | 调用目标不是函数名 |
| E-LIB-NOT-FOUND | error | 库里没有这个名字（或库不存在） |
| E-TYPE-UNKNOWN | error | 未知类型（struct/enum 尚未支持） |
| E-TYPE-MISMATCH | error | 类型不匹配（无隐式转换） |
| E-LIT-RANGE | error | 字面量超出目标类型范围（不是截断）；无注解时超出默认 `i32` 也报这个 |
| E-INFER-AMBIGUOUS | error | 推断不出局部绑定类型：初始值没有类型、也没有注解（§3.8：不猜） |
| E-CALL-ARITY | error | 调用实参个数不对 |
| E-MISSING-RETURN | error | 声明了返回类型却没有 `return` |
| E-MISSING-TYPE | error | 既无类型标注也无初始值 |
| E-UNUSED-RESULT | error | 调用有返回值却被丢弃 |
| E-BLOCK-TAIL | error | 块尾表达式的值被丢弃：v1 所有块都是语句位（函数/闭包显式 `return`、`if` 只能作语句），块尾必须是 `()` 或 `!`（GL-04f，GAP-19 条件 2；块尾值规则） |
| E-UNSUPPORTED | error | 语法接受但类型系统暂不支持 |
| E-ASSERT-FAILED | error | 编译期断言失败：`const _: () = assert(cond)` 的条件求值为 false（GL-11a 主线 R7，第 2026-12-19 轮） |
| E-TRAIT-METHOD-MISSING | error | impl 少了 trait 要求的方法（列出缺哪几个） |
| E-METHOD-NOT-FOUND | error | 
ecv.m(...) 找不到方法（该类型没有这个 trait impl 方法；列出可用方法） |
| E-DYN-NOT-OBJECT-SAFE | error | trait 不能被 dyn 使用（方法缺 &self/&mut self 接收者；列出违规方法） |
| E-FIELD-UNKNOWN | error | 结构体没有这个字段（报错时列出全部字段） |
| E-ASSIGN-IMMUTABLE | error | 给不可变的地方赋值（缺 `let mut` 或 `*mut`） |
| E-NOT-A-PLACE | error | 赋值左边不是一个可以写的位置 |
| E-VARIANT-UNKNOWN | error | 枚举没有这个变体（报错时列出全部变体） |
| E-MATCH-NON-EXHAUSTIVE | error | `match` 没有覆盖所有变体（必须穷尽） |
| E-MIR-BLOCK | error | MIR 跳转到不存在的块（或函数没有块） |
| E-MIR-LOCAL | error | 参数下标超出局部变量表 |
| E-MIR-TYPE | error | MIR 里的类型 id 不在类型表中 |
| E-MIR-MISMATCH | error | MIR 赋值两边类型不一致 |
| E-MIR-NOT-LIVE | error | 局部变量在 StorageLive 之前被使用 |
| E-MIR-DUP-TARGET | error | `switch` 的同一值出现两次 |
| E-MIR-SWITCH-NOT-INT | error | `switch` 判别式不是整数 |
| E-MIR-DOUBLE-LIVE | error | 同一局部被 StorageLive 两次（Live/Dead 不配对） |
| E-MIR-DEAD-NOT-LIVE | error | 未 StorageLive 就 StorageDead |
| E-MIR-DROP | error | Drop 的目标类型不需要析构（Copy/无堆资源），或 Drop 前局部未 live（D68-R4） |
| E-ATTR-UNKNOWN | error | 未知属性（拼错会静默失效，所以必须报错） |
| E-ATTR-VALUE | error | 属性参数值不合法（如 `repr(align(3))` 不是 2 的幂、`align(0)`） |
| E-UNSAFE-REQUIRED | error | 该在 `unsafe` 里的操作没包 `unsafe`（v1：`static mut` 的访问） |
| E-SHADOW-WITHOUT-OVERRIDE | error | 与库函数同名却没写 `#[override]` |
| E-OVERRIDE-NO-BASE | error | 写了 `#[override]` 但库里没有同名函数 |
| E-ITEM-INTERNAL | error | 跨包访问 `#[internal]` 项 |
| E-PLATFORM-STD-UNAVAILABLE | error | 目标没有 OS（`PlatformSpec.has_os=false`；freestanding/裸机、wasm32、thumbv8m、UEFI）时 `use std`：`std` 不可用（GL-08 G8-5a；24 章 §4.7 R-24.7-d；其余 6 个 `E-PLATFORM-*` 仍为计划码，未注册） |
| E-PLATFORM-NO-ALLOC | error | 目标没有分配器（`PlatformSpec.has_alloc=false`；freestanding/裸机、wasm32、thumbv8m）时用 `alloc`/`free` 内建（GL-08 G8-0；24 章 §4.7 R-24.7-d；其余 6 个 `E-PLATFORM-*` 仍为计划码，未注册） |
| E-PLATFORM-NO-STDIO | error | 目标没有标准输出（`PlatformSpec.has_stdio=false`；freestanding/裸机、wasm32、thumbv8m）时用 `print`（GL-08，2027-01-01；24 章 §4.7 R-24.7-d；编译期拒绝，不等到链接期 undefined `stdout`/`fwrite`；`kprint`/`format_into` 不依赖 stdio；host/UEFI 放行；其余 6 个 `E-PLATFORM-*` 仍为计划码，未注册） |
| E-PLATFORM-NO-THREADS | error | 目标没有线程（`PlatformSpec.has_threads=false`；freestanding/裸机、wasm32、thumbv8m、UEFI）时全限定调用 `std::thread::*`（GL-08，2027-01-02；24 章 §4.7 R-24.7-d；编译期拒绝，先于「std 模块未接入」诊断） |
| E-PLATFORM-NO-FS | error | 目标没有文件系统（`PlatformSpec.has_fs=false`；freestanding/裸机、wasm32、thumbv8m）时全限定调用 `std::fs::*`（GL-08，2027-01-02；24 章 §4.7 R-24.7-d；编译期拒绝） |
| E-PLATFORM-NO-TIME | error | 目标没有时间能力（`PlatformSpec.has_time=false`；freestanding/裸机、wasm32、thumbv8m）时全限定调用 `std::time::*`（GL-08，2027-01-02；24 章 §4.7 R-24.7-d；编译期拒绝） |
| E-PLATFORM-SPEC-CONFLICT | error | target 包 `target.toml` 的 `has_*` 能力声明比目标 triple 基底更宽（GL-08，2027-01-02；24 章 R-24.7-b：目标包只能提供更窄声明；`lanc` 读 `MAN_HOME/targets/<triple>/target.toml`；冲突即编译错误，不静默当成可用） |
| E-BORROW-CONFLICT | error | 借用冲突（含"v1 不做 NLL"导致的保守拒绝） |
| E-BORROW-ESCAPE | error | 函数返回引用：v1 无生命周期，保守拒绝所有返回引用（含结构体/枚举/容器/闭包里的引用；GAP-01/R6，1.x 放开参数派生） |
| E-UNINIT-USE | error | 使用未初始化的局部：`let mut x: T` 后未赋值就 `&x`/`&mut x` 借用或 `*p` 解引用（GAP-03 新批 R7；先 `x = ...` 再借用/解引用） |
| E-REF-ARITH | error | 引用做算术（`&T ± int`）：引用是受限指针，先 `as` 成 `*const/*mut` 或 `usize`（GAP-01） |
| E-CAP-FORGE | error | 尝试构造 `Cap<T>`（用户代码不能伪造能力） |
| E-CAP-COPY | error | 尝试复制 `Cap<T>` |
| E-CAST-INVALID | error | `as` 的源/目标不在白名单（D29：只允许标量↔标量、指针↔整数、N→N） |
| E-INDEX-OOB | error | 数组下标越界（常量下标编译期报；非恒定下标运行期 panic） |
| E-NEST-DEPTH | error | 块嵌套超过编译器上限（128 层）——报错而不是栈溢出（D66 H3） |
| E-DOMAIN-VIOLATION | error | user 域用了禁止的构造（裸指针解引用、`asm!`、`unsafe`） |
| E-NO-PANIC-HANDLER | error | 有检查算术但没有 `#[panic_handler]`，失败时无处可去 |
| E-PANIC-HANDLER-RET | error | `#[panic_handler]` 能返回：panic 路径的 `unreachable` 会执行 = UB（GAP-01） |
| E-ISR-RET | error | `#[interrupt]` handler 返回类型不是 `()`/`!`（23 章 ISR-6；返回值没有接收者） |
| E-ISR-REF-SIGNATURE | error | `#[interrupt]` handler 的参数/返回值含引用或切片（23 章 ISR-1/2） |
| E-ISR-ALLOC | error | `#[interrupt]` handler 的调用图会分配/释放内存（alloc/free/Drop；23 章 ISR-3） |
| E-ISR-STATIC-MUT | error | `#[interrupt]` handler 的调用图访问了非原子 `static mut`（共享状态须原子或临界区；23 章 ISR-7） |
| E-STATIC-NOT-SYNC | error | 不可变 `static` 的类型不是 `Sync`（会被所有上下文共享；23 章 SS-1/§5.2；裸指针/Cap/Mmio/Volatile/闭包/dyn 不是 Sync） |
| E-ISR-REASON | error | `#[interrupt]` handler 的调用图访问/修改了静态状态（含 Atomic），但 handler 没带 `#[unsafe(reason = "...")]` 声明并发理由（23 章 ISR-9） |
| E-ISR-TARGET | error | `#[interrupt]` 用在非 x86 目标（aarch64/riscv/thumb/wasm）；ISR 桩/保存集目前是 x86 ABI（23 章 ISR-5、12 §12.3.5-c） |
| E-ISR-BLOCKING | error | `#[interrupt]` handler 的调用图会调到 `#[blocking]` 函数（可能阻塞/睡眠；第 151 轮，23 章 ISR-4） |
| E-ISR-CS | error | `#[interrupt]` handler 的调用图在 ISR 上下文创建 `CriticalSection` 令牌（ISR 内不得嵌套 CS；第 151 轮，23 章 ISR-8） |
| E-ISR-INDIRECT | error | `#[interrupt]` handler 的调用图含经函数指针/`dyn`/闭包的间接调用；ISR-3/4/7/8/9 的静态检查只追直接调用，无法证明它不分配/不阻塞/不建令牌/不碰非原子 static（第 154 轮，23 章 ISR-4/8） |
| E-ISR-EXTERN | error | `#[interrupt]` handler 的调用图调到静态不可分析的外部调用（无函数体 `extern "C"` 声明 / 库函数 `Callee::Lib`）；ISR-3/4/7/9 只分析有函数体的 Man 函数（第 158 轮，23 章 ISR-4） |
| E-CS-EFFECT | error | `CriticalSection` 临界区内（令牌持有期间）分配/释放、可能阻塞的 I/O（`print`/`kprint`）、调到 `#[blocking]` 函数（含经调用链）或未知外部/间接调用（SYN-2；第 156 轮） |
| E-ASM-OPTION | error | `asm!` 的 `options(...)` 里有未知选项 |
| E-ATTR-UNSUPPORTED | error | 属性认得出但还没实现（接受即静默错值） |
| W-UNUSED-VARIABLE | warning | 局部绑定声明了但没被读取（只写不读也算；`_` 抑制） |
| W-DEPRECATED | warning | 调用了标了 `#[deprecated]` 的函数 |
| W-MUST-USE | warning | `#[must_use]` 函数的返回值被 `let _ =` 丢弃 |
| E-FORMAT-TYPE | error | `@{...}` 里的表达式类型不是整数/`str`/`bool` |
| E-FORMAT-NEEDS-FORMAT | error | 把含 `@` 的字面量存进变量；要写 `format(...)` |
| E-FORMAT-MISUSE | error | `Format` 被当普通值用（存/传/返回/拼接） |
| E-DROP-COPY | error | `drop(v)` 的实参类型不需要析构（`Copy`/无堆资源） |
| E-DROP-REF | error | `drop(v)` 的实参不是直接局部变量（v1 不支持临时/字段） |
| E-DROP-CAP | error | `Cap`/`Mmio`/`Volatile` 不能按值 `drop`；用显式撤销/解映射 |
| E-USE-AFTER-MOVE | error | 值被 `drop`/`free` 后继续使用 |
| E-DOUBLE-DROP | error | 同一路径上重复 `drop`/`free` |
| E-MOVE-OUT-OF-REF | error | 从引用/解引用后移出（或释放）owned 值（`*r`、`h.s` 经 `&`/`&mut`、`match *e`、`vec_push(v, r.s)`、`string_free(r.s)` 等）；引用/裸指针/`Box` 解引用不拥有该值，搬走会让所有者与接收方重复析构（Rust E0507；新批 R4） |

## 分层

- `E-LEX-*` / `E-PARSE-*`：L1（词法/语法）
- `E-RESOLVE-*` / `E-LIB-*` / `E-TYPE-*`：L2（名字与类型）
- 后续：`E-BORROW-*`、`E-DOMAIN-*`、`W-*`

## 报错原则

**每条都要说清"怎么改"**，不只是"哪里错了"：

| 码 | help 里要给什么 |
|---|---|
| E-RESOLVE-UNDEFINED | 已知的库清单，或"用 `use 库::名字` 引入" |
| E-LIB-NOT-FOUND | 已知的库清单 |
| E-TYPE-UNKNOWN | 当前支持哪些类型 |
| E-RESOLVE-DUPLICATE | 换个名字 / 开新作用域 |
