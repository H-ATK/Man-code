# L0-4 目标与 ABI

> 问题：**同一份源码换个目标重新编译，哪些行为必须一致，哪些允许不同？**
>
> 上游：[类型系统](03-type-system.md)。布局规则在那边，这里只定"跨目标时它怎么变"。

---

## 1. 三条 ABI，不要混

| ABI | 谁用 | 稳定性 |
|---|---|---|
| **语言内部 ABI** | 编译器自己（函数调用、传参、返回值） | **不承诺**，随便改；不跨编译器版本 |
| **C ABI** | FFI、驱动、系统调用边界 | **承诺**：`repr(C)` + `extern "C"` 按目标 C ABI |
| **驱动 ABI** | 第三方驱动 ↔ 内核 | **版本化稳定**：major 内不破坏，跨 major 重编 |

**规则：语言内部 ABI 不对外。**
想让两段代码用同一 ABI 交互，必须显式走 `extern "C"` + `repr(C)`。

**为什么**：内部 ABI 一承诺就锁死了优化空间（传参用寄存器还是内存、
`Option<&T>` 的 niche、单态化后的符号名）。Rust 吃过这个苦头。

---

## 2. `TargetSpec` 是一等输入

编译器必须把目标当**输入**，而不是编译时常量：

| 字段 | 影响 |
|---|---|
| `triple` | 目标三元组（`x86_64-unknown-none` 等） |
| `data_layout` | 指针宽度、字节序、对齐（**来自 LLVM，不由我们定义**） |
| `cpu` / `features` | 指令集子集（SSE/AVX、`+crt-static` 等） |
| `relocation_model` | 静态/位置无关（内核通常 `static`/`pic`） |
| `panic_strategy` | `abort`（v1 只有这个） |
| `linker_script` | 内存布局（内核必需） |
| `entry` | 入口符号（`_start`，不是 `main`） |

**硬规则：`data_layout` 必须从 LLVM 拿，不允许手写。**

自己写一份 data layout 就是第二套布局规则——和 §1 的"单一布局源"直接冲突，
表现是"某些目标上结构体大小差几个字节"，静默。

---

## 3. 哪些必须一致，哪些允许不同

这是本文档的核心表。

### 3.1 必须一致（跨所有 Tier 1/2 目标）

| 行为 | 为什么 |
|---|---|
| 整数宽度（`i8`=1 字节…`i64`=8 字节） | 语义，不是实现 |
| 各类型**内部**布局（`repr(C)` 规则） | 换目标只改宽度/对齐，不改规则 |
| 溢出语义（debug 检查 / release 回绕） | 语义 |
| 除零/移位越界 trap | 语义 |
| `bool` 只取 0/1 | 语义 |
| `char` 是 Unicode 标量（4 字节） | 语义 |
| `Option<&T>` 与 `&T` 同大小 | 语言保证 |
| 字符串是 `ptr + len`，非 NUL 结尾 | 语义 |
| 数组/切片边界检查 | 语义 |

### 3.2 允许不同（必须用显式 API 处理）

| 行为 | 差异来源 | 应对 |
|---|---|---|
| `usize`/`isize` 宽度 | 指针宽度（4/8） | 只用于地址；**不用于序列化/ABI** |
| 字节序 | 大端/小端 | 用 `to_le_bytes`/`from_be_bytes` 等显式 API |
| 结构体填充字节数 | 对齐不同 | 不逐字节 memcmp；用字段比较 |
| 指针宽度 | 32/64 位 | 同上 |
| 浮点可用性 | 无 FPU 目标 | 可裁剪或编译期拒绝 |
| 原子可用性 | 无 CAS 目标 | 关中断模拟或编译期拒绝 |
| 代码大小/性能 | 后端 | 不承诺（Tier 2/3） |
| 栈大小默认值 | 平台 | `TargetSpec` 指定 |

**规则：任何"跨目标可能不同"的东西，都必须有显式 API，不能靠默认行为。**

---

## 4. 目标分级

| 级别 | 目标 | 承诺 |
|---|---|---|
| **Tier 1** | `x86_64-unknown-none`、`aarch64-unknown-none`、`riscv64gc-unknown-none-elf` | 功能 + 性能门（C `-O2` 的 95%） |
| **Tier 2** | `riscv32imac-unknown-none-elf`、`thumbv8m-none-eabi`、`x86_64-unknown-uefi`、`wasm32-unknown-unknown` | 功能可用；性能 best effort |
| **Tier 3** | 其他（社区 BSP/后端） | 能跑就行；不保证性能/调试/维护 |
| **不支持** | 8/16 位、极小内存、银行切换、分段地址 | 官方不做 |

**门槛怎么定**：用最小镜像实测——`core + panic handler + 最小分配器 + hello/blinky`
放不下 → 不支持。

**规则：不为"更小的设备"加语言机制。**
8 位 MCU 的银行切换/分段地址会污染整个类型系统（指针不再是单一宽度），
代价远超收益。

---

## 5. 入口与启动

| 属性 | 作用 |
|---|---|
| `#[entry]` | 指定入口符号；**不硬编码 `main`** |
| `#[naked]` | 不生成序言/尾声；函数体只允许 `asm!` |
| `#[interrupt]` | 编译器生成寄存器保存/恢复 |
| `#[panic_handler]` | 指定 panic 时做什么（halt/reboot/日志） |
| `#[link_section("...")]` | 放到指定段（`.text.boot`、`.bss`） |

**没有隐式启动代码。**
用户态/内核的启动序列必须自己写：设置栈、清 `.bss`、初始化、跳 `main`。

**这和"不用 libc/CRT"是一体的**：有 CRT 就有隐式启动，就没有确定性。

---

## 6. C ABI 的边界

| 允许 | 不允许 |
|---|---|
| `repr(C)` 结构体 | `repr(Rust)`（不存在） |
| `extern "C" fn(..)` | 内部 ABI 的函数指针跨语言 |
| `c_char`/`c_int`/`c_long`/`c_void`/`size_t` | 直接传 `usize` 当 C 类型 |
| 返回 `Result` 用 `#[repr(C)]` 枚举 | 返回 Rust 的 `Option<T>` 给 C |
| 简单 union（以后） | 位域、varargs（用 wrapper） |

**规则：C ABI 只做最小互操作。** 复杂 C 库写 wrapper，不追求 100% 兼容。

**为什么不做 C++ ABI**：Itanium/MSVC 两套 ABI、名字修饰、异常、模板
——任何一项都能让"兼容"变成无底洞。

---

## 7. panic 策略

| 场景 | 行为 |
|---|---|
| v1 唯一支持 | `panic = abort` |
| 内核 | halt 或 reboot（由 `#[panic_handler]` 决定） |
| 用户态 | fault，由监督者重启 |
| unwinding | **不支持**（无异常、无 `catch_unwind`） |

**为什么只做 abort**：
unwinding 需要栈展开表、需要保证展开路径安全（`Drop` 可能 panic 的二次展开问题），
内核里还可能需要特殊栈。成本远超收益。

**代价**：`Drop` 在 panic 时不保证执行（见[内存模型](02-memory-model.md) §3）。
这是已声明语义。

---

## 8. 链接与镜像

| 输入 | 说明 |
|---|---|
| `linker_script` | 内存布局（`.text`/`.rodata`/`.data`/`.bss` 的地址与对齐） |
| `entry` | 入口符号名 |
| 静态链接 | **默认**；无 PLT/GOT、无动态加载 |
| `function-sections` | 每函数一段，便于链接期裁剪（惰性编译的配套） |
| 链接期 DCE | 只拉取被引用的 `.mans` 函数 |

**验收要在产物上验，不在 IR 上验**：

- `readelf -h` 入口地址 == 链接脚本里的 `ENTRY`
- `readelf -S` 有 `.bss` 且大小正确
- 无 `.dynsym`/`.interp`（静态链接的证明）

---

## 9. 交叉编译矩阵（CI）

| 目标 | 构建 | 运行 |
|---|---|---|
| `x86_64-unknown-none` | ✅ | QEMU |
| `aarch64-unknown-none` | ✅ | QEMU |
| `riscv64gc-unknown-none-elf` | ✅ | QEMU |
| `riscv32imac-unknown-none-elf` | ✅ | QEMU（Tier 2） |
| `thumbv8m-none-eabi` | ✅ | QEMU（Tier 2） |
| `x86_64-unknown-uefi` | ✅ | QEMU + OVMF |
| `wasm32-unknown-unknown` | ✅ | Node/WASI（Tier 2） |

**规则：没有 QEMU 验证的目标不算"能用"，只算"能编译"。**

---

## 10. 验收

| 测试 | 期望 |
|---|---|
| 同一源码交叉编译全部 Tier 1 | 全部产出镜像 |
| QEMU 启动并输出 | `M` 出现在串口/控制台 |
| 入口 | `readelf -h` 的 entry == 链接脚本 ENTRY |
| 无 libc/CRT | 产物里没有 `printf`/`__libc_start_main` 等符号 |
| 静态 | 无 `.dynsym`、无 `PT_INTERP` |
| O0/O2 一致 | 行为相同，IR 都过 `llvm-as` |
| `asm!`/`#[naked]` | IR 里有内联汇编，反汇编对得上 |
| `#[panic_handler]` | 触发 panic 后按策略 halt/reboot |
| 布局跨目标 | `layout_of` 与 LLVM 在每个目标上一致 |
| `usize` 宽度 | 32 位目标上 `usize` 真的是 4 字节 |

**最后一条特别重要**：如果某天 `usize` 在 32 位目标上还是 8 字节，
那就是静默错值（数组下标算错、结构体大小算错），必须有测试钉死。

---

## 11. 下一步

第五份（最后一份）：**测试策略**。
核心问题：**怎么保证"每个构造的失败表现"在整个编译器里都被验证过，而不是靠人记得写测试。**
