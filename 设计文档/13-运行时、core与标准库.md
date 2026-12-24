# 13 运行时、core 与标准库

> 性质：规范正文（运行时契约；`core`/`alloc`/`std` 尚不存在，实现现状逐条标注）
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次大改：2026-12-14（对齐事实、去自评、去多真源、标 GAP）

> **本章地位**：回答「Man 程序跑起来时，除了用户代码还有哪些东西必须存在」。
> 上游是 12（代码生成会发出哪些符号）；下游是 14（安装包里带什么）、17（L8–L10 排期）。
>
> **一句话**：`core` 是**语言的运行时契约**（不是库的附属品）——它必须能在没有 OS、没有 I/O、没有分配器的目标上自洽；
> `alloc` 与 `std` 是**可选层**，谁想用谁显式引入。

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 设计已定；`core`/`alloc`/`std` crate **仍不存在**（§13.6.1）。编译器已落 L8b/L8c 部分内建：`String`/`Vec`/`alloc`/`free`、`AtomicU32/U64`+`atomic_*`+`fence`、`Volatile<T>`/`Mmio<T>`、`format`/`print`/`format_into`/`kprint`（**均非 `.man` 库，是编译器内建**；**GL-11c R25（2026-12-19）`Box<T>` 第一刀 + R26 收尾**：`box_new`/`Box::new`、`*b` 读写（写需 `let mut b`）、`&*b`/`&mut *b`、`box_take(b)`、`b.field` 自动解引用（Copy/纯数据字段）、元素 drop glue（先析构元素再 free 外壳）；R26 起支持 `Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/含堆聚合（move 进堆）；`*b` 移出非 Copy 值、`*b =` 非 Copy 写回、`Box<dyn Trait>`/模式解构、`HashMap`/async/事件循环/TLS/threads 仍缺；见 `docs/l9.5/gl-11c-box-2026-12-19.md`、`docs/l9.5/gl-11c-box-owned-2026-12-19.md`、03/18 BI-29；s` crate 形态**）；OOM/符号边界缺陷见 §13.3.3-a、§13.3.5；内存模型/原子序见 22 章 GAP-03 |
| 事实基线 | **测试数以 `status/manifest.json` 为准（本文校准 2026-12-14）**；`crates/` 下只有编译器，无运行时 crate。历史：827 条（2026-12-11，`5e7b482`），不是当前值 |
| 主要证据 | `crates/l-codegen-llvm/src/emit.rs`（`l.panic`/`llvm.*`）、`crates/l-types/src/lib.rs`（`Format`/`Str`/`Cap`）、`crates/l-hir/src/{check,resolve}.rs`、`crates/lanc/src/main.rs`（freestanding/`--kernel-only`）、`crates/lanc/tests/{qemu,interrupts,usermode,checks}.rs` |
| 设计来源 | 原文档 §3.2、§5.8、§5.9、§7.7、§7.8、§8.3、§13.2–§13.4；仓库 `docs/l0/02-memory-model.md`、`docs/l0/03-type-system.md` §2.2、`docs/l5/formatting-design.md`、`docs/spec/volatile-v0.5-draft.md` |
| 状态标记 | ✅ 已实现且有测试 · 🟡 部分 · ⬜ 计划 · ⛔ 明确不做 · ⚠️ 未核实/冲突 |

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
| D2 | `memcpy`/`memset` 在 freestanding 下不是未定义符号 | 🟡 靠"不用 memcpy"实现（整体 load/store），无运行时实现；`String`/`Vec`/`alloc` 用到时仍会引 `malloc`/`free`/`memcpy` → 链接期未定义符号（§13.3.3-a） |
| D3 | `#[panic_handler]` 是链接契约，缺了编译期报错 | ✅ `E-NO-PANIC-HANDLER`；✅ handler 不可返回由 MIR 验证器检查（`E-PANIC-HANDLER-RET`，第 133 轮） |
| D4 | `Format` 进类型系统、`@` 可解析、误用有码 | ✅ |
| D5 | `print`/`format`/`kprint` 可用 | 🟡 编译器内建已实现（L5-format B/C/D：`format`/`print`/`format_into`/`kprint`，非 `core`/`std` crate；`fmt::write<W>` 阶段 E 未做） |
| D6 | `str` 有布局、可存可传 | 🟡 `str` = `{ptr,len}` 胖指针（L8b-5）；`String`/`Vec` 为编译器内建（L8b/L8c，OOM 缺陷见 §13.3.5） |
| D7 | 有 `core`/`alloc`/`std` crate | ⬜ **本仓库尚不存在**（只有编译器内建 helper） |
| D8 | 原子/`Volatile`/`MaybeUninit` 可用 | 🟡 `AtomicU32/U64`/`atomic_*`/`fence` + `Volatile<T>`/`Mmio<T>` 已内建（D57/L8b）；`MaybeUninit` ⬜ |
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
- `crates/l-codegen-llvm/src/emit.rs:135-138` **无条件**发射三条声明：`declare void @llvm.memcpy...`、`declare ptr @malloc(i64)`、`declare void @free(ptr)`（即使 freestanding 程序完全不用它们）。
- L8b/L8c 的 `String`/`Vec`/`alloc` 内建会生成引用 `malloc`/`free`/`llvm.memcpy` 的 helper（`__man_string_from`、`__man_string_push_str`、`__man_vec_*`；`emit.rs:141-169`、`1096-1129`、`1306+`）。**因此 freestanding 下用 `String`/`Vec`/`alloc` → 链接期未定义符号**（`ld.lld: undefined symbol: malloc/free/memcpy`），是**显式链接失败**，不是静默错值；但 `--emit-ir`/`--kernel-only` 不链接，问题只在最终产镜像那一步暴露。
- 没有编译期诊断码能提前拦"freestanding 用了分配器"这件事（`#[no_alloc]` 只能检查函数调用链上的 `alloc`/`free`，不是目标能力检查）。→ 边界登记：22 章 **GAP-17** 邻近项 + 12 章 §12.3.8-d。
- 正确口径：**freestanding 目标目前没有可用的 `String`/`Vec`/`alloc`**（因为 `core` 不存在）；不要写"freestanding 支持 String"，也不要写"用 String 会静默错值"（实际是链接错误）。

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
// 目标形态（⬜ L8/L9 完整形态；**v1 现状：具体宽度内建 + u32 常量顺序**）
enum Ordering { Relaxed, Acquire, Release, AcqRel, SeqCst }   // 目标形态，未实现
// v1 已实现（D57/L8b-3，编译器内建，不是 core crate）：
//   AtomicU32 / AtomicU64 类型；atomic_load_u32/u64、atomic_store_u32/u64、
//   atomic_fetch_add_u32/u64、atomic_xchg_u32/u64、atomic_cmpxchg_u32/u64、
//   fence(order: u32 编译期常量 0..=4；0=Relaxed 是 no-op)
struct AtomicU8  { /* 目标形态：内部表示由目标定（单字节 / 关中断保护） */ }
struct AtomicU16 { }
struct AtomicU32 { }
struct AtomicU64 { }
struct AtomicUsize { }
struct AtomicPtr<T> { }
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

⬜ 未实现（无泛型）；但它决定了 `static mut IDT: [u8; 4096]` 这类"先零初始化再逐字段写"的写法在 L8 之后应被替换成 `MaybeUninit`。

#### E. `Cell<T>` / `RefCell<T>`

**R-13.3.4-i（必须）内部可变性只有两种入口：`Cell<T>`（Copy 值，`get`/`set`/`replace`）与 `RefCell<T>`（`borrow`/`borrow_mut`，运行期借用检查）。**
`Cell`/`RefCell` 都**不是** `Sync`；跨中断/跨核共享必须用原子或显式关中断（`docs/l0/02-memory-model.md` §5）。
⬜ 未实现（无泛型）。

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
| 赋值/传参是 move | 移动后原值不可再用 | 🟡 GL-04a 已落 owned 值的 move 检查（`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`）；**R14（2026-12-19）起字段级/部分 move**：`let a = p.s`/`take(p.s)`/`return p.s` 只移走字段、剩余字段仍按 RAII Drop（逆声明序、嵌套递归）、字段可重初始化、move 检查路径感知（`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 既有码；`drop(p.s)` 仍 `E-DROP-REF` 边界）；泛型 move/`Vec` 元素级 move/Drop trait 未做（GAP-06；条件分支部分 move 仍流不敏感） |
| `Copy` 仅标量/指针/引用 | struct/enum 默认不 Copy | ✅ `TyData::is_copy`（enum 明确不 Copy） |
| `Clone` 显式 | 深拷贝必须写 `.clone()` | ⬜ |
| `Drop` 顺序：字段 → 变量逆序 | 结构化销毁 | 🟡 GL-04a：`needs_drop` + MIR `Statement::Drop` + drop glue（String→free、Vec 递归、聚合逆声明序）；**Drop trait/pattern binding 未做**（GAP-06） |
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

**R-13.3.5-f（必须）内核/嵌入式禁止隐式分配；不许 overcommit。** OOM 是可见错误，不是"神秘卡死"。
**R-13.3.5-g（必须）`ManuallyDrop<T>` 与 `mem::forget` 是显式泄漏**，只在 `unsafe` 或明确的所有权转移协议里用。
**R-13.3.5-h（⛔）不做 tracing GC、不做 cycle collector v1。** `Rc`/`Arc` 的循环泄漏是逻辑泄漏（不是 UB），文档必须写清。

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
实现：`lanc/src/main.rs::needs_panic_handler`（扫描 `Statement::Panic`）+ `main.rs:727-736`。

**R-13.3.6-b（必须）panic 符号固定 `l.panic`、无 unwinding、`panic = abort`。**
失败块是 `call @l.panic()` + `unreachable`；不生成 `.eh_frame`（freestanding 下被 `/DISCARD/`），不链 `_Unwind_*`。

**R-13.3.6-c（必须）不同环境的 handler 语义：**

| 环境 | handler 做什么 | 默认（没有用户 handler 时） |
|---|---|---|
| 内核 | 打印诊断（UART）→ `hlt`/`cli; hlt` 循环 | 不允许：必须用户提供 |
| hosted 用户态 | abort（`std::process::abort` 等价）→ 由监督者重启 | 允许**默认 abort**（⬜ 未实现默认 handler） |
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
| `@@name` | 字面量 `@name`，不是插值 | ⚠️ **无测试**（现有测试体是复制粘贴） |
| `@` 在字符串外 | 语法错误 | ⚠️ 无测试 |
| `format("x=@x")` | 返回 `String` | ✅ `format_builds_string_from_interpolation`（`String` 为编译器内建，OOM 缺陷见 §13.3.5-i） |
| `print "x=@x"` | 输出，不建中间 `String` | ✅ `print_writes_formatted_output` |
| `kprint "x=@x"` | QEMU UART 输出 | ✅ x86 freestanding（`kprint_rejected_outside_x86_freestanding` 是负例；正例在 QEMU 测试） |
| 内核产物无 `printf`/`stdout` 符号 | `llvm-nm -u` 空 | 🟡 靠不实现来保证；无自动化符号审计 |

**第 247 轮（`@{}` 接受 `&str`/`&mut str`）**：`@{}` 现在接受 `&str`/`&mut str`（变量、切片结果如 `@{s[2..5]}`、任意表达式；`&mut str` 变量也可）；lower 走既有 `FormatPart::Str`（读 `{ptr,len}` → `__man_string_push_str` / kprint 字节），`print`/`format`/`format_into`/`kprint` 自动生效。`String` 值、`&String`/`&mut String`、`&[T]`、`&&str`、`char` 等仍 `E-FORMAT-TYPE`（文案更新为“整数 / 浮点 / `str` / `&str` / `bool`”，help 提示 `String` 先转 `&str`）；类型检查与各 sink 共用，无额外限制。证据 `docs/l6/at-str-interpolation-2026-12-18.md`。

#### 13.3.7-a `@` 插值与格式化人体工程学（2026-12-14 用户要求，GAP-19）

> 用户要求：像 `@` 插值一样顺手、看着舒服。当前是阶段 A–D（`Format` 类型 + `@name`/`@{expr}`/`@@` + `print`/`format`/`format_into`/`kprint`）；**尚未达到"专业级好用"**。

**必须补齐的规则（目标形态）**：

1. **支持类型**：有符号/无符号整数、`f32`/`f64`、`bool`、`char`、`&str`/`String`、指针（十六进制）、用户类型（经 `Display` trait，阶段 E 后）。
2. **转义**：`@@` → 字面 `@`；`@name` 取同名字段/局部；`@{expr}` 任意表达式；嵌套/多参数规则写死。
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
| `let c: char = 65 as char` | ⚠️ 需范围检查（`char` 必须是合法标量值）；当前 `as char` 未定义 |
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
| **L10** 宏 | 声明式（`macro`）/过程宏？ | L9 完成 | v1 **不做**通用宏（原文档 §3.7）；声明式 UI 走库 + 编译器钩子 |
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

### 13.3.11 零多余生成（ZRG-01）的运行时/CRT 落点（D170）

- 遵循 01 章 §4.4；**不改语言语义/panic 契约**。
- 只为实际用到的 core/std/运行时功能链接；未用 locale/时间/文件/TLS/堆/格式化不引入；panic/错误/检查路径按语义保留（释放仅按显式 Profile/审计）。
- 构建 Profile：`dev`（`-g`/debug CRT/DWARF/DAP，不进 release）；`release`（无 debug/符号/debug CRT）；`embedded-min`（freestanding、无 CRT/libc、最小启动/panic；无 unwind 仅当目标/ABI 允许）。
- host 静态 CRT/动态 UCRT/自定义最小运行时为明确取舍（D53 自包含 vs 体积）；不默认牺牲零依赖；`lanc.exe` PE 图标=C+4 已知限制，非生成程序 ZRG 范围。
- 未用运行时=0；审计/最低界见 15/22；GAP-34 OPEN。
## 13.4 表格与文法

### 13.4.1 分层 API 矩阵

| 能力 | `core` | `alloc` | `std` | 备注 |
|---|---|---|---|---|
| 标量/指针/数组/struct/enum | ✅ | ✅ | ✅ | 语言内建 |
| `Option`/`Result`/`?` | ✅（L8） | ✅ | ✅ | `?` 只用于这两个 |
| 原子/`fence`/`Ordering` | ✅（⬜） | ✅ | ✅ | 目标裁剪 |
| `Volatile<T>` | ✅（⬜） | ✅ | ✅ | MMIO |
| `MaybeUninit<T>` | ✅（⬜） | ✅ | ✅ | 未初始化 |
| `Cell`/`RefCell` | ✅（⬜） | ✅ | ✅ | 内部可变性 |
| `memcpy`/`memset`/`memcmp` | ✅（⬜） | ✅ | ✅ | 内建/实现 |
| `panic`/`abort` | ✅（handler） | ✅ | ✅ | 链接契约 |
| `Layout`/`Allocator`/`Region` | ⛔ | ✅（⬜） | ✅ | core 无分配 |
| `Box`/`Vec`/`String` | ⛔ | ✅（⬜） | ✅ | 堆类型 |
| `Rc`/`Arc`/`Weak` | ⛔ | ⛔ | ✅（⬜） | 可选 |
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
| `malloc`/`free` | CRT（host）；freestanding **无** | `alloc`/`free` 内建、`String`/`Vec` 增长 | 🟡 host 可用（直接映射 CRT）；freestanding 用即未定义符号（显式链接失败）；OOM 缺陷见 §13.3.5-i |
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

**状态**：✅ 原子类型/指令/`fence` 已内建（`AtomicU32`/`AtomicU64`、`atomic_load/store/fetch_add/xchg/cmpxchg_u32/u64`、`fence(order: 0..=4)`；D57/L8b-3）。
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
> **现状（2026-12-14 校准；第 223/224/225 轮补充）**：L8b/L8c 已落**编译器内建子集**：`String`（`String::from`/`string_push_str`/`string_free`/`string_eq`）、`Vec`（`vec_new/len/push/pop/get/set/free`）、`alloc`/`free`；切片 `&[T]`/`&[T;N]` 已可传参/下标/遍历。**第 223 轮起 `Vec<T>` 下标 `v[i]`（读）/ `v[i] = x`（写）可用**：仅 **Copy 元素**、下标须 `usize`、运行期查 `len` 越界 trap；非 Copy 元素（`Vec<String>` 等）明确报 `E-UNSUPPORTED`（用 `vec_pop`/`vec_set` 或 `Vec<&T>`）；**第 224 轮起 `&Vec<T>` / `&mut Vec<T>` 下标也可用**（同规则：Copy 元素、`usize` 下标、越界 trap；`&Vec` 写元素报 `E-ASSIGN-IMMUTABLE`；**第 241 轮起 `&&Vec<T>` 等引用链下标也可用**——逐层解引用到 `Vec`，规则同上：Copy 元素、`usize` 下标、越界 trap）。**第 225 轮起 `Vec` 非 Copy 元素所有权收紧**：`vec_get` 只允许 Copy 元素（非 Copy → `E-UNSUPPORTED`：复制 owned 值曾双 free；用 `vec_pop`/`Vec<&T>`）；`vec_set` 对 owned 元素先析构旧值再存新值；`vec_pop` 把 owned 元素 move 给调用方；`Vec<&T>` 作只读视图。**第 226 轮起 `vec_clear`/`vec_free` 支持 owned 元素**：MIR 携带元素类型，先逐个析构 `[0..len]` 元素再归零/释放（`vec_clear` 保留 cap 可复用；`vec_free` 仍须 `unsafe`，释放后由 move 检查防止作用域结束双析构）；Copy 元素行为不变。**第 227 轮起新增 `vec_insert(v, index, value)`（`0 <= index <= len`；可增长；owned 值 move 进）与 `vec_remove(v, index) -> T`（`index < len`；owned 元素 move 出；其余元素 memmove 移位）；越界 trap；`vec_insert` 可能分配故 CS 内报 `E-CS-EFFECT`，`vec_remove` 不分配**。**第 234 轮起 `vec_capacity(v) -> usize`（读 cap）、`vec_reserve(v, additional)`（保证 `cap >= len + additional`，按需倍增；`len+additional` 溢出 panic；CS 内报 `E-CS-EFFECT`）、`vec_shrink_to_fit(v)`（`cap > len` 时缩到 `cap == len`；`len == 0` 释放缓冲 cap=0；CS 内报 `E-CS-EFFECT`）**；**第 236 轮起 `vec_with_capacity(n) -> Vec<T>`**（预分配容量 n；T 由期望类型决定；n==0 不分配；n 过大/乘法溢出/OOM panic；CS 内报 `E-CS-EFFECT`）；**第 245 轮起 `vec_try_reserve(v, additional) -> bool`**（像 `vec_reserve` 但**不 panic**：成功返回 true；`len+additional` 溢出/分配失败返回 false，Vec 内容与容量不变；`v` 须可变地点；可能分配，CS 内报 `E-CS-EFFECT`；`#[no_alloc]`/ISR 视为分配）；**第 237 轮起 `v[a..b]` 切片**（`Vec<T>` → `&[T]` 视图；仅 Copy 元素；`a/b` 须 `usize`；`a <= b <= len` 否则 trap；基须 `Vec<T>` 地点；**第 241 轮起 `&Vec`/`&mut Vec`/`&&Vec` 引用链基切片可用**（逐层解引用到 `Vec`；`r[1..3]`/`rm[1..3]`/`rr[1..3]`；返回仍 `&[T]` 只读视图）；**第 243 轮起数组 `[T; N]`、`&[T; N]`、`&[T]`/`&mut [T]` 也可切片/再切片**（`a[1..3]`/`r[2..4]`/`xs[1..4]`/`xs2[0..2]`/Vec 切片再切 `vs[1..3]`；运行期 `a<=b<=len` 否则 trap；仅 Copy 元素；数组/切片基须地点）；**第 244 轮起 `&str`/`&mut str`/`&&str` 切片 `s[a..b]` → `&str`**（字节偏移；`a<=b<=len` 且 a/b 须 UTF-8 字符边界，否则 panic；base 须地点——字面量直接切 `E-UNSUPPORTED`；`String` 基 `E-TYPE-MISMATCH`；结构体基仍不支持）；**第 246 轮起 `&str`/`&mut str` 的 `<`/`<=`/`>`/`>=` 按字节字典序**（逐字节无符号；全同比长度；`&str` 与 `&mut str` 混合仍 `E-TYPE-MISMATCH`；`String`/`&[T]`/结构体拒绝）；切片借用活到持有者释放——期间写 Vec 报 `E-BORROW-CONFLICT`；`&mut Vec` 切片活着时经 `rm[i] = x` 写也报 `E-BORROW-CONFLICT`；`&&Vec` 切片/下标同规则）。**不是** `core`/`alloc` crate；`drain`/`retain`/`vec_iter`/`HashMap` 等仍未实现；分配失败语义见 §13.3.5-i。`[T; N]` 越界已由 P0-14 改为"常量 `E-INDEX-OOB` + 运行期 trap"（12 章 §12.5.1 #13）。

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
| `E-ATTR-UNSUPPORTED` | `global_allocator`/`opaque`/`derive`/`cfg`/`driver`/`task`/`fault_handler` 等（`no_alloc`/`no_mangle`/`link_section` **已实现**，不在此列） | ✅ |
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
| 1 | 缺 `#[panic_handler]` | 【报错】 | `E-NO-PANIC-HANDLER` | ✅ |
| 2 | panic 触发（内核） | 【有定义】halt/重启 | handler 自定义（测试用 `loop {}`） | ✅ |
| 3 | panic 触发（hosted，无 handler） | 【有定义】abort | ⬜ 无默认 handler | 🟡 |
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
| 20 | `65 as char`（非法标量值） | 【报错】或【有定义】 | `as char` 未定义 | ⬜ OQ-13-07 |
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

## 13.6 实现落点

### 13.6.1 现状：仓库里**没有** core/std crate（平台契约见 24 章）

| 期望 | 实际 | 证据 |
|---|---|---|
| `crates/l-core`/`crates/l-std` | **不存在** | `crates/` 只有 `l-frontend`、`l-types`、`l-hir`、`l-mir`、`l-borrow`、`l-codegen-llvm`、`lanc` + 旧原型 `man-*`/`manc` |
| `lib/core/*.mans` | **不存在** | 全仓库 `*.mans` 数量 = 0（`Get-ChildItem -Filter *.mans`） |
| `MAN_STD` 环境变量 | 不存在 | 安装/doctor 未实现（L7 §18） |
| `.mans` 搜索路径 | 只有"源文件同目录" | `main.rs::load_libraries` 只读 `path.parent()` 下的 `*.mans` |

**结论**：目前所谓"运行时"有**四类**东西（2026-12-14 校准）：
1. **编译器生成的桩**（`_start`、`<name>_isr`）；
2. **用户提供的 `#[panic_handler]`**（符号 `l.panic`）；
3. **LLVM intrinsics**（`llvm.*`，后端展开）；
4. **L8b/L8c 的编译器内建 helper**：`String`/`Vec`/`alloc`/`free`、`atomic_*`/`fence`、`Volatile`/`Mmio`、`format`/`print`/`format_into`/`kprint`——它们由 `l-codegen-llvm/src/emit.rs` 发射，**直接引用 `malloc`/`free`/`llvm.memcpy`**，不是 `.mans` 库、也不是可替换的 `core`。

也就是说：**没有 `.mans` 形态的 `core`/`alloc`/`std`；能跑的内核是"用户代码 + 桩 + LLVM 内建"**（`String`/`Vec` 在 freestanding 下不可用，见 §13.3.3-a）。这是事实，不许在验收里说成"已有 core"。→ 22 章 GAP-17。

### 13.6.2 目标布局（⬜）

```text
lib/
  core/                     # 无 OS / 无 I/O / 无分配
    core.mans               # 顶层：prelude 类型与函数
    mem.mans                # memcpy/memset/memcmp/compare/swap
    atomic.mans             # Atomic*/Ordering/fence
    volatile.mans           # Volatile<T>
    maybe_uninit.mans       # MaybeUninit<T>
    cell.mans               # Cell/RefCell
    ffi.mans                # c_char/c_int/c_long/c_void/size_t/CStr
  alloc/                    # 分配器抽象 + 堆类型
    alloc.mans              # Layout/Allocator/GlobalAlloc/AllocError
    region.mans             # Region/Pool
    box.mans / vec.mans / string.mans
  std/                      # 可选；有 OS
    std.mans                # prelude、panic 默认、abort
    io.mans                 # stdout/stderr/Read/Write（文件）
    fmt.mans                # format/print/try_print（sink 组合）
    collections.mans        # HashMap/BTreeMap
    time/process/fs/net.mans
```

**包与解析**：

| 项 | 目标 | 现状 |
|---|---|---|
| 库发现 | `MAN_STD` 指向 `lib/`，编译器按 `use core::mem` 查 | ⬜ 只有同目录 `.mans` |
| 库格式 | `.mans`（免导入、顶层默认公开） | ✅ 语法已有（L5a） |
| `lib::name` 调用 | `Callee::Lib { lib, name }` → `<lib>.<name>` | ✅ codegen 已有；但 `resolve` 传的是 `NoLibraries` |
| 依赖检查 | `core` 不能 `use alloc`/`std` | ⬜ |

### 13.6.3 编译器的钩子（哪些必须由编译器认，不能放库）

| 钩子 | 为什么必须是编译器认的 | 落点 | 状态 |
|---|---|---|---|
| `Format` 类型 + `@` 插值 | 编译期解析格式串，运行期不能解析 | `l-frontend`（lexer/parser）、`l-hir`（`Format` 类型）、`l-types`（`TyData::Format`） | ✅ 阶段 A |
| `fmt::write` 展开 | 必须展开到具体 sink，不建中间对象 | `l-codegen-llvm`（`emit_string_helpers` 等） | 🟡 阶段 B/C/D 已实现；`fmt::write<W>`（E）未做 |
| `#[panic_handler]` | 失败块必须知道符号 `l.panic` | `l-mir`（`Statement::Panic`）+ `l-codegen-llvm` + `lanc` | ✅ 链接契约 + 不可返回检查（第 133 轮） |
| `#[entry]`/`#[naked]`/`#[interrupt]` | 生成桩，不能放库 | `l-codegen-llvm` | ✅ |
| `size_of`/`align_of`/`offset_of` | 编译期常量，走 LLVM 常量表达式 | **L 线未实现**（只有旧原型 `man-sema`） | ⬜ ⚠️ |
| `#[no_alloc]` 效果检查 | 调用图分析 | `l-hir`/`l-mir` | ✅ 已实现（`main.rs:1040-1049`；`no_alloc_attribute_is_enforced`） |
| `memcpy`/`memset` 的降级 | 小常量长度折成 load/store | `l-codegen-llvm` | 🟡 语言级聚合搬运不发；`String`/`Vec` helper 会引用 |
| `#[global_allocator]` | 需要确定 `Box`/`Vec` 的默认后端 | `l-hir`/`l-mir` | ⬜ |

⚠️**冲突（必须记账）**：`AGENTS.md` 的"已知不足/已修"里写「`size_of` 已实现」，但那是**旧原型** `man-sema` 的实现；
L 线（`l-frontend`/`l-hir`/`l-mir`/`l-codegen-llvm`）里**没有** `size_of`/`align_of`/`offset_of`（`grep` 零命中）。
本章按"L 线未实现"记录，见 §13.9 OQ-13-10。

### 13.6.4 落地顺序（建议，别跳）

```text
1. core.mans + mem.mans          ← 先让 memcpy/memset/memcmp 有定义（freestanding 自洽）  [⬜ 未做]
2. panic 契约硬化                 ← handler 不可返回已检查（第 133 轮）；PanicInfo 形状定稿（OQ-13-01） [🟡]
3. Volatile<T>                   ← MMIO 正确性的最低要求                                  [✅ D57 已落]
4. 原子（按宽度）                 ← 关中断模拟或原生指令，目标裁剪                          [🟡 原子已落；目标裁剪 ⬜]
5. no_alloc 效果检查              ← 内核/ISR 的硬约束                                       [✅ 已落]
6. format_into（阶段 B）          ← 需要切片；内核第一个真输出 kprint                      [✅ 已落 B/C]
7. String/Vec/Box（L8）           ← 依赖泛型/分配器                                          [🟡 String/Vec 内建已落；Box/分配器 ⬜]
8. format/print（阶段 D）         ← 依赖 String                                              [✅ 已落]
9. fmt::write<W>（阶段 E）        ← 依赖 trait/单态化                                         [⬜ 未做]
```

**为什么先 1 后 6**：`kprint` 需要"写 UART"，而 UART 驱动（`asm! outb`）已经可用；但如果先做 `kprint` 而不做 `core`，
格式化会把"没有 memcpy"的问题带进内核——顺序反了会返工。（现状是按 3/4/5/6/7/8 的顺序先落了编译器内建，`core.mans` 仍未做；这是"实现先于规范"的现状，不是推荐顺序。）

---

## 13.7 测试与验收

### 13.7.1 现有测试（能证明本章哪些点）

| 测试 | 文件 | 证明了什么 |
|---|---|---|
| `format_literal_cannot_be_stored` | `checks.rs` | `E-FORMAT-NEEDS-FORMAT` |
| `at_name_must_be_defined` | `checks.rs` | `@name` 未定义 → `E-RESOLVE-UNDEFINED` |
| `at_brace_with_unsupported_type_is_rejected` | `checks.rs` | `@{expr}` 类型限制 → `E-FORMAT-TYPE` |
| `double_at_is_a_plain_string_not_a_format` | `checks.rs` | ⚠️ **名不副实**：测试体与 `at_name_must_be_defined` 相同，**没有测 `@@`** |
| `division_without_panic_handler_is_rejected` | `checks.rs` | panic 链接契约 |
| `division_with_panic_handler_compiles` | `checks.rs` | 有 handler 可编 |
| `freestanding_has_no_dynamic_linking` | `cli.rs` | 无动态段（无 libc/CRT 的旁证） |
| `freestanding_produces_an_executable_elf` | `cli.rs` | `EXEC` + x86-64 |
| `entry_point_is_the_start_symbol` | `cli.rs` | 入口正确 |
| `freestanding_ir_avoids_sse` | `checks.rs` | 无 SSE 类型 |
| `qemu_boots_the_slice_and_prints_m` | `qemu.rs` | 裸机真的跑起来（无运行时也能跑） |
| `interrupts.rs` / `usermode.rs` | 各自 | 无 libc 下的异常/用户态 |
| `format_builds_string_from_interpolation`、`print_writes_formatted_output` | `checks.rs` | `format`/`print`（阶段 B–D） |
| `format_into_writes_bytes_and_reports_size` | `checks.rs` | `format_into` 无堆 sink |
| `kprint_rejected_outside_x86_freestanding` | `checks.rs` | `kprint` 只在 x86 freestanding 可用 |
| `no_alloc_attribute_is_enforced` | `checks.rs` | `#[no_alloc]` 直接/间接分配都拒 |
| `fence_emits_barrier_and_runs`、`fence_order_rules_are_enforced` | `checks.rs` | `fence(order)` 发 LLVM `fence`，order 0..=4 |
| L8b/L8c String/Vec/alloc 相关测试（`string_*`/`vec_*`/`alloc` 组） | `checks.rs` | 编译器内建（非 crate）；OOM 行为**不符合** C-5（§13.3.5-i） |

### 13.7.2 缺失的测试（按优先级）

| # | 测试 | 断言 | 优先级 |
|---|---|---|---|
| 1 | `@@` 真的不是插值 | `"@@name"` 的 MIR/类型是普通 `str`（或 `E-UNSUPPORTED` 前能看出 parts 只有字面量） | P1 |
| 2 | `@` 在字符串外 | 语法错误码 | P2 |
| 3 | freestanding 符号审计 | `llvm-nm -u` 为空 | P1 |
| 4 | `memcpy` 不得出现 | 聚合赋值/`[v;N]` 的符号表里没有 `memcpy` | P1 |
| 5 | panic handler 返回值检查 | `fn on_panic() {}` 编不过（`E-PANIC-HANDLER-RET`） | ✅ 第 133 轮（GAP-01 关闭） |
| 6 | handler 不可返回时 IR | 失败块有 `call @l.panic` + `unreachable` | P2 |
| 7 | 内核无 stdout/printf | 产物符号表断言 | P1 |
| 8 | `format_into` 缓冲不足 | 返回 `Err`，不越界写 | ✅ 已有（`format_into_writes_bytes_and_reports_size`） |
| 9 | `kprint` QEMU 输出 | 串口出现格式化文本 | 🟡 部分（负例已测） |
| 10 | `format` 分配一次 | `String` 构造点可见（无隐藏分配） | L8 |
| 11 | `no_alloc` 调用链 | 分配函数进不了 `#[no_alloc]` | ✅ 已有（`no_alloc_attribute_is_enforced`） |
| 12 | `try_reserve` 失败 | `Err`，不 panic | L8 |
| 13 | `Drop` 顺序 | 字段→变量逆序（GL-04a 已可测：`drop_frontend.rs`/`l-codegen-llvm/tests/drop.rs`） | P1 |
| 14 | 原子序 | 双核/中断场景下的同步（QEMU 双 vCPU）；x86 语义单测（release/acquire 无多余 fence） | L9（GAP-03） |
| 15 | `Volatile` 不被优化 | `-O2` 下写 MMIO 仍存在（v0.5 草案的验证方法） | L8 |
| 16 | `CStr` 边界 | `c"..."` → `&CStr` → C 函数读到 NUL | L8 |
| 17 | `char` 非法标量 | `65 as char` 的行为（报错或 panic） | L8 |
| 18 | **OOM 可见性** | `String::from`/`push_str`/`Vec` 增长在 malloc 失败时返回 `Err`/abort（不是空串/UB） | **P0（GAP-17）** |

### 13.7.3 验收命令

```powershell
# 现状能跑的
cargo test -p lanc --test checks -- format
cargo test -p lanc --test cli
cargo test -p lanc --test qemu
cargo test -p lanc --test interrupts
cargo test -p lanc --test usermode

# 产物级（手工/脚本，见 12 章 §12.4.7）
llvm-nm -u out\kernel64.elf        # 期望空
llvm-readelf -d out\image.elf     # 期望 "There is no dynamic section"
llvm-readelf -s out\kernel64.elf  # 不应有 printf/malloc/__libc_start_main
```

---

## 13.8 现状与差距

### 13.8.1 ✅ 已实现

| 项 | 证据 |
|---|---|
| `Format` 类型进类型系统 | `TyData::Format`（`l-types`）；`format_literal_cannot_be_stored` |
| `@` 的词法/语法/AST（`@name`/`@{expr}`/`@@`） | `ast::FormatPart`、`HirFormatPart`、`resolve.rs:795-817` |
| 三个格式化诊断码 | `E-FORMAT-TYPE`/`E-FORMAT-NEEDS-FORMAT`/`E-FORMAT-MISUSE` |
| `Format` 无布局、不可存/传/返回 | `layout_of`/`llvm_ty` 双 panic + 语义层拦截 |
| `#![no_std]` 事实上是默认 | freestanding 路径不链 libc/CRT；`cli.rs` 四条 |
| 内核无 libc/CRT/动态段 | `freestanding_has_no_dynamic_linking` 等 |
| `#[panic_handler]` 链接契约 + `E-NO-PANIC-HANDLER` | `needs_panic_handler` + 测试 |
| `panic = abort`（无 unwinding、`.eh_frame` 丢弃） | 链接脚本 `/DISCARD/`；无 `_Unwind_*` |
| 无隐式启动代码（`_start` 桩自建栈/清 `.bss`） | `emit.rs:126-152` |
| `char`/`u8` 不混用 | 类型检查（无隐式转换） |
| `str` 不是 NUL 字符串 | `str` = `{ptr,len}` 胖指针（L8b-5，`l-types` 有布局） |
| `memcpy` 不进语言级操作 | 聚合搬运走整体 load/store（P0 回归测试） |
| L5-format B/C/D（`format_into`/`kprint`/`format`/`print`） | `format_builds_string_from_interpolation` 等（编译器内建展开） |
| `#[no_alloc]` 效果检查 | `no_alloc_attribute_is_enforced`（MIR 调用图） |
| 原子/`fence`/`Volatile`/`Mmio` 内建（D57/L8b） | `fence_emits_barrier_and_runs` 等；**非 core crate** |
| `String`/`Vec`/`alloc`/`free` 编译器内建（L8b/L8c） | 相关 `string_*`/`vec_*` 测试；⚠️ OOM 行为不合 C-5（§13.3.5-i） |

### 13.8.2 🟡 部分实现

| 项 | 缺口 |
|---|---|
| `Format` | A–D 已实现（`format`/`print`/`format_into`/`kprint` 均为编译器内建展开）；⬜ 阶段 E（`fmt::write<W: Write>`/trait 统一） |
| panic | 无 `PanicInfo`（零参数）；**handler 不可返回已检查**（第 133 轮）；hosted 无默认 handler |
| `str`/`String`/`Vec` | 有布局/内建子集；无 `.mans` 库、无 `core`/`alloc` crate；OOM 静默错值/UB（§13.3.5-i） |
| `mem` 内建 | 语言级靠"不发"避免 `memcpy`；`String`/`Vec` helper 会引 `memcpy`；没有 `core::mem` 实现 |
| freestanding 符号审计 | 靠链接器兜底；无 `llvm-nm -u` 测试；`malloc`/`free`/`memcpy` 声明无条件发射 |
| `@@` | 解析实现了，**测试没测**（`double_at_is_a_plain_string_not_a_format` 是复制粘贴） |
| `no_std` 默认 | 事实默认（不链 std），但没有"显式 opt-in std"的机制 |
| asm/中断运行时 | 桩已生成，但没有统一的 `core` 层封装（用户直接写 `asm!`） |
| 原子 | 类型/指令/`fence` 已内建；⬜ 内存模型规范（GAP-03）、目标能力裁剪（无 CAS/无 FPU 的编译期拒绝） |

### 13.8.3 ⬜ 未实现（按层）

| 层 | 项 | 阶段 |
|---|---|---|
| `core` | crate 本身、`mem.mans`、`maybe_uninit.mans`、`cell.mans`、`ffi.mans` | L8 前 |
| `core` | `atomic.mans`/`volatile.mans` 的**库形态**（编译器内建已有，见 §13.8.1） | L8 前（GAP-03/07） |
| `core` | `size_of`/`align_of`/`offset_of` 内建（L 线） | L2 遗留，⚠️ AGENTS 记的是旧原型 |
| `core` | `abort`（无 handler 时的最终动作） | L7 |
| `alloc` | `Layout`/`Allocator`/`GlobalAlloc`/`Region`/`Pool`、`Box`；`Vec`/`String` 的**分配器泛型**（`Vec<T, A>`） | L8 |
| `alloc` | `#[global_allocator]`、`try_*`/OOM 可见错误（§13.3.5-i）；`#[no_alloc]` ✅ 已算落 | L8（GAP-17） |
| `std` | `log`/`try_print`、stdout sink 的失败语义；`String` sink ✅ 已有 `format` | L8 |
| `std` | 文件/网络/进程/时间、`HashMap`、`Rc`/`Arc` | L8–L9 |
| 运行时 | `fmt::write<W: Write>`、`Write` trait、单态化展开 | L8/L9（阶段 E） |
| 运行时 | 栈溢出 guard 页 | L7 |
| 运行时 | `PanicInfo` + handler ABI 定稿；**handler 必须返回 `!`** | L7；零参数 + 必须 `!` 已实现（第 133 轮 GAP-01 关闭）；`PanicInfo` 待 L8 |
| 运行时 | 原子目标裁剪（`E-TARGET-NO-CAS`/`NO-FPU`）、内存模型规范 | L8/L9（GAP-03） |
| 互操作 | `core::ffi` 类型、`c"..."`/`CStr`、`extern "C"` 真互调/ABI 版本化 | L7/L8（GAP-10） |

---

## 13.9 开放问题（OQ）

| ID | 问题 | 选项 | 建议 | 影响章 |
|---|---|---|---|---|
| **OQ-13-01** | `#[panic_handler]` 的签名与 `PanicInfo` 形状 | A 零参数（现状）；B `fn panic(info: &PanicInfo) !`（规划） | **B**，但 `PanicInfo` 要等 `&str`（L8）→ 过渡期先定"零参数 + 必须 `!`"；**返回型检查已实现（第 133 轮，`E-PANIC-HANDLER-RET`）** | 11、12、13 |
| **OQ-13-02** | `Volatile` 用类型包装还是块标记 | A `Volatile<T>`；B `volatile { }` | **A 已落地（D57）**；块标记不做 | 06、13 |
| **OQ-13-03** | `#![no_std]` 的 opt-in 形式 | A 包描述符 `std = true`；B 文件头 `#![std]`；C 默认全关、`use std` 即隐式开启 | A（可审计、和 `mans.toml` 一致） | 07、13、14 |
| **OQ-13-04** | `Write::write_str` 的错误类型 | A 专用 `fmt::Error`（零大小）；B 统一 `io::Error` | A（`core` 不该有 IO 错误；sink 自己的失败映射成 `fmt::Error`） | 13 |
| **OQ-13-05** | 默认分配失败策略（hosted） | A abort；B panic；C 返回 `Result` 强制处理 | A（`Box::new`）+ `try_new` 备选；**当前 OOM 静默（§13.3.5-i）→ 必须先修成"可见错误"，GAP-17** | 11、13 |
| **OQ-13-06** | 无 CAS 目标的原子怎么办 | A 编译期拒绝；B 关中断模拟并标注 | A 默认；B 只在 `TargetSpec` 显式声明时允许；当前无裁剪检查（GAP-03） | 12、13 |
| **OQ-13-07** | `as char` 的非法标量值 | A 编译期可查则报错、否则 panic；B 一律 UB（unsafe） | A（与 `f as iN` 的失败模型一致） | 06、11 |
| **OQ-13-08** | `CStr` 的表示 | A `*const c_char` + 长度缓存；B 只 `*const c_char`（长度按需扫） | B（简单；NUL 扫描成本可见） | 13 |
| **OQ-13-09** | core 包的**名字** | A `core`（与 Rust 冲突但语义清晰）；B `man_core` | A（这是 Man 的命名空间，不是 Rust 的） | 03、13 |
| **OQ-13-10** | `size_of`/`align_of`/`offset_of` 在 L 线的形态 | A 内建函数（原型风格）；B `core::mem::size_of::<T>()`（泛型） | 过渡期 A，L8 后 B | 03、12、13 |
| **OQ-13-11** | 栈 guard 的实现 | A 页表 guard 页；B 哨兵值 + 检查；C 两者 | 内核 A、MCU B | 12、13 |
| **OQ-13-12** | `Rc`/`Arc` 是否进 1.0 内（D103）| A 进 `std`；B 只做 `Arc`；C 都不做 | A（UI/编辑器需要），但必须写清循环泄漏 | 13、17 |

---

## 13.10 交叉引用

### 13.10.1 原文档

| 原文档 | 本章对应 |
|---|---|
| §3.2 复合类型（`str`/`Format`/堆类型/底层类型/`core::ffi`） | §13.3.8、§13.4.1、§13.4.6 |
| §5.8 内存管理 | §13.3.5 |
| §5.9 失败语义冻结 | §13.5.1、§13.3.6 |
| §7.7 字符串插值 | §13.3.7、§13.4.4 |
| §7.8 格式化与输出 sink | §13.3.7（全节） |
| §8.3 运行时 | §13.3.1–§13.3.3、§13.4.2 |
| §13.2 五层可移植性（`core` 移植） | §13.3.3、§13.4.2 |
| §13.4 可移植性规则（`#![no_std]`、原子/浮点裁剪） | §13.2.2 C-11、§13.4.3 |
| §11.2 UI 需要的语言特性 | §13.3.9、§13.4.5 |
| §17.7 1.0 门（安装/std 可用） | §13.8.3 |

### 13.10.2 本目录其他章

| 章 | 关系 |
|---|---|
| 01 不变量 | 不变量 4/5/6/7/9/10 在本章的落点 |
| 02 执行模型 | freestanding vs hosted、Tier |
| 03 关键字/属性 | `panic_handler`/`global_allocator`/`no_alloc`/`used` 的属性定义 |
| 04 词法 | `c"..."` 前缀、`@` 的 Token 化 |
| 06 类型/布局 | `Format`/`Str`/`Cap` 的布局规则；`char` 4 字节 |
| 07 模块/包 | `core`/`alloc`/`std` 作为包；`use` 与 `.mans` |
| 08 HIR/类型检查 | `Format` 的类型检查、`@{expr}` 的限制 |
| 09 MIR | `Statement::Panic`、`StorageLive/Dead`（Drop 的挂点） |
| 10 借用/能力/域 | `Cell`/`RefCell` 的借用语义、`Region` 的能力模型 |
| 11 失败语义 | panic 契约、分配失败、`as`/`f as iN` 的失败分类 |
| 12 代码生成 | `l.panic`/`_start`/`llvm.*`/`memcpy` 的发射点与 P0 台账 |
| 14 工具链 | `MAN_STD`、`lanc doctor`、安装包内容 |
| 15 测试策略 | 符号审计、QEMU、`-O0/-O2` |
| 17 路线图 | L8（集合/字符串）、L9（`dyn`/闭包）、L10（宏/UI） |
| 18 附录 | 诊断码总表（`E-STD-*`/`E-ALLOC-*`/`E-TARGET-NO-*` 待新增） |
| 19 决策 | 已关闭：OQ-13-02；仍开放：OQ-13-01/03/05/06 等 |
| **22 章** | **GAP-01/02（已关闭）**、**GAP-03**（内存模型/原子序/中断并发，部分）、**GAP-06**（Drop）、**GAP-13**（性能证据）、**GAP-17**（OOM/分配失败）、**GAP-07**（Cap/域）、**GAP-10**（ABI/FFI） |

