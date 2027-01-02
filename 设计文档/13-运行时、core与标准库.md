# 13 运行时、core 与标准库


> **当前口径（D505/D507/D508）**：除 Pure 外全部 MITNC-1.0；Pure/Man-App 私有；路线/门况见 19 与 `status`。**省 token**：非规范/历史/证据已归档（见文末/节内指针），正文只留规范；默认按任务 grep，不整读。
> 性质：规范正文（运行时契约；`core`/`alloc`/`std` 尚不存在，实现现状逐条标注）
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次大改：2026-12-14（对齐事实、去自评、去多真源、标 GAP）

> **本章地位**：回答「Man 程序跑起来时，除了用户代码还有哪些东西必须存在」。
> 上游是 12（代码生成会发出哪些符号）；下游是 14（安装包里带什么）、17（L8–L10 排期）。
>
> **一句话**：`core` 是**语言的运行时契约**（不是库的附属品）——它必须能在没有 OS、没有 I/O、没有分配器的目标上自洽；
> `alloc` 与 `std` 是**可选层**，谁想用谁显式引入。

> **D508 归档**：顶部“章节状态/事实基线/证据”长表（现状摘要，非规范）已移至 [archive/token-slim-2027-01-01/13-运行时、core与标准库.md](../docs/l9.5/archive/token-slim-2027-01-01/13-运行时、core与标准库.md)。规范正文从 §1 开始；当前门况/计数只认 `status/manifest.json`+`HANDOFF.md`。

---

## 13.1 范围与目标

### 13.1.1 本章管什么

| # | 管的内容 | 交付形态 |
|---|---|---|
| 1 | 三层分工：`core`（无 OS/无 I/O/无分配）→ `alloc`（分配器抽象）→ `std`（可选，有 OS） | 分层契约（§13.3.1、§13.4.1） |
| 2 | `#![no_std]` 是**默认能力**而不是补丁：默认不链 `std`，要用得显式声明 | 规则（§13.3.2） |
| 3 | `core` 自包含：`memcpy`/`memset`/`memcmp`、原子、panic handler、abort 的来源 | 符号来源表（§13.4.2） |
| 4 | 内核不链接 libc/CRT 的具体含义与验收 | 规则 + 证据（§13.3.3） |
| 5 | 运行时内建：原子 `Ordering`/`fence`、`Volatile<T>`、`MaybeUninit<T>`、`Cell`/`RefCell`、栈 guard | 语义表（§13.4.3） |
| 6 | 内存管理：RAII/Drop/移动/Copy/Clone、`Box/Vec/String`、`GlobalAlloc`/`Region`、`try_alloc`、`#[no_alloc]` | 契约（§13.3.5） |
| 7 | panic 运行时：`#[panic_handler]`、`panic = abort`、hosted 默认、内核 halt、`PanicInfo` 形状 | 契约（§13.3.6） |
| 8 | 格式化（L5-format A–E）：`Format`、`@`、`fmt::write`、`Write` trait、各 sink 的签名 | 签名表 + sink 图（§13.3.7、§13.4.4） |
| 9 | `str`/`CStr`/`c"..."`、Unicode `char` 与 `u8` 不混用 | 规则（§13.3.8） |
| 10 | L8/L9/L10 的边界契约（集合/字符串、`dyn`/闭包、宏/声明式 UI）：只给契约 | 契约表（§13.4.5） |
| 11 | C ABI 互操作的最小范围：`core::ffi`、`extern "C"`、`repr(C)` | 表（§13.4.6） |
| 12 | 实现落点与现状差距（本仓库**没有** core/std crate） | §13.6、§13.8 |

### 13.1.2 本章不管什么

| 不管的内容 | 归哪章 | 理由 |
|---|---|---|
| `layout_of`/类型规则 | 06 | 本章只用类型（`Format`/`Str`/`Cap`） |
| MIR 指令与验证 | 09 | 分配/原子最终表现为 MIR 指令，但定义在 09 |
| 失败三分类总表 | 11 | 本章只给"运行时失败"的具体落点 |
| 后端如何发出这些符号 | 12 | 本章规定"必须有什么符号"，12 章规定"怎么发" |
| `lanc doctor`/安装包内容 | 14 | 本章只说"装完必须能找到 `MAN_STD`" |
| L8–L10 的实现细节 | 17 | 本章只给契约与不变量 |
| 具体库 API 文档 | 后续章节 | 本章给签名与语义，不给逐个方法 |

### 13.1.3 读者与前置

- **内核/驱动实现者**：§13.3.3（无 libc）、§13.3.6（panic）、§13.3.7（`kprint`/UART sink）。
- **标准库实现者**：§13.3.5（分配）、§13.4.1（分层）、§13.4.5（L8 契约）。
- **评审者**：§13.8 的 ✅/🟡/⬜ 清单就是"当前能不能说支持"的唯一口径。

### 13.1.4 术语

| 术语 | 英文 | 本章含义 |
|---|---|---|
| 自由站立 | freestanding | 无 OS 抽象、无 libc、无 `std` |
| 有宿 | hosted | 有 OS/文件系统/进程模型，可用 `std` |
| 分配效果 | allocation effect | 「这个函数会不会分配」作为可检查的函数属性（`#[no_alloc]`） |
| 汇聚点 | sink | 格式化的输出目的地（字符串/缓冲/标准输出/UART） |
| 全局分配器 | `#[global_allocator]` | hosted 下 `Box`/`Vec` 的默认后端 |
| 区域 | `Region` | 静态预算的内存块，批量分配、整体释放 |

### 13.1.5 成功判据

| # | 判据 | 当前 |
|---|---|---|
| D1 | 内核产物不含 libc/CRT/动态段 | ✅ `freestanding_has_no_dynamic_linking` 等 |
| D2 | `memcpy`/`memset` 在 freestanding 下不是未定义符号 | 🟡 靠"不用 memcpy"实现（整体 load/store），无运行时实现；host 下 `String`/`Vec`/`alloc` 用到时仍会引 `malloc`/`free`/`memcpy`；freestanding 下 `alloc`/`free` 内建与分配 API（`format`/`String`/`Vec`/`HashMap`/`Box::new`）→ 编译期 `E-PLATFORM-NO-ALLOC`（G8-0/G8-5b，2027-01-01）；v1 注入 `#[no_mangle] extern "C" fn malloc/free` 后放行（32 位 QEMU 堆测试） |
| D3 | `#[panic_handler]` 是链接契约，缺了编译期报错 | ✅ `E-NO-PANIC-HANDLER`；✅ handler 不可返回由 MIR 验证器检查（`E-PANIC-HANDLER-RET`，第 133 轮） |
| D4 | `Format` 进类型系统、`@` 可解析、误用有码 | ✅ |
| D5 | `print`/`format`/`kprint` 可用 | 🟡 编译器内建已实现（L5-format B/C/D：`format`/`print`/`format_into`/`kprint`，非 `core`/`std` crate；`fmt::write<W>` 阶段 E 未做） |
| D6 | `str` 有布局、可存可传 | 🟡 `str` = `{ptr,len}` 胖指针（L8b-5）；`String`/`Vec` 为编译器内建（L8b/L8c，OOM 缺陷见 §13.3.5） |
| D7 | 有 `core`/`alloc`/`std` crate | ⬜ **本仓库尚不存在**（只有编译器内建 helper） |
| D8 | 原子/`Volatile`/`MaybeUninit` 可用 | 🟡 `AtomicU8/U16/U32/U64`/`atomic_*`/`fence` + `Volatile<T>`/`Mmio<T>` 已内建（D57/L8b）；`MaybeUninit` ⬜ |
| D9 | `#[no_alloc]` 有效 | ✅ 已实现（MIR 调用图检查，`main.rs:1040-1049`；违规走 `E-UNSUPPORTED`） |
| D10 | C ABI 最小互操作（`core::ffi` + `extern "C"` + `repr(C)`） | 🟡 `repr(C)`/`extern "C"` 基础可用；`core::ffi` 类型、版本化、双向互测未做（22 章 GAP-10） |

---

## 13.2 约束与不变量

### 13.2.1 与十条不变量的关系

| # | 不变量 | 在本章的落点 |
|---|---|---|
| 4 | 无隐藏成本 | 分配只发生在**可见调用**（`Box::new`/`push`/`format`）；`print`/`kprint` 不建中间 `String` |
| 5 | 安全分层 | `core` 的 unsafe 面最小；`Volatile`/`MaybeUninit`/原子把 UB 关进小盒子 |
| 6 | 能力不是布尔 | `Cap<T>` 不进 `core` 的分配 API；`Region` 是能力式分配 |
| 7 | 运行时不是语言 | `core` 无 I/O；`print`/`alloc`/`panic` 可替换；编译器只认 `Format` + `fmt::write` |
| 9 | 静默错值是 P0 | 分配失败必须是可见错误（**当前 OOM 静默：§13.3.5-i，已知缺陷 GAP-17**）；原子序不能"猜"；`str`/`u8` 不混用 |
| 10 | 文档从代码生成 | 本章的符号表必须与 12 章的发射点一一对应 |

### 13.2.2 本章新增约束

| 编号 | 约束（必须） | 违反后果 | 检测 |
|---|---|---|---|
| **C-1** | `core` 不依赖 OS、不依赖 I/O、不依赖分配器；只依赖语言内建与目标 BSP 提供的最小符号 | 内核/嵌入式用不了 | 依赖白名单（§13.4.1） |
| **C-2** | `#![no_std]` 是默认：每个包默认不链 `std`，`std` 必须显式 opt-in | "默认带一堆 OS 假设" | 包描述符校验（⬜） |
| **C-3** | `core` 必须自包含：`memcpy`/`memset`/`memcmp`/原子/panic/abort 不能是"外部未定义符号" | freestanding 链接失败或运行期跳飞 | 符号审计（§13.7） |
| **C-4** | 内核、ISR、实时路径禁止隐式分配；只能 `Region`/固定池 + `try_alloc` | 热路径卡死/OOM 不可控 | `#[no_alloc]` 调用链检查（⬜） |
| **C-5** | 分配失败是**可见错误**，不是"神秘卡死" | 违反不变量 9 | `try_alloc`/`try_reserve` 返回 `Result` |
| **C-6** | `print`/`log`/`kprint` **不得**写死到 `stdout`/`printf`；底层是 `fmt::write` + sink | 内核不能用 | 设计约束 + 后续 codegen 测试 |
| **C-7** | `Format` 只能由含 `@` 的字面量产生，只能传给格式化入口；无布局、不可存/取地址 | 格式串变运行期值 | `E-FORMAT-*`（阶段 A 已实现） |
| **C-8** | `str` **不是** NUL 结尾；`CStr`/`c"..."` 只在 FFI 边界 | 字符串语义与 C 混淆 | 类型系统区分（⬜） |
| **C-9** | `char` 是 Unicode 标量（4 字节），与 `u8`/`u32` **不混用**；字节串用 `[u8]`/`u8` | 编码错误静默发生 | 类型不匹配（✅ 现状：`char`/`u8` 无隐式转换） |
| **C-10** | panic = abort：不展开、不保证 `Drop`；`#[panic_handler]` 是链接契约 | 半展开的资源泄漏/二次 panic | `E-NO-PANIC-HANDLER`（✅） |
| **C-11** | 原子/浮点按目标能力裁剪：没有 CAS/FPU 的目标必须**编译期拒绝**而不是生成错误指令 | 运行期 `#UD`/错值 | `E-TARGET-*`（⬜） |
| **C-12** | 不做 C 源码兼容、不做 C++ ABI、不做 POSIX 二进制兼容 | 范围爆炸 | ⛔ 明确不做 |

### 13.2.3 现状里已经违反/悬空的点

| 位置 | 现象 | 违反 | 严重度 |
|---|---|---|---|
| 整个仓库 | 没有 `core`/`alloc`/`std` crate；没有 `.mans` 运行时库 | C-3 无法成立（只是"还没用到"） | ⬜ 结构性缺口 |
| `lanc/src/main.rs` freestanding | 不链 libc/CRT，但**也没有**运行时；`memcpy` 靠"不发"来避免 | C-3 | 🟡 只是绕开 |
| `l-codegen-llvm/src/emit.rs:135-169` + `l-hir/src/check.rs:1884-1959` | **L8b/L8c 内建**：`alloc`/`free` 直接映射 CRT `malloc`/`free`；`String::from`（`__man_string_from`）malloc 失败返回 `zeroinitializer`；`string_push_str` 增长时 `malloc` **不查 null** | **C-5（分配失败必须可见）**：OOM 会静默得到空 `String`/在 null 上 memcpy → 错值/UB | 🔴 **已知缺陷（GAP-17）**，详见 §13.3.5-f |
| `l-hir/src/resolve.rs` | `no_alloc` **已实现**（MIR 调用图检查）；`global_allocator`/`opaque` 仍在 `UNSUPPORTED_ATTRS` | C-4 已能表达；其余两项无法表达 | 🟡 |
| `l-codegen-llvm/src/emit.rs` | panic 入口叫 `l.panic`，**无参数**；**handler 不可返回**（`E-PANIC-HANDLER-RET`，第 133 轮） | `PanicInfo` 契约（§13.3.6） | ✅ 已实现 |
| `l-types/src/lib.rs` | `str` 已有布局（L8b-5：`{ptr,len}` 胖指针）；`String`/`Vec` 为内建（L8b/L8c） | C-8 字符串语义仍待 `CStr`/`c"..."` | 🟡 |
| `l-codegen-llvm/src/emit.rs`（`emit_string_helpers`） | `Format` 输出入口 **已实现**阶段 B/C/D：`format`/`print`/`format_into`/`kprint` | C-6/C-7 已可执行；`fmt::write<W>`（阶段 E）未做 | 🟡 |
| `l-types`/`l-codegen-llvm` | `Volatile<T>`/`Mmio<T>` 已按**方案 A**（类型包装）落地（D57）：volatile load/store + DCE 不删 | C-5（MMIO 正确性） | 🟡 未进规范/审计 |
| `docs/spec/volatile-v0.5-draft.md` | `volatile { }` 块方案是设计草案（未实现；D57 选了方案 A） | — | ⬜ 不做 |

---

## 13.3 规范正文

### 13.3.1 三层分工与依赖方向

```text
┌──────────────────────────────────────────────────────────────┐
│ std      可选；有 OS：文件/网络/进程/时间/stdout                │
│          依赖：alloc + core + 平台 syscall 层                  │
├──────────────────────────────────────────────────────────────┤
│ alloc    分配器抽象：Allocator / GlobalAlloc / Region          │
│          Box<T> / Vec<T> / String；依赖 core，不依赖 OS         │
├──────────────────────────────────────────────────────────────┤
│ core     无 OS、无 I/O、无分配：标量/指针/数组/Option/Result、   │
│          原子、Volatile、MaybeUninit、Cell/RefCell、            │
│          memcpy/memset/memcmp、panic handler、abort             │
│          依赖：语言内建 + 目标 BSP 的最小符号                    │
└──────────────────────────────────────────────────────────────┘
```

**R-13.3.1-a（必须）依赖只能向下：** `core` 不许 `use alloc`/`use std`；`alloc` 不许 `use std`；`std` 可以两者都用。
违反在包解析阶段报错（⬜ 需要依赖检查，见 §13.6.3）。

**R-13.3.1-b（必须）`core` 的能力白名单：**

| 允许 | 不允许 |
|---|---|
| 标量运算、比较、位运算 | 文件、网络、进程、时间 |
| 指针/引用/数组/元组/struct/enum | `print`/`log`/`stdout` |
| `Option`/`Result`（L8 起） | 堆分配（`Box`/`Vec`/`String`） |
| 原子与 `fence` | 线程/锁（`Mutex` 在 `std`） |
| `memcpy`/`memset`/`memcmp` | `println!` 式宏（v1 无宏） |
| `panic`/`abort`（由 handler 定义） | 任何 libc 符号 |

**R-13.3.1-c（必须）`std` 是**可选**的：** 目标没有 OS 时不允许引入 `std`；`--target *-none` 下 `use std::…` 必须是编译错误（⬜ 待实现，建议 `E-STD-NOT-AVAILABLE`）。

### 13.3.2 `#![no_std]` 是默认能力，不是补丁

**R-13.3.2-a（必须）默认 freestanding。** 一个没有声明的 Man 包只依赖 `core`（以及 BSP 提供的最小符号）。
理由：如果把 `std` 设为默认，内核/嵌入式就得"减掉"它——减不干净（`println!` 式隐式依赖会漏进来）。
只有当包声明 `std` **且** 目标有 OS 时，才链接 `std`。

**R-13.3.2-b（必须）`std` 的引入是显式的、可审计的：** 包描述符（`mans.toml`）里声明依赖，编译产物里能查到 `std` 符号。
⬜ 目前 `mans.toml` 只解析 `edition`/`[workspace]`/`[dependencies]`（L6b `lanc pkg`），没有 std 开关。

**R-13.3.2-c（必须）`core` 的 API 不得因为"方便"而加 OS 假设：** 例如 `core::time` 不存在；`core::io` 不存在；`core` 里不许有 `println`。

### 13.3.3 内核不链接 libc/CRT；`core` 自包含

**R-13.3.3-a（必须）freestanding 产物只允许三类符号：**

```text
1. 用户代码与用户提供的 #[panic_handler]
2. 编译器内建（LLVM intrinsics：llvm.*.with.overflow、llvm.fabs… 由后端展开）
3. BSP/链接脚本提供的符号（__stack_top / __bss_start / __bss_end / _start）
```

禁止：`memcpy`/`memset`/`memcmp`/`memmove`/`printf`/`puts`/`malloc`/`free`/`__libc_start_main`/`__stack_chk_fail`/`_Unwind_*`。

⚠️**实现边界（2026-12-14 校准，必须写进"能不能用"的口径）**：
- `crates/l-codegen-llvm/src/emit.rs` 默认发射 `declare void @llvm.memcpy...`、`declare ptr @malloc(i64)`、`declare void @free(ptr)`（2026-12-14 校准时无条件；B2-R3 起用户自带 `#[no_mangle] extern "C" fn malloc/free` 时省略 `malloc/free` 的 `declare`，32 位 `size_t` ABI 经 `@__man_alloc_bytes` 适配，见 12 章）。
- L8b/L8c 的 `String`/`Vec`/`alloc` 内建会生成引用 `malloc`/`free`/`llvm.memcpy` 的 helper（`__man_string_from`、`__man_string_push_str`、`__man_vec_*`；`emit.rs:141-169`、`1096-1129`、`1306+`）。2026-12-14 时 freestanding 下用 `String`/`Vec`/`alloc` 会落到链接期未定义符号（`ld.lld: undefined symbol: malloc/free/memcpy`）；**2027-01-01 G8-5b 起编译期能力门先拦**，不再等到链接期。
- **2027-01-01 GL-08 G8-0/G8-5b**：`alloc`/`free` 内建与全部分配 API（`format`；`string_from`/`string_push_str`/`string_push_char`/`string_reserve`/`string_try_reserve`/`string_shrink_to_fit`/`string_insert`/`string_replace`/`string_reverse`；`vec_push`/`vec_extend`/`vec_insert`/`vec_reserve`/`vec_try_reserve`/`vec_shrink_to_fit`/`vec_with_capacity`/`vec_try_with_capacity`；`hashmap_insert`/`hashmap_with_capacity`/`hashmap_try_with_capacity`/`hashmap_reserve`/`hashmap_try_reserve`/`hashmap_keys`/`hashmap_values`/`hashmap_entries`/`hashmap_get_or_insert`/`hashmap_shrink_to_fit`；`Box::new`/`box_new`）在 `has_alloc=false` 目标（freestanding/裸机、wasm32、thumbv8m）且**未注入**时 → 编译期 **`E-PLATFORM-NO-ALLOC`**（`l-hir::resolve`；24 章 §4.4-c/§4.7 R-24.7-d；`lanc/tests/platform.rs` 19 tests；UEFI/host 放行）。不分配的内建（`string_new`/`vec_new`/`hashmap_new`/`format_into`/`print`/`kprint`/len/capacity 等）放行；`#[no_alloc]` 调用图检查仍独立有效。**2027-01-01 起 `print` 另受 stdio 门**：`has_stdio=false` 目标（freestanding/wasm32/thumbv8m）`print` → 编译期 `E-PLATFORM-NO-STDIO`（`l-hir::resolve_callee`；不再落到链接期 undefined `stdout`/`fwrite`；host/UEFI 放行；`kprint`/`format_into` 不依赖 stdio）。
- **v1 注入形态（G8-5b）**：顶层定义 `#[no_mangle] extern "C" fn malloc/free`（两者都定义且 `extern "C"`）→ 分配 API 与 `alloc`/`free` 内建放行；32 位 QEMU 堆测试用自备 bump 分配器验证 `String`/`Vec`/`HashMap` 运行期。`#[global_allocator]`/`Region`/`try_alloc`/OOM 策略仍 ⬜。→ GAP-17/GAP-20 仍 OPEN。
- **2027-01-02 GL-11c 进度**：`std::alloc::try_alloc(size: usize, align: usize) -> Option<*mut u8>` / `std::alloc::try_alloc_zeroed(...)`（host std 运行时 v1；`malloc` / `malloc`+IR 显式清零；OOM → `None` 不 panic；`#[no_alloc]`/ISR 视为分配入口；`oom_injection` 3 tests）；`GlobalAlloc`/`#[global_allocator]`、`Region`、`Result<_, AllocError>` 仍 ⬜。2027-01-02 goal 第 15 轮：再落 `std::io::stdin`/`read_some`/`IoError`/`last_error`/`error_message`（v1；`strerror` + UTF-8 校验，失败 → None；`std_runtime` 17 tests）。2027-01-02 goal 第 16 轮：再落 `std::fs::file_size`/`is_dir`/`is_file`（v1 `_stat64`/`stat`；`std_runtime` 18 tests）。2027-01-02 goal 第 17 轮：再落 `std::io::read_line`（v1 fgetc 逐字节读 stdin 到 `\n`/EOF，返回不含换行的 String，EOF 无字节 → None；`std_runtime` 19 tests）。2027-01-02 Round 29：新增 v1 `std::alloc::Region`（`region_new`/`region_alloc`/`region_reset`；绝对地址对齐、bump 不 overcommit、耗尽/非法对齐返回 None、reset 回收复用；`#[no_alloc]`/ISR 允许固定预算 Region；64 位目标含 freestanding、不依赖 OS/分配器）；`GlobalAlloc`/`#[global_allocator]`/`Allocator`/`Pool`/`Result<_, AllocError>` 仍 ⬜。2027-01-02 Round 30：新增 v1 `std::io::ErrorKind`（12 类）与 `std::io::Error {kind, code}`、`std::io::error_from_code(code: IoError) -> Error`（errno→稳定类别）；现有 Option/bool v1 API 签名不变，File RAII/`io::Write` trait/操作 Result 化仍待续。2027-01-02 Round 31：新增 `std::fs::open_result(path, mode) -> Result<File, Error>`；复用四态 OpenMode，失败保留 errno 并分类 NotFound 等；旧 open/create Option API 不变。2027-01-02 Round 32：新增 `std::fs::read_result(path) -> Result<Vec<u8>, Error>`；成功返回原始字节，失败保留 errno 并分类；旧 fs::read Option API 不变。2027-01-02 Round 33：新增 `std::fs::write_result(path, data) -> Result<(), Error>`；Ok 写完全部字节，失败保留 errno 并分类；旧 fs::write bool API 不变。2027-01-02 Round 34：新增 `std::fs::metadata_result(path) -> Result<Metadata, Error>`；Ok 返回 Metadata，缺失路径 Err 保留 errno 并分类；旧 fs::metadata Option API 不变。2027-01-02 Round 35：新增 `std::fs::remove_result(path)` 与 `std::fs::rename_result(from, to)`，返回 `Result<(), Error>`；失败保留 errno 并分类，旧 bool API 不变。2027-01-02 Round 36：新增 `std::fs::copy_result`/`create_dir_result`/`remove_dir_result`，返回 `Result<(), Error>`；复用对应 bool helper，旧 API 不变。2027-01-02 Round 37：新增 `std::fs::read_dir_result`/`append_string_result`，返回 `Result<Vec<String>, Error>`/`Result<(), Error>`；Windows read_dir 失败路径补 GetLastError→errno；旧 API 不变。2027-01-02 Round 38：新增 `std::fs::read_to_string_result`/`write_string_result`，返回 `Result<String, Error>`/`Result<(), Error>`；补齐字符串 helper 按需发射，旧 API 不变。2027-01-02 Round 39：新增 `std::fs::file_size_result` 与 `std::io::error_from_last`；旧 `fs::file_size` Option API 不变。
- **2027-01-02 GL-11c R12 allocator error / Region Result v1**：`std::alloc::AllocError` 升级为无载荷枚举 `OutOfMemory`/`InvalidLayout`；`alloc`/`alloc_zeroed` 的 OOM 返回 `Err(OutOfMemory)`；`realloc` 的 new_size=0 返回 `Err(InvalidLayout)` 且旧块保持有效，malloc 失败仍为 `OutOfMemory`；新增 `std::alloc::region_try_alloc(&mut Region, size: usize, align: usize) -> Result<*mut u8, AllocError>`，成功按绝对地址对齐 bump，预算不足 `OutOfMemory`，align 0/非 2 的幂 `InvalidLayout`，失败不推进 cursor；旧 `region_alloc -> Option<*mut u8>` 保留。证据：`host_std_alloc_region_try_alloc_error_variants`、`oom_injection_alloc_error_variants_are_observable`、`oom_injection` 6/6、既有 alloc/realloc 回归。**未做**：`#[global_allocator]`/`GlobalAlloc`/`Allocator` trait/泛型 `Pool<T,N>`；GAP-17 不关闭。
>
- **2027-01-02 GL-11c R12 `#[global_allocator]` v1**：`#[global_allocator] static A: MyAlloc = MyAlloc(...)` 已接（至多一个、不可变 static、属性无参数；不得用于函数/const/struct/enum）。v1 方法契约：`alloc(&self, size: usize, align: usize) -> *mut u8` + `dealloc(&self, ptr: *mut u8)`；lanc 解析后生成 `#[no_mangle] extern "C" fn malloc/free` 转发 shim（malloc 调 `(*A).alloc(n, 16usize)`，free 调 `(*A).dealloc(p)`），复用既有用户分配器注入路径，使 std::alloc/String/Vec 等内部 malloc/free 全走用户分配器；freestanding 的分配门也因此放行。证据：`host_std_global_allocator_routes_alloc_and_dealloc`、`global_allocator_freestanding_satisfies_alloc_gate`（仅 --check）、`global_allocator_attribute_validation`（7 负例）；回归 oom_injection 6/6、host_std_alloc 6/6、l-hir visibility 13/13。**v1 边界**：无 Layout 类型、无完整 GlobalAlloc/Allocator trait；分配固定 align=16，free/dealloc 无真实尺寸；失败策略/毒化未承诺。GAP-17 不关闭。
>
- **2027-01-02 GL-11c R12 TLS 析构器 v1**：新增 `std::thread::tls_alloc_dtor(dtor: fn(i64)) -> Option<i64>`（host 线程平台）；使用该 API 时所有 TLS 键改为 `{value,dtor}` 单元表示（Windows FLS callback、Linux pthread_key_create callback），线程退出时调用 `dtor(value)` 并释放单元；普通 TLS 键以单元存在性区分值 0。`tls_free` 清当前线程槽后释放单元并删键；其他线程的单元不因显式 free 触发回调。证据：`host_std_thread_tls_destructor_runs_on_thread_exit`、负例 3 例、既有 TLS/线程回归 4/4；Windows 已实跑、Linux 未实跑。GAP-03/GAP-30 不关闭。
>
- **2027-01-02 GL-11c R12 GlobalAlloc Layout 升级**：新增 `std::alloc::Layout { size: usize, align: usize }` 与 `std::alloc::layout_new(size, align) -> Layout`（64 位；v1 纯字段装载不校验）；`#[global_allocator]` 方法契约升级为 `alloc(&self, layout: Layout) -> *mut u8` / `dealloc(&self, ptr: *mut u8, layout: Layout)`。shim 在 malloc 侧分配 16B 头存 `total=size+16` 并返回 raw+16；free 侧回退 16B 读 total，以 `Layout(total,16)` 调 dealloc。证据：`host_std_global_allocator_routes_alloc_and_dealloc` 断言 dealloc 收到 `{size=32, align=16}`、计数与 String::from 路径；freestanding gate/7 负例/oom_injection 6/6/host_std_alloc 6/6 通过。**仍缺**：真正 `GlobalAlloc`/`Allocator` trait 未接，header 有 16B 额外开销、固定 align=16；GAP-17 不关闭。
>
- **2027-01-02 GL-11c R12 `layout_try_new` v1**：新增 `std::alloc::layout_try_new(size, align) -> Result<Layout, AllocError>`——align 0/非 2 的幂或 `size > usize::MAX - (align-1)` → `Err(InvalidLayout)`，否则 `Ok(Layout{size,align})`；不分配、沿用便携 alloc 门；`layout_new` 仍不校验。证据：`host_std_alloc_layout_try_new_validates`（合法、size0/align1、align0、align3、溢出）与 freestanding `--check`；负例套件 arity/type 2 例。**边界**：64 位 host 实跑；32 位 helper 生成未实跑；GAP-17 不关闭。
- **2027-01-02 GL-11c R12 `GlobalAlloc` trait**：`std::alloc::GlobalAlloc` 成为内置 trait；导入时 lanc 注入 `trait GlobalAlloc { unsafe fn alloc(&self, layout: Layout) *mut u8; unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) }`（方法均为 `unsafe fn`；Round 8 起另含默认方法 `unsafe fn alloc_zeroed(&self, layout: Layout) *mut u8` 与 `unsafe fn realloc(&self, ptr: *mut u8, old: Layout, new: Layout) *mut u8`；impl 标记不一致报 `E-TYPE-MISMATCH`）；用户可 `use std::alloc::GlobalAlloc` + `impl GlobalAlloc for MyAlloc`，`#[global_allocator]` shim 静态分派到 trait impl，同时保留结构方法契约。证据：`host_std_global_allocator_routes_alloc_and_dealloc`（`unsafe fn` impl）、`allocator_trait_unsafe_fn_impl_mismatch`（安全 fn impl 被拒）、`unsafe_fn_call_requires_unsafe_context`（安全上下文直接/trait 调用被 `E-UNSAFE-REQUIRED` 拦截）、`function_pointer_unsafe_marker_enforced`（`unsafe fn(...)` 指针类型与间接调用检查）；freestanding gate、属性负例、oom_injection 6/6、host_std_alloc 6/6 保持。**仍缺**：泛型容器接线；GAP-17 不关闭。
>
- **2027-01-02 GL-11c R12 `Allocator` trait**：`std::alloc::Allocator` 为编译器内置 trait；导入时注入 `unsafe fn alloc(&mut self, layout: Layout) Result<*mut u8, AllocError>` 与 `unsafe fn dealloc(&mut self, ptr:*mut u8, layout: Layout)`（方法均为 `unsafe fn`；Round 7 起新增默认方法 `alloc_zeroed`/`realloc`；无关联类型）；泛型 `A: Allocator` 可调用四方法；另注入 `impl Allocator for Region`（`unsafe fn` alloc→region_try_alloc、dealloc 无操作），可直接传 `&mut Region`。证据：`host_std_alloc_allocator_trait_with_region`（`unsafe fn` trait impl + 泛型 alloc_with/dealloc_with；对齐分配/写入读回/预算耗尽 Err(OutOfMemory)；freestanding --check 通过）、`host_std_alloc_allocator_region_impl`（Region 直接作为 A）：对齐分配/写入读回/OutOfMemory/InvalidLayout；mono 已识别 `region_new` 返回 `Region`、`layout_new` 返回 `Layout`、`layout_try_new` 返回 `Result<Layout, AllocError>`，跨泛型调用无需标注（`host_std_alloc_layout_builtin_inference` 经 `id<T>` 验证）。**仍缺**：`Vec<T,A>`/`Box<T,A>` 接线、`Pool<T,N>`、关联类型；GAP-17 不关闭。
>
- **2027-01-02 GL-11c R12 `io::Write` trait v1**：`std::io::Write` 内置 trait 注入 `write(&mut self, data: &[u8]) Result<usize, Error>` / `write_all(&mut self, data: &[u8]) Result<(), Error>` / `write_vectored(&mut self, bufs: &[&[u8]]) Result<usize, Error>` / `flush(&mut self) Result<(), Error>`；注入 `impl Write for File`（write 委托 fs::write_some_result 并从 i64 转 usize；flush 委托 fs::flush_file_result）。证据：`host_std_io_write_trait_file_roundtrip` 通过（泛型 W: Write 写入 hello、flush、close、读回一致）。**内存后端**：另注入 `impl Write for Vec<u8>`（逐字节 `vec_try_push`，失败返回 ENOMEM 类 Error）与 `impl Write for String`（严格 UTF-8，非法输入返回 Err 且原串不变；改用 `str_from_utf8(data) -> Option<&str>` 借用校验后直接 `string_try_push_str`，不再复制输入）。新增 `str_from_utf8(bytes: &[u8]) -> Option<&str>`（不分配、失败 None、`str::from_utf8` 同义）；证据：`str_from_utf8_run_and_freestanding_check`（ASCII/emoji/空串/非法 UTF-8 + freestanding 检查）。新增 `std::io::ok_result() -> Result<(), Error>` 成功值构造器，供自定义 Write 的 flush 使用；Man 源语言直接返回 `Result<(), E>` 成功值仍受既有 codegen 限制。证据：`host_std_io_write_trait_string_and_vec`、`host_std_io_write_trait_file_roundtrip`、负例 ok_result arity/freestanding。**Stdout/Stderr 后端**：v1 中 `Stdout`/`Stderr` 为 `i64` 句柄别名，另注入 `impl Write for i64`（write/flush 委托 fs 助手，`*self` 传句柄）；证据：`host_std_io_write_trait_stdout_and_stderr`。同时修正内建类型 trait 方法符号标签重复（String/i64 曾共用 `anon`）。**write_all**：trait 方法 `write_all` 自 Round 6 起带默认实现（基于 `write` 的逐字节循环；`write` 返回 0 时返回 Err），File/i64 委托 `std::io::write_all_result`，Vec 循环 `vec_try_push`，String 复用 `write` 的 UTF-8 校验；证据：`host_std_io_write_trait_write_all`（Vec/String/File 完整写入与非法 UTF-8 后原串不变）。**别名规范化**：mono 阶段将 `Stdout`/`Stderr`/`Stdin`/`IoError`/`Thread`/`Mutex`/`Condvar`/`EventLoop` 展开为 `i64`、`Path` 展开为 `str`，并识别 `stdout()`/`stderr()`/`stdin()` 返回 i64，`let mut o = stdout()` 无需标注即可经泛型 `W: Write` 推断（证据：`host_std_io_write_trait_stdout_and_stderr` 移除静态类型标注后通过、`host_std_io_bufwriter_over_stdout_inferred` 验证 `BufWriter::new(stdout())`）；**write_vectored**：trait 方法 `write_vectored` 自 Round 6 起带默认实现（逐缓冲调用 `write_all` 并累加长度），顺序完整写入各缓冲区并返回总字节数，出错保留此前已写部分；证据：`host_std_io_write_trait_write_vectored`（Vec/String/File/Stdout 写入 hi!、String 非法 UTF-8 返回 Err）。**边界**：独立句柄类型未做，用户自定义 writer 需自行 `impl Write` 并实现四方法（证据：`host_std_io_write_trait_custom_writer` 自定义 Acc 经泛型 write_vectored 累加 3 字节）；无额外用户态缓冲；Round 6 起 `write_all`/`write_vectored`/`flush` 有默认方法（`write` 仍为唯一必需方法）；GAP-17 不关闭。
>
- **2027-01-02 GL-11c R12 `std::io::BufWriter` v1**：导入 `std::io::BufWriter` 时注入泛型 `BufWriter<W: Write> { inner: W, buf: Vec<u8> }` 与 `new(inner: W)`；另有 `with_capacity(cap, inner)`，cap 为自动 flush 触发阈值（write 后缓冲长度 ≥ cap 即 flush，cap=0 无界），并预分配 cap 字节缓冲、`capacity()` 返回当前容量；实现四方法并实现泛型 `Drop` 自动 flush（忽略错误），另有 `buffered()` 返回待 flush 字节数。write/write_all/write_vectored 追加缓冲，flush 成功后清空、失败保留并返回 Err。证据：`host_std_io_bufwriter_flushes_and_drop_flush`（显式 flush hello + Drop flush world，读回 hello world）、`host_std_io_bufwriter_buffered_count`（buffered 5→0→6）、`host_std_io_bufwriter_capacity_flush`（cap=4 预分配/自动 flush）、`host_std_io_bufwriter_flush_failure_retains_buffer`（flush Err 后 buffered 保留）。**边界**：`new`/cap=0 为无界缓冲，`with_capacity` 的 cap 是自动 flush 触发阈值而非硬上限，预分配失败沿 `vec_with_capacity`；flush 失败保留缓冲；`get_ref`/`get_mut`/`into_inner`（v1 无生命周期不能返回引用），分配失败码 12 且前缀保留；mono 已能从 `BufWriter::new(f)` 推断返回类型并传播给泛型函数调用（无需显式标注）；Drop 错误忽略，flush 失败重试可能重复已部分写入的数据；需要 alloc；GAP-17 不关闭。

- **2027-01-03 GL-11c R12 trait 默认方法 v1（语言/编译器特性）**：trait 内 `fn ... { ... }` 可带默认方法体。v1 仅支持非泛型 trait 的默认方法（泛型 trait 的默认方法暂不支持）；在 AST 单态化前展开：`expand_default_trait_methods` 收集非泛型 trait 中带 body 的方法，向缺少同名方法的 `impl` 注入对应 `FnDecl`，保留方法级类型参数、unsafe 标记、接收者/参数/返回类型；显式 impl 同名方法优先（不注入）；注入方法走既有 impl 方法与 trait 对象 vtable 路径。证据：`trait_default_methods_expanded_into_impls`（默认方法调用必需方法、默认方法调用另一默认方法、带参默认方法、显式 override 优先、泛型 `impl<T> Greet for Wrap<T>`、`&dyn Greet` vtable；缺必需方法仍报 `E-TRAIT-METHOD-MISSING`）；解析器 32 项单测、trait 相关 13 项、coherence 2 项、Write 6/6、alloc 10/10、负例套件 1/1 保持。**边界**：泛型 trait 的默认方法见下条（已补齐）；关联类型/关联常量未做；内置 `GlobalAlloc` 默认方法见 Round 8 条目；`Allocator` 默认方法见 Round 7 条目、`Write` 默认方法见 Round 6 条目；GAP-17 不关闭。

- **2027-01-03 GL-11c R12 泛型 trait 默认方法（Round 5/40）**：在 2027-01-03 R12 非泛型 trait 默认方法基础上补齐泛型 trait 默认方法——mono 在泛型 trait impl 实例化时按 trait 形参→实参替换后注入缺少同名方法的 impl（具体 impl 的 `rewrite_impl` 与泛型 impl 模板的 `instantiate_impls_for` 两路），类型形参进入类型替换 map、const 形参进入 `cur_consts`；显式 override 优先；泛型 impl 模板期“缺方法”检查跳过带默认体的方法，仍要求实现所有无默认方法。证据：`generic_trait_default_methods_instantiate` 1/1（泛型 trait 具体 impl 与 `impl<U> Show<U> for Wrap<U>`、默认方法调用必需方法、默认方法体内 `let x: T`、override、const 泛型 trait `Scale<const K>` 的默认方法体使用 K；泛型 impl 模板缺必需方法仍报 `E-TRAIT-METHOD-MISSING`）；generics 47/47、const_generics 20/20、trait 13/13、coherence 2/2、非泛型默认方法 1/1、Write 6/6、alloc 10/10、负例套件 1/1 保持。**边界**：仅注入无方法级类型参数的默认方法（方法级泛型 trait 默认方法未覆盖）；关联类型/关联常量未做；内置 `GlobalAlloc` 默认方法见 Round 8 条目；`Allocator` 默认方法见 Round 7 条目、`Write` 默认方法见 Round 6 条目；GAP-17 不关闭。

- **2027-01-03 GL-11c R12 `io::Write` 默认方法（Round 6/40）**：`Write` trait 的 `write_all`、`write_vectored`、`flush` 提供默认实现（`write` 仍为唯一必需方法）——`write_all` 基于 `write` 逐字节写入（单字节数组 `as &[u8]`；`write` 返回 0 → Err，避免死循环），`write_vectored` 逐缓冲调用 `write_all` 累加长度，`flush` 默认返回 `ok_result()`；显式 override 优先（File/i64 保留专用写/刷新路径，BufWriter 保留缓冲刷新）；Vec<u8>/String 删除与默认等价的 `write_vectored`/`flush` override 并继承默认。证据：`host_std_io_write_trait_default_methods` 1/1（仅实现 `write` 的 Acc 继承三默认方法并累计 2→5 字节；`write` 返回 0 的 Stuck 在 `write_all` 返回 Err）；`host_std_io_write_trait_` 7/7、`host_std_io_bufwriter_` 回归、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：默认 `write_all` 为逐字节 fallback（内置实现保留高效路径）；仍无 `write_fmt`/`write_all_fmt`；泛型 trait 默认方法边界同前；GAP-17 不关闭。

- **2027-01-03 GL-11c R12 `Allocator` 默认 `alloc_zeroed`/`realloc`（Round 7/40）**：`std::alloc::Allocator` 新增两个 `unsafe fn` 默认方法——`alloc_zeroed(&mut self, layout: Layout) Result<*mut u8, AllocError>` 在 `alloc` 成功后把 `layout.size` 字节清零；`realloc(&mut self, ptr: *mut u8, old: Layout, new: Layout) Result<*mut u8, AllocError>` 先 `alloc(new)`，成功时复制 `min(old.size,new.size)` 字节并 `dealloc(old)`，`alloc(new)` 失败时返回 Err 且不释放/不改动旧块。用户 impl 只需实现 `alloc`/`dealloc` 即可继承；`impl Allocator for Region` 同样继承（Region 为 bump 分配，`dealloc` 无操作）。证据：`host_std_alloc_allocator_zeroed_realloc_defaults` 1/1（只实现 alloc/dealloc 的 MyAlloc 经泛型 `A: Allocator` 调用默认 `alloc_zeroed`/`realloc`：Region reset 后脏内存清零、成功 realloc 复制 8 字节前缀且对齐、realloc 1000 字节 OOM 后旧块数据仍可读；`--check --freestanding` 通过）；`host_std_alloc_` 11/11、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：默认 `realloc` 为通用 alloc+逐字节 copy+dealloc 实现（Region bump 下旧块空间不回收）；零大小 Layout 的 dangling 语义未在本轮专项测试；关联类型未做；`GlobalAlloc` 默认方法见 Round 8 条目；GAP-17 不关闭。

- **2027-01-03 GL-11c R12 `GlobalAlloc` 默认 `alloc_zeroed`/`realloc`（Round 8/40）**：`std::alloc::GlobalAlloc` 新增两个 `unsafe fn` 默认方法——`alloc_zeroed(&self, layout: Layout) *mut u8` 在 `alloc` 返回非空后把 `layout.size` 字节清零（`alloc` 失败返回空指针）；`realloc(&self, ptr: *mut u8, old: Layout, new: Layout) *mut u8` 先 `alloc(new)`，成功时复制 `min(old.size,new.size)` 字节并 `dealloc(old)`，失败返回空指针且不释放/不改动旧块。`alloc`/`dealloc` 仍是必需方法，`impl GlobalAlloc for ...` 只需实现两者即可继承；`#[global_allocator]` shim 仍静态分派 alloc/dealloc。证据：`host_std_global_allocator_default_methods` 1/1（只实现 alloc/dealloc 的 DirtyAlloc 经泛型 `A: GlobalAlloc` 调用默认方法：预填 0xAA 的脏块被 `alloc_zeroed` 清零、成功 `realloc` 复制 8 字节前缀且对齐、1000 字节扩容失败返回空指针且旧块数据保留、`alloc_zeroed(1000)` 返回空指针；`--check --freestanding` 通过）；`host_std_global_allocator` 2/2、`global_allocator_attribute_validation` 1/1、`host_std_alloc_` 11/11、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：默认 `realloc` 为 alloc+逐字节 copy+dealloc（自定义分配器可 override 更高效实现）；零大小 Layout 语义未专项测试；泛型容器/Pool、关联类型未做；GAP-17 不关闭。

- **2027-01-03 GL-11c R13 `std::cell::{Cell, RefCell}` 内部可变性 v1（Round 9/40）**：导入 `std::cell::{Cell, RefCell}` 时 lanc 注入泛型定义（`Cell<T>`、`RefCell<T>`、`Ref<T>`、`RefMut<T>`）；`Cell<T: Copy>` 提供 `new`/`get`/`set`/`replace`（`&self` 内部可变）；`RefCell<T>` 用 `borrow: i64` 计数与 guard Drop 归还实现运行期借用检查，`borrow`/`borrow_mut` 冲突返回 `None`；guard 通过 `with::<U>`/`with_mut::<U>` 回调访问值（v1 无生命周期，不返回引用）。静态契约：`Cell`/`RefCell` 恒 `!Sync`、Send 随 T、非 Copy；`static Cell` 报 `E-STATIC-NOT-SYNC`。证据：`std_cell_and_refcell_interior_mutability` 1/1（Cell get/set/replace、RefCell 双共享/独占冲突、guard Drop、with 回调读写、static 负例、freestanding `--check` 通过）；`l-types` `send_sync` 12/12、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：guard 不能返回 `&T`/`&mut T`（无生命周期，仅回调）；`Cell<T>` 仅 `T: Copy` 提供方法；当前经 `std::cell` 导入、无独立 core crate 路径；其他 R13 静态契约（RACE/HB/SMP）未做；GAP-17/GAP-03 不关闭。**（Round 10 安全修正：上述 `Ref`/`RefMut` guard 因悬垂风险已移除，改为 `borrow`/`borrow_mut` 作用域回调）**

- **2027-01-03 GL-11c R13 `RefCell` 安全修正：guard → 作用域回调（Round 10/40）**：Round 9 的 `Ref<T>`/`RefMut<T>` guard 在无生命周期 v1 中保存指向 `RefCell` 内部的裸指针；若 guard 存活期间移动/析构 `RefCell`，Drop 会写悬垂内存。Round 10 移除 `Ref`/`RefMut` 类型与 guard API，改为 `RefCell::borrow<U>(f: fn(&T, &RefCell<T>) -> U) Option<U>` / `borrow_mut<U>(f: fn(&mut T, &RefCell<T>) -> U) Option<U>`：借用计数在回调前递增/置独占、回调返回后恢复（冲突返回 None）；不暴露任何可逃逸的 guard/引用，修复该悬垂风险。`Cell` 保持原 API（无逃逸指针）；静态契约（!Sync、Send 随 T、非 Copy、static 检查）不变。证据：`std_cell_and_refcell_interior_mutability` 1/1（共享/嵌套共享、共享时拒独占、独占时拒共享、回调后计数归零、值更新 10→11、static 负例、freestanding `--check` 通过）；`l-types` send_sync 12/12、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：回调 API 不能把借用带出回调（这是安全设计而非缺陷）；`Cell` 仍只对 `T: Copy` 提供方法；RACE/HB/SMP 等其他 R13 项未做；GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `ManuallyDrop<T>`/`mem::forget` 显式泄漏 v1（Round 11/40）**：导入 `std::mem::{ManuallyDrop, forget}` 时 lanc 注入泛型 `ManuallyDrop<T>`（`new`、`ManuallyDrop::into_inner(m)`）与 `unsafe fn forget<T>`；l-types 将 `ManuallyDrop$...` 特判为 `needs_drop=false`（不析构内部 T），`into_inner` 取回后可正常析构，`forget` 在 unsafe 下包装丢弃实现显式泄漏；Send/Sync/Copy 仍跟随 T。证据：`std_mem_manually_drop_and_forget` 1/1（Drop 计数基线 1→包装不增→into_inner 增至 2→forget 不增；freestanding `--check`；安全上下文 forget 报 E-UNSAFE-REQUIRED）；`l-types` send_sync 13/13；负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：取回必须用 `ManuallyDrop::into_inner`；`forget` 需 unsafe；RACE/HB/SMP 等其他 R13 项未做；GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `AtomicU8`/`AtomicU16` 宽度扩展（Round 12/40）**：新增 8/16 位原子类型内建（parser `AtomicU8`/`AtomicU16` → `Type::Atomic {bits}`，l-types 增加 `u16()`），原子内建函数扩展为 `atomic_load/store/fetch_add/xchg/cmpxchg_u8/u16/u32/u64`；checker 按 bits 选用 u8/u16/u32/u64 值类型，codegen 复用既有按位宽生成（load/store/atomicrmw/cmpxchg）。证据：`atomic_u8_u16_operations_run` 1/1（AtomicU8/AtomicU16 的 store/load/fetch_add/xchg/cmpxchg 端到端，验证 7→12→11 与 300→500→401）；`l-types` send_sync 13/13（新增 atomic(8)/(16)）；`atomics` 其余 6 项回归、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：仍不支持 `AtomicUsize`/`AtomicPtr`、`Atomic<T, Ordering>` 泛型；原子序仍用 u32 常量；RACE/HB/SMP 等其他 R13 项未做；GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `std::sync::Ordering` 枚举（Round 13/40）**：`use std::sync::Ordering` 时 lanc 注入 `enum Ordering { Relaxed, Acquire, Release, AcqRel, SeqCst }`；原子内建 `atomic_load/store/fetch_add/xchg/cmpxchg` 与 `fence` 的 order 参数同时接受 u32 编译期字面量（既有）和 Ordering 变体（映射为 0..4，load/store/RMW 允许集校验不变）；checker 新增 `ordering_variant_value` 识别枚举变体类型，MIR lowering 读取 Variant 序号生成既有 `AtomicLoad/Store/Rmw/Cmpxchg` 与 `Fence` order。证据：`atomic_ordering_enum_operations_run` 1/1（Ordering::Release/Acquire/AcqRel/SeqCst/Relaxed 的 store/load/fetch_add/xchg/cmpxchg/fence 端到端；`atomic_load(A, Ordering::Release)` 被拒并报 load 允许集）、`atomics` 8/8、`l-types` send_sync 13/13、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：`Ordering` 经 `std::sync::Ordering` 导入（无独立 core crate 路径）；仍是 5 种枚举 + 兼容 u32 常量；`AtomicUsize`/`AtomicPtr`/`Atomic<T, Ordering>` 泛型未做；RACE/HB/SMP 等其他 R13 项未做；GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `AtomicUsize`（Round 14/40）**：新增 `AtomicUsize` 类型（parser Named → resolve 映射为 `TypeTable::atomic(target.pointer_bits)`，mono 已知类型登记）；新增 `atomic_load/store/fetch_add/xchg/cmpxchg_usize` 内建（bits=0 sentinel），checker 将 sentinel 解析为目标指针位宽的原子类型、值类型为 `usize`，lowering 按目标位宽做对齐检查；host 64 位下与同宽 `AtomicU64` 共享类型身份（类型层同宽整数别名）。证据：`atomic_usize_operations_run` 1/1（store/load/fetch_add/xchg/cmpxchg 端到端，值类型 usize）；`atomics` 9/9、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**边界**：`AtomicPtr<T>`、`Atomic<T, Ordering>` 泛型未做；`AtomicUsize` 与同宽 `AtomicU*` 在类型层同一（按目标位宽别名）；RACE/HB/SMP 等其他 R13 项未做；GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `MaybeUninit<T>` / `zeroed()` v1（Round 16/40）**：`use std::mem::MaybeUninit` 注入泛型 `MaybeUninit<T>`（`new`/`uninit`/unsafe `assume_init(self)`；内部值不运行 Drop，l-types `is_maybe_uninit`）；新增 unsafe 内建 `zeroed() -> T`（期望类型推断，`Rvalue::MakeHidden{None}` 发 `zeroinitializer`，仅可零化类型；`use std::mem::zeroed` 别名，freestanding 导入门放行）。证据：`std_mem_maybe_uninit_zeroable_and_assume_init` 1/1（含 freestanding `--check`、安全上下文/类型混淆/非可零化负例）、`l-types` `maybe_uninit_suppresses_inner_drop`、`send_sync` 14/14、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：v1 `uninit()` 用全零位模式，无 `as_mut_ptr`/就地写（逐字节写待裸指针/transmute）；`unsafe {}` 仅语句位置，`assume_init` 需在 unsafe 块内赋值或安全函数内 `unsafe { return ... }`；枚举/引用/所有权类型不能 `uninit()`；R-13.3.4-h 尚未完整；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `AtomicPtr<T>` 指针原子 v1（Round 17/40）**：`AtomicPtr<T>` 映射到目标指针位宽的原子存储（类型层与同宽 `AtomicU*`/`AtomicUsize` 同一）；新增 `atomic_load_ptr`/`atomic_store_ptr`/`atomic_xchg_ptr`/`atomic_cmpxchg_ptr`，值/返回类型为 `*mut T`，load 的 `T` 由期望类型推断、store/xchg/cmpxchg 的 `T` 由指针实参推断（cmpxchg 两个指针必须同一 `*mut T`）；内存序同样接受 u32 常量与 `Ordering` 变体；`static mut AP: AtomicPtr<T> = 0` 空指针初始化。证据：`atomic_ptr_operations_run` 1/1（Ordering::Release/Acquire/AcqRel/SeqCst/Relaxed 的 store/load/xchg/cmpxchg 与旧值返回）、`atomic_ptr_type_checks` 1/1（缺类型上下文 `E-INFER-AMBIGUOUS`、结果非 `*mut T`/`*const T`、store 非指针、原子对象宽度不符 `E-TYPE-MISMATCH`）、`atomics` 11/11、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：`T` 不进入原子类型身份（`AtomicPtr<i64>` 与 `AtomicPtr<u8>` 同一类型；跨调用不追踪 T，仅每次指针操作调用点校验）；无指针 `fetch_add`/算术；无运行时指针有效性/来源追踪；`*const T` 不作为值/返回类型；RACE/HB/SMP 等其他 R13 项与 R12 余项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `MaybeUninit<T>` 就地写入扩展（Round 18/40）**：`MaybeUninit<T>` 新增 `write(&mut self, value: T)`（安全；以 `mem_replace` 取回旧值并包进不析构的 `MaybeUninit` 泄漏，覆盖不析构旧值，与 Rust `MaybeUninit::write` 一致）、`as_mut_ptr(&mut self) -> *mut T`、`as_ptr(&self) -> *const T`（安全取内部指针；解引用/写入仍须 unsafe 且由调用者保证已初始化/别名规则）。证据：`std_mem_maybe_uninit_write_and_pointers` 1/1（uninit 数组 write 1..4→assume_init、as_mut_ptr 裸指针写 [5;4]、as_ptr 读 42、Drop 计数两次 write 不析构旧值、最终 assume_init 后 1 次析构、freestanding `--check` 通过）、`std_mem_maybe_uninit_zeroable_and_assume_init` 回归、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**Round 18 更正 Round 16**：移除 `zeroed` 可零化类型限制（mono 会实例化 impl 未调用的 `uninit`，否则 `MaybeUninit<String>::new` 失败）；`uninit()` 对任意 `T` 可用（仍零化存储；零位非法 T 须先 `write`/覆盖），并新增 `MaybeUninit<String>` host 正例。**边界**：`write` 不析构旧值且无 `assume_init_drop`（覆盖已初始化值会泄漏旧值）；`uninit()` 仍零化存储；真正未初始化字节/引用访问/`as_mut_ptr` 别名安全仍待；R-13.3.4-h 尚未完整；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `Rc<T>` 单线程引用计数 v1（Round 19/40）**：`use std::rc::Rc` 注入 `Rc<T>`/内部 `RcBox<T>`（`strong: usize` + `value: MaybeUninit<T>`），按需自动注入 MaybeUninit；堆块用 `alloc(size_of::<RcBox<T>>(), align_of::<RcBox<T>>())` 分配、裸指针持有；计数经 `*mut AtomicUsize` 用 `atomic_fetch_add_usize`/`atomic_load_usize`；API `Rc::new`、`clone`、`strong_count`、`with`（回调读 `&T`）；最后一个引用 drop 时 `assume_init_drop` + `free`；`MaybeUninit::assume_init_drop` 新增（mem_replace 取回旧值自然 drop，无析构类型 no-op）。`alloc`/`alloc_zeroed` 对齐参数新增接受 `align_of::<T>()` 编译期求值。证据：`std_rc_reference_counting_v1` 1/1（clone 计数 2→1、drop 递减、T 恰好析构 1 次、`with` 读值、Rc<i64>/Rc<String>、`Rc<&i64>` 报 E-BORROW-ESCAPE、freestanding Rc::new 报 E-PLATFORM-NO-ALLOC）、`l-types` `rc_with_raw_pointer_is_not_send_sync`、`send_sync` 15/15、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：仅 Rc（Arc/Weak/into_raw/from_raw 未做）；仅 64 位导入（计数常量按 64 位）；需要分配器；循环引用泄漏（逻辑泄漏非 UB）；`Rc<T>` 非 Send/非 Sync；`with` 回调不可带走 `&T`；无 try_new；`align_of::<RcBox<T>>` ≤16；mono 对 owned 泛型参数传给带 `&mut self` 方法参数有既有 E-DOUBLE-DROP 误报，`Rc::new` 用 `mem_replace` 内联写槽位规避；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `Arc<T>` 跨线程引用计数 v1（Round 20/40）**：`use std::sync::Arc` 注入 `Arc<T>`/`ArcBox<T>`（与 Rc 同构，独立 ArcBox；`new`/`clone`/`strong_count`/`with`，AtomicUsize 计数，末引用 `assume_init_drop` + `free`）；l-types 新增 `arc_inner` 从 ptr→ArcBox→MaybeUninit 取 T，特判 `Arc<T>` Send/Sync ⇔ T: Send + Sync（Rc 仍 !Send/!Sync）；导入门 64 位+分配器（freestanding 无分配器 `Arc::new` 报 E-PLATFORM-NO-ALLOC）；Arc<&T> 报 E-BORROW-ESCAPE。证据：`std_arc_reference_counting_v1` 1/1（clone 2→1、drop 递减、T 恰析构 1 次、with、Arc<i64>/Arc<String>、借用逃逸/无分配器负例）、`arc_send_sync_follows_inner`（Arc<i64>/Arc<String> 双 Send+Sync；Arc<raw>/Arc<Cell<i64>> 双否）、`send_sync` 16/16、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：仅 Arc（Weak/into_raw/from_raw/ptr_eq/downgrade 未做）；仅 64 位+分配器；循环泄漏；Arc<&T> 借用逃逸拒绝；`with` 回调不可带走 &T；无 try_new；ArcBox/Arc 对齐 ≤16；Rc/Arc 共享同一实现但各自独立类型（l-types 只特判 Arc）；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R13 `RcWeak<T>`/`ArcWeak<T>` 弱引用 v1（Round 21/40）**：`use std::rc::RcWeak`/`std::sync::ArcWeak` 注入弱引用（显式名；RcBox/ArcBox 布局改为 `{strong,weak,value:MaybeUninit<T>}`，weak 含强引用持有的隐式弱计数）；`Rc::downgrade`/`Arc::downgrade`、`RcWeak::upgrade`/`ArcWeak::upgrade`（`atomic_cmpxchg_usize` CAS 循环；strong==0 → None）、`strong_count`/`weak_count`（strong>0 时 weak-1，strong==0 时 weak）；末强引用 `assume_init_drop`+释放隐式弱计数、末弱引用 `free`；l-types `arc_inner` 延伸至 ArcWeak（Send/Sync ⇔ T: Send+Sync），RcWeak 保持 !Send/!Sync。证据：`std_weak_upgrade_and_counts_v1` 1/1（downgrade/upgrade/计数、双 Weak、Rc/Arc 各末强引用析构 T 一次、末弱引用后 upgrade None）、`arc_weak_send_sync_follows_inner`、`send_sync` 17/17、Rc/Arc 回归 1/1、cargo check/fmt/doc_budget failures=0。**边界**：显式名 `RcWeak`/`ArcWeak`（裸 `Weak` 名待模块命名空间）；仅 64 位+分配器；无 `ptr_eq`/`into_raw`/`from_raw`/`try_new`；循环泄漏（Weak 可断环）；`weak_count` 跨线程近似；`with` 回调不可带走 &T；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 hosted 默认 panic handler（Round 22/40）**：hosted（`PlatformSpec.has_os`）无用户 `#[panic_handler]` 时，lanc 跳过 `E-NO-PANIC-HANDLER`，codegen 新增 `CodegenOptions.hosted_default_panic` 并在无 handler 时定义 `@l.panic() noreturn { call void @abort(); unreachable }`（有用户 `abort` 符号时不重复 declare）；freestanding/无 OS 目标仍编译期报 `E-NO-PANIC-HANDLER`。证据：`hosted_default_panic_handler_aborts` 1/1（无 handler 的无 panic host 程序 exit 0；运行时除零 panic 非 0 abort；`--emit-ir` 含 `define void @l.panic()`/`call void @abort()`/`unreachable`；hosted `--check` 通过；freestanding `--check` 报 E-NO-PANIC-HANDLER）；cargo check/fmt/doc_budget failures=0。**边界**：hosted 默认 handler 仅调用 CRT abort（不做 stderr 打印/PanicInfo；13 章 R-13.3.6-d PanicInfo 形状仍开放）；freestanding 仍需用户 handler；其他 R13/R12 项未做；GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 trait 签名 `Self` v1（Round 23/40）**：trait 声明先登记 `HirTrait` 占位与 `trait_ids`/`types.set_trait_name`，将 `Self` 映射为 `TraitObject{idx}` 占位再降级签名；移除 S3 "trait 签名里 Self 未实现" 拒绝；`impl Trait for Ty` 校验时 `subst_self_in_type` 递归替换为 `self_ty`（支持 &/&mut/*mut/*const/[T;N]/[T]/元组/Vec/Box/HashMap/UserPtr/UserSlice/Volatile/Mmio/Shared/SpinLock/Once/SpinGuard/Cap/函数指针/闭包/dyn Fn 内的 Self；Option/Result/用户泛型实例内的 Self 暂不替换）；dyn 对象安全检测新增 Self 签名（`ty_mentions_trait_object`），报 `E-DYN-NOT-OBJECT-SAFE` 并区分"签名含 Self"；`trait_ty_has_self` 旧拒绝函数删除。证据：`trait_self_signatures_and_dyn_rejection`（`fn dup(&self) Self`、`fn same(&self, other: &Self) bool`、默认方法内 Self、泛型 `T: Dup` 调用；dyn 负例）、`generics` 48/48 全套回归、cargo check/fmt/doc_budget failures=0。**边界**：Self 仅支持上述结构位置（Option/Result/用户泛型参数内的 Self 不替换；泛型 trait 的 Self 语义未单独验证）；含 Self 的 trait 不能做 dyn（符合对象安全）；关联类型/关联常量仍未做；其他 R12/R13 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 `Clone` 显式深拷贝 v1（Round 24/40）**：`use std::clone::Clone`（host）导入时注入 `trait Clone { fn clone(&self) Self }` 与具体 impl——标量 i8/i16/i32/i64/u8/u16/u32/u64/f32/f64/bool/char（`isize`/`usize` 由同宽整数 impl 覆盖）、`String`（`string_new`+`string_push_str`）、`Vec<i64>`/`Vec<u8>`/`Vec<String>`（`vec_with_capacity`+逐元素 `&self[i]` 后 `.clone()`+`vec_push`）；`impl_ty_label` 泛型实参进符号名（`Vec_1`→`Vec_i64`/`Vec_String`，修同 trait 具体 impl 重复符号）。证据：`std_clone_trait_v1` 1/1（标量/usize/String 深拷贝独立性、Vec<i64>/Vec<String>/Vec<u8> 克隆独立；freestanding 导入 E-PLATFORM-STD-UNAVAILABLE；未导入 .clone() E-METHOD-NOT-FOUND）、`host_std_io_write_trait_string_and_vec` 与 `host_std_io_write_trait_file_roundtrip` 回归、cargo check/fmt/doc_budget failures=0。**边界**：`std::clone::Clone` 仅 host 导入；泛型 `impl<T: Clone> Clone for Vec<T>` 受 mono 不实例化内置泛型 self 的泛型 trait impl 限制未做，当前 Vec Clone 仅 i64/u8/String 具体实例；Option/Result/Box/HashMap 等 Clone 未做；无 derive；Clone 仅方法 trait（无 Copy 自动派生）；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 内置泛型 trait impl 实例化（Round 25/40）**：mono 此前只为用户泛型 struct/enum 实例化泛型 trait impl；本轮 `instantiate_impls_for` 支持内置泛型 type base（Vec/Box/Option/Result/HashMap/UserPtr/UserSlice/Volatile/Mmio/Shared/SpinLock/Once/AtomicPtr），`fix_type` 在遇到内置泛型 `Type::Generic` 时触发；生成 impl 的 `self_ty` 保持 `Type::Generic`（非用户实例 Named）；新增 `instantiated_builtin_impls: HashSet<(模板地址, 基名$实参)>` 去重；`current_self_ty` 对内置泛型用 Generic。lanc Clone 注入由三个具体 Vec impl 改为泛型 `impl<T: Clone> Clone for Vec<T>`（Round 24 的 impl_ty_label 已把泛型实参纳入符号名，避免 Vec<i64>/Vec<String> 同名冲突）。证据：`std_clone_trait_v1` 扩展（Vec<PairC: Clone> 自定义元素、嵌套 Vec<Vec<i64>>、Vec<i64>/Vec<String>/Vec<u8> 深拷贝独立）、`generics` 48/48、cargo check/fmt/doc_budget failures=0。**边界**：内置泛型 trait impl 仅在类型经 fix_type 出现时触发（无显式/可推断类型位置的调用仍可能不可见）；Clone 仍仅 host 导入，Option/Result/Box/HashMap 的 Clone/derive 未做；trait 自身约束语义未扩展；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 `Clone` 扩展 Box（Round 26/40）**：`use std::clone::Clone` 注入新增 `impl<T: Clone> Clone for Box<T>`（`let r: &T = &**self` 经 Box 两层解引用取 `&T`，`r.clone()` 后 `box_new` 重新装盒；深拷贝独立）。尝试 Option/Result 泛型 Clone：`match self`（`&Option<T>`/`&Result<T,E>`）的 owned 载荷绑定（如 `Option::Some(v)` 的 `v: T`）在当前"引用 match owned 载荷绑定未支持"规则下被拒（`E-UNSUPPORTED`），故未注入；等引用模式绑定能力后再做。证据：`std_clone_trait_v1` 扩展（`Box<String>` clone + box_take 长度校验；Vec/PairC/嵌套仍通过）、cargo check/fmt/doc_budget failures=0。**边界**：Box<T> Clone 依赖 `box_new` 的 owned T 约束（T 非 owned 时实例化报错）；Option/Result Clone 未做；HashMap Clone/derive 未做；Clone 仅 host 导入；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 引用 scrutinee 的 owned 载荷绑定为 `&T` + Option/Result Clone（Round 27/40）**：`match &o { Option::Some(v) => ... }` 中 owned 载荷绑定改为 `&T`（checker 新增 `ref_shared` 跟踪所有引用层均为共享 `&`；含 `&mut` 层仍 `E-UNSUPPORTED`）；MIR 新增 `Rvalue::EnumPayloadRef`（取枚举 payload 字段地址、不 load、不移动），lower 把绑定局部类型设为 `&T`，dce/verify/print/codegen/borrow/move_check 补齐读 place / 共享借用语义（绑定存活期间写被借根报 `E-BORROW-CONFLICT`）。解锁 `impl<T: Clone> Clone for Option<T>` 与 `impl<T: Clone, E: Clone> Clone for Result<T,E>`（`match self` 的 `Some(v)`/`Ok(v)`/`Err(e)` 绑定 `&T`/`&E` 后 `v.clone()`）。证据：`std_clone_trait_v1` 扩展（`match &Option<String>` 绑定 `&String`、`Option<String>`/`Result<i64,String>` 深拷贝）；`checks` 新增 `match_ref_shared_owned_bind_as_ref`（`&o`/`&&o` 绑定 `&T`、不消费原 enum、借用冲突负例）并更新 `match_ref_scrutinee_unit_and_scalar`（`&mut` 层仍拒）；`checks` match_ref 3/3、borrow_soundness 179/179、enum_drop 3/3、generics 48/48、ref_container_borrow 2/2、move_borrow 3/3、std_clone_trait_v1 1/1。**边界**：仅全共享引用层（`&`/`&&`）；`&mut` 层 owned 绑定仍拒；Option/Result Clone 仅 host 导入且仍显式 `.clone()`；HashMap Clone/derive 未做；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 `Clone` 扩展 HashMap（Round 28/40）**：`use std::clone::Clone` 注入新增 `impl Clone for HashMap<i64, i64>`——`let mut out: HashMap<i64, i64> = hashmap_new()`，`for (k, v) in self` 快照迭代（不消费、不借用原表），逐项 `hashmap_insert(out, k, v)` 重建新表，深拷贝独立。证据：`std_clone_trait_v1` 扩展（克隆 `HashMap<i64,i64>` 后向副本插入/查值，验证副本 3 项而原表仍 2 项且键值正确）；`hashmap` 5/5、`hashmap_for_each` 4/4、`checks` hashmap_entries 1/1、generics 48/48、负例套件 1/1；cargo check/fmt 通过。**边界**：HashMap v1 仅 `HashMap<i64,i64>`（其他键/值类型未支持），故 Clone 为具体 impl 而非泛型；Clone 仅 host 导入且仍显式 `.clone()`；derive 未做；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 `Clone` 扩展 Rc/Arc/Weak（Round 29/40）**：仅当同时导入 `std::clone::Clone` 与 `std::rc::Rc`/`std::sync::Arc`（含 RcWeak/ArcWeak 触发）时，Clone 注入追加 `impl<T> Clone for Rc<T>`/`Arc<T>`（调用固有 `self.clone()`，强计数 +1）与 `impl<T> Clone for RcWeak<T>`/`ArcWeak<T>`（`atomic_fetch_add_usize` 弱计数 +1）；不要求 `T: Clone`，是共享句柄克隆（与 Rust 一致）而非深拷贝。证据：`std_clone_trait_v1` 扩展（`dup<T: Clone>(x: T)` 验证 `Rc<String>`/`Arc<String>`/`Rc<NoCloneC>`/`Arc<NoCloneC>` 满足 `Clone` 约束；克隆后 `strong_count` 1→2；Weak clone 后 `weak_count` 2 且 `strong_count`/upgrade 仍工作）；`std_rc_reference_counting_v1`、`std_arc_reference_counting_v1`、`std_weak_upgrade_and_counts_v1` 各 1/1、generics 48/48、负例套件 1/1；cargo check/fmt 通过。**边界**：Rc/Arc/Weak 的 Clone 是引用计数共享句柄（非深拷贝）；仅 host、仅同时导入 Clone 与 Rc/Arc 时注入；循环泄漏、`try_new`/`ptr_eq`/`into_raw`/`from_raw` 未做等既有边界不变；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12/R13 Rc/Arc `try_new`/`ptr_eq` + `try_alloc` align_of（Round 30/40）**：`Rc<T>`/`Arc<T>` 新增 `ptr_eq(&other) -> bool`（比较堆块指针）与 `try_new(value) -> Option<Rc<T>>`/`Option<Arc<T>>`——经 `std::alloc::try_alloc(size_of::<..>(), align_of::<..>())` 分配，OOM 返回 `None`（不 deref null；成功时等价 `new`，失败时 `value` 正常析构）；`std::alloc::try_alloc`/`try_alloc_zeroed` 与 `std::alloc::alloc`/`alloc_zeroed` 的对齐参数接受编译期 `align_of::<T>()`（与 `alloc` 内建一致；此前仅整数字面量）。证据：`oom_injection_rc_arc_try_new_returns_none`（注入 OOM 时 Rc/Arc try_new 均 None，恢复后 Some、计数与 ptr_eq 正确；oom_injection 7/7）；`std_clone_trait_v1` 扩展（Rc/Arc ptr_eq 同句柄/不同句柄）；`std_rc_reference_counting_v1`、`std_arc_reference_counting_v1`、`std_weak_upgrade_and_counts_v1`、`host_std_alloc_try_alloc`、`host_std_alloc_result_api` 各 1/1；generics 48/48、负例 1/1；cargo check/fmt 通过。**边界**：`into_raw`/`from_raw` 仍未做；`try_new` 仅 64 位+分配器、对齐 ≤16；`Rc::new` 等不可恢复 OOM 仍 panic/abort；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12/R13 Rc/Arc `into_raw`/`from_raw` + unsafe 关联函数调用检查（Round 31/40）**：`Rc<T>`/`Arc<T>` 新增 `into_raw(self) -> *mut RcBox<T>`/`*mut ArcBox<T>`（Man v1 往返令牌；先强计数 +1、`self` 正常析构，净计数不变）与 `unsafe fn from_raw(ptr) -> Rc<T>`/`Arc<T>`（`Rc::<T>::from_raw(p)`，须 unsafe 上下文）；修复 `HirAssocFn` 未记录 `is_unsafe` 的静态契约缺口——无接收者 `unsafe fn` 关联函数（普通/泛型/注入 Rc/Arc）在安全上下文调用现在报 `E-UNSAFE-REQUIRED`，包进 `unsafe { ... }` 后放行。证据：`std_rc_arc_into_raw_from_raw_v1`（Rc/Arc 往返后 strong_count=1、值可读、再 clone 计数 2；安全上下文 `Rc::<i64>::from_raw` 负例 E-UNSAFE-REQUIRED）；`checks` 新增 `unsafe_assoc_fn_requires_unsafe_context`（普通与泛型正负例）；完整 `std_runtime` 93/93、generics 48/48、oom_injection 7/7；cargo check/fmt 通过。**边界**：`into_raw`/`from_raw` 为 Man 专用 `*mut RcBox<T>`/`*mut ArcBox<T>` 令牌（非 Rust `*const T` 形式）；无接收者 unsafe 关联函数调用检查覆盖普通/泛型关联函数，trait 关联函数仍无接收者支持；`Rc::new` 等不可恢复 OOM 仍 panic/abort；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12 内置 `#[derive(Clone)]`（Round 32/40）**：lanc 新增 mono 前预 pass `expand_derive_clone`——对带 `#[derive(Clone)]` 的命名/元组 struct、enum 与泛型 struct/enum 生成 `impl<T: Clone> Clone for Name<T> { fn clone(&self) Name<T> { ... } }` 并移除该 derive 的 Clone 参数（其他 derive 参数/名字仍由既有 `E-ATTR-UNSUPPORTED` 拒绝）；`has_derive_clone` 触发 Clone trait/impls 注入（无需显式 `use std::clone::Clone`）；struct 逐字段构造、enum 用 `match self` 分支（泛型用 `Name::<T>::Variant`/`GenericVariant`），标量/数组/引用等语法可复制字段直接复制（避免缺 Clone 的数组/元组），String/Vec/Box/泛型 T 等走 `.clone()`；字段无 Clone impl 时报 `E-METHOD-NOT-FOUND`。证据：`std_derive_clone_struct_enum_generic_v1`（命名 struct 深拷贝独立、元组 struct、数组字段、枚举三变体、`G<String>`、`GE<String>`；负例 `derive(Clone, Debug)` 仍 E-ATTR-UNSUPPORTED、非 Clone 字段 E-METHOD-NOT-FOUND）；完整 `std_runtime` 94/94、generics 48/48、oom_injection 7/7；cargo check/fmt 通过。**边界**：v1 仅 `#[derive(Clone)]`（其他 derive 名字/参数、derive(Copy/Debug/...) 未做）；仅 host（Clone trait 注入仅 host）；泛型枚举/变体构造仍沿用显式 turbofish 规则（生成内部已用 turbofish）；字段类型必须实现 Clone；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12/R13 `Clone` 扩展 Cell/RefCell/ManuallyDrop（Round 33/40）**：仅同时导入 `std::clone::Clone` 与对应模块时，Clone 注入追加 `impl<T: Copy> Clone for Cell<T>`（复制内部值，克隆为独立 Cell）、`impl<T: Clone> Clone for RefCell<T>`（克隆内部值并新建 borrow=0 的独立单元）与 `impl<T: Clone> Clone for ManuallyDrop<T>`（`ManuallyDrop::new(self.value.clone())`，不自动析构）。证据：`std_clone_cell_refcell_manuallydrop_v1`（Cell 克隆后 set 互不影响、RefCell 克隆后 borrow_mut/borrow 只影响副本、ManuallyDrop<String> clone + into_inner 长度）；完整 std_runtime 95/95、generics 48/48；cargo check/fmt 通过。**边界**：Cell Clone 仅 T: Copy；RefCell/ManuallyDrop Clone 需 T: Clone；仅 host 且同时导入对应模块时注入；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

- **2027-01-03 GL-11c R12/R13 Cell/RefCell `into_inner` + Weak `ptr_eq`（Round 34/40）**：`Cell<T: Copy>`/`RefCell<T>` 新增 `into_inner(self) -> T`（移动内部值取回）；`RcWeak<T>`/`ArcWeak<T>` 新增 `ptr_eq(&other) -> bool`（比较堆块指针，同堆块 true）。证据：`std_cell_refcell_into_inner_and_weak_ptr_eq_v1`（Cell/RefCell 取回值、RcWeak/ArcWeak 同堆块/不同堆块比较）；完整 std_runtime 96/96（一次完整运行遇 `lld-link` 写 `a.out` 权限偶发失败，单测与重跑完整 96/96 通过）、generics 48/48、oom_injection 7/7；cargo check/fmt 通过。**边界**：Cell `into_inner` 仍受 T: Copy impl 门；Weak `ptr_eq` 仅比较同类型堆块地址；Weak `into_raw`/`from_raw`/`try_new` 未做；其他 R13/R12 项未做，GAP-17/GAP-03 不关闭。

> **阶段 11（GL-11c）主线收口（2027-01-02，goal 第 18 轮）**：本轮为收口回归轮，无新 API；回归 `box_heap` 6/6、`box_field_move` 8/8、`box_pattern` 2/2、`box_try_new` 3/3、`hashmap` 5/5、`hashmap_for_each` 4/4、`hashmap_try_insert` 4/4、`hashmap_try_with_capacity` 4/4、`std_runtime` 19/19、`oom_injection` 3/3、`std_module` 3/3、`platform` 19/19。已交付（跨轮）：`Box<T>`（R25/R26 + 字段部分移出/`*b=`/try_new/模式解构）、`HashMap<i64, i64>`（R36/R38 + try_insert/try_with_capacity/for-each 快照）、`Vec`/`String`/`try_*` 既有核心、std 命名空间与 host std 运行时（GL-08 阶段 + GL-11c：`std::alloc::try_alloc/try_alloc_zeroed`、`std::io::stdin/read_some/IoError/last_error/error_message/read_line`、`std::fs::file_size/is_dir/is_file`）。**未做（明确移交，不关闭 GL-11c/GAP-30）**：`GlobalAlloc`/`#[global_allocator]`、`Region`/`try_alloc(&mut Region)`、`Result<_, AllocError>` → 阶段 16（GL-11h）/阶段 17（GL-11i）；TLS/threads/async/事件循环 → 阶段 29（OQ-U-08）与最终验证；`io::Error` 完整结构、`io::Write` trait 与缓冲语义 → 阶段 16/17；HashMap 其他键值/`Entry`/迭代、`Box<dyn Trait>`、`is_symlink`/`read_dir` → 后续/最终验证。**阶段 11 收口 ≠ GL-11c/GAP-30 关闭。**

- 正确口径：**freestanding 默认没有可用 `String`/`Vec`/`alloc`**（因为 `core`/`alloc` crate 不存在）；不要写"freestanding 支持 String"，也不要写"用 String 会静默错值"。**2027-01-01 起**：未注入时分配 API/内建 → 编译期 `E-PLATFORM-NO-ALLOC`（G8-0/G8-5b）；源码注入 `malloc/free` 后才可用（运行时走用户分配器，OOM 行为仍按当前实现、GAP-17 未闭）；`print` 在 `has_stdio=false` 目标由 `E-PLATFORM-NO-STDIO` 单独拦截（与分配无关）。

**R-13.3.3-b（必须）没有隐式启动代码。** 不链 `crt1.o`/`crti.o`/`Scrt1.o`；入口是 `#[entry]` 的 naked 桩（12 章 §12.3.5）；
栈由链接脚本给（`__stack_bottom`/`__stack_top`，默认 64 KiB），`.bss` 由桩 `rep stosb` 清。

**R-13.3.3-c（必须）验收要在产物上做，不在 IR 上做：**

| 检查 | 命令 | 期望 |
|---|---|---|
| 可执行 | `llvm-readelf -h img.elf` | `Type: EXEC` |
| 无动态段 | `llvm-readelf -d img.elf` | `There is no dynamic section` |
| 无 `PT_INTERP` | `llvm-readelf -l img.elf` | 无 `INTERP` |
| 入口 | `llvm-readelf -h` 的 `Entry point` == `_start` | 相等 |
| 符号 | `llvm-readelf -s img.elf` | 只有用户/BSP/内建符号 |
| 未定义符号 | `llvm-nm -u img.elf` | **空**（⬜ 无自动化测试） |

### 13.3.4 运行时内建

#### A. `memcpy`/`memset`/`memcmp` 的来源

**R-13.3.4-a（必须）freestanding 下这三个**不得**是未定义符号。三条合法来源（按优先级）：**

| 优先级 | 来源 | 什么时候用 | 现状 |
|---|---|---|---|
| 1 | **不做**：用整体 load/store 或内联循环代替 | 聚合赋值、`[v; N]`、清零 | ✅ 已用（`emit.rs:664-691`、`_start` 桩的 `rep stosb`） |
| 2 | `core` 的实现（纯 Man 循环，或 `asm!` 的 `rep movsb`/`rep stosb`） | 运行期长度未知的拷贝 | ⬜ 无 `core` |
| 3 | 编译器把调用折成内联序列（`-mmemcpy-strategy` 之类） | 小常量长度 | 🟡 由 clang 决定，未控制 |

**规则**：
- 编译器**不应**主动发 `llvm.memcpy` 调用来做**语言级聚合搬运/清零**（那两条走整体 load/store）；L8b/L8c 的 `String`/`Vec` helper 是**显式内建调用**的实现细节，它们会引用 `malloc`/`free`/`llvm.memcpy`（因此只在 host/有分配器的目标可用，见 §13.3.3-a 边界注）。
- 用户显式写 `copy(dst, src, n)`（未来的 `core::ptr::copy`）时，才允许落到 `memcpy`；此时必须由 `core` 提供定义（来源 2）。
- `memset` 同理：清零一律走 `store zeroinitializer`/`rep stosb`，不走 `memset`。

**R-13.3.4-b（必须）`memcpy` 的语义是"非重叠"，`memmove` 才是重叠安全。** 语言层不自动选；用户显式调用。

#### B. 原子 `Atomic<T, Ordering>` 与 `fence`

**R-13.3.4-c（必须）原子类型在 `core`，`Ordering` 是枚举：**

```man
// 目标形态（⬜ L8/L9 完整形态；**v1 现状：具体宽度内建 + u32 常量 / Ordering 枚举兼容**）
enum Ordering { Relaxed, Acquire, Release, AcqRel, SeqCst }   // v1：use std::sync::Ordering 注入
// v1 已实现（D57/L8b-3，编译器内建，不是 core crate；2027-01-03 R13 扩展 8/16 位、Ordering 枚举、AtomicUsize 与 AtomicPtr）：
//   AtomicU8 / AtomicU16 / AtomicU32 / AtomicU64 / AtomicUsize / AtomicPtr<T>（均按目标指针位宽映射原子存储）类型；
//   atomic_load_u8/u16/u32/u64/usize、atomic_store_u8/u16/u32/u64/usize、
//   atomic_fetch_add_u8/u16/u32/u64/usize、atomic_xchg_u8/u16/u32/u64/usize、
//   atomic_cmpxchg_u8/u16/u32/u64/usize、
//   atomic_load/store/xchg/cmpxchg_ptr（AtomicPtr<T>，值/返回类型 *mut T，T 在调用点校验；无 fetch_add 指针算术）、
//   fence(order: u32 编译期常量或 Ordering 变体 0..=4；0=Relaxed 是 no-op)
```

| 操作 | 语义 | 备注 |
|---|---|---|
| `load(Ordering)` | 读；`Acquire`/`SeqCst` 带获取语义 | — |
| `store(v, Ordering)` | 写；`Release`/`SeqCst` 带释放语义 | — |
| `compare_exchange(old, new, succ, fail)` | CAS，返回 `Result<T, T>` | **无 CAS 目标必须编译期拒绝**（`E-TARGET-NO-CAS`） |
| `fetch_add/sub/and/or/xor` | 读改写 | 同上 |
| `fence(Ordering)` | 编译器/CPU 屏障 | 对应 `llvm.fence` 或目标等价的 `mfence`/`dmb` |

**R-13.3.4-d（必须）原子序不许"猜"：** 所有原子操作必须显式给 `Ordering`（没有默认参数）；`SeqCst` 不是默认值。
理由：默认值会让用户在不该用 `SeqCst` 的地方付全屏障代价，或在不该用 `Relaxed` 的地方丢同步。

**R-13.3.4-e（必须）目标裁剪：** 无 CAS 的目标（部分 32 位 MCU）在**编译期**报错，而不是生成"用关中断模拟但语义不同"的代码。
若模拟，必须写进 `TargetSpec` 并标出"这不是真原子"（`docs/l0/04` §3.2 的显式 API 规则）。

#### C. `Volatile<T>`

**R-13.3.4-f（必须）MMIO 访问必须是 volatile。** 优化器会把"写一块没人读的内存"判成死代码删掉（`docs/spec/volatile-v0.5-draft.md` §1）；
本地测试一万次都通过，因为本地那个地址不是寄存器；真机表现是"设备毫无反应"。

目标形态与现状（2026-12-14 校准：**方案 A 已按 D57 落地**，方案 B 不做）：

```man
// 方案 A：类型包装（**已实现**：D57 内建 Volatile<T> / Mmio<T>，布局透明）
let reg: *mut Volatile<u32> = 0x4000_0000 as *mut Volatile<u32>
unsafe { (*reg).write(1) }
let status = unsafe { (*reg).read() }
// 底层是内建 volatile_new/read/write（+ cap_mmio_read/write 走 Cap<Mmio<T>>）

// 方案 B：块标记（原型草案 docs/spec/volatile-v0.5-draft.md）——**未实现，不选**
unsafe { volatile { *reg = 1; let s = *reg } }
```

| 方案 | 优点 | 缺点 | 现状 |
|---|---|---|---|
| A `Volatile<T>` | 粒度精确；可与 `&Volatile<T>` 组合；无块级污染 | 需要泛型（L8 才有） | ✅ D57 已落地（内建泛型，非 `core` crate） |
| B `volatile { }` 块 | 零类型系统改动 | 粒度粗：块内所有指针访问都变 volatile | ⬜ 不选 |

**R-13.3.4-g（必须）volatile 的语义是"每次访问都真的发生、顺序保持、不被合并"**，不是"原子"也不是"同步"。
需要同步时用原子/`fence`；`Volatile` 不提供 happens-before。
⚠️现状：`Volatile`/`Mmio` 的语义未进规范/审计（22 章 GAP-03/07），跨线程/中断顺序仍无规范依据。

#### D. `MaybeUninit<T>`

**R-13.3.4-h（必须）未初始化内存必须用 `MaybeUninit<T>` 表达**，不许 `let x: T` 后"先读后写"。
理由：读未初始化内存是 UB；类型系统必须能表达"这里可能没初始化"。

```man
let mut buf: MaybeUninit<[u8; 4096]> = MaybeUninit::uninit()
// … 逐字节写 …
let buf: [u8; 4096] = unsafe { buf.assume_init() }   // unsafe：调用者保证已初始化
```

**v1（2027-01-03 GL-11c R13；Round 16，Round 18 扩展）**：导入 `std::mem::MaybeUninit` 时注入泛型 `struct MaybeUninit<T> { value: T }`（内部值不运行 Drop：l-types `is_maybe_uninit` 按 `needs_drop=false`）。API：`MaybeUninit::new(value)`（安全包装）、`MaybeUninit::uninit()`（安全；v1 以全零位模式表示未初始化存储，任意 `T` 可用；零位非法的 `T` 在 `assume_init` 前必须用 `write`/覆盖初始化）、`MaybeUninit::write(&mut self, value: T)`（安全就地写入；覆盖不析构旧值、旧值泄漏，与 Rust 语义一致；实现用 `mem_replace` 取回旧值再包进不析构的 `MaybeUninit` 泄漏掉）、`as_mut_ptr(&mut self) -> *mut T` / `as_ptr(&self) -> *const T`（安全取内部指针；解引用/写入仍需 unsafe 且调用者保证初始化与别名规则）、`unsafe fn assume_init_drop(&mut self)`（就地析构内部值：以 `mem_replace` 取出旧值后让其自然 drop，无析构类型为 no-op；Round 19）、`unsafe fn assume_init(self) -> T`（值接收者，调用者保证已初始化）。`zeroed() -> T` 为 unsafe 编译期内建（`use std::mem::zeroed` 别名；lower 复用 `Rvalue::MakeHidden { payload: None }` 发 `zeroinitializer`），由期望类型推断 `T`，对任意 `T` 开放（unsafe 契约：零位模式在 `assume_init`/使用前必须完全覆盖或零位本身合法；编译器不做有效性不变量检查）。Round 18 更正：mono 会为每个 `MaybeUninit<T>` 实例化 impl 的全部方法（含未调用的 `uninit`），若 `zeroed` 限制类型则 `MaybeUninit<String>::new` 等会因未调用的 `uninit` 失败，故移除可零化类型限制。**v1 边界**：`uninit()` 仍是零化存储而非真正未初始化字节；`write` 不析构旧值（与 Rust 一致），对已初始化值覆盖会泄漏旧值；`as_mut_ptr`/`as_ptr` 返回的内部指针在 unsafe 下解引用/写入，由调用者保证写入完成后再 `assume_init`；`assume_init` 必须位于 `unsafe {}` 块内，而 `unsafe {}` 目前仅支持语句位置（不能写 `let x = unsafe { ... }`），需 `let mut out: T = ...; unsafe { out = m.assume_init() }` 或安全函数内 `unsafe { return m.assume_init() }`；`MaybeUninit<T>` 与 `T` 是不同类型，直接当 `T` 用报 `E-TYPE-MISMATCH`；安全上下文调用 `assume_init`/`zeroed` 报 `E-UNSAFE-REQUIRED`，非可零化类型 `uninit()` 报 `E-UNSUPPORTED`。证据：`std_mem_maybe_uninit_zeroable_and_assume_init` 1/1（i64/[u8;4] 零化 + `zeroed`、Drop 计数 0→1→1→2、类型混淆/安全上下文负例、freestanding `--check` 通过）、`std_mem_maybe_uninit_write_and_pointers` 1/1（`write` 覆盖数组、`as_mut_ptr` 裸指针写入、`as_ptr` 读取、Drop 计数：两次 write 不析构旧值、最终 assume_init 后恰 1 次析构；freestanding `--check` 通过；另含 `MaybeUninit<String>` 的 new/write/assume_init host 用例）、`l-types` `maybe_uninit_suppresses_inner_drop`、`send_sync` 14/14、负例套件 1/1、cargo check/fmt 通过；`doc_budget` failures=0。**仍待**：真正 uninit 字节表示、`assume_init_drop`/引用访问等；R-13.3.4-h 尚未完整宣称。

#### E. `Cell<T>` / `RefCell<T>`

**R-13.3.4-i（必须）内部可变性只有两种入口：`Cell<T>`（Copy 值，`get`/`set`/`replace`）与 `RefCell<T>`（`borrow`/`borrow_mut`，运行期借用检查）。**
`Cell`/`RefCell` 都**不是** `Sync`；跨中断/跨核共享必须用原子或显式关中断（`docs/l0/02-memory-model.md` §5）。
**v1（2027-01-03 GL-11c R13；Round 10 安全修正）**：导入 `std::cell::{Cell, RefCell}` 时注入泛型定义。`Cell<T: Copy>` 提供 `new`/`get`/`set`/`replace`（`&self` 内部可变）；`RefCell<T>` 以共享/独占借用计数实现运行期借用检查：`borrow(f: fn(&T, &RefCell<T>) -> U) Option<U>` 与 `borrow_mut(f: fn(&mut T, &RefCell<T>) -> U) Option<U>` 在作用域回调内借用、回调返回后恢复计数（冲突返回 `None`，不 panic）。v1 无生命周期，不暴露 guard/引用，避免裸指针逃逸；**Round 9 曾用 `Ref`/`RefMut` guard + 裸指针，移动/析构 `RefCell` 可悬垂，Round 10 已移除并改为作用域回调**。**静态契约**：`Cell`/`RefCell` 恒 `!Sync`、Send 随内部 `T`、非 Copy；不可变 `static Cell` 报 `E-STATIC-NOT-SYNC`。证据：`std_cell_and_refcell_interior_mutability` 1/1（Cell get/set/replace、RefCell 共享/嵌套共享/独占冲突与释放、`static Cell` 负例、freestanding `--check` 通过）、`l-types` `send_sync` 12/12。**边界**：`Cell<T>` 仅 `T: Copy` 提供方法；当前导入路径为 `std::cell`（无独立 core crate）；跨线程共享仍须原子/显式同步；Round 33 起同时导入 `std::clone::Clone` 时提供 `impl<T: Copy> Clone for Cell<T>` 与 `impl<T: Clone> Clone for RefCell<T>`（克隆出独立单元/借用计数；仅同时导入时注入）；Round 34 起 `Cell::into_inner(self)`/`RefCell::into_inner(self)` 取回内部值。

#### F. 栈溢出 guard（计划）

**R-13.3.4-j（⬜）栈溢出必须**可诊断**，不能只是"踩到别的内存"。**
计划：链接脚本在栈底放一个 4 KiB 的 guard 页（`__stack_guard`），并在 MPU/页表里设为不可访问（内核）或哨兵值（无 MMU 目标）；
溢出时触发 `#PF`/`HardFault` → `#[panic_handler]` → 打印后 halt。

现状：链接脚本只给 `__stack_bottom`/`__stack_top`（64 KiB），**没有 guard 页**；`docs/l5c/usermode-design.md` §7.6 也确认"无 guard page"。

### 13.3.5 内存管理（分配器/RAII/`Region` 契约见 24 章）

**R-13.3.5-a（必须）默认 RAII + 所有权：**

| 规则 | 说明 | 现状 |
|---|---|---|
| 栈值自动分配/释放 | 离开作用域结束 | ✅（MIR `StorageLive/Dead` 已有配对） |
| 堆值由构造分配 | `Box::new`/`Vec::new`/`String::from` 是**可见**分配点 | 🟡 `String`/`Vec`/`alloc`/`free` 是**编译器内建**（L8b/L8c，host=CRT）；无 `Box`/`core`/`alloc` crate |
| 赋值/传参是 move | 移动后原值不可再用 | 🟡 GL-04a 已落 owned 值的 move 检查（`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`）；**R14（2026-12-19）起字段级/部分 move**：`let a = p.s`/`take(p.s)`/`return p.s` 只移走字段、剩余字段仍按 RAII Drop（逆声明序、嵌套递归）、字段可重初始化、move 检查路径感知（`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 既有码；`drop(p.s)` 字段 drop 自 B10-R6 起已允许；2027-01-01 起自有数组字面量下标元素 `drop(a[0])`/`drop(a[0].s)`/嵌套 `drop(a[0][1])` 亦允许，其余仍 `E-DROP-REF`）；2027-01-02 Round 16 起字段级条件 `drop`/重赋值/条件 move 混合路径的运行时 drop 标志对用户 `Drop` 结构体（含字段全标量）会整体析构；Round 18 起未初始化根含 owned 字段的用户 `Drop` 结构体按“整体自标志 + 字段叶”跟踪（整字段移出清自标志，部分字段初始化不置自标志），Round 21 起禁止从用户 `Drop` 类型部分移出字段/元素（Rust E0509 语义；`E-UNSUPPORTED`），整体移动/整体析构仍允许；Round 22 补齐显式 `drop(字段)`（HIR 检查，含 Box 自动解引用）与用户 Drop 枚举 owned 载荷的 `EnumPayload` 移出拒绝（Copy 载荷读取仍允许）；Round 26–27 起用户 `Drop` 结构体逐字段初始化齐备后由 `upgrade_init` 判定并补置整体自标志（Round 27 补齐同步时写 `leaf_may`，分支内逐字段初始化也在作用域末发整体守卫并运行用户析构）；其余余项仍按 GAP-06 留后续 |
| `Copy` 仅标量/指针/引用 | struct/enum 默认不 Copy | ✅ `TyData::is_copy`（enum 明确不 Copy） |
| `Clone` 显式 | 深拷贝必须写 `.clone()` | 🟡 v1（2027-01-03 GL-11c R12；Round 24/25/26/27/28/29/32/33）：`use std::clone::Clone` 注入 `trait Clone { fn clone(&self) Self }` 与 impl（i8..i64/u8..u64/f32/f64/bool/char、String、泛型 `impl<T: Clone> Clone for Vec<T>`/`Box<T>`/`Option<T>`、`impl<T: Clone, E: Clone> Clone for Result<T,E>`、`impl Clone for HashMap<i64, i64>`（Round 28，`for (k, v) in self` 快照重建新表）、`impl<T> Clone for Rc<T>`/`Arc<T>`/`RcWeak<T>`/`ArcWeak<T>`（Round 29，仅同时导入对应模块时注入；共享句柄引用计数 +1，不要求 `T: Clone`、非深拷贝）、`impl<T: Copy> Clone for Cell<T>`/`impl<T: Clone> Clone for RefCell<T>`/`impl<T: Clone> Clone for ManuallyDrop<T>`（Round 33，仅同时导入对应模块时注入）；`isize`/`usize` 由同宽整数 impl 覆盖）；深拷贝独立；仅 host 导入；Option/Result 依赖引用 match 的 owned 载荷绑定 `&T`（Round 27）；HashMap v1 仅 `HashMap<i64,i64>`（其他键值未支持）；内置 `#[derive(Clone)]` v1（Round 32：命名/元组 struct、枚举、泛型 struct/enum；无需显式 `use std::clone::Clone` 即注入 Clone；字段标量/数组/引用直接复制、String/泛型 T 走 `.clone()`；其他 derive 参数/名字仍 `E-ATTR-UNSUPPORTED`） |
| `Drop` 顺序：字段 → 变量逆序 | 结构化销毁 | 🟡 GL-04a：`needs_drop` + MIR `Statement::Drop` + drop glue（String→free、Vec 递归、聚合逆声明序）；用户 Drop trait/泛型 move/pattern binding/panic=abort 已落（2027-01-02）；部分 move/条件路径余项见 GAP-06 |
| 显式提前释放 `drop(v)` | 移动 + 析构 + drop 后不可用；不是关键字 | ✅ 已可用（D68；`E-DROP-COPY`/`E-DROP-REF`/`E-DROP-CAP`、`E-DOUBLE-DROP`） |
| `panic = abort` 不保证 `Drop` | 进程/内核结束，资源由 OS/复位回收 | ✅ 与 11 章一致 |

> **D68 的编译器强制规则 R1–R10 以 09 章 §5.4 为准**（owned T、drop 后不可用、借用拒绝、Copy 拒绝、Cap/MMIO 拒绝、drop 顺序、`Drop` trait、`no_alloc`、panic=abort）。  
> 用户指南（只用于大对象/峰值内存、热路径复用、drop 不保证归还 OS）是**非规范**内容，后续放用户手册/示例/lint，不写进编译器。

**R-13.3.5-b（必须）没有隐藏分配：** 运算符、`print`、循环、字符串比较都不分配；分配只发生在构造/`push`/`format` 这类可见调用。
**R-13.3.5-c（必须）分配是效果：** `Vec::push`/`String::from`/`Box::new`/`format` 都带 `alloc` 效果；`#[no_alloc]` 函数禁止调用它们（沿调用链检查）。

**R-13.3.5-d（🟡 已实现，契约按实际）`#[no_alloc]` 的契约：**

| 项 | 契约 |
|---|---|
| 标记位置 | 函数（`fn`），可标整个 `impl`（L9 之后） |
| 检查 | 调用图闭包内不得出现 `alloc`/`free`（直接或间接） |
| 诊断 | 违规走 `E-UNSUPPORTED`（错误文本含 `no_alloc`；**没有** `E-ALLOC-IN-NO-ALLOC` 专用码） |
| 适用 | 内核、ISR、实时路径、`#[interrupt]` 桩调用的 handler |
| 现状 | ✅ **已实现**：`main.rs:1040-1049` 的 MIR 调用图检查；测试 `no_alloc_attribute_is_enforced`（直接/间接/放行三例） |

**R-13.3.5-e（⬜）分配器分层：**

```man
// alloc 层（目标形态）
trait Allocator {
    fn alloc(&mut self, layout: Layout) Result<*mut u8, AllocError>;
    fn dealloc(&mut self, ptr: *mut u8, layout: Layout);
}

trait GlobalAlloc {              // hosted 的默认后端
    unsafe fn alloc(&self, layout: Layout) *mut u8;
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout);
}

struct Region { /* 静态预算：base/len/cursor */ }   // 内核/嵌入式
fn try_alloc(&mut self, layout: Layout) Result<*mut u8, AllocError>
```

| 类型 | 何时用 | 失败行为 |
|---|---|---|
| `Box::new`（hosted） | 用户态普通堆 | 默认 abort/panic（可配）；要可恢复用 `try_new` |
| `Vec::with_capacity` / `try_reserve` | 热路径/大块 | 显式 `Result` |
| `Region` | 内核/帧循环/请求生命周期 | `try_alloc` 返回 `Result`；OOM 必须处理 |
| 固定池（`Pool<T, N>`） | ISR/实时 | 池空返回 `None` |
| `malloc`/`free` | 仅 C ABI 互操作 | C 侧语义 |

**v1（2027-01-03 GL-11c R13，手工归还）**：导入 `std::alloc::{Pool, Slot}` 时注入泛型 `Pool<T, const N: usize>` 与 `Slot<T>`；池内为固定 `[u8; N]` 空闲位图 + `used` 计数，`Pool::<T,N>::new()`、`capacity/used/available/is_empty/is_full`、`alloc(&mut self, value: T) -> Option<Slot<T>>`（池空返回 None）、`release(&mut self, slot: Slot<T>) -> T`。`Slot<T>` 只保存 `value: T` 与 `index: usize`，不保存 Pool 指针，因此移动/析构 Pool 不会使 Slot 悬垂；但 v1 没有生命周期，Slot 不会在 Drop 时自动归还——必须显式 `release`（忘释放仅容量丢失，不 UB）；RAII Slot 待生命周期支持。固定池不分配堆内存、不依赖 OS，64 位 `--freestanding --check` 可用；旧无类型 `std::alloc::Pool` 与 `pool_new/pool_alloc/pool_free` 保持兼容（裸 `Pool` 仍是旧内建，`Pool<T,N>` 是泛型新类型）。证据：`host_std_alloc_typed_pool_manual_release` 1/1；`host_std_alloc_pool_reuses_slots_and_rejects_bad_free` 回归。**边界**：Slot 手动 release；RAII 自动归还、`Pool<T,N>` 内联值存储等未做；导入 64 位门；GAP-17 不关闭。

**R-13.3.5-f（必须）内核/嵌入式禁止隐式分配；不许 overcommit。** OOM 是可见错误，不是"神秘卡死"。
**R-13.3.5-g（必须）`ManuallyDrop<T>` 与 `mem::forget` 是显式泄漏**，只在 `unsafe` 或明确的所有权转移协议里用。

**v1（2027-01-03 GL-11c R13）**：`use std::mem::{ManuallyDrop, forget}` 时注入泛型 `ManuallyDrop<T>`（`new`、关联函数 `ManuallyDrop::into_inner(m)`）与 `unsafe fn forget<T>(value: T)`；`ManuallyDrop<T>` 在类型层按 `needs_drop=false` 处理，不运行内部 T 的析构，`into_inner` 取回所有权后可正常析构；`forget` 把值包入 ManuallyDrop 后丢弃，仅能在 unsafe 上下文调用（安全上下文调用报 `E-UNSAFE-REQUIRED`）。Send/Sync/Copy 仍跟随内部 T。证据：`std_mem_manually_drop_and_forget` 1/1（Drop 计数：基线 1、包装不增、into_inner 增至 2、forget 不增；freestanding `--check` 通过；安全上下文 forget 负例）；`l-types` `send_sync` 13/13（含 needs_drop 抑制与 Copy 跟随）。**边界**：`ManuallyDrop` 包装值必须经 `ManuallyDrop::into_inner(m)` 取回；显式泄漏属调用者所有权协议；Round 33 起同时导入 `std::clone::Clone` 时提供 `impl<T: Clone> Clone for ManuallyDrop<T>`（克隆内部值，仍不自动析构）；GAP-17/GAP-03 不关闭。
**R-13.3.5-h（⛔）不做 tracing GC、不做 cycle collector v1。** `Rc`/`Arc` 的循环泄漏是逻辑泄漏（不是 UB），文档必须写清。

**v1（2027-01-03 GL-11c R13；Round 19/30/31）**：`use std::rc::Rc` 时 lanc 注入单线程引用计数 `Rc<T>`（并按需自动注入 `MaybeUninit`）。内部 `RcBox<T> { strong: usize, weak: usize, value: MaybeUninit<T> }` 由 `alloc(size_of::<RcBox<T>>(), align_of::<RcBox<T>>())` 分配并由裸指针持有；`strong` 通过 `*mut AtomicUsize` 用 `atomic_fetch_add_usize`/`atomic_load_usize` 计数（load Relaxed、增减 SeqCst）；API：`Rc::new(value)`、`rc.clone()`、`strong_count()`、`with<U>(f: fn(&T) -> U) -> U`（回调暴露 `&T`，不逃逸引用，与 RefCell 同策略）、Round 30 新增 `ptr_eq(&other)`（指针相等）与 `try_new(value) -> Option<Rc<T>>`（经 `std::alloc::try_alloc`，OOM 返回 `None`、成功等价 `new`）、Round 31 新增 `into_raw(self) -> *mut RcBox<T>`（Man v1 往返令牌；先强计数 +1、`self` 正常析构，净计数不变）与 `unsafe fn from_raw(ptr: *mut RcBox<T>) -> Rc<T>`（调用 `Rc::<T>::from_raw(p)`，须 unsafe 上下文）；最后一个引用释放时 `assume_init_drop` 析构 `T` 后 `free`（Drop 计数证据：clone 后显式 drop 一个引用、最后一个离开作用域，`T` 恰析构 1 次）。**v1 边界**：`into_raw`/`from_raw` 为 Man v1 往返令牌（`*mut RcBox<T>`，非 Rust `*const T` 形式；`Arc` 见 Round 20、`Weak` 见 Round 21）；仅 64 位目标导入（计数常量按 64 位）；需要分配器（freestanding 无分配器使用 `Rc::new` 报 `E-PLATFORM-NO-ALLOC`）；`T` 含引用（如 `Rc<&T>`）被借用逃逸 `E-BORROW-ESCAPE` 拒绝；循环引用泄漏（逻辑泄漏，不是 UB）；`Rc<T>` 含裸指针字段，l-types 推导为 `!Send`/`!Sync`；`with` 回调内不能带走 `&T`；`Rc::new` OOM 仍走 `alloc` checked panic（`try_new` 可恢复返回 `None`）；`align_of::<RcBox<T>>` 须 ≤16（`alloc` v1 门）；mono 对 owned 泛型参数传给带 `&mut self` 方法参数会误报 `E-DOUBLE-DROP`（既有移动检查缺陷），故 `new` 用 `mem_replace` 内联写槽位。

**v1（2027-01-03 GL-11c R13；Round 20/30/31）**：`use std::sync::Arc` 注入 `Arc<T>`/`ArcBox<T>`（与 Rc 同构，独立 ArcBox 名；原子计数、`new`/`clone`/`strong_count`/`with`、Round 30 `ptr_eq(&other)`/`try_new(value) -> Option<Arc<T>>`（`try_alloc` OOM→None）、Round 31 `into_raw(self) -> *mut ArcBox<T>`/`unsafe fn from_raw(ptr: *mut ArcBox<T>) -> Arc<T>`（Man v1 往返令牌，净计数不变，`Arc::<T>::from_raw` 须 unsafe 上下文）、最后一个引用 `assume_init_drop` + `free`）。l-types 特判 `Arc<T>` 的 Send/Sync ⇔ `T: Send + Sync`（`arc_inner` 沿 `ptr→ArcBox→MaybeUninit` 取 T）；`Rc<T>` 仍为 `!Send`/`!Sync`。导入仅 64 位并需分配器；`Arc<&T>` 报 `E-BORROW-ESCAPE`；`into_raw`/`from_raw` 为 Man v1 往返令牌（`*mut ArcBox<T>`，非 Rust `*const T`）；`Weak` 见 Round 21；循环泄漏为逻辑泄漏。证据：`std_arc_reference_counting_v1` 1/1、`oom_injection_rc_arc_try_new_returns_none`、`std_rc_arc_into_raw_from_raw_v1`、`arc_send_sync_follows_inner`、`send_sync` 16/16。

**v1（2027-01-03 GL-11c R13；Round 21）**：`use std::rc::RcWeak` / `use std::sync::ArcWeak` 注入弱引用（显式类型名 `RcWeak<T>`/`ArcWeak<T>`；模块命名空间合并前不使用裸 `Weak` 名）。`RcBox<T>`/`ArcBox<T>` 布局为 `{ strong: usize, weak: usize, value: MaybeUninit<T> }`，`weak` 含一个由强引用持有的隐式弱计数（初始 strong=1、weak=1）；`Rc::downgrade`/`Arc::downgrade` 使 weak+1 并返回弱引用；`RcWeak::upgrade`/`ArcWeak::upgrade` 以 `atomic_cmpxchg_usize` 循环把非零 strong 加 1 并返回 `Option<Rc<T>>`/`Option<Arc<T>>`，strong==0 返回 `None`；`strong_count`/`weak_count`（strong>0 时 weak_count=weak-1，strong==0 时 weak_count=weak）；最后一个强引用释放时 `assume_init_drop` 析构 T 并释放隐式弱计数，最后一个弱引用释放时 `free`。证据：`std_weak_upgrade_and_counts_v1` 1/1（downgrade/upgrade/strong_count/weak_count、双 Weak、末强引用析构 T 一次、末弱引用释放后 upgrade None）、`arc_weak_send_sync_follows_inner`（ArcWeak<i64> Send+Sync、ArcWeak<raw> 双否、RcWeak 双否）、`send_sync` 17/17、cargo check/fmt/doc_budget failures=0。**边界**：显式名 `RcWeak`/`ArcWeak`（裸 `Weak` 名待模块命名空间）；仅 64 位+分配器；Round 34 已补 `RcWeak::ptr_eq`/`ArcWeak::ptr_eq`；`into_raw`/`from_raw`/`try_new` 未做；`ArcWeak` Send/Sync ⇔ T: Send+Sync、`RcWeak` 非 Send/非 Sync；循环泄漏（Weak 可用于断环）；`weak_count` 跨线程为近似值；`with` 回调不可带走 &T。

**R-13.3.5-i（已知缺陷，2026-12-14 校准；22 章 GAP-17 邻近项）OOM 处理不满足 C-5：**

L8b/L8c 的分配器内建是**直接映射 CRT**，分配失败**静默**，与 R-13.3.5-f/C-5 的"OOM 是可见错误"直接冲突：

| 构造 | 实现 | 失败行为 | 分类 |
|---|---|---|---|
| `alloc(size, align)` / `free(ptr)` | 直接 `call ptr @malloc(i64)` / `call void @free(ptr)`（`emit.rs` 的 `Rvalue::Alloc`/`Rvalue::Free`）；align 必须编译期常量、2 的幂、≤16 | 返回 null 不检查；解引用 null → **UB**；double free 由用户负责（move 检查只管显式 `drop` 两次） | UB |
| `String::from(&str)` / str→owned | 内建 `__man_string_from`（`emit.rs:141-169`）：`malloc(n+1)` 失败 → **返回 `{ i8*, i64, i64 } zeroinitializer`**（空 String） | **静默错值**：得到一个空字符串而不是错误/panic | 错值 |
| `string_push_str(s, &str)` | 内建 `__man_string_push_str`（`emit.rs:1096-1129`）：增长时 `%buf = call ptr @malloc(...)` **不查 null**，随后 `call llvm.memcpy(dst=%buf, ...)` 并以 `%buf` 覆写 `s.ptr` | malloc 失败 → 往 null 写/读 null → **UB** | UB |
| `Vec` 增长（`vec_push` 等） | 同批内建 helper，同样直接 `malloc`/`free`/`memcpy`，未见 null 检查 | 同上 | UB（待逐项核实） |

**对文档的要求**：在 OOM 语义修复前，**不得**把 `String`/`Vec`/`alloc` 写成"分配失败会 abort/panic/返回 `Result`"；`try_alloc`/`try_reserve`/`try_format` 当前**不存在**（表中"失败行为"是目标形态）。关闭条件：所有分配失败变成可见错误（`Result` 或 abort/panic），并给 OOM 正/负例测试；负责章 13 + 11（GAP-17）。

### 13.3.6 panic 运行时

**R-13.3.6-a（必须）`#[panic_handler]` 是失败路径的**链接契约**：**
只要 MIR 里存在可达的 `Statement::Panic`（检查算术/除零/移位/`f as iN`），就必须有 handler，否则编译期报 `E-NO-PANIC-HANDLER`。
实现：`lanc/src/main.rs::needs_panic_handler`（扫描 `Statement::Panic`）+ `main.rs:727-736`。**2027-01-03 GL-11c R12（Round 22）**：hosted 目标（`PlatformSpec.has_os`）无用户 handler 时由 codegen 生成默认 `@l.panic` 定义——调用 CRT `abort()` 后 `unreachable`（`CodegenOptions.hosted_default_panic`），不再报 `E-NO-PANIC-HANDLER`；freestanding 无 OS 目标仍按本规则编译期报 `E-NO-PANIC-HANDLER`（必须用户提供）。

**R-13.3.6-b（必须）panic 符号固定 `l.panic`、无 unwinding、`panic = abort`。**
失败块是 `call @l.panic()` + `unreachable`；不生成 `.eh_frame`（freestanding 下被 `/DISCARD/`），不链 `_Unwind_*`。

**R-13.3.6-c（必须）不同环境的 handler 语义：**

| 环境 | handler 做什么 | 默认（没有用户 handler 时） |
|---|---|---|
| 内核 | 打印诊断（UART）→ `hlt`/`cli; hlt` 循环 | 不允许：必须用户提供 |
| hosted 用户态 | abort（`std::process::abort` 等价）→ 由监督者重启 | 允许**默认 abort**（✅ 2027-01-03 GL-11c R12 Round 22：无用户 handler 时 codegen 定义 `@l.panic` 调用 CRT `abort()`；freestanding 仍需用户 handler） |
| 嵌入式 | 关中断 → 置错误码 → 复位/停机 | 不允许：必须用户提供 |
| 测试/宿主运行 | 打印到 stderr + 非零退出 | 同上 |

**R-13.3.6-d（⚠️冲突）`PanicInfo` 的形状未定，且现状与规划不一致：**

| 来源 | 形状 |
|---|---|
| 规划 §0.3 的接口草图 | `#[panic_handler] fn panic(info: &PanicInfo) !` |
| 仓库现状（`checks.rs`/`interrupts.rs`/`fixtures`） | `#[panic_handler] fn on_panic() ! { loop { } }`（**零参数**） |
| codegen | `call void @l.panic()`（无实参） |

**判定**：现状是零参数，规划要 `PanicInfo`。这是**未实现**而不是"已决定"——见 §13.9 OQ-13-01。
目标形状（建议，`D19+（待评审）`）：

```man
struct PanicInfo {
    message: &str,      // 需要 &str（L8）
    file: &str,
    line: u32,
    column: u32,
}
```

**R-13.3.6-e（必须）handler 必须**返回 `!`**（不可返回）。** **已实现该检查**（第 133 轮，MIR 验证器 `E-PANIC-HANDLER-RET`）；修复前（2026-12-14 校准）：`fn on_panic() {}` 会被接受，执行落到 `unreachable`（UB）；实测 `#[panic_handler] fn p() {}` `--check` exit 0，IR `define void @l.panic() { ret void }` + `call @l.panic; unreachable`。**22 章 GAP-01 已修（第 133 轮）**。

### 13.3.7 格式化与输出 sink（L5-format）

**R-13.3.7-a（必须）格式化与输出去向分离。**
`Format` 是编译期格式描述（`"x=@x"`），它不知道自己会被写到哪：用户态有 stdout 没有 UART，内核有 UART 没有 stdout，`core` 两者都没有（`docs/l5/formatting-design.md` §1）。

```text
Format（编译期格式字面量，无布局）
  ↓
fmt::write(sink, fmt) → Result<(), Error>      编译器在调用点展开的原语
  ├─ String sink  → format(fmt) String          （std，显式分配）
  ├─ buffer sink  → format_into(&mut [u8], fmt) （core/内核，无堆）
  ├─ stdout sink  → print / log                 （用户态平台门面）
  └─ UART sink    → kprint / console::print     （内核平台门面）
```

**R-13.3.7-b（必须）核心 API 的签名（目标形态）：**

```man
trait Write {
    fn write_str(&mut self, s: &str) Result<(), Error>;
}

fn fmt::write<W: Write>(w: &mut W, fmt: Format) Result<(), Error>;
fn format(fmt: Format) String;                                      // std，分配
fn format_into(buf: &mut [u8], fmt: Format) Result<usize, Error>;   // core/内核，无堆
fn print(fmt: Format);                                              // 用户态门面；失败 abort/panic
fn log(fmt: Format);                                                // 日志门面
fn try_print(fmt: Format) Result<(), Error>;                        // 可恢复版本
fn kprint(fmt: Format);                                             // 内核门面（UART）
```

**R-13.3.7-c（必须）六条关键规则：**

| # | 规则 | 理由 |
|---|---|---|
| 1 | `Format` 只能由含 `@` 的字面量产生 | 它是编译期描述，不是运行期值 |
| 2 | 只能传给 `fmt::write`/`print`/`log`/`format`/`format_into`/`kprint` | 没有布局，不能存/返回 |
| 3 | `fmt::write` 在**调用点展开** | 不做运行期格式串解析 |
| 4 | `Write` 是 `core` 的**静态 trait**，v1 单态化，不用 `dyn`/闭包 | 内核不能用堆，也不要间接调用开销 |
| 5 | `print`/`kprint` **不建中间 `String`**；只有 `format` 分配 | 无隐藏成本 |
| 6 | 写失败默认 abort/panic，`try_print` 返回 `Result` | 失败必须可行动 |

**R-13.3.7-d（必须）为什么内核没有 stdout：** 内核没有"进程 + 文件描述符"这套抽象；把 `print` 绑到 `stdout` 等于把 libc 的假设带进内核。
内核的门面是 `kprint`/`console::print`，sink 是 UART（`0x3F8`）。**编译器只认 `Format` + `fmt::write`；`print` 是平台门面，不是语言魔法。**

**R-13.3.7-e（必须）分阶段落地（2026-12-14 校准：A–D 已实现，E 未做）：**

| 阶段 | 内容 | 前置 | 状态 |
|---|---|---|---|
| A | `Format` 类型 + `@` 语法 + 三个诊断码 | 无 | ✅（`Format` 进 `TyData`；`E-FORMAT-TYPE`/`E-FORMAT-NEEDS-FORMAT`/`E-FORMAT-MISUSE`） |
| B | 无堆 sink：`format_into(&mut [u8])` | 切片 `&mut [u8]` | ✅ 已实现（`format_into_writes_bytes_and_reports_size`） |
| C | UART sink：`kprint` | 无（UART 驱动已有） | ✅ 已实现（x86 freestanding；非该目标显式拒绝，`kprint_rejected_outside_x86_freestanding`） |
| D | `String`/stdout sink：`format`/`print` | `String` + allocator | ✅ 已实现（`String` 内建 + `print`；`format_builds_string_from_interpolation`、`print_writes_formatted_output`） |
| E | 把 `print`/`kprint` 接到 `fmt::write<W: Write>` | 泛型 + 单态化 + trait | ⬜ L8/L9 |

> 阶段 A–D 不需要 trait/泛型（编译器直接展开到具体 sink 函数）；只有阶段 E 需要真正的 `dyn`-free 泛型。
> 这样最终形态仍是 `fmt::write<W>`，而中间阶段不为"形状好看"提前引入泛型。**注意：A–D 是编译器内建展开，不是 `core`/`std` crate 形态**（§13.6.1）。

**R-13.3.7-f（必须）格式化验收清单（A–D 已过，E 待做）：**

| 验收项 | 判据 | 状态 |
|---|---|---|
| `"x=@x"` 的类型 | `Format` | ✅ `format_literal_cannot_be_stored` 的反面 |
| `"plain"` 的类型 | `str` | ✅（`double_at_is_a_plain_string_not_a_format` ⚠️ 名不副实，见 §13.8） |
| `let s = "x=@x"` | `E-FORMAT-NEEDS-FORMAT` | ✅ |
| `"x=@y"`（y 未定义） | `E-RESOLVE-UNDEFINED` | ✅ `at_name_must_be_defined` |
| `@{struct 值}` | `E-FORMAT-TYPE` | ✅ `at_brace_with_unsupported_type_is_rejected` |
| `@{&str 变量 / 切片 / 表达式}` | 输出内容 | ✅ 第 247 轮 `at_brace_accepts_str_values`（`&str`/`&mut str`；`print`/`format`/`format_into` 共用） |
| `@{String 值}` | 输出内容（**不消费**；读 `{ptr,len}`；宽度/对齐/填充同 `&str`） | ✅ 2027-01-01 `format_spec.rs::format_spec_string_value_interpolation_and_width`（`print`/`format`/`format_into`；kprint 同构） |
| `@{char 值}` | 输出该字符的 UTF-8 编码（1..4 字节；宽度/对齐/填充按字节计） | ✅ 2027-01-01 `format_spec.rs::format_spec_char_interpolation_and_width`（print/format/format_into + kprint IR；`é` 多字节） |
| `@{*const T / *mut T 值}` | `0x` + 小写十六进制（最小位数；空指针 `0x0`；纯 `@p`/`@{p}`，不支持格式说明符） | ✅ 2027-01-01 `ptr_format.rs` 3 tests（print/format/format_into + kprint IR） |
| `@@name` | 字面量 `@name`，不是插值 | ✅ `double_at_is_a_plain_string_not_a_format`（`@@` 全字面量 → 普通 `str`）；混用 `@@`+插值：`at_format.rs::double_at_escape_mixed_with_interpolation_prints_literal_at` |
| `@` 在字符串外 | 语法错误（`E-PARSE-EXPR`） | ✅ `at_format.rs::at_sign_outside_string_is_parse_error` |
| `format("x=@x")` | 返回 `String` | ✅ `format_builds_string_from_interpolation`（`String` 为编译器内建，OOM 缺陷见 §13.3.5-i） |
| `print "x=@x"` | 输出，不建中间 `String` | ✅ `print_writes_formatted_output` |
| `kprint "x=@x"` | QEMU UART 输出 | ✅ x86 freestanding（`kprint_rejected_outside_x86_freestanding` 是负例；正例在 QEMU 测试） |
| 内核产物无 `printf`/`stdout` 符号 | `llvm-nm -u` 空 | 🟡 靠不实现来保证；无自动化符号审计 |

**2027-01-01（GL-04f）**：`String` 值可直接 `@` 插值——不消费（读 ptr/len；lower 走 `FormatPart::String`），`char` 值按 UTF-8 编码输出（lower 走 `FormatPart::Char`，`__man_char_utf8`）；宽度/对齐/填充同 `&str`（按 UTF-8 字节计），`print`/`format`/`format_into`/`kprint` 共生效；`format_spec.rs` 11 tests。

**2027-01-02（GL-04f）**：`@{}` 接受引用链 `&String`/`&mut String`/`&&String`/`&&str`/`&mut &str` 等（类型检查循环剥离 `Ref` 到 `String`/`str`；lower 叠加 `Deref` 投影后分别走 `FormatPart::String`（读 `{ptr,len}` 不消费）/`FormatPart::Str`（`&&str` 读 `{ptr,len}`））；宽度/对齐/填充规则与 `String`/`&str` 相同；标量引用链 `&i64`/`&bool`/`&char`/`&f64` 等（类型检查/lower 同样剥离 `Ref` 到基础标量，按基础类型格式化；进制/精度/宽度说明符按该标量规则）；`&[T]`/`&用户类型` 等其他引用仍 `E-FORMAT-TYPE`；`tests/at_format.rs` 增加正/负例（`&String`/`&mut String`/`&&str`/标量引用运行输出与 `&[i64]` 拒绝）。

**2027-01-01（GL-04f）**：`@name` 也取顶层 `const`（与 `@{name}` 一致；局部/参数优先、局部遮蔽 const；前向引用可用；`use` 导入的 const 亦可）；未定义名/非 const 名仍 `E-RESOLVE-UNDEFINED`；`tests/at_name_const.rs` 2 tests。

**2027-01-01（GL-04f）**：裸指针 `*const T`/`*mut T` 可 `@` 插值——纯 `@p`/`@{p}` 输出 `0x` + 小写十六进制（最小位数；空指针 `0x0`），`print`/`format`/`format_into`/`kprint` 四 sink 共用整数格式化（不新增隐藏调用/分配）；任何格式说明符 `E-FORMAT-MISUSE`；安全引用 `&T`/`&mut T`（`&str`/`&mut str` 除外）仍 `E-FORMAT-TYPE`；`tests/ptr_format.rs` 3 tests。

**第 247 轮（`@{}` 接受 `&str`/`&mut str`）**：`@{}` 现在接受 `&str`/`&mut str`（变量、切片结果如 `@{s[2..5]}`、任意表达式；`&mut str` 变量也可）；lower 走既有 `FormatPart::Str`（读 `{ptr,len}` → `__man_string_push_str` / kprint 字节），`print`/`format`/`format_into`/`kprint` 自动生效。`&[T]` 等切片/聚合仍 `E-FORMAT-TYPE`；`String`/`char` 于 2027-01-01 起可直接插值，`&String`/`&mut String`/`&&str` 于 2027-01-02 起支持（见上）；类型检查与各 sink 共用，无额外限制。证据 `docs/l6/at-str-interpolation-2026-12-18.md`。

**`@` 插值规范表（2027-01-01 校准；GAP-19 条件 1 现状）**

| 项 | 现状（已实现/边界） |
|---|---|
| 语法 | 仅字符串**字面量**内：`@name`（裸标识符，取局部/参数/顶层 `const`（`use` 导入的 const 亦可）；字段/表达式用 `@{...}`）；`@{expr}`（任意完整表达式；`()[]{}` 括号配对，不能含语句/尾随 token）；`@@` → 字面 `@`（全字面量仍是 `str`，不是 `Format`）；字符串外 `@` → `E-PARSE-EXPR` |
| 支持类型 | 整数（全部 `i*`/`u*` 宽度 + `isize`/`usize`）；`f32`/`f64`（提升 f64；最多 6 位小数、去尾零、大数指数形式、NaN/inf 固定拼写）；`bool`（`true`/`false`）；`str`/`&str`/`&mut str`（含切片表达式）；`String` 值（直接插值、不消费；读 ptr/len）；`&String`/`&mut String`/`&&String`/`&&str` 等引用链（自动解引用到 `String`/`&str`，不消费）；标量引用链 `&i64`/`&bool`/`&char`/`&f64` 等（自动解引用到基础标量）；`char` 值（UTF-8 编码输出；宽度按 UTF-8 字节）；裸指针 `*const T`/`*mut T`（`0x` 小写十六进制；纯 `@p`） |
| 不支持类型 | 其他安全引用（`&[T]`、`&用户类型` 等；`&String`/`&&str`/标量引用链除外）、聚合/切片、用户类型（`Display` 未实现）→ `E-FORMAT-TYPE` |
| 格式说明符 | **v1 部分（2027-01-01）**：整数 `:x` 小写十六进制 / `:X` 大写 / `:b` 二进制，宽度/对齐/零填充/居中/自定义填充 `[填充][<|>|^][0][宽度][radix]`（宽度 1..=64、默认空格填充、右/左/居中、`0` 零填充仅右对齐且十进制负数符号在零前、自定义单 ASCII 填充字符（如 `:*<8`/`:_>6`/`:0>5`；填充 `0` 非符号感知，区别于 `:05`）且仅默认填充可用零填充；可与进制组合如 `:8x`/`:<8x`/`:08x`/`:^8x`/`:*<8x`；`v=0` → `0`；`print`/`kprint`/`format_into`/`format` 四入口一致；`tests/format_spec.rs` 11 tests）；浮点 `[填充][<|>|^][0][宽度][.N]`：宽度/对齐/居中/自定义填充/零填充（符号感知：`-` 后补零；`inf`/`NaN` 回退空格并整串前置空格；自定义填充 `'0'` 非符号感知）与 `:.N` 精度（N 0..=9，固定 N 位小数、half-up 舍入、保留尾随零；`NaN`/`inf`/`-inf` 拼写不变；`|x| >= 2^64` 指数形式尾数同精度）；整数用 `.N` 报 `E-FORMAT-MISUSE`；浮点进制 `:x`/`:X`/`:b` 报 `E-FORMAT-TYPE`（不支持）；`bool`/`str`/`&str`/`String`/`char` 宽度/对齐/居中/自定义填充（`str`/`String`/`char` 宽度按 UTF-8 字节计；零填充/精度/进制不支持）；裸指针仅纯 `@p`（`0x` + 小写十六进制、最小位数；空指针 `0x0`；任何说明符 `E-FORMAT-MISUSE`）；**`Display` 未做**；未知/空说明符与非法精度/非数值零填充 `E-FORMAT-MISUSE`、非整数进制与浮点进制 `E-FORMAT-TYPE`；`@name` 不支持说明符 |
| `Display` / 用户类型 | **未实现**（阶段 E：依赖 `fmt::write<W: Write>` trait/泛型；当前一律 `E-FORMAT-TYPE`） |
| 入口与分配 | `print(fmt)`、`format(fmt) -> String`（**唯一分配**）、`format_into(&mut [u8], fmt) -> Result<usize, Error>`、`kprint(fmt)`（仅 x86 freestanding 门面）；**非 Format 入口不隐式转换/不隐式分配**（`let s = "x=@x"` → `E-FORMAT-NEEDS-FORMAT`；`format`/`print` 收普通 `str` → `E-FORMAT-*`） |
| 编译期展开 | 字面量在 parser 拆成 `FormatPart`（`Lit`/`Named`/`Interp`）；check 定型（`Format` 无布局、不可存/返回）；lower 展开为具体 sink 写片段（不解析运行期格式串、不调 `printf`/`snprintf`；浮点格式化纯指令展开） |
| 诊断 | `E-FORMAT-TYPE`（类型不支持）；`E-FORMAT-NEEDS-FORMAT`（`@` 字面量存进非 Format 位置）；`E-FORMAT-MISUSE`（入口收到普通字符串等）；`E-PARSE-EXPR`（`@` 后无名字 / `@{}` 不完整或含语句 / `@` 在字符串外）；`E-RESOLVE-UNDEFINED`（`@name` 未定义） |
| 测试（2027-01-01） | `checks.rs`：`format_builds_string_from_interpolation`、`print_writes_formatted_output`、`format_into_writes_bytes_and_reports_size`、`format_interpolates_floats`、`print_float_special_and_large_values`、`format_and_print_interpolate_bool_variables`、`at_brace_accepts_str_values`、`format_literal_cannot_be_stored`、`interpolation_rejects_assignment_statements_and_trailing_tokens` 等；`crates/lanc/tests/at_format.rs` 5 tests（字符串外 `@`、`@@`+插值混用、`@name`/`@{expr}`、空 `@{}`/尾部 `@`、`&String` 拒绝）；`format_spec.rs` 11 tests（含 String/char 值宽度/对齐/填充、不消费、临时 String、`é` 多字节与零填充拒绝）；`ptr_format.rs` 3 tests（裸指针 `0x`/`&T` 拒绝/格式说明符拒绝/kprint IR）；`at_name_const.rs` 2 tests（`@NAME` 顶层 const：各类型/前向引用/局部遮蔽/format+format_into/-O2；数组 const 拒绝/未定义 help）；`sugar_tokens.rs` 2 tests（token 级糖形态/fmt token 流稳定） |
| 仍缺（GAP-19 条件 1 未闭） | 浮点进制（整数进制/宽度/对齐/零填充/居中/自定义填充、浮点宽度/对齐/零填充/居中/自定义填充/精度、`bool`/`str`/`String`/`char` 宽度/对齐/居中/自定义填充已落）；`Display`/用户类型；内核产物 `llvm-nm -u` 符号审计自动化（🟡 靠不实现保证）；与手册示例一致（GL-05） |

#### 13.3.7-a `@` 插值与格式化人体工程学（2026-12-14 用户要求，GAP-19）

> 用户要求：像 `@` 插值一样顺手、看着舒服。当前是阶段 A–D（`Format` 类型 + `@name`/`@{expr}`/`@@` + `print`/`format`/`format_into`/`kprint`）；**尚未达到"专业级好用"**。

**必须补齐的规则（目标形态）**：

1. **支持类型**：有符号/无符号整数、`f32`/`f64`、`bool`、`char`、`&str`/`String`、指针（十六进制；2027-01-01 已落裸指针 `*const T`/`*mut T`，安全引用不做）、用户类型（经 `Display` trait，阶段 E 后）。
2. **转义**：`@@` → 字面 `@`；`@name` 取局部/参数/顶层 `const`（字段用 `@{p.x}`）；`@{expr}` 任意表达式；嵌套/多参数规则写死。
3. **格式说明符（最小集）**：十进制/十六进制/二进制、宽度/对齐、浮点精度。语法进 05 章，诊断进 18 章；**不做** `printf` 全集中毒。
4. **四入口一致性**：`print`/`kprint`/`format_into` 必须**不建中间 `String`**（编译期展开）；`format` 才分配；不得在非 Format 入口隐式分配（`let s = "x=@x"` 仍报错，要写 `format(...)`）。
5. **错误诊断**：未定义变量、类型不支持、Format 误用、格式说明符非法，各有码 + help。
6. **性能约束**：插值展开后不得引入隐藏分配/隐藏锁/隐藏格式化；浮点格式化不得走 `snprintf`（保持现有纯指令展开）。

**验收**（GAP-19 关闭条件）：类型矩阵测试 + 四入口一致性 + 无隐藏分配（IR 断言）+ 格式说明符正/负例 + 与手册示例一致。

### 13.3.8 `str`、`CStr`、`c"..."`、`char` 与 `u8`

**R-13.3.8-a（必须）`str` 是 `ptr + len` 的字符串视图，**不是 NUL 结尾**。**
比较是"长度优先 + 逐字节"，不依赖 `strcmp`；不调用 libc。

**R-13.3.8-b（必须）`c"..."` 只在 FFI 边界产生 `CStr`；`CStr` 不能当普通字符串用。**

| 类型 | 表示 | 用途 | 现状 |
|---|---|---|---|
| `str` | `ptr + len` | 语言字符串 | 🟡 L8b-5 起**有布局**：胖指针 `{ i8*, i64 }`（`l-types`）；`let s = "abc"` 可编（作为内建字符串视图） |
| `&str` | `ptr + len` 引用 | 只读视图 | 🟡 胖指针（`{ i8*, i64 }`） |
| `String` | `ptr + len + cap`（堆） | 可增长字符串 | 🟡 **编译器内建**（L8b-6，`{ptr,len,cap}`，`String::from`/`string_push_str`/`string_free`）；**非 `core`/`alloc` crate，OOM 缺陷见 §13.3.5-i** |
| `CStr` | `*const u8` + NUL | FFI 边界 | ⬜ |
| `c"..."` | 字面量 → `&CStr` | FFI 边界 | ⬜ lexer 不支持前缀 |

**R-13.3.8-c（必须）`char` 是 Unicode 标量（4 字节），与 `u8`/`u32` 不混用：**

| 表达式 | 结果 |
|---|---|
| `let c: char = 'A'` | ✅ |
| `let b: u8 = 'A'` | ❌ `E-TYPE-MISMATCH`（无隐式转换） |
| `let n: u32 = 'A' as u32` | ✅（显式 `as`） |
| `let c: char = 65 as char` | ✅（2027-01-01 GL-04f：整数→char；须为合法标量值 0..=0x10FFFF 且非代理区，非法运行期 panic、常量上下文编译期报错；`tests/char_cast.rs` 4 tests） |
| 遍历字符串得 `char` 还是 `u8`？ | ⬜ L8 定（`chars()` 得 `char`、`bytes()` 得 `u8`） |

**R-13.3.8-d（必须）字节串与文本串分开：** 二进制/协议用 `[u8]`/`&[u8]`；文本用 `str`。
不许把 `str` 强转成 `[u8]` 再按字节改（UTF-8 不变量会被破坏）；要改就显式 `as_bytes`/`from_utf8`（L8）。

### 13.3.9 L8/L9/L10 的边界（只给契约）

| 阶段 | 内容 | 进入条件 | 契约（本章约束） |
|---|---|---|---|
| **L8** 集合/字符串 | `String`、`Vec<T>`、`[T]`/`&[T]` 切片、`Option`/`Result`、`?`、`HashMap`、arena、`Allocator` 泛型 | L7 冻结后 | 全部在 `alloc`/`std`；`core` 不含分配；`Vec`/`String` 的分配必须走 `Allocator`/`GlobalAlloc`；`try_reserve` 必须存在 |
| **L8** 分配器泛型 | `Vec<T, A>`、`Box<T, A>` | 泛型可用 | `A: Allocator` 静态分发；不许 `dyn` 分配器（v1） |
| **L8** `HashMap` | 开放寻址或链地址（实现自由） | 泛型 + `Hash` trait | 必须能指定分配器；默认 hasher 可替换 |
| **L8** arena/`Region` | 批量分配、整体释放 | 无 | `Region` 不实现 `GlobalAlloc`（它是能力式预算） |
| **L9** `dyn Trait` | 动态分发 | trait 稳定 | 对象安全规则由 06/08 定；`Write` 必须是**对象安全**的备选（阶段 E 用静态分发） |
| **L9** 闭包 | 匿名函数 + 捕获 | 借用/所有权成熟 | `Fn`/`FnMut`/`FnOnce` 三件套；捕获方式由借用检查决定 |
| **L10** 宏 | 声明式（`macro`）/过程宏？（形态待设计） | L9 完成 | **L10 宏/声明式 UI 属 1.0 必交付（阶段后置、非核心层；D103/D171/D497）**；不塞入语言核心；声明式 UI 可走库 + 编译器钩子；原“v1 不做/非目标”口径已由 D103 覆盖 |
| **L10** 声明式 UI | retained/immediate 二选一 | UI 核心库（U 轨道） | 语言只提供 `dyn`/闭包/集合，不加 UI 专用语法 |

### 13.3.10 C ABI 互操作（最小范围）

**R-13.3.10-a（必须）只做最小互操作：`repr(C)` + `extern "C"` + `core::ffi` 类型。**

| 允许 | 不允许 |
|---|---|
| `#[repr(C)]` 结构体/枚举（跨 FFI） | C++ ABI（Itanium/MSVC） |
| `extern "C" fn(…)` | 位域、varargs（用 wrapper） |
| `c_char`/`c_int`/`c_long`/`c_void`/`size_t` | 直接把 `usize` 当 C 类型传 |
| 返回 `Result` 用 `#[repr(C)]` 枚举 | 把 Man 的 `Option<T>` 直接给 C |
| `c"..."` → `&CStr` | C 源码级兼容 / 头文件解析 |
| 简单 union（以后） | POSIX/Windows 二进制兼容（⛔） |

**R-13.3.10-b（⬜）`core::ffi` 的目标类型表：**

| 类型 | 宽度（x86_64 SysV） | 对应 C |
|---|---|---|
| `c_char` | `i8` | `char`（有符号性由目标定） |
| `c_int` | `i32` | `int` |
| `c_long` | `i64`（LP64） | `long` |
| `c_void` | 无值类型 | `void` |
| `size_t` | `usize` | `size_t` |
| `c_short`/`c_uint`/`c_ulong` | 目标相关 | — |

**R-13.3.10-c（必须）复杂 C 库写 wrapper，不追求 100% 兼容**（`docs/l0/04-target-abi.md` §6）。
理由：C++ ABI/位域/varargs 任何一项都能让"兼容"变成无底洞。

---

## 13.4 表格与文法

### 13.4.1 分层 API 矩阵

| 能力 | `core` | `alloc` | `std` | 备注 |
|---|---|---|---|---|
| 标量/指针/数组/struct/enum | ✅ | ✅ | ✅ | 语言内建 |
| `Option`/`Result`/`?` | ✅（L8） | ✅ | ✅ | `?` 只用于这两个 |
| 原子/`fence`/`Ordering` | ✅（⬜） | ✅ | ✅ | 目标裁剪 |
| `Volatile<T>` | ✅（⬜） | ✅ | ✅ | MMIO |
| `MaybeUninit<T>` | ✅（⬜） | ✅ | ✅ | 未初始化 |
| `Cell`/`RefCell` | ✅（v1） | ✅ | ✅ | 内部可变性（`std::cell` 注入，作用域回调借用） |
| `memcpy`/`memset`/`memcmp` | ✅（⬜） | ✅ | ✅ | 内建/实现 |
| `panic`/`abort` | ✅（handler） | ✅ | ✅ | 链接契约 |
| `Layout`/`Allocator`/`Region` | ⛔ | ✅（⬜） | ✅ | core 无分配 |
| `Box`/`Vec`/`String` | ⛔ | ✅（⬜） | ✅ | 堆类型 |
| `Rc`/`Arc`/`Weak` | ⛔ | ⛔ | ✅（Rc/Arc/Weak v1） | 可选；Rc 单线程计数（`std::rc`），Arc 跨线程计数（`std::sync`，Send/Sync 随 T: Send+Sync）；Weak 显式名 `RcWeak`/`ArcWeak`（`downgrade`/`upgrade`）；均 64 位+分配器 |
| 文件/网络/进程/时间 | ⛔ | ⛔ | ✅（⬜） | OS 相关 |
| `print`/`log`/`format`/`kprint` | ⛔（只认 `Format`+`fmt::write`） | ⛔ | ✅（⬜） | 平台门面 |
| `stdio`/`stdout` | ⛔ | ⛔ | ✅（⬜） | 内核没有 |
| `core::ffi` 类型 | ✅（⬜） | ✅ | ✅ | C ABI |
| `HashMap`/arena | ⛔ | ✅（⬜） | ✅（⬜） | L8 |

> **现状（2026-12-14 校准）**：上表是**分层设计**，不是现状——`core`/`alloc`/`std` crate 都不存在。已经能用的是**编译器内建**（不按层归属）：原子/`fence`、`Volatile`/`Mmio`、`String`/`Vec`/`alloc`/`free`、`format`/`print`/`format_into`/`kprint`；没有 `Box`/`Option`(prelude 已内建)/`HashMap`/`std`。freestanding 下的可用性边界见 §13.3.3-a。

### 13.4.2 运行时符号表（"跑起来必须有什么"）

| 符号 | 谁提供 | 何时必需 | 现状 |
|---|---|---|---|
| `_start` | 编译器（naked 桩） | 裸机镜像 | ✅ |
| `l.<entry>` | 用户 `#[entry]` | 裸机镜像 | ✅ |
| `l.panic` | 用户 `#[panic_handler]` | 有 `Statement::Panic` 时 | ✅（`E-NO-PANIC-HANDLER` 把关） |
| `<name>_isr` | 编译器（`#[interrupt]` 桩） | 装 IDT 时 | ✅ |
| `__stack_top`/`__stack_bottom` | 链接脚本 | 桩建栈 | ✅（64 KiB） |
| `__bss_start`/`__bss_end` | 链接脚本 | 桩清 `.bss` | ✅ |
| `llvm.*.with.overflow.*` | LLVM 内建（后端展开） | 检查算术 | ✅ |
| `llvm.fabs`/`llvm.fmuladd`… | LLVM 内建 | 浮点优化 | 🟡 由后端决定 |
| `memcpy`/`memset`/`memcmp` | **`core`**（不得未定义） | 用户显式调用/未来 `core::ptr` | 🟡 **无 `core`**；语言级聚合搬运靠"不发"；但 `String`/`Vec` helper 会引用 `memcpy`（`emit.rs:135-169` 无条件 declare + helper 调用）→ freestanding 链接期未定义（§13.3.3-a） |
| `malloc`/`free` | CRT（host）；freestanding **无**（用户可注入 `#[no_mangle] extern "C" fn malloc/free`） | `alloc`/`free` 内建、`String`/`Vec` 增长 | 🟡 host 可用（直接映射 CRT）；**freestanding 未注入 → 编译期 `E-PLATFORM-NO-ALLOC`（G8-0 `alloc`/`free` 内建 + G8-5b 分配 API 全覆盖）**；注入后走用户分配器（32 位 QEMU 堆测试）；OOM 缺陷见 §13.3.5-i |
| `__stack_chk_fail` | — | 栈保护 | ⛔ freestanding 不启用 |
| `_Unwind_*`/`.eh_frame` | — | 异常展开 | ⛔ 不用（`.eh_frame` 丢弃） |
| `__libc_start_main`/`printf` | — | libc | ⛔ 禁止 |

### 13.4.3 原子与内存序（规范正文见 23 章）

> ⚠️ **2026-12-14 校准（技术错误修正）**：旧表把 `Release` 写成 `sfence`、`Acquire` 写成 `lfence` 是**错的**。
> x86 是 TSO：**release store / acquire load 就是普通 `mov` + 编译器屏障**（不需要 `sfence`/`lfence`）；`sfence` 只排 store，`lfence` 不是 acquire load 的屏障。
> 当前实现**把内存序交给 LLVM**：原子操作发 `load atomic ... <order>` / `store atomic` / `atomicrmw` / `cmpxchg`（`emit.rs:2904-2982`），`fence(order)` 发 LLVM `fence <order>`（`emit.rs:2390-2399`；order 名映射见 `:3517-3519`），由 LLVM 的 x86 后端按 TSO 正确降级。下表是"实现实际发射的 order → x86 语义"。

| `Ordering`（v1 数值） | LLVM IR 实际发射 | x86 实际指令语义 | 典型场景 |
|---|---|---|---|
| `Relaxed`（0） | `monotonic`；`fence(0)` 是 no-op | 普通 `mov`（原子性由指令/对齐宽度保证） | 计数器 |
| `Acquire`（1） | `acquire` | **load = 普通 `mov` + 编译器屏障**（x86 TSO 已保证 load 不后于后续读写；不需要 `lfence`）；独立 `fence` 只留 `#MEMBARRIER` 编译器屏障注释 | 取锁/读标志 |
| `Release`（2） | `release` | **store = 普通 `mov` + 编译器屏障**（x86 TSO 已保证 store 不早于之前读写；不需要 `sfence`）；独立 `fence` 同上 | 放锁/写标志 |
| `AcqRel`（3） | `acq_rel`（RMW） | RMW 由 `lock` 前缀（如 `lock xadd`）保证；独立 `fence` 在 x86 上仍只是编译器屏障（TSO） | `fetch_add` |
| `SeqCst`（4） | `seq_cst`；`fence(4)` → `fence seq_cst` | RMW 用 `lock` 前缀；独立 fence 是完整屏障——LLVM 23 在 x86_64 上发 `lock orl $0, (%rsp)`（与 `mfence` 等价，别把 `mfence` 写死进契约） | 强同步 |

> **指令证据（2026-12-14 第 142 轮，`crates/lanc/tests/atomics.rs`）**：`--emit-ir` 对 5 档 order 逐一断言（含 `cmpxchg` 的 `seq_cst seq_cst` 双序）；`--emit-asm -O2` 断言 acquire load/release store 是普通 `movl`、`fetch_add(acq_rel)` 是 `lock xaddl`、`cmpxchg(seq_cst)` 是 `lock cmpxchgl`、`fence(1/2/3)` 只有 `#MEMBARRIER`、`fence(4)` 是完整屏障，且**整个文件不出现 `lfence`/`sfence`**（钉死旧表错误）。

**状态**：✅ 原子类型/指令/`fence` 已内建（`AtomicU8`/`AtomicU16`/`AtomicU32`/`AtomicU64`/`AtomicUsize`/`AtomicPtr<T>`、`atomic_load/store/fetch_add/xchg/cmpxchg_u8/u16/u32/u64/usize`、`atomic_load/store/xchg/cmpxchg_ptr`、`fence(order: 0..=4)`；D57/L8b-3；2027-01-03 GL-11c R13 新增 8/16 位、`std::sync::Ordering` 枚举形式（兼容 u32 常量）、`AtomicUsize` 与 `AtomicPtr<T>`（目标指针位宽；指针值类型 `*mut T` 在调用点校验））。
⚠️**仍缺（22 章 GAP-03，未关闭）**：内存模型的**规范落地**（数据竞争定义→检查、happens-before 进借用、各目标 order 映射含 ARM、`fence` 与 ISR/`CriticalSection` 的关系、线程/`Shared`）；上面只是"实现怎么发 IR"，不是完整规范。**已落地部分（第 142–150 轮）**：`Send`/`Sync` 自动推导（`l-types`）、不可变 `static` 必须 `Sync`、原子序/对齐 IR/指令证据、并发负例与 ISR-1/2/3/5/6/7/9 检查、PIT 异步 IRQ/irqsave/嵌套 ISR QEMU 证据、`critical_section_enter()` 的 `CriticalSection` 令牌/RAII（第 150 轮；非 Copy/非 Send/非 Sync，析构恢复先前 IF）。

| 目标能力 | 允许的操作 | 不允许 |
|---|---|---|
| 有原生原子指令 | 全部 | — |
| 只有部分宽度 | 只允许受支持宽度；其余编译期报错 | 生成"看似原子"的非原子序列 |
| 无 CAS | 只允许 load/store + `fence` | `compare_exchange`/`fetch_*` |
| 无 FPU | 无浮点（或软浮点显式开关） | 默认启用 `f32/f64` |

> 上表是**目标裁剪规则**；当前实现还没有"按目标能力编译期拒绝"的检查（`E-TARGET-NO-CAS`/`E-TARGET-NO-FPU` 均不存在），见 §13.9 OQ-13-06 与 GAP-03。

### 13.4.4 格式化 sink 表

| sink | 入口 | 返回 | 分配 | 失败行为 | 层 |
|---|---|---|---|---|---|
| `String` | `format(fmt)` | `String` | ✅ 显式 | abort/panic（或 `try_format`） | `std` |
| `&mut [u8]` | `format_into(buf, fmt)` | `Result<usize, Error>` | ⛔ | 缓冲区不足 → `Err` | `core`/内核 |
| stdout | `print(fmt)` | 无 | ⛔ | abort/panic | `std`（用户态） |
| 日志 | `log(fmt)` | 无 | ⛔ | 写失败忽略或 abort（平台定） | 平台 |
| UART | `kprint(fmt)`/`console::print` | 无 | ⛔ | panic/halt | 内核 |
| 任意 | `fmt::write<W: Write>(w, fmt)` | `Result<(), Error>` | ⛔ | 由 `W` 决定 | `core` |
| 任意（可恢复） | `try_print(fmt)` | `Result<(), Error>` | ⛔ | 返回 `Err` | 平台 |

### 13.4.5 L8 集合/字符串契约表（只给契约）

| 类型 | 布局 | 分配 | 必须的 API | 不承诺 |
|---|---|---|---|---|
| `String` | `ptr + len + cap` | ✅ | `new`/`with_capacity`/`push_str`/`as_str`/`try_reserve`/`truncate`/`clear` | 小字符串优化（SSO）**不做**（影响 ABI/布局可预测性） |
| `Vec<T>` | `ptr + len + cap` | ✅ | `new`/`with_capacity`/`push`/`pop`/`as_slice`/`try_reserve`/`drain` | 不承诺增长因子（实现自由，但必须文档化） |
| `&[T]`/`&mut [T]` | `ptr + len`（胖指针） | ⛔ | `len`/`is_empty`/`get`/`get_mut`/`split_at_mut`/`iter` | 越界必须 panic（不是 UB） |
| `[T; N]` | 值类型 | ⛔ | 下标（**必须边界检查**：P0-14 已修，常量 `E-INDEX-OOB`/运行期 trap，见 12 章 §12.5.1 #13） | 无隐式转切片（要显式） |
| `HashMap<K,V>` | 实现自由 | ✅ | `insert`/`get`/`remove`/`entry` | 不承诺迭代顺序 |
| `Region` | `base + len + cursor` | 预算内 | `try_alloc`/`reset` | 不做 `GlobalAlloc` |
| `Option<T>`/`Result<T,E>` | 枚举（tag + payload） | ⛔ | `is_some`/`unwrap_or`/`?` | 不做 niche 优化（除 `Option<&T>` 特例） |

> **第 263 轮**：`vec_contains` / `vec_position`——`vec_contains(v, x) -> bool` 线性查找是否存在等于 `x` 的元素；`vec_position(v, x) -> i64` 返回**首个**匹配下标（未找到 `-1`；重复元素返回第一个）；两者**只读** `v`（可读不可变 `Vec`；`&Vec` 活跃时查找不冲突；CS 内允许）；元素仅支持**整数/`bool`/`char`/`&str`**（`&str` 按内容，复用 `@__man_str_eq`；查找值 `&str`/`&mut str`/`&String`/`&mut String` 隐式转 `&str`）；`f64`/`String`/结构体/枚举等报 `E-UNSUPPORTED`“`vec_contains` 只支持整数/`bool`/`char`/`&str` 元素，`Vec<T>` 不支持”（help：浮点/`String`/结构体/枚举查找未实现；可手写循环或用 `str_contains`/`str_find`）；查找值类型不符报 `E-TYPE-MISMATCH`（“vec_contains 的查找值需要 `i64`，却得到 `i32`”/“需要 `&str`，却得到 `i64`”）；首参非 `Vec` → “第一个参数必须是 `Vec<T>`”；元数 2；实现：`VecBuiltin::Contains`/`Position`；`Rvalue::VecContains`/`VecPosition { vec: Place, value: Operand, elem, ret }`；`emit.rs` 生成 `@__man_vec_contains_<id>(ptr %v, {ty} %x) -> i1` 与 `@__man_vec_position_<id>(ptr %v, {ty} %x) -> i64`（`entry` 读 len/datap；`&str` 预取 `%x` 的 ptr/len；循环 `i` 从 0 到 len，`%val = load {ty}`，标量 `icmp eq {ty} %val, %x`、`&str` 调 `@__man_str_eq`；命中返回 true / `i`；未命中 false / -1）；`need_eq` 扫描为 `VecContains{&str}`/`VecPosition{&str}` 置位；借用：`check_place_read(..., Shared, ...)` + 读查找值；`dce` `mark_place_read` + 读 value、纯 `operand_is_pure(value)`；运行 `r=11111 c1=true p1=1 p3=-1`（`Vec<i64>` `[10,20,30,20]`：contains 20 true、99 false、position 20=1（首个）、30=2、99=-1；空不可变 Vec contains false/position -1；`Vec<bool>`、`Vec<char>` `'é'`、`Vec<&str>` 按内容 + `&String` 隐式转；`Vec<&str>` 查 `"kiwi"` false/-1）；回归 `vec_contains_position_run_and_borrow`。
>
> **第 261 轮**：`vec_sort(v)`——原地升序**插入排序**（稳定：相等不换位；`i` 从 1 扫到 len，取出 key 后把更大元素右移一位再落位）；元素仅支持**整数**（按符号性：有符号 `sgt`、无符号 `ugt`）、**`char`**（按码位 `ugt`）、**`&str`**（按内容字节序，复用 `@__man_str_cmp`，`&mut str` 元素同样按内容）；`f64`/`f32`/`bool`/`String`/结构体等报 `E-UNSUPPORTED`“`vec_sort` 只支持整数/`char`/`&str` 元素，`Vec<T>` 不支持”（help：浮点/`bool`/`String`/结构体排序未实现；可先转成可排序键或手写排序）；`v` 须可变 `Vec<T>` 地点；不分配、不析构；CS 内允许（只比较/搬移，无分配）；`emit.rs` 生成 `@__man_vec_sort_<id>(ptr %v)`（`len<2` 早退；`&str` 元素调用 `@__man_str_cmp` 并在 `need_str_cmp` 扫描时为 `VecSort{&str}` 置位）；借用：写 Vec 地点（活跃切片/`&Vec` 报 `E-BORROW-CONFLICT`“无法写入 `v`”），无其它操作数；运行 `Vec<i64>` `[3,1,4,1,5,9,2,6]`→`[1,1,2,3,4,5,6,9]`、`Vec<u64>` `[5,1,9,3]`→`[1,3,5,9]`、`Vec<i32>` `[7,-3,0,-1]`→`[-3,-1,0,7]`、`Vec<char>` `['z','é','a','z']`→`['a','z','z','é']`、`Vec<&str>` `["pear","apple","fig","apple","é"]`→`["apple","apple","fig","pear","é"]`、空/单元素 no-op、排序后可继续 `vec_push`；回归 `vec_sort_run_and_borrow`。
>
> **第 260 轮**：`vec_retain` / `vec_swap_remove` + `&mut v[i]` 更正——`vec_retain(v, pred)` 用 **fn 指针回调** `pred: fn(T) -> bool`（命名函数或 fn 指针变量；闭包不隐式转 fn 指针）原地**稳定**筛选：双指针（i 读、w 写，w<=i）对每个元素调 `pred`，为真保留到 w 并 w++，最后 `len = w`；**仅 Copy 元素**（整数/浮点/bool/char/指针/引用/全 Copy 数组/元组/结构体；`Vec<String>` 等 owned 元素报 `E-UNSUPPORTED`“`vec_retain` 只支持 Copy 元素”）；不分配；CS 内报 `E-CS-EFFECT`“`vec_retain` 会调用回调（可能分配/未知效果）”；`vec_swap_remove(v, index) -> T`：`index < len` 否则 panic；取出 index 处元素返回；若 `index != len-1` 把**最后一个元素搬到 index**；`len -= 1`；不分配、不析构（owned 元素 move 语义：返回被移除元素、末尾移入槽位；`Vec<String>` 可 `let y = vec_swap_remove(t, 0usize)` 后 `string_eq_str(y, ...)`、剩余元素继续 `vec_pop`）；CS 内允许（只搬移）；实现：`VecBuiltin::Retain`/`SwapRemove`；`Rvalue::VecRetain { vec, pred, elem, ret }`/`VecSwapRemove { vec, index, elem, ret }`；`check.rs` 用 `self.types.intern(TyData::Fn { params: vec![elem], ret: bool })` 构造期望谓词类型并用 `expect` 诊断（`fn(i64) -> i64` 报“vec_retain 的谓词需要 `fn(i64) -> bool`，却得到 `fn(i64) -> i64`”）；`emit.rs` 生成 `@__man_vec_retain_<id>(ptr %v, ptr %pred)`（`%keep8 = call i8 %pred({ty} %val)`；bool 返回 i8 0/1；`&str` 等胖引用 `T` 也按 `{ i8*, i64 }` 传值）与 `@__man_vec_swap_remove_<id>(ptr %v, i64 %idx) -> {ty}`；借用：两项写 Vec 地点（对活跃切片/`&Vec` 报 `E-BORROW-CONFLICT`“无法写入 `v`”），`pred`/`index` 只读；
>
> **更正（第 260 轮核实）**：此前待修/说明里写的“`&mut vec[i]`/`&mut a[i]` 单元素可变引用未做”**不准确**——`&mut v[i]`、`&mut a[i]`、`&mut p.x`、`&mut s[i]`（切片下标）**已可用**（随地点引用 + `&mut` 投影；`let r: &mut i64 = &mut v[0]; *r = 9i64`；借用按 v1 词法：`r` 活着时不能读写 `v`，用 `if true { }` 或函数作用域收窄；Man 没有裸 `{ }` 块语句）。本轮回归 `vec_mut_elem_refs_still_work` 覆盖。
>
> **第 259 轮**：`str_trim` / `str_rfind` / `&mut str` 读重借——`str_trim(s) -> &str` 去掉两端 ASCII 空白（空格 `0x20`/TAB `0x09`/LF `0x0A`/CR `0x0D`；ASCII 空白不会出现在 UTF-8 多字节序列内部，按字节裁剪仍落字符边界）；返回原串子视图（不分配、不改原串；`helper @__man_str_trim(ptr, i64) -> { i8*, i64 }`）；`str_rfind(a, b) -> i64` 最后一个匹配的字节下标（未找到 -1；空 b 返回 `a` 的长度，与 `str_find(a,"")==0` 对称；helper `@__man_str_rfind` 从 `alen-blen` 往回扫）；两者实参 `&str`（`&String`/`&mut String` 隐式转）且**第 259 轮起 `&mut str` 可按只读 `&str` 重借**（`str_eq`/`str_contains`/`str_starts_with`/`str_ends_with`/`str_find`/`str_rfind`/`str_trim` 与 `==`/`!=`/`<`/`<=`/`>`/`>=` 的 `&str` 与 `&mut str` 混合比较均可；只按读取操作数登记，不产生新借用事实；`&mut s`/`&s` 活着时写 String 仍冲突）；`str_trim` 结果不额外登记借用事实（沿用视图/切片同一 v1 词法规则：显式绑定 `&str` 视图后写源仍冲突；`str_trim((&s) as &str)` 这类临时视图接住后马上写源是已知派生视图限制）。
>
> **第 258 轮**：`Vec` 原地编辑内建——`vec_reverse(v)`（原地反转任意 T；栈缓冲按元素字节交换；不分配、不析构）；`vec_drain(v, start, end)`（移除 `[start, end)`：owned 元素在区间内逐个析构 `__man_drop_<id>`，`memmove` 尾部左移，`len -= end-start`；`0 <= start <= end <= len` 否则 panic；不分配）；`vec_truncate(v, new_len)`（`new_len < len` 时析构 `[new_len, len)` 并截断；`new_len >= len` 为 no-op；不分配）；`v` 须可变 `Vec<T>` 地点；helper `@__man_vec_reverse_<id>` / `@__man_vec_drain_<id>` / `@__man_vec_truncate_<id>` 按元素类型生成（`__man_drop_<id>` 经 `collect_drop_types` 按需生成）；`vec_drain` 的 `%cnt==0` 跳过 memmove（空 Vec 不碰 null）；CS 内：reverse 允许，drain/truncate 仅当元素 drop glue 可能释放堆内存时报 `E-CS-EFFECT`（与 `Statement::Drop` 同口径）。
>
> **第 257 轮**：`String` 编辑内建——`string_pop(s) -> char`（移除并返回最后一个 UTF-8 字符；空串 panic；只改 len、不分配）；`string_remove(s, byte_idx) -> char`（移除 `byte_idx` 起一个字符；`byte_idx < len` 且须为 UTF-8 字符起始边界，否则 panic；memmove 左移尾部、不分配）；`string_insert(s, byte_idx, ch)`（在 `byte_idx` 处插入一个字符；`byte_idx <= len` 且须字符边界，否则 panic；经 `@__man_string_reserve` 增长后 memmove 右移；可能分配/CS 内报 `E-CS-EFFECT`）；`idx` 为 `usize` 字节下标；`s` 须可变 String 地点；helper `@__man_string_pop`/`@__man_string_remove`/`@__man_string_insert` 按需发射；UTF-8 编解码按 1–4 字节。
>
> **第 255 轮**：`str` 谓词/查找内建——`str_contains(a, b)`/`str_starts_with(a, b)`/`str_ends_with(a, b) -> bool`（按字节子串/前缀/后缀；空 needle 恒真）；`str_find(a, b) -> i64`（首个匹配的字节下标；未找到 -1；空 needle 0；UTF-8 有效输入下命中必在字符边界）；两个实参 `&str`（`&String`/`&mut String` 隐式强转；`&mut str` 第 255 轮仍不接受，**第 259 轮起可按只读 `&str` 重借**）；只读、不分配；helper `@__man_str_pred`（kind 0/1/2）与 `@__man_str_find` 按需发射。
>
> **第 253 轮**：`String` 字符/截断/缩容内建——`string_push_char(s, ch)` 把 `char` 按 UTF-8 编码（1–4 字节）追加（可能分配，增长/OOM 语义同 `string_push_str`；emojis/中文可用）；`string_truncate(s, new_len)` 截断到 `new_len`（须 `<= len` 且为 UTF-8 字符边界，否则 panic；只改 len、不分配）；`string_shrink_to_fit(s)` 在 `cap > len` 时缩到 `len`（`len==0` 释放缓冲 → ptr=null/cap=0；否则 malloc+memcpy+free，失败 panic；可能分配/释放）；写 String 地点走借用检查；`s` 须可变地点；`ch` 须 `char`、`new_len` 须 `usize`。
>
> **第 252 轮**：`String` 容量/清空内建——`string_capacity(s) -> usize` 读 cap；`string_reserve(s, additional)` 保证 `cap >= len + additional`（`len+add` 溢出/OOM panic；容量倍增，够用不分配）；`string_try_reserve(s, additional) -> bool`（不 panic；溢出/malloc 失败返回 false 且 String 不变）；`string_clear(s)` 置 `len=0`（保留容量、不分配）；写 String 地点走借用检查（同 `string_push_str`）；`string_reserve`/`string_try_reserve` 计入“可能分配”（CS 内 `E-CS-EFFECT`、`#[no_alloc]` 拒绝）。
>
> **第 251 轮**：`&mut base[a..b]` → `&mut [T]` 可变切片（数组/Vec/`&mut [T]` 基；写穿 `s[i] = x`；独占借用，活着时改/读基或 `vec_push` 冲突；非可变基 `E-ASSIGN-IMMUTABLE`；`&str`/`String` 只读）；`&base[a..b]` 与 `base[a..b]` 同义。
>
> **第 250 轮**：`String` 直接切片 `s[a..b]`（`&String`/`&mut String` 基亦可）→ `&str`，与 `&str` 切片共用 `@__man_str_slice_<u8>`（UTF-8 字符边界/越界/逆序 trap）；`string_push_str(s, ..)` 补写地点借用检查；`(&s) as &str` 等强转的借用事实沿 `StrFromString`/`Cast` 链传播到真正持有视图的局部（修 `(&s) as &str` 后改 `s` 悬垂）。
>
> **2027-01-01（GL-04f / GAP-33 F8）**：开区间切片 `s[i..]`/`s[..j]`/`s[..]`——缺省 start 去糖为 0、缺省 end 取 base 的 len（`&str`/`String` 字节、`Vec<T>`/`&[T]` 元素、`[T; N]` 取 N），不引入隐藏调用/分配；`&str`/`String`/`&String`/数组/Vec/`&[T]`/`&arr[..]`/`&mut m[..]` 均可用（`&str`/`String` 仍按 UTF-8 字符边界/越界 trap）；`@{}` 可直接 `@{s[2..]}`；`tests/open_slice.rs` 4 tests。
> **现状（2026-12-14 校准；第 223/224/225 轮补充）**：L8b/L8c 已落**编译器内建子集**：`String`（`String::from`/`string_push_str`/`string_free`/`string_eq`）、`Vec`（`vec_new/len/push/pop/get/set/free`）、`alloc`/`free`；切片 `&[T]`/`&[T;N]` 已可传参/下标/遍历。**第 223 轮起 `Vec<T>` 下标 `v[i]`（读）/ `v[i] = x`（写）可用**：仅 **Copy 元素**、下标须 `usize`、运行期查 `len` 越界 trap；非 Copy 元素（`Vec<String>` 等）明确报 `E-UNSUPPORTED`（用 `vec_pop`/`vec_set` 或 `Vec<&T>`）；**第 224 轮起 `&Vec<T>` / `&mut Vec<T>` 下标也可用**（同规则：Copy 元素、`usize` 下标、越界 trap；`&Vec` 写元素报 `E-ASSIGN-IMMUTABLE`；**第 241 轮起 `&&Vec<T>` 等引用链下标也可用**——逐层解引用到 `Vec`，规则同上：Copy 元素、`usize` 下标、越界 trap）。**第 225 轮起 `Vec` 非 Copy 元素所有权收紧**：`vec_get` 只允许 Copy 元素（非 Copy → `E-UNSUPPORTED`：复制 owned 值曾双 free；用 `vec_pop`/`Vec<&T>`）；`vec_set` 对 owned 元素先析构旧值再存新值；`vec_pop` 把 owned 元素 move 给调用方；`Vec<&T>` 作只读视图。**第 226 轮起 `vec_clear`/`vec_free` 支持 owned 元素**：MIR 携带元素类型，先逐个析构 `[0..len]` 元素再归零/释放（`vec_clear` 保留 cap 可复用；`vec_free` 仍须 `unsafe`，释放后由 move 检查防止作用域结束双析构）；Copy 元素行为不变。**第 227 轮起新增 `vec_insert(v, index, value)`（`0 <= index <= len`；可增长；owned 值 move 进）与 `vec_remove(v, index) -> T`（`index < len`；owned 元素 move 出；其余元素 memmove 移位）；越界 trap；`vec_insert` 可能分配故 CS 内报 `E-CS-EFFECT`，`vec_remove` 不分配**。**第 234 轮起 `vec_capacity(v) -> usize`（读 cap）、`vec_reserve(v, additional)`（保证 `cap >= len + additional`，按需倍增；`len+additional` 溢出 panic；CS 内报 `E-CS-EFFECT`）、`vec_shrink_to_fit(v)`（`cap > len` 时缩到 `cap == len`；`len == 0` 释放缓冲 cap=0；CS 内报 `E-CS-EFFECT`）**；**第 236 轮起 `vec_with_capacity(n) -> Vec<T>`**（预分配容量 n；T 由期望类型决定；n==0 不分配；n 过大/乘法溢出/OOM panic；CS 内报 `E-CS-EFFECT`）；**第 245 轮起 `vec_try_reserve(v, additional) -> bool`**（像 `vec_reserve` 但**不 panic**：成功返回 true；`len+additional` 溢出/分配失败返回 false，Vec 内容与容量不变；`v` 须可变地点；可能分配，CS 内报 `E-CS-EFFECT`；`#[no_alloc]`/ISR 视为分配）；**2027-01-01 GL-11c：`vec_try_with_capacity(n) -> Option<Vec<T>>`**（可失败预分配：`Some` = `{buf, 0, n}`、`n==0` 不分配；`usize::MAX/size` 溢出或 malloc 失败 → `None`（**不 panic**）；`T` 由 `Option<Vec<T>>` 上下文决定、无上下文 `E-INFER-AMBIGUOUS`；`n` 须 `usize`；可能分配，CS 内 `E-CS-EFFECT`、`#[no_alloc]`/ISR 视为分配；目标 `Result<Vec<T>, AllocError>` 待 GL-08 G8-0 的 `AllocError`/`try_alloc`）；**第 237 轮起 `v[a..b]` 切片**（`Vec<T>` → `&[T]` 视图；仅 Copy 元素；`a/b` 须 `usize`；`a <= b <= len` 否则 trap；基须 `Vec<T>` 地点；**第 241 轮起 `&Vec`/`&mut Vec`/`&&Vec` 引用链基切片可用**（逐层解引用到 `Vec`；`r[1..3]`/`rm[1..3]`/`rr[1..3]`；返回仍 `&[T]` 只读视图）；**第 243 轮起数组 `[T; N]`、`&[T; N]`、`&[T]`/`&mut [T]` 也可切片/再切片**（`a[1..3]`/`r[2..4]`/`xs[1..4]`/`xs2[0..2]`/Vec 切片再切 `vs[1..3]`；运行期 `a<=b<=len` 否则 trap；仅 Copy 元素；数组/切片基须地点）；**第 244 轮起 `&str`/`&mut str`/`&&str` 切片 `s[a..b]` → `&str`**（字节偏移；`a<=b<=len` 且 a/b 须 UTF-8 字符边界，否则 panic；base 须地点——字面量直接切 `E-UNSUPPORTED`；`String` 基 `E-TYPE-MISMATCH`；结构体基仍不支持）；**第 246 轮起 `&str`/`&mut str` 的 `<`/`<=`/`>`/`>=` 按字节字典序**（逐字节无符号；全同比长度；`&str` 与 `&mut str` 混合仍 `E-TYPE-MISMATCH`；`String`/`&[T]`/结构体拒绝）；切片借用活到持有者释放——期间写 Vec 报 `E-BORROW-CONFLICT`；`&mut Vec` 切片活着时经 `rm[i] = x` 写也报 `E-BORROW-CONFLICT`；`&&Vec` 切片/下标同规则）。**不是** `core`/`alloc` crate；`drain`/`retain`/`vec_iter` 等仍未实现；**HashMap（GL-11c R36/R38/B2-R2）**：仅 `HashMap<i64, i64>` 第一刀（`hashmap_new/insert/get/contains/remove/len/clear/with_capacity/capacity/reserve/keys/values/entries/get_or_insert/shrink_to_fit/try_reserve`）；**2027-01-01 增 `hashmap_try_with_capacity(n) -> Option<HashMap<i64, i64>>`**（可失败预分配：`Some` 成功、`None` = 过大/表容量溢出/malloc 失败（**不 panic**）；`n` 须 `usize`；结果须 `Option<HashMap<i64, i64>>` 上下文、无上下文 `E-INFER-AMBIGUOUS`；可能分配，CS 内 `E-CS-EFFECT`、`#[no_alloc]`/ISR 视为分配；目标 `Result<..., AllocError>` 待 GL-08 G8-0）；**2027-01-01：HashMap 直接 `for` 迭代**（`for (k, v) in m`/`&m`/`&mut m`/Box 链；快照式：先 `hashmap_entries(m)` 复制 `(i64, i64)` 键值对，顺序未定义，循环内改 `m` 不影响本轮迭代；`for x in m` 单变量得 `(i64, i64)`；不消费 `m`）；分配失败语义见 §13.3.5-i。`[T; N]` 越界已由 P0-14 改为"常量 `E-INDEX-OOB` + 运行期 trap"（12 章 §12.5.1 #13）。

### 13.4.6 C ABI 边界表

| 边界 | Man 侧 | C 侧 | 规则 |
|---|---|---|---|
| 函数 | `extern "C" fn f(a: c_int) c_int` | `int f(int)` | 符号不 mangle；按 C 约定 |
| 结构体 | `#[repr(C)] struct S { … }` | `struct S { … }` | 字段顺序/对齐一致 |
| 枚举 | `#[repr(C)] enum E { … }` | `enum`/`int` | tag 宽度按目标 C |
| 字符串 | `&CStr` / `c"..."` | `const char*` | NUL 结尾、仅边界 |
| 缓冲 | `*mut u8` + `usize` | `void*` + `size_t` | 显式长度 |
| 错误 | `#[repr(C)] enum Err { … }` | `int`/`enum` | 不用 `Result<T,E>` 直传 |
| 回调 | `extern "C" fn(…)` 指针 | 函数指针 | 需要函数指针（⬜） |

### 13.4.7 运行时诊断码（与仓库核对）

| 码 | 触发 | 现状 |
|---|---|---|
| `E-NO-PANIC-HANDLER` | 有失败路径无 handler | ✅ `codes.rs:133` |
| `E-FORMAT-TYPE` | `@{expr}` 类型不支持 | ✅ |
| `E-FORMAT-NEEDS-FORMAT` | `let s = "x=@x"` | ✅ |
| `E-FORMAT-MISUSE` | `Format` 当普通值 | ✅ |
| `E-UNSUPPORTED` | 分配器/字符串内建的类型或参数不合法；freestanding 下不可用的内建 | ✅ |
| `E-ATTR-UNSUPPORTED` | `global_allocator`/`opaque`/`derive`（v1 仅 `Clone`）/`cfg`/`driver`/`task`/`fault_handler` 等（`no_alloc`/`no_mangle`/`link_section` **已实现**，不在此列） | ✅ |
| `E-ATTR-VALUE` | `repr(align(N))` 非法 | ✅ |
| `E-UNSAFE-REQUIRED` | `static mut` 访问未包 `unsafe`；`asm!` 不在 unsafe 上下文 | ✅ |
| `E-STD-NOT-AVAILABLE` | `--target *-none` 下 `use std` | ⬜ 建议（`std` crate 本身不存在） |
| `E-ALLOC-IN-NO-ALLOC` | `#[no_alloc]` 调用链里有分配 | ⬜ 建议（当前违规走 `E-UNSUPPORTED`） |
| `E-ALLOC-FAILED` | 可恢复分配失败（`try_*`） | ⬜ 建议（当前 OOM 静默，见 §13.3.5-i） |
| `E-TARGET-NO-CAS`/`E-TARGET-NO-FPU` | 目标不支持原子/浮点 | ⬜ 建议 |
| `E-FFI-CSTR-NOT-NUL` | `c"..."` 里有 NUL | ⬜ 建议（字面量层可查） |

---

## 13.5 语义细则与边界

### 13.5.1 逐构造三分类

| # | 构造 | 期望分类 | 当前实现 | 判定 |
|---|---|---|---|---|
| 1 | 缺 `#[panic_handler]` | freestanding【报错】；hosted 默认 abort | `E-NO-PANIC-HANDLER`（freestanding） | ✅ |
| 2 | panic 触发（内核） | 【有定义】halt/重启 | handler 自定义（测试用 `loop {}`） | ✅ |
| 3 | panic 触发（hosted，无 handler） | 【有定义】abort | ✅ 默认 abort（`@l.panic` 调 CRT `abort()`） | ✅ |
| 4 | panic handler 返回 | 【报错】 | 报错（MIR 验证器，第 133 轮） | ✅ **GAP-01 已修** |
| 5 | `Box::new` 失败（hosted） | 【有定义】abort/panic（可配） | ⬜ 无 `Box`；`String`/`Vec` 的 OOM 见 §13.3.5-i | 🟡 |
| 6 | `try_alloc`/`try_reserve` 失败 | 【有定义】返回 `Err` | ⬜ 无 `try_*` | ⬜ |
| 7 | 内核隐式分配 | 【报错】 | 🟡 `#[no_alloc]` 已实现（调用图检查；违规 `E-UNSUPPORTED`，无专用码） | 🟡 |
| 8 | `memcpy` 重叠 | 【UB】（契约：非重叠） | ⬜ 无 `core::ptr`；helper 的 memcpy 是内部实现 | ⬜ |
| 9 | `memcpy` 在 freestanding 下未定义 | 【报错】链接期 | 🟡 语言级聚合搬运不引 `memcpy`；但 `String`/`Vec` helper 会引 → 链接期未定义（§13.3.3-a）；无自动化测试 | 🟡 |
| 10 | 原子操作缺 `Ordering` | 【报错】 | 内建 `atomic_*` 强制编译期常量 order（0..=4） | ✅ |
| 11 | 无 CAS 目标用 `compare_exchange` | 【报错】 | ⬜ 无目标能力裁剪（GAP-03） | ⬜ |
| 12 | MMIO 写被优化掉 | 【错值】（比 UB 更糟：看起来正常） | ✅ D57 `Volatile`/`Mmio` 已发 volatile load/store（不会删）；但语义未进规范/审计（GAP-03/07） | 🟡 |
| 13 | 读 `MaybeUninit` 未初始化 | 【UB】 | 无类型（`static mut` 零初始化绕开） | ⬜ |
| 14 | `Drop` 在 panic 时不执行 | 【有定义】（已声明） | ✅ 与 `panic=abort` 一致 | ✅ |
| 15 | `str` 当值使用 | 【有定义】（L8b 起胖指针） | 可编（`{ptr,len}`）；不再 `E-UNSUPPORTED` | ✅（历史说法已删） |
| 16 | 想存字符串 | 【有定义】`String`/`String::from`（编译器内建） | ✅ 可编；OOM 缺陷见 §13.3.5-i | 🟡 |
| 17 | `let s = "x=@x"` | 【报错】`E-FORMAT-NEEDS-FORMAT` | ✅ | ✅ |
| 18 | `Format` 当参数/返回/字段 | 【报错】`E-FORMAT-MISUSE` | ✅ | ✅ |
| 19 | `char` 当 `u8` 用 | 【报错】类型不匹配 | ✅（无隐式转换） | ✅ |
| 20 | `65 as char`（非法标量值） | 【报错】（常量）/【有定义】（运行期 panic） | ✅ 2027-01-01：`整数 as char` 合法；非法标量值运行期 panic、常量上下文编译期报错（`tests/char_cast.rs` 4 tests） | ✅ OQ-13-07 已闭 |
| 21 | `c"..."` 里有 `\0` | 【报错】 | 不支持 `c"..."` | ⬜ |
| 22 | `print` 写失败 | 【有定义】abort/panic 或 `Err` | `print` 已实现（host）；失败行为未规范化 | 🟡 |
| 23 | `format_into` 缓冲不足 | 【有定义】`Err` | ✅ 已实现（`Result<usize, Error>`）；错误值形状待定 | 🟡 |
| 24 | 分配失败（`String::from`/`push_str`/`Vec` 增长） | 【报错】/【有定义】 | **静默错值/UB**：null 返回 `zeroinitializer` 或未检查 | 🔴 **已知缺陷（GAP-17，§13.3.5-i）** |

### 13.5.2 正例 / 反例

| 规则 | 正例 | 反例（必须能失败） |
|---|---|---|
| `memcpy` 不进 freestanding | 语言级聚合赋值只有 load/store | 手工把聚合搬运改成 `llvm.memcpy` → `llvm-nm -u` 出现 `memcpy`，链接失败（`String`/`Vec` helper 已会引，见 §13.3.3-a） |
| panic 契约 | 有 handler 可编 | 删 handler → `E-NO-PANIC-HANDLER`；`fn p() {}` 返回型 → 报 `E-PANIC-HANDLER-RET`（第 133 轮 GAP-01 关闭） |
| `E-FORMAT-NEEDS-FORMAT` | `format("x=@x")` 通过 | `let s = "x=@x"` → 报错 |
| `Format` 不可存 | 传给 `format`/`print` | `let f: Format = …` → `E-FORMAT-MISUSE` |
| `str` 不是 NUL 结尾 | `str` 是 `{ptr,len}` 胖指针 | 把 `str` 当 `*const u8` 传给 C → 类型不匹配 |
| `char`/`u8` 分离 | `'A' as u32` 显式 | `let b: u8 = 'A'` → 类型错误 |
| 内核无 stdout | `kprint` 走 UART | 把 `print` 绑到 `stdout` → 内核里链 `printf` |
| OOM 必须可见 | （目标形态）`try_*` 返回 `Err` | 当前 `String::from` malloc 失败 → **返回空 String**（§13.3.5-i，反例暴露缺口） |

### 13.5.3 UB 边界（`core` 必须关住的盒子）

| 盒子 | 允许的 UB 契约 | 谁负责检查 |
|---|---|---|
| `unsafe` 裸指针解引用 | 指针必须有效/对齐/可读 | 用户（域检查只限制 user 域） |
| `MaybeUninit::assume_init` | 必须真的初始化过 | 用户 |
| `memcpy`/`copy_nonoverlapping` | 非重叠 + 长度正确 | 用户 |
| `Volatile::read/write` | 地址必须是设备/有效内存 | 用户 |
| `transmute`（未来） | 大小相同 + 位型合法 | 用户 |
| 原子序 | 必须用足够的 `Ordering` | 用户（`SeqCst` 是保守选择） |
| `asm!` | RSP/RBP/寄存器契约 | 用户（文档 + 未来检查） |

**目标规则：安全子集里不存在 UB；GAP-01/GAP-02 已关闭（第 133/138 轮）** —— GAP-02 由按块数据流 + 投影 provenance-lite + 枚举读 + 临时借用作用域关闭（42 例反例，见 22 章 §5）；属性仍默认关。上表每一条**设计上**都必须包在 `unsafe` 里，并且有 `#[unsafe(reason)]` 账本（`lanc audit unsafe`）；GAP-03/07 关闭前仍不得对外宣称"安全子集无 UB"。

### 13.5.4 与 C 的边界语义

| 情形 | 规则 |
|---|---|
| C 传 `char*` 给 Man | 只能收 `&CStr`/`*const c_char`，不许收 `&str` |
| Man 传 `str` 给 C | **禁止**（没有 NUL 终止保证）；必须显式 `CString`（L8） |
| C 回调进 Man | 需要函数指针（⬜ L9）；现在只能用 asm 取符号 |
| C 的 `int` 宽度 | 用 `c_int`，不用 `i32` 冒充 |
| 结构体填充字节 | 不逐字节比较；用字段比较 |

---


> **D508 省 token 归档（非规范，默认不读）**：原 §13.6–§13.10（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 原文见 [archive/token-slim-2027-01-01/13-运行时、core与标准库.md](../docs/l9.5/archive/token-slim-2027-01-01/13-运行时、core与标准库.md)。规范正文见上文；当前口径见 19 D505/D507/D508。
