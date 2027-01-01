# Archive — 13-运行时、core与标准库.md

> 来源：`设计文档/13-运行时、core与标准库.md`（D508 token 瘦身；原文未改，仅移出正文）
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/13-运行时、core与标准库.md`
> 说明：以下为移出的非规范/历史/证据/实现状态内容；正文保留指针。当前口径见 19 D505/D507/D508。

---

## 归档段：原 §13.6–§13.10（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 归档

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

---


## 归档段：顶部状态表（非规范现状摘要）

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 设计已定；`core`/`alloc`/`std` crate **仍不存在**（§13.6.1）。编译器已落 L8b/L8c 部分内建：`String`/`Vec`/`alloc`/`free`、`AtomicU32/U64`+`atomic_*`+`fence`、`Volatile<T>`/`Mmio<T>`、`format`/`print`/`format_into`/`kprint`（**均非 `.man` 库，是编译器内建**；**GL-11c R25（2026-12-19）`Box<T>` 第一刀 + R26 收尾**：`box_new`/`Box::new`、`*b` 读写（写需 `let mut b`）、`&*b`/`&mut *b`、`box_take(b)`、`b.field` 自动解引用（Copy/纯数据字段）、元素 drop glue（先析构元素再 free 外壳）；R26 起支持 `Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/含堆聚合（move 进堆）；`*b` 移出非 Copy 值、`*b =` 非 Copy 写回、`Box<dyn Trait>`/模式解构、`HashMap`/async/事件循环/TLS/threads 仍缺；见 `docs/l9.5/gl-11c-box-2026-12-19.md`、`docs/l9.5/gl-11c-box-owned-2026-12-19.md`、03/18 BI-29；s` crate 形态**）；OOM/符号边界缺陷见 §13.3.3-a、§13.3.5；内存模型/原子序见 22 章 GAP-03 |
| 事实基线 | **测试数以 `status/manifest.json` 为准（本文校准 2026-12-14）**；`crates/` 下只有编译器，无运行时 crate。历史：827 条（2026-12-11，`5e7b482`），不是当前值 |
| 主要证据 | `crates/l-codegen-llvm/src/emit.rs`（`l.panic`/`llvm.*`）、`crates/l-types/src/lib.rs`（`Format`/`Str`/`Cap`）、`crates/l-hir/src/{check,resolve}.rs`、`crates/lanc/src/main.rs`（freestanding/`--kernel-only`）、`crates/lanc/tests/{qemu,interrupts,usermode,checks}.rs` |
| 设计来源 | 原文档 §3.2、§5.8、§5.9、§7.7、§7.8、§8.3、§13.2–§13.4；仓库 `docs/l0/02-memory-model.md`、`docs/l0/03-type-system.md` §2.2、`docs/l5/formatting-design.md`、`docs/spec/volatile-v0.5-draft.md` |
| 状态标记 | ✅ 已实现且有测试 · 🟡 部分 · ⬜ 计划 · ⛔ 明确不做 · ⚠️ 未核实/冲突 |


---
