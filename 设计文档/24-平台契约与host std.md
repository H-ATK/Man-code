# 24 平台契约与 host std

> 性质：规范正文（平台契约与 host std 的目标形态；实现现状逐条标注）
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次新增：2026-12-14（用户要求：编译器代管内存 + 为编辑器/Pure 铺垫）

> **本章地位**：13 章给运行时分层骨架；本章把"语言/运行时 ↔ 平台"这一层写成可验收契约：host std 最小 API、分配器/`Region`、freestanding 能力、FFI/ABI、Unicode 边界、`PlatformSpec` 与安全边界。
> **现状边界（先读）**：`core`/`alloc`/`std` crate **不存在**（13 章 §13.6.1、16 章 §7）；本章 API 全部是**目标形态**；当前能用的只有编译器内建（`print`/`format`/`format_into`/`kprint`、`String`/`Vec` 子集、`malloc/free` 直映射、`extern "C"` 最小 ABI、`--freestanding`）与未关闭缺陷（OOM 静默 = GAP-17）。**不得把本章任何一条读成"已实现"。**

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 契约已写（17 章 **GL-08** 与 **GL-09** 的“能力/地址空间”“生命周期/分配”两项地基、22 章 **GAP-20/GAP-23** 的规范正文）；host std / 分配器 / `PlatformSpec` **均未实现**（§9 逐条对 GAP）；依赖 01/02/07/12/13/23 → 本章 → 14/17/22 |
| 状态标记 | ✅ 有测试/证据 · 🟡 部分实现或仅编译器内建 · ⬜ 计划（目标形态） · ⛔ 不做 |
| 计划码 | `E-PLATFORM-*` 是**计划码**，**不在** `codes::ALL`；实现前按 18 章流程登记（`codes::ALL` + 18 章表 + 契约测试） |

---

## 2. 范围与目标

### 2.1 本章管什么

| # | 管的内容 | 交付形态 |
|---|---|---|
| 1 | 语言/运行时与平台（host OS / freestanding / UEFI / wasm）的契约边界 | 分层（§4.1）+ 能力矩阵（§5.2） |
| 2 | host std 最小 API：文件/目录、进程/参数/环境、线程/join、时间/睡眠、标准输出/错误、基本 Unicode 文本 | 签名草案+错误类型+状态（§4.3、§5.1） |
| 3 | allocator / `Region` 契约：`Layout`/对齐/`alloc`/`dealloc`/`realloc`/`alloc_zeroed`/`#[global_allocator]`/`try_alloc`/失败策略/`#[no_alloc]` | 契约表（§4.2、§5.3） |
| 4 | freestanding：启动/入口、内存区域、分配器注入、panic/abort、无 libc 符号、MMIO/`Cap`、栈/guard；C ABI 子集/回调/版本化结构体/错误约定（不做 C++ ABI） | 规则（§4.4、§4.5） |
| 5 | 文本/Unicode（`str` UTF-8、`char` 标量、迭代/切片基础、无 locale、无隐式分配）；`PlatformSpec` 能力声明 + 编译期拒绝（`E-PLATFORM-*`）；安全边界（host std 的 unsafe 内核、用户/内核、`Cap`/`UserPtr`） | 规则（§4.6–§4.8） |

### 2.2 本章不管什么

本章**不管**：UI 控件/布局/渲染与驱动/MMIO 设备代码、BSP（UI 控件/布局/渲染属应用 UI `Man-ui-application`、系统 UI `Man-ui-pure-system` 或嵌入式 UI `Man-ui-embedded`；**BSP/启动必需驱动留 ISO/板级（`Pure系统开发`/`Man-driver-iso`），可移植驱动库属四驱动库 core/common/iso/embedded（post-Gate-E；D495/D497）；BSP 不进驱动库**；D57 的“Pure drivers 后再拆第五产品”为历史口径；01 C-06、02 §7.1、25 章）；并发语义（数据竞争/happens-before/原子序/ISR 借用/`Send`/`Sync`，归 23 章，本章只给 `has_threads` 与线程 API 形状）；`core`/`alloc`/`std` 符号表、panic 运行时、格式化 sink、ABI 映射/入口桩/ISR 保存集、安装/doctor/`MAN_STD`、`mans.toml`/包可见性（归 13/12/14/07 章）；失败三分类总表与 1.0 门/Gate-L（归 11/17 章，本章只给平台相关分类与缺口）。

### 2.3 成功判据（本章 Done）

| # | 判据 | 当前 |
|---|---|---|
| D1 | host std 六类最小 API 在 Windows/Linux 各有实现、smoke 全过；freestanding 产物 `llvm-nm -u` 为空、无 libc 符号 | ⬜ 无 std；🟡 x86_64 启动已有但无符号审计测试（13 章 §13.3.3-c） |
| D2 | 分配失败可见（abort/`Result`），无 null→空串/UB；`#[no_alloc]` 覆盖 std 分配 API | ⬜ GAP-17（内建 `alloc/free` 已查） |
| D3 | `PlatformSpec` 编译期拒绝：目标无能力时用 std API 报码 | ⬜ |
| D4 | C ABI 往返（Man↔C）+ 版本化结构体 + 回调；std 句柄 RAII、dogfood 手动 free 为 0；编辑器前置检查（file/thread/time/env/text）通过 | ⬜ GAP-10、GAP-06、§9.2 |

---

## 3. 约束与不变量

### 3.1 继承的不变量与要求

- **INV-04 无隐藏成本**：分配点可见（构造/`push`/`try_*`）；`print`/`format_into` 无中间 `String`；线程只由 `spawn` 创建；锁必须文档化且可判。
- **INV-05/06 安全分层/能力**：host std 的 unsafe 内核最小化；`Cap`/`UserPtr` 不是布尔；撤销 = trap/fault，绝不 UB（契约，GAP-07）。
- **INV-07/09 运行时不是语言 / 静默错值 P0**：`core` 无 I/O，`print`/`alloc`/`panic` 可替换；I/O/OOM/线程创建失败必须有定义。
- **01 章 S1/S7/S9、C-02、D73/D75；13 章 C-1/C-3/C-5**：freestanding 不依赖 libc；C ABI 稳定（⬜）；编译器代管内存（⬜ GAP-06/17）；安全默认，手动内存/MMIO 必须 `unsafe`+理由+账本；`core` 自包含、不链 libc/CRT、OOM 可见。

### 3.2 本章新增约束

| 编号 | 约束 | 违反后果 | 检测 |
|---|---|---|---|
| C-24-1 | 分层单向依赖 `core`←`alloc`←`std`←`platform`，`core` 不得依赖 `alloc`/`std`；默认 core-only，`std` 必须由包描述符 + 目标能力**显式**开启 | 内核/裸机被 std 假设绑架、减不干净 | 包依赖检查、包描述符校验（⬜）；none 目标 `use std` 编译错误（⬜）+ 符号审计 |
| C-24-2 | 平台**安全** API 失败只能是【报错】或【有定义】（`Result` 或定义 abort/panic）；禁止 null/空串/部分写进入安全代码 | 静默错值/裸 UB | OOM 注入 + 边界负例（⬜） |
| C-24-3 | 平台句柄 RAII（`File`/`Thread` 离开作用域释放）；无隐藏线程/锁：线程只由 `spawn` 建、内部锁写入 API 契约且提供可判形态（`try_*`/结果）；不得要求用户手写 `close`/`free` | 违反 D75；泄漏/不可预测阻塞 | dogfood 手动 free=0；析构测试、API 表 + 源码审计 + 并发负例（⬜） |
| C-24-4 | 长度/字节/路径入参必须有定义校验；`&str` 的 UTF-8 由类型不变量保证，OS 边界字节必须显式校验 | 用户输入打穿内核 | 边界负例（空路径、NUL、超长、非法 UTF-8） |
| C-24-5 | freestanding 禁止 `malloc/free/memcpy/memset/memcmp/printf/puts` 等 libc 符号；分配器必须注入 | 裸机链接失败/运行期跳飞 | `llvm-nm -u` 为空 + 负例链接 |
| C-24-6 | 能力缺失在**编译期**报错；`PlatformSpec` 由目标决定，源码不得伪造 | 伪装可移植/安全边界失守 | `E-PLATFORM-*` 契约测试（⬜）+ 反例 |

### 3.3 现状里已经违反/悬空的点

| 位置 | 现象 | 违反 | 严重度 |
|---|---|---|---|
| 全仓库 | 无 `core`/`alloc`/`std` crate，无 `.mans` 运行时库（13 章 §13.6.1、16 章 §7）；文件/目录/进程/线程/时间/环境变量/网络 API 全部不存在 | C-24-1/2 无法成立 | 结构性缺口 |
| `String`/`Vec` 内建 | 直映射 CRT `malloc/free`；`String::from` 失败返回 `zeroinitializer`；`push_str` 不查 null → 错值/UB（13 章 §13.3.5-i）；freestanding 引用 `malloc/free/memcpy` → 链接期未定义符号（13 章 §13.3.3-a） | C-24-2/5 | 🔴 GAP-17 |
| 目标层 | 无 `PlatformSpec`；`--target` 接受任意字符串，`DATALAYOUT` 硬编码 x86_64（12 章 §12.2.3、14 章 §3.1.4） | C-24-6 | 🔴 GAP-16 |
| panic/属性/ABI/启动 | handler 发散检查已落（第 133 轮 GAP-01 关闭）；`#[global_allocator]` 未实现（13 章 §13.2.3）；ABI 无版本化/回调（GAP-10）；启动契约已落地：`cld`/`-mno-red-zone`/ISR 保存 x87+XMM（GAP-18 已关闭，12 §12.3.5.1） | §4.2/§4.4/§4.5 | 🟡 |

---

## 4. 规范正文

### 4.1 分层与依赖方向

```text
用户代码 → std（可选：文件/进程/线程/时间/stdout；只依赖 alloc+core+platform）
         → alloc（Allocator/GlobalAlloc/Region/Pool、Box/Vec/String；只依赖 core）
         → core（无 OS/无 I/O/无分配：标量/复合/Option/Result/原子/Volatile/MaybeUninit/
                  mem*/panic handler/abort；只依赖语言内建 + BSP 最小符号）
         → platform（目标能力层，不暴露给用户：host syscall ABI / UEFI protocols / freestanding BSP）
```

- **R-24.1-a（必须）依赖只能向下。** `core` 不许 `use alloc`/`use std`；`alloc` 不许 `use std`；`std` 可两者都用；`platform` 只能由 `std`（及编译器运行时）内部使用，**不得**出现在用户命名空间（用户直接平台调用属 `unsafe`/FFI，§4.5）。违反在包/依赖解析阶段报错（⬜ 需包依赖检查，07 章 §3.4）。
- **R-24.1-b（必须）`#![no_std]` 的等价物是默认 + 显式 opt-in，不是属性。** Man v1 无 crate 级 `#![...]` 属性；等价形态：① 包默认 core-only（13 章 R-13.3.2-a）；② 包描述符显式开启 std（schema 归 07 章，目标形态 `[package] std = true`，13 章 OQ-13-03 选 A）；③ 目标能力满足 `PlatformSpec`（§4.7），否则报 `E-PLATFORM-STD-UNAVAILABLE`（计划码）。**不引入没实现的 `#![std]`。**
- **R-24.1-c（必须）没有"隐式平台"。** 每个安全 API 必须能说出它落在哪个能力（`has_fs`/`has_threads`/…）与哪一层；不能有"在 host 碰巧能用、在 freestanding 碰巧链接过"的 API。检测：§5.1 每行必须标能力。

| 层 | 可以依赖 | 禁止依赖 | 用户可见 |
|---|---|---|---|
| `core` | 语言内建、BSP 最小符号 | `alloc`、`std`、平台 API | ✅（默认） |
| `alloc` | `core` | `std`、平台 API | ✅（opt-in） |
| `std` / `platform` | `core`、`alloc`、目标 OS/BSP/固件 | `std` 的用户面 API 不得外泄；不得反向依赖用户 crate | `std` ✅（opt-in）；`platform` ⛔（内部层） |

### 4.2 allocator 契约

- **R-24.2-a（必须）`Layout` 是分配的唯一定义。** `Layout { size: usize, align: usize }`；`align` 是 2 的幂且 ≥1，`size` 向上取整到 `align`（由 `Layout` 保证）。`Layout::from_size_align(size, align) -> Result<Layout, LayoutError>`：非法对齐/溢出 → `Err`，不得静默截断。**`size == 0` 写死**：返回对齐的非空悬挂指针且**不分配**；对应 `dealloc` 接受同 `layout` 且为空操作（消除"零大小分配"的 UB 空洞）。
- **R-24.2-b（必须）分配器原语全部可失败；默认不可恢复路径由上层包装成 abort/panic（不由原语静默吞）。**

| 操作 | 签名（目标形态） | 失败 | 安全等级 |
|---|---|---|---|
| `alloc` / `alloc_zeroed` | `fn alloc(&mut self, layout: Layout) -> Result<*mut u8, AllocError>` / `fn alloc_zeroed(...)` 同形 | `Err(OutOfMemory)`；成功返回按 `align` 对齐、可写 `size` 字节（`alloc_zeroed` 成功 = 全零，可测试） | 原语（实现者 `unsafe` 契约） |
| `dealloc` | `unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout)` | 契约不满足 = UB（unsafe 内）；`ptr` 必须同分配器/同 `layout`/未释放（double free = UB） | `unsafe` |
| `realloc` | `unsafe fn realloc(&mut self, ptr, old: Layout, new: Layout) -> Result<*mut u8, AllocError>` | 失败时**旧块保持有效且内容不变**（可测试规则）；成功按 `new` 对齐 | `unsafe` |
| `try_alloc` | 用户面可失败入口：`Box::try_new`/`Vec::try_with_capacity`/`String::try_from` 等 | `Err(AllocError)`；**不 abort** | 安全 |

- **R-24.2-c（必须）失败策略三选一，不许第四种。** ① 默认（不可恢复）：`Box::new`/`Vec::push`/`String::push_str` 等安全默认 API → **abort/panic**（有定义失败；`panic=abort`），用于用户态普通堆；② 显式可恢复：`try_*` → 返回 `Err(AllocError)`，用于热路径/大块/内核 `Region`；③ 编译期禁止：`#[no_alloc]` 调用链 → **编译错误**，用于内核/ISR/实时路径。**禁止**返回 null 给安全代码、返回空 `String` 冒充成功、`push_str` 在 null 上 `memcpy`（当前缺陷 = GAP-17）。
- **R-24.2-d（必须）`#[global_allocator]` 是链接契约。** 目标形态 `#[global_allocator] static A: MyAllocator = MyAllocator::new();`；全程序至多一个；host 默认由 `std` 提供（用户可覆盖）；freestanding **必须显式注入**（§4.4-c）；未注入且有分配点 → 编译错误（目标）/链接期未定义符号（当前）。⚠️ 现状：属性在 `UNSUPPORTED_ATTRS`（13 章 §13.2.3）。**R-24.2-e（必须）OOM 必须可见**：分配点是可见构造（`Box::new`/`Vec::with_capacity`/`push`/`format`），运算符/`print`/`format_into`/循环/字符串比较**不分配**（13 章 R-13.3.5-b）；`try_*` 返回 `Err`，默认路径 abort/panic，**安全代码不得观察到 null/部分写/空串**。当前违反：GAP-17。
- **R-24.2-f（必须）`#[no_alloc]` 效果覆盖整条调用链。** 标记函数调用图闭包内不得出现 `alloc`/`free`（直接或间接），std 分配 API 计入闭包；建议专用码 `E-ALLOC-IN-NO-ALLOC`（13 章 §13.4.7；当前违规走 `E-UNSUPPORTED`）。现状：✅ 内建 `alloc/free` 已查（`no_alloc_attribute_is_enforced`）；std 层不存在，覆盖面待补。**R-24.2-g（必须）内核 `Region`/固定池契约（目标；需用户泛型/const 泛型 GL-04b）**：`Region` = `base+len+cursor`，bump 分配、`reset()` 整体回收、**不实现 `GlobalAlloc`**（13 章 §13.4.5），空间不足 → `Err(OutOfMemory)`，`reset` 后旧指针悬垂（契约：reset 前无存活借用）；`Pool<T,N>` = 定长槽 + 空闲表，`alloc() -> Option<Slot<T>>`、池空 → `None`（不是 panic）；`Cap<Region>` 只有能力持有者可分配，撤销后使用 = trap/fault（GAP-07）。规则：`Region` 必须按 `Layout.align` 对齐、不得 overcommit、`reset` 不返还 OS；ISR 中只能用固定池/预分配（除非证明无重入，23 章定）。

### 4.3 host std 最小 API（目标形态）

> 本节每行都是**目标形态**，现状一律 ⬜（§5.1 状态表）。签名是**语义草案**不是最终语法；`fs::read` 一类全限定调用当前 parser 不支持（07 章 §4.2，`lib::f` 不可用），最终 surface 由 07 章定。**错误类型总则**：错误值必须无堆分配、可比较，不携带 `String` 消息；`io::Error = { kind: ErrorKind, code: u32 }`。

**R-24.3-a（必须）文件/目录（`has_fs`）。**
```man
fn fs::read(path: &Path) -> Result<Vec<u8>, io::Error>;
fn fs::write(path: &Path, bytes: &[u8]) -> Result<(), io::Error>;
fn fs::open(path: &Path, mode: OpenMode) -> Result<File, io::Error>;
fn File::read(&mut self, buf: &mut [u8]) -> Result<usize, io::Error>;  // Ok(0)=EOF
fn File::write(&mut self, bytes: &[u8]) -> Result<usize, io::Error>;   // 实写字节数
fn fs::remove/metadata/read_dir(...) -> Result<_, io::Error>;          // Metadata 最小集：len/is_dir/is_symlink
```
路径是 `Path`（平台原生表示，§4.6-e）；空路径/NUL/非法字节 → `Err(InvalidInput)`，不得 UB；`read`/`write` 允许部分完成，**禁止**短写静默当成功（调用方循环）；`File` 关闭由 RAII（C-24-3）。

**R-24.3-b（必须）进程/参数/环境（`has_os`）。**
```man
fn process::args() -> Args;                            // 元素为 OS 字符串（§4.6-e），借用不分配
fn process::exit(code: u8) -> !;                       // 0–255；越界 = 定义错误
fn env::var(name: &str) -> Result<String, env::Error>; // NotPresent/NotUnicode/InvalidName
fn env::vars() -> Vars;  fn env::set_var(name: &str, value: &str) -> Result<(), env::Error>;
```
安全代码不直接看 CRT `envp`；`args`/`vars` 借用启动块（不隐式分配）；`set_var` 是进程全局副作用，目标形态只在**单线程启动期**允许（线程模型见 23 章）；`exit` 不返回且**不保证** `Drop`（11 章）。

**R-24.3-c（必须）线程/`join`（`has_threads`，语义见 23 章）。**
```man
// 目标形态（依赖 L9 闭包/用户泛型 GL-04b/c；无泛型前不提供线程 API，不做半成品）
fn thread::spawn<F: FnOnce() + Send + 'static>(f: F) -> Result<Thread, thread::Error>;
fn Thread::join(self) -> ();      // v1：panic=abort，child panic = 进程 abort
```
`spawn` **可失败**（资源不足 → `Err`），不得静默降级成同步执行；`join` 消费句柄（move 后不可用，编译期保证）；v1 `panic=abort` 下子线程 panic = 进程 abort（**有定义**），故 `join` 不返回 `Result<_, Panic>`；若 23 章引入 unwind 则同步修改。

**R-24.3-d（必须）时间/睡眠（`has_time`）。**
```man
struct Instant;   // 单调时钟，不可回到过去；比较/相减有定义
struct Duration;  // 纯算术类型；秒/纳秒；溢出口径写死一种（建议 panic，与 D70 一致）
fn Instant::now() -> Instant;  fn Instant::elapsed(self) -> Duration;
fn sleep(d: Duration);          // 可被信号/中断打断：重试到满足（写死）
```
`Instant` 必须**单调**（不受墙钟跳变影响）；墙钟（`SystemTime`）属 1.0 内（D103）（OQ-24-04）；`sleep` 是阻塞点，必须写入 API 契约。注：13 章 §13.3.2-c 规定 `core` 不设 `core::time`，时间类型全部在 `std` 层。

**R-24.3-e（必须）标准输出/错误（`has_stdio`）。**
```man
fn io::stdout() -> Stdout;   // io::Write；行缓冲语义写死
fn io::stderr() -> Stderr;   // io::Write；无缓冲
trait io::Write { fn write_all(&mut self, bytes: &[u8]) -> Result<(), io::Error>; }
```
`print`/`kprint` 是**平台门面**（13 章 §13.3.7-d、D60），不是 `std::io` 的替代：`print` 不建中间 `String`、失败 abort/panic；`stdout`/`stderr` 是显式句柄，写失败返回 `Err`；内部缓冲/锁必须文档化（C-24-3）；内核无 `stdout`（只有 `kprint`/UART sink）。

**R-24.3-f（必须）基本 Unicode 文本（`core` 层，无能力要求）。** `str::chars/bytes/char_indices`（迭代 `char`/`u8`/`(byte_index,char)`）、`str::is_char_boundary`、`str::get(r) -> Option<&str>`、`String::push_char(c) -> Result<(), AllocError>`、`String::from_utf8(bytes) -> Result<String, Utf8Error>`；迭代器**借用不分配**；`str` 下标只按字节范围且必须走边界检查；非法 UTF-8 只能经 `from_utf8` 显式校验；`char` 是 Unicode 标量（4 字节），与 `u8`/`u32` 不混用（13 章 C-9）。

### 4.4 freestanding 契约

- **R-24.4-a（必须）启动/入口。** 无 CRT、无 `__libc_start_main`；入口是链接脚本 `ENTRY(_start)` + `#[entry]`；`_start` 桩：建栈 → 清 `.bss` → 跳真入口（12 章 §12.3.5-a）。启动状态契约（**本章定契约、12 章落实现、23 章引用**）：① 进入 `_start` 时 DF 未定义 → 桩**必须先 `cld`**（GAP-18 第 131 轮实现）；② 栈来自链接脚本（当前 64 KiB），无 guard 页；③ freestanding 必须 `-mno-sse/-mno-sse2/-mno-mmx`（12 章 R-12.3.9-c），x86_64 必须 `-mno-red-zone`（GAP-18 第 131 轮实现）；④ 浮点/SSE 初始状态不保证，使用前必须 BSP 初始化（x86 `_start` 已开 CR4.OSFXSR/OSXMMEXCPT）；⑤ ISR 保存集含 x87/XMM（x86_64；GAP-18 第 141 轮往返测试）。
- **R-24.4-b（必须）内存区域。** freestanding 只有四类区域：栈（链接脚本）、静态区（`.bss`/`.data`）、`Region`/固定池（BSP 注入物理内存）、MMIO（`Cap<Mmio<T>>`，volatile）。任何"堆"都必须由上述之一构造，**不得**假设 OS 分配器存在。
- **R-24.4-c（必须）分配器注入。** freestanding 默认**没有**分配器；启用 `alloc` 层必须显式注入 `#[global_allocator]` 或传 `Region`；未注入 + 有分配点 → 编译错误（目标）/链接期未定义符号（当前）。**因此 `String`/`Vec` 在 freestanding 下不可用**（13 章 §13.3.3-a 正确口径），除非注入分配器并链接 `core`/`alloc`（⬜）。检测：`#[no_alloc]` 调用图（✅）+ 目标能力检查（⬜）。
- **R-24.4-d（必须）panic/abort。** 有可达失败路径就必须有 `#[panic_handler]`（`E-NO-PANIC-HANDLER`，✅）；handler **必须发散（`!`）**——返回型 handler 报 `E-PANIC-HANDLER-RET`（第 133 轮关闭 GAP-01，✅）；`panic=abort`：不展开、不保证 `Drop`、不生成 `.eh_frame`；内核默认动作 = 打印诊断（UART）→ `hlt`/`cli; hlt`（13 章 §13.3.6-c）。
- **R-24.4-e（必须）无 libc 符号要求。** freestanding 产物只允许：① 用户代码与 `#[panic_handler]`；② LLVM intrinsics（`llvm.*`）；③ BSP/链接脚本符号（`_start`/`__stack_top`/`__bss_start`/`__bss_end`/`_kernel_blob`）。禁止 `memcpy/memset/memcmp/memmove/printf/puts/malloc/free/__libc_start_main/__stack_chk_fail/_Unwind_*`。验收：`llvm-readelf -d` 无动态段、`llvm-nm -u` 为空（⬜ 无自动化符号审计，13 章 §13.3.3-c）；当前 `String`/`Vec`/`alloc` helper 会引 `malloc/free/memcpy`（显式链接失败，GAP-17）。
- **R-24.4-f（必须）MMIO/`Cap` 边界。** MMIO 访问必须 `Volatile<T>`/`Mmio<T>`（✅ D57 内建；语义未进规范 = GAP-03/07）；设备能力用 `Cap<Mmio<T>>`（不可伪造/复制，✅ `E-CAP-COPY` 有发射点）；撤销后使用 = trap/fault，绝不 UB（契约，⬜ GAP-07）；`#[domain(user)]` 禁裸指针/`asm!`（✅），`#[domain(kernel)]` 的 unsafe 必须带理由 + 审计（✅）。**R-24.4-g（必须）栈/guard（目标）**：栈溢出必须**可诊断**（guard 页或哨兵值 → `#PF`/`HardFault` → panic handler）；当前无 guard（13 章 §13.3.4-j）；栈大小是链接脚本/`TargetSpec` 的一部分（12 章 §12.4.4），不得由库硬编码。

### 4.5 FFI / ABI

**R-24.5-a（必须）只做 C ABI 子集，⛔ 不做 C++（Itanium/MSVC）与 POSIX/Windows 二进制兼容**（01 章 N5、13 章 C-12）。

| 边界 | Man 侧 | C 侧 | 规则 | 现状 |
|---|---|---|---|---|
| 函数 | `extern "C" fn f(a: c_int) c_int` | `int f(int)` | 符号不 mangle；按目标 C ABI | 🟡 定义/声明/声明块可用（12 章 §12.3.4-c） |
| 结构体/枚举 | `#[repr(C)] struct/enum` | `struct`/`enum` | 顺序/对齐一致；`repr(C)` 是默认布局；错误码用显式值 | 🟡 允许；与 C 侧未对测 |
| 字符串/缓冲 | `&CStr`/`c"..."`；`*mut u8`+`usize` | `const char*`；`void*`+`size_t` | NUL 仅边界，`str` 不直接传；显式长度 | ⬜/🟡 |
| 错误 | `#[repr(C)] enum ErrorCode` | `int` | 0 = 成功；不用 `Result` 直传；`errno` 不作规范来源 | ⬜ |
| 回调 / `core::ffi` | `extern "C"` 函数指针 + `*mut c_void` 上下文；`c_char`/`c_int`/`c_long`/`c_void`/`size_t` | 函数指针；同 C | **需要函数指针类型**（v1 无，12 章 §12.3.5-i）；`core::ffi` 类型表见 13 章 §13.3.10-b | ⬜ GAP-10 |

- **R-24.5-b（必须）回调 ABI（目标形态）。** 回调必须是 `extern "C"` 函数指针 + 显式上下文指针（不得把 Man 闭包直接给 C）：`type Callback = extern "C" fn(ctx: *mut c_void, ev: *const Event) -> i32;`。上下文生命周期由注册方保证；跨边界 panic = 进程 abort；`dyn Fn`/闭包**不是** C 函数指针（`&fn_ptr as &dyn Fn` 被显式拒绝，D67），不能替代回调 ABI。
- **R-24.5-c（必须）版本化结构体规则（可测试）。** ① 首字段必须是 `abi_version: u32` 并显式赋值；② 新字段只能**追加到末尾**，不得改类型/语义/顺序；③ 接收方先读版本：低版本按已知字段读，高版本 → **有定义错误**（返回 `UnsupportedVersion`），不得按旧布局越界读；④ 大小由 `size_of` 得到，C 侧用同一 `sizeof`，填充字节不逐字节比较（13 章 §13.5.4）；⑤ 改语义 = 新接口 + 新版本号。反例：版本 +1 后旧接收方必须返回错误而非读垃圾；追加字段后旧接收方必须仍工作。
- **R-24.5-d（必须）符号规则（与 12 章一致）。** 普通函数 `l.<name>`；`extern "C"`/`#[no_mangle]` 不 mangle；panic 固定 `l.panic`；入口 `_start`；中断桩 `<name>_isr`。**当前只有一级前缀**，无包前缀/泛型后缀 → 跨包同名撞符号（GAP-10），关闭前不得宣称"符号契约支持包隔离"。

### 4.6 文本 / Unicode 契约

- **R-24.6-a（必须）`str` 是合法 UTF-8。** 跨 OS 边界读入的字节是 `Vec<u8>`/`&[u8]`，转文本必须经 `String::from_utf8`（`Result`）；`from_utf8_lossy` 必须显式调用，不得隐式替换。**R-24.6-b（必须）`char` 是 Unicode 标量值**：4 字节；与 `u8`/`u32` 无隐式转换；`as char` 对非法标量值（代理区/越界）语义必须写死（报错或 panic，13 章 OQ-13-07）——当前未定义，标 ⬜。
- **R-24.6-c（必须）迭代/切片基础。** 文本按 `char` 或字节迭代；切片只允许字节范围且必须 `is_char_boundary`；`str::get` 返回 `Option` 而非 panic；**`str` 不支持 `s[i]` 下标**（13 章 §13.4.5）；`for x in str` 的目标形态 = `for c in s.chars()`（当前 D63 明确不做 `str` 直接遍历）。**R-24.6-d（必须）无 locale、无隐式分配**：不提供 locale 相关大小写折叠/排序/数字格式化；排序是字节序（长度优先 + 逐字节），不依赖 `strcmp`/locale（13 章 R-13.3.8-a）；`chars`/`bytes`/`char_indices` 借用不分配，`to_string`/`from_utf8` 显式分配，`format_into` 无堆，`print` 不建中间 `String`（13 章 §13.3.7-c）。
- **R-24.6-e（必须）Unicode 版本与 OS 字符串边界（目标）。** 大小写/字符属性依赖的 Unicode 版本必须**固定并写清**（随工具链 vs 固定表 = OQ-24-08；标识符版本未冻结 = GAP-08）；不隐式 NFC/NFD；Windows 路径是 UTF-16、Linux 是字节串，因此必须有 `Path`/`OsStr` 不透明类型，`Path::to_str() -> Result<&str, Utf8Error>`（失败可处理），安全 API 不得把非 UTF-8 路径截断/替换。⬜ 当前无 `Path` 类型。

### 4.7 平台能力声明 `PlatformSpec`

**R-24.7-a（必须）`PlatformSpec` 是目标能力的布尔投影（最小集；扩展需 12 章 `TargetSpec` 同步）。**

| 字段 | 为真表示 | 为假时使用相关 API 的结果 |
|---|---|---|
| `has_os` | 有进程/文件/时间等 OS 抽象 | `use std` = 编译错误 `E-PLATFORM-STD-UNAVAILABLE` |
| `has_threads` | 可创建线程 | `thread::spawn` = 编译错误 `E-PLATFORM-NO-THREADS` |
| `has_fs` | 有文件系统 | `fs::*` = 编译错误 `E-PLATFORM-NO-FS` |
| `has_alloc` | 有可用分配器（host 默认真；freestanding 注入后真） | 分配 API = 编译错误 `E-PLATFORM-NO-ALLOC` |
| `has_stdio` | 有标准输出/错误 | `stdout`/`stderr` = 编译错误 `E-PLATFORM-NO-STDIO` |
| `has_time` | 有单调时钟/睡眠 | `Instant`/`sleep` = 编译错误 `E-PLATFORM-NO-TIME` |

- **R-24.7-b（必须）来源与防伪造。** `PlatformSpec` 由**构建目标**决定（编译器内置 triple 能力表；target 包 `target.json` 只能提供**更窄**声明，14 章 §3.9.6），**源码不得声明/覆盖**（C-24-6）；冲突 → `E-PLATFORM-SPEC-CONFLICT`。理由：否则"用 std 编到裸机"会变成运行期崩溃而不是编译错误。
- **R-24.7-c（必须）与 12 章 `E-TARGET-*` 分工。** **目标不存在/无后端** = `E-TARGET-*`（12 章）；**目标存在但能力不足** = `E-PLATFORM-*`（本章）；两族不互借、不合并。
- **R-24.7-d（⬜）编译期拒绝计划码**（**未进 `codes::ALL`**；13 章曾建议 `E-STD-NOT-AVAILABLE`，最终只保留一族，不并存）：`E-PLATFORM-STD-UNAVAILABLE`（`has_os=false` 时 `use std`）、`E-PLATFORM-NO-{THREADS,FS,ALLOC,STDIO,TIME}`（对应能力为假）、`E-PLATFORM-ALLOC-NOT-INJECTED`（freestanding 有分配点未注入）、`E-PLATFORM-SPEC-CONFLICT`（声明与目标冲突）、`E-PLATFORM-DEP-DIRECTION`（分层依赖倒置）。**平台能力矩阵见 §5.2。**

### 4.8 安全边界

- **R-24.8-a（必须）host std 的 unsafe 内核最小化。** 每个 std API 的"unsafe 内核 / 安全 API 必须补的校验"必须逐条写清：

| API | unsafe 内核 | 安全 API 必须校验 |
|---|---|---|
| `fs::read`/`fs::write` | syscall/`read`/`write` | 路径合法、EOF 语义、短读/短写循环、文件关闭 |
| `thread::spawn` | clone/线程创建 syscall | 句柄所有权、join 一次、失败不降级 |
| `sleep`/`stdout::write`/`env::set_var` | 时钟/写 fd/写进程环境 | `Duration` 合法、EINTR 重试；缓冲/锁语义、短写；单线程启动期约束、名称合法 |

- **R-24.8-b（必须）用户/内核边界。** 用户域（`#[domain(user)]`）不得直接调用内核函数/裸指针/`asm!`（✅ 已实现，P0-25 已修），只能经 syscall/IPC（系统侧 ABI，不在本章定义）；内核域（`#[domain(kernel)]`）unsafe 必须 `#[unsafe(reason)]` + 审计（✅）。**链接/页表隔离是目标形态，未实现**（GAP-07）：不得把"域检查"说成"隔离已成立"。
- **R-24.8-c（必须）`Cap`/`UserPtr` 关系。** `Cap<T>` = 不可伪造的所有权证明：可持有/派生/撤销、`Cap<Mmio<T>>` 做 MMIO；不可复制（`E-CAP-COPY`）、不可由普通值构造、不可伪造。`UserPtr<T>` = 内核持有的用户地址空间指针（目标形态）：可复制后交给校验/拷贝例程、由 syscall 边界产生；**不可直接解引用**、不可当成内核 `*mut T`、不可由整数伪造。规则：`UserPtr` 解引用必须经"校验长度/可访问性 → 拷贝"的安全 API（目标）；撤销/解映射后使用 = trap/fault，绝不 UB（契约，⬜ GAP-07）；`cap_from_mmio` 一类构造点必须进 03/18 规范表（当前未进 = GAP-07）。
- **R-24.8-d（必须）不把平台细节泄漏给安全层。** fd/句柄必须是**不透明类型**（`File`/`Thread`），不得暴露 `i32` fd；错误必须是 `enum`（无堆字符串）；不得让用户把 `usize` 当句柄；平台私有结构（`FILE*`/`HANDLE`）不进安全 API。**R-24.8-e（必须）unsafe 账本**：每个 std 平台适配的 `unsafe` 块必须有理由、前置/后置条件、测试；`lanc audit unsafe` 缺理由即失败（14 章）；std 的 unsafe 行数计入 01 章 unsafe <20% 目标。

---

## 5. 表格

### 5.1 std API 状态表

> 状态：✅ 有测试 · 🟡 部分/仅编译器内建 · ⬜ 计划。第 1–7 行是 host std 目标 API（全 ⬜）；第 8–10 行是平台/ABI 现状；第 11–13 行是编译器内建（不属 std，但可作当前能力的唯一证据）。

| # | 模块/API | 层/能力 | 状态 | 证据/缺口 |
|---|---|---|---|---|
| 1 | `fs::read/write/open/remove/metadata/read_dir`、`File::*` | std/`has_fs` | ⬜ | 无 API（13 章 §13.6.1） |
| 2 | `process::args/exit`、`env::var/vars/set_var`；`thread::spawn/join` | std/`has_os`、`has_threads` | ⬜ | 无 API；线程依赖 23 章 + 泛型/闭包 |
| 3 | `Instant`/`Duration`/`sleep`；`io::stdout/stderr/Write` | std/`has_time`、`has_stdio` | ⬜ | 无 API |
| 4 | `str::chars/bytes/char_indices/is_char_boundary/get`；`String::from_utf8/push_char` | core/alloc | ⬜ | `str` 有布局（13 章 §13.3.8-b）；无文本 API |
| 5 | `Path`/`OsStr`、`io::Error`/`ErrorKind` | std/`has_os` | ⬜ | 无类型（OQ-24-08） |
| 6 | `Layout`/`Allocator`/`GlobalAlloc`/`Region`/`Pool`/`try_alloc`/`#[global_allocator]` | alloc/`has_alloc` | ⬜ | 无 trait/属性（13 章 §13.3.5-e、§13.2.3） |
| 7 | `core::ffi`（`c_int`/`CStr`/`c"..."`） | core | ⬜ | 无类型；`c"..."` lexer 不支持（13 章 §13.3.8-b） |
| 8 | `--freestanding` 启动/入口 | 平台 | ✅ | x86_64 可启动（`boot.rs`/`qemu.rs`）；`cld`/red zone/ISR 浮点保存 GAP-18 已关闭（`fp_context.rs`） |
| 9 | `extern "C"` 最小 ABI | 平台 | 🟡 | 定义/声明/声明块可用；版本化/回调整体 ⬜ GAP-10 |
| 10 | 分配器直映射 `alloc`/`free` | 平台 | 🟡 | `emit.rs` 直映射 CRT `malloc/free`；OOM 静默 = GAP-17 |
| 11 | `print`/`format`/`format_into`/`kprint` | 平台门面 | ✅ | 编译器内建、编译期展开（13 章 §13.3.7-f；非 std crate） |
| 12 | `String`/`Vec` 基础子集 | 平台门面 | 🟡 | 编译器内建（L8b/L8c）；OOM 缺陷 GAP-17；非 crate |
| 13 | `#[no_alloc]` 调用图检查 | 编译器 | ✅ | `no_alloc_attribute_is_enforced`（13 章 §13.3.5-d）；std API 未覆盖 |

### 5.2 平台能力矩阵

| 目标族 | `has_os` | `has_threads` | `has_fs` | `has_alloc` | `has_stdio` | `has_time` | `std` 可用 | 现状 |
|---|---|---|---|---|---|---|---|---|
| host：Windows x64 / Linux x64 | 真 | 真 | 真 | 真（默认） | 真 | 真 | 可（目标） | ⬜ std 不存在；`lanc env --json` 已留 `std` 字段但路径不存在（14 章 §3.8.4） |
| freestanding x86_64（Tier 1） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 QEMU 启动 `BLM`；无可注入分配器（13 章 §13.3.3-a） |
| freestanding aarch64/riscv64（Tier 1） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 交叉 QEMU 实跑；data layout 硬编码 x86_64（GAP-16） |
| UEFI（Tier 2） | 假 | 假 | 真（目标） | 真（目标） | 真（目标） | 真（目标） | ⛔（v1） | 🟡 编译/链接 COFF+PE32+，不启动（12 章 §12.4.4） |
| wasm32（Tier 2） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 编译级只产 WASM object（12 章 §12.4.4） |
| thumbv8m（Tier 2） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 编译级 `EM_ARM`，无启动验收 |

> 本表是**目标能力设计**，现状列才是实现状态。"真"= 规范上该目标族拥有该能力；"仅注入"= 只有显式提供分配器才为真；"std 可用"= 目标形态允许 `use std`（当前无 std crate，全部 ⛔）。UEFI 归 freestanding 家族（固件环境，无进程/线程模型），能力按固件协议单列。

> **D94 兼容目标不改变本表**：32/64 位冷门/DIY 架构的 AOT 兼容（MIR→C/LLVM/胖包）是 1.0 兼容批次（19 §4.17），需目标 profile/BSP/证据；未实现/未验证不计入支持。8/16 位仍非目标。**A6/D500：D94 不阻塞 Gate-L/Gate-E；排在 Gate-E 后，与四驱动库/嵌入式通用内核并行（Pure 最后且搁置，D503），BOMB-01 前完成**。

### 5.3 allocator 失败策略表

| 构造 | 默认（不可恢复） | 显式可恢复（`try_*`） | `#[no_alloc]` 内 | 当前实现 |
|---|---|---|---|---|
| `Box::new` | abort/panic | `Box::try_new` → `Err` | 编译错误 | ⬜ 无 `Box` |
| `Vec::with_capacity`/`push` | abort/panic | `try_with_capacity`/`try_reserve` → `Err` | 编译错误 | 🟡 内建；OOM 未检查（UB）= GAP-17 |
| `String::from`/`push_str` | abort/panic | `String::try_from`/`try_reserve` → `Err` | 编译错误 | 🟡 失败返回空串/不查 null = GAP-17 |
| `format` | abort/panic | `try_format` → `Err` | 编译错误 | 🟡 内建；`try_format` 不存在（13 章 §13.3.5-i） |
| `Region::try_alloc` / `Pool::alloc` | —（没有不可恢复版） | `Err(OutOfMemory)` / `None` | 允许（预分配） | ⬜ 无 `Region`/`Pool` |

### 5.4 多架构目标 profile 与目标解析（D94；规划，未实现）

> 决策见 19 §4.17 D94、D500（A6）；12 §12.4.4-C、14 §3.8.6。**规划；不改变当前平台矩阵/现状**。范围仅 32/64 位；8/16 位不做；**D94 不阻塞 Gate-L/Gate-E，Gate-E 后与四驱动库/嵌入式通用内核并行（Pure 最后且搁置，D503），BOMB-01 前完成**。

**目标 profile 字段（语义）**：

| 字段 | 含义 |
|---|---|
| `id`/`name` | 板卡/平台标识（用户可见板卡名/产品名，优先于裸架构名） |
| `triple`/`arch` | 目标三元组/ISA；只接受 32/64 位目标 |
| `pointer_bits` | 32 或 64；决定 `usize`/指针/ABI/布局 |
| `endian`/`abi` | 字节序、C ABI/调用约定/符号/入口 |
| `layout` | data layout/对齐/链接脚本/内存布局 |
| `memory` | Flash/RAM/栈/加载地址/分区/容量 |
| `flash` | 容量/擦除/保护/烧录协议（D95 使用） |
| `probe_id` | SWD/JTAG/UART/USB/ROM bootloader 等只读身份匹配规则 |
| `toolchain` | C 编译器/LLVM/SDK/BSP 来源与版本 |
| `support` | native Tier / AOT 兼容 / planned/partial/unsupported + 证据 |
| `capabilities` | `has_os`/`has_threads`/`has_fs`/`has_alloc`/`has_stdio`/`has_time` 等（§5.2） |

**目标解析（必须 fail-closed）**：

1. 显式 `--board`/`--target`；
2. 项目/板卡清单（`mans.toml` 等声明）；
3. **本机宿主**（仅目标=宿主/显式 host；freestanding/嵌入式项目不得默认宿主）；
4. 连接的设备探针（D95；只读识别 + 用户确认）；
5. 显式的胖/可移植模式（D94；胖包选择/VM 运行时）；
6. 仍无法确定 → **报错并列出候选/指引**。

- **禁止静默回退**：不得在目标不明时默认宿主、VM、模拟器、旧架构或“先烧测试镜像猜架构”；目标与板卡 profile 不一致必须拒绝。
- **架构 ≠ 板卡**：同架构不同 Flash/RAM/时钟/引脚/启动/分区/烧录算法，必须用 profile；仅选架构不足以嵌入式烧录。
- **执行路径**：原生 AOT（现有 Tier）/构建期 AOT（MIR→C/LLVM）/胖二进制/可选应用级 VM；运行时机器码翻译仅 PC/旧二进制兼容，不是默认；系统级 BSP/驱动/ISR/MMIO/DMA 仍需目标平台实现；8/16 不支持。
- **D95 烧录助手**消费 profile/probe/容量/自检/烧录服务；其流程和安全约束见 19 §4.18、编辑器 26.4.3/22 ED-61/13 §8.1.1。
- **源码分离**：profile/后端/烧录相关代码放 `compat/` 与 BSP/嵌入式仓；core 不加设备特判/厂商名；未实现/未验证不得标 supported。**规划，未实现**；不影响当前 §5.2 状态。

### 5.5 两平台层（PC/嵌入式）与公共核心（D96；D108 删服务器；规划）

> 决策见 19 §4.19 D96；**规划/边界，不改变当前 §5.2 矩阵与 Gate-L**。不改语言语法/关键字；平台差异走 target/profile/BSP/驱动/SDK/`compat/`。

| 平台层 | 组成 | 阶段/边界 |
|---|---|---|
| **PC/桌面** | Pure 内核/驱动宿主/FS/合成器/系统 UI/AppReg/进程/用户/桌面；Man-App/应用 UI；Windows 旧应用 W0/W1 桥接（非 TCB/可选）；GPU/W2 按 D103 纳入 1.0（阶段后置） | Gate-S/P1–P5；不新增语言特性；不替代 Windows 内核/反作弊；**D503/D505：Pure 最后阶段、当前搁置（非当前主环；恢复时源码公开但禁商用，计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款，具体文本恢复前定稿，当前不改 LICENSE）；Man-App 当前搁置（范围保留、不删除；许可 MITNC-1.0）** |
| **嵌入式** | Man System/no_std + BSP/板卡 profile/驱动/嵌入式 UI/probe/烧录/真机；**Man 嵌入式通用内核（Man Embedded Kernel；名称暂定；D501/D503/D505）；K0–K3 正式里程碑（非 Gate）；计划仓库 `Man-embedded-kernel`、本地 `Man嵌入式内核`（K0 时才建仓，不早于四驱动库完成）；K1=QEMU riscv32 virt + STM32F407G-DISC1（Cortex-M4F，thumbv7em，板载 ST-LINK）；K2=ESP32-C6-DevKitC-1（RISC-V RV32IMAC）+ I2C/SPI；独立小内核、复用 `Man-driver-common/embedded`/PlatformSpec/C ABI/可选嵌入式 UI；MITNC-1.0 可商用+公开源码；K1 后公开源码/示例/移植指南，二进制/Release 不发布；不写实现**；D94 目标/AOT + D95 烧录 | post-Gate-E 非阻塞；**四驱动库后 → 内核 K0–K3 → Pure 前**；仅 32/64；8/16 非目标；不承诺所有板卡/无线 |


- **公共核心**：一套 Man System（Gate-L）+ C ABI/FFI + Cap/域/UserPtr + 并发/异步/线程/TLS + host std/allocator + 诊断/工具链 + 目标 profile/AOT；不在 core 写平台特判。
- **四要求**：无 GC/隐藏分配/运行时；安全默认/不静默错值；语言核心/27 关键字不膨胀；平台 API 放独立 SDK/驱动/BSP/`compat/`；不承诺“一份代码/一个二进制通吃所有平台”。
- **顺序（D503/D505）**：**语言（Gate-L）→ 编辑器（Gate-E）→ 四驱动库 → Man 嵌入式通用内核（Man Embedded Kernel；K0–K3；D501/D503/D505；正式里程碑非 Gate；K1=QEMU riscv32 virt + STM32F407G-DISC1，K2=ESP32-C6-DevKitC-1 + I2C/SPI）→ Pure（最后阶段、Gate-S、当前搁置、非当前主环）**；**Man-App 当前搁置（范围保留、不删除；许可 MITNC-1.0）**；**BOMB-01 在 Pure 后**；不新增 Gate；**D94 不阻塞 Gate-L/Gate-E，排在 Gate-E 后，与四驱动库/嵌入式通用内核并行（Pure 最后且搁置，D503），BOMB-01 前完成（A6/D500）**；**D95 可选 post-Gate-E，不计入 Gate-E 首期/DM-EMB 核心验收**；不改 D72/D90/ED-53/ED-55。**服务器线路已删除（D108）**。
- **不做**：8/16、XT/AT/8086、Windows 内核驱动/反作弊、平台 API 塞 core、语言方言/领域关键字、所有 DIY/板卡承诺；**服务器产品线/完整栈/服务器 profile（D108 删除）**。
- 详见 19 D96/D108、17 §3.2.19/§5.4、22 GAP-27（已删除）、GAP-16/D94/D95、Pure 设计文档与 D95 编辑器文档。

### 5.6 五模式/目标能力/库使用矩阵与负例测试（D97；规划）

> 决策见 19 §4.20 D97、D500；模式/库矩阵见编辑器 26.10；**规划，不改当前平台矩阵/§5.2**，不新增模式/语法。**“五模式”是设计/模式矩阵本体，不等于首期交付五个编辑器页面**（D326/D497/D500：首期 EMB/DRV/LIB+项目中心；ISO/APP 设计保留、首期不展示入口；页面独立/函数定位条/两级验收见 17 §3.4.3）。

**目标 profile 增补（D97 规划字段，与 24 §5.4/D94 对齐）**：

| 字段 | 说明 |
|---|---|
| `platform` | `pure` / `linux` / `windows` / `baremetal` / `rtos` / `custom`；Pure 系统/Pure 应用/宿主/裸机/RTOS 区分 |
| `modes` | 该目标允许的项目模式子集（ISO/应用/嵌入式/驱动/库；库可跨目标）；项目 mode 必须 ∈ modes |
| `capabilities` | `has_os`/`has_threads`/`has_fs`/`has_alloc`/`has_stdio`/`has_time`；host/Pure 可增最小 `network`/`tls`（非服务器产品；D108 删 `server`）；Pure 可增 `pure_api`/`pure_app_sdk`；未声明=false |
| `bsp`/`toolchain`/`board` | BSP/工具链/板卡标识；D95 使用 probe/flash 信息 |
| `requires`（库侧） | 能力/平台/服务契约（如 `has_os`、`has_alloc`、`has_threads`、`pure_api`、`pure_app_sdk`、`pure_system_ui`、`embedded_ui`、`server_sdk`）；缺失即拒绝 |

**能力门控（必须 fail-closed）**：

- 应用/嵌入式/驱动/ISO/库只能使用 `requires` 满足的目标能力；目标 `has_os=false` 时 FS/网络/线程/TLS/宿主进程 API 不可用；`has_alloc=false` 时 String/Vec/malloc 不可用，除非显式注入 allocator；`has_threads=false` 时线程/阻塞 API 不可用；无 MMU 目标不提供页表/用户态隔离，仅 Cap/域/审计/板级约束；
- `use std` 只对 `std` 允许的 target/profile；裸机/无 host 目标报 `E-PLATFORM-STD-UNAVAILABLE`（规划）；无 host libc/CRT；`#[no_alloc]` 覆盖调用图；交叉 `--run` 拒绝；
- **Pure 专属**（内核/DriverOps/AppReg/系统 UI/App SDK）只在 `platform=pure` + 对应 mode/官方库；**Win32/COM/POSIX** 五模式均禁（兼容层另隔离）；**server host API** 1.0 内（D103）只在 `network`/`tls`/`server` + 支持 modes；嵌入/驱动禁止；**无静默回退宿主/VM/模拟器**；目标/板卡未知 fail-closed；
- 库 `kind`/`supported_modes`/`requires` 与项目 mode/目标/能力不符 → 包管理器/编译器/链接器拒绝；传递依赖同样检查；UI/驱动/应用 SDK 按 26.8；官方 UI 库特例；未声明/空 `supported_modes` 无效；8/16 拒绝；32/64 由 D94 profile/pointer_bits 校验；
- 交叉目标/产物：不链宿主 libc/CRT、不混模式产物、无 host 符号 fallback；链接失败即失败；产物类型按模式（ISO/应用 `.pck`/嵌件固件/驱动库/库包）；D95 烧录不猜目标。

**负例（目标/能力/链接子集；完整见编辑器 26.10 D97-N01..N24）**：

1. 嵌入目标 `has_os=false` 使用 FS/线程/网络/TLS/host std → 编译/包校验拒绝；
2. 嵌入目标 `has_alloc=false` 用 String/Vec/malloc 或 `#[no_alloc]` 被破坏 → 拒绝；
3. 嵌入/交叉目标 `--run`、或静默起宿主进程 → 拒绝；
4. 应用/ISO/Pure 专属 API 在非 `pure`/非对应 mode 目标 → 拒绝；
5. 目标无 BSP/profile/未知板卡/模式不在 `modes` → fail-closed；
6. 8/16 位、64 位二进制塞 32 位目标、AOT 目标不匹配 → 拒绝；
7. 嵌入/驱动链接到 host libc/CRT/未声明 C 库或混合产物 → 链接/包校验失败；
8. 服务器 API 已删除（D108）；network/tls 仅作 host/Pure 最小系统能力，嵌入/驱动/无能力目标 → 拒绝；不得新增第六模式；
9. C/asm/unsafe 绕过被禁子系统 → 包/链接/审计拒绝（允许模式内的显式出口除外）。

**阶段/归属**：GL-08/PlatformSpec + GAP-20；GAP-16/D94 profile；GAP-22/GL-04e 包元数据；编辑器 26.10/26.7.3；**D94 不阻塞 Gate-L/Gate-E，Gate-E 后与四驱动库/嵌入式通用内核并行（Pure 最后且搁置，D503），BOMB-01 前完成（A6/D500）**；**D95 可选 post-Gate-E（不计入 Gate-E 首期/DM-EMB 核心验收）**；D97 设计/验收，**不是 Gate-L must、不新开 Gate**；未实现，不宣称当前已保证。**首期编辑器范围按 D326/D497/D500（EMB/DRV/LIB+项目中心；ISO/APP 设计保留、首期不展示入口；非统一页面；Gate-E 两级验收）**；**A5/D500：GAP-21/22 为 Gate-E 入口硬条件（语言阶段关闭、无通用 waiver）；GAP-11 仅 E0–E1 限时 waiver、E2 前必须关闭**。

### 5.7 库包 `.manpkg` 的验证/目标/模式契约（D98/D99；规划）

> 见 19 §4.21/§4.22、14 §3.7.6/§3.7.7、编辑器 26.11；**规划，不改变当前 §5.2/§5.4/§5.6**。

- **库包是单文件 `.manpkg`**：manifest + 源码/IR + 可选目标静态对象 + assets/docs + 许可/SBOM/签名；不是 `.so`/`.dll`/文件夹；静态链接进应用/编辑器/ISO/固件；Pure 应用 `.pck`/`.gm`、系统 ISO、嵌入固件另属产物第三方运行兼容 C ABI/WASM/RZ/VM。
- **目标/模式契约**：包 manifest 记录 `kind`/`supported_modes`/`requires`，与 D97 目标 profile（platform/modes/capabilities/pointer_bits/ABI/endian/compiler/edition）匹配；嵌入不得使用 ISO/Pure/系统 UI/应用库/宿主 API/宿主 libc/CRT/动态库；不满足 fail-closed；未知/多候选拒绝；无静默回退。
- **验证（D99）**：包/文件哈希+签名+发布者信任；manifest 签名（不靠明文说明）；逐文件完整/无未列/无穿越；**整包内容**（所有模块/依赖/预编译对象，不只样例/被调用函数）在 mode+target 下验证；预编译对象符号/重定位/节/动态依赖/ABI/target/指针宽度/CPU/endian/编译器检查；禁止被禁子系统/宿主 libc/CRT/`.so`/混合对象；递归依赖；C/asm/unsafe 审计；编译器/链接器/包管理器/CI 多层拒绝；手改 manifest/CLI 同规则。
- **“跑一遍库”**：无独立入口/需硬件/OS；宿主运行不能证明目标；可能只触发部分路径；不能证明无禁用调用/安全；可选自检/QEMU/板卡/D95 仅补充；不默认在宿主跑不可信库；不把跑通当 supported。
- **信任边界**：签名=发布者/完整性，不等于安全；预编译不能完全语义证明；C/asm/unsafe/硬件/无 MMU 边界；恶意发布者需 registry/审计/SBOM/撤销；不承诺零漏洞；本地未签名包仅显式开发模式、不得进发布。
- **阶段**：D98/D99 设计/验收，非 Gate-L/Gate-E must、不新开 Gate；实现按 GL-08/GAP-09/11/12/22/D97 + 编辑器/包管理/驱动/UI 发布阶段；当前无 `.manpkg`/验证器/registry；不宣称已防护。见 26.11 负例/验收。

---

## 6. 语义细则与边界

### 6.1 平台失败三分类

| 构造 | 期望分类 | 规范行为 | 当前实现 | 判定 |
|---|---|---|---|---|
| 文件不存在/权限不足/路径非法（空/NUL/非 UTF-8） | 【有定义】 | `Err(io::Error{kind: NotFound/PermissionDenied/InvalidInput})`；不得 panic/UB/截断 | 无 API | ⬜ |
| 短读/短写、`EINTR`、EOF、超时 | 【有定义】 | 返回实际字节数，调用方循环；std 内部重试 `EINTR`；EOF/零长度 = `Ok(0)`；超时 = `Err(TimedOut)`，不得无限阻塞 | 无 API | ⬜ |
| OOM（默认 API / `try_*`） | 【有定义】 | abort/panic；`try_*` 返回 `Err(OutOfMemory)` | 静默空串/UB；无 `try_*` | 🔴 GAP-17 |
| 线程创建失败 / 线程 panic（v1） | 【有定义】 | `Err(thread::Error)`，不得静默同步执行；子线程 panic = 进程 abort | 无 API | ⬜ |
| 未注入分配器却有分配 / 目标无能力却用 std API | 【报错】 | 编译错误（目标）或链接期未定义符号（当前）/ `E-PLATFORM-*`（计划码） | 链接失败（显式）；无能力检查 | 🟡/⬜ GAP-17 |
| panic handler 返回（不发散） | 【报错】 | `E-PANIC-HANDLER-RET`（第 133 轮实际码名；12 章 §12.4.9 的 `E-ABI-PANIC-NO-RETURN` 为建议名，以 18 章码表为准） | 报错（MIR 验证器） | ✅ GAP-01 已关闭 |

### 6.2 "不隐藏"检查清单

| # | 检查 | 判定方法 | 当前 |
|---|---|---|---|
| 1 | 无隐藏分配 | `#[no_alloc]` 调用图闭包检查；`--emit-ir` 断言函数内无 `malloc` 调用 | ✅ 内建 `alloc/free` 已查；std 未覆盖 |
| 2 | `print`/`format_into` 不建中间 `String`；`format` 分配点可见 | IR/汇编断言调用点分配；`format` 外无分配调用 | ✅ `print_writes_formatted_output`、`format_into` 已测；🟡 OOM 缺陷 GAP-17 |
| 3 | 无隐藏线程/锁 | API 表只有 `thread::spawn` 建线程；内部锁写入契约且提供可判形态（`try_*`/结果） | ⬜ 无 API |
| 4 | 无隐藏阻塞 | 每个可能阻塞的 API 必须写"阻塞点 + 有无超时版本"；safe API 不得无超时阻塞 | ⬜ 无 API |
| 5 | OOM 可见 | null 分配器注入：默认 abort、`try_*` 返回 `Err` | 🔴 GAP-17 |
| 6 | 无隐藏格式化/平台调用 | `print`/`kprint` 只接受 `Format`；每个安全 API 列出其 syscall/BSP 集合 | ✅ 格式化内建（13 章 §13.3.7-c）；平台调用 ⬜ |

### 6.3 正例 / 反例（反例必须能失败）

| 规则 | 正例 | 反例（当前应失败/已失败） |
|---|---|---|
| std 默认不链 | core-only 程序编到 `x86_64-unknown-none` | `use std` 编到 none 目标 → 应 `E-PLATFORM-STD-UNAVAILABLE`（当前无检查 = 缺口） |
| OOM 可见 | 注入 null 分配器后默认 API abort | 当前 `String::from` 返回空串（**反例未失败** = GAP-17） |
| freestanding 无 libc | 聚合搬运用整体 load/store | `String`/`Vec` 在 freestanding 链接 → `undefined symbol: malloc`（**显式失败**，符合"报错"） |
| `#[no_alloc]` | 纯计算/`format_into` | `#[no_alloc]` 函数调用 `alloc` → 编译错误（✅ 已实现） |
| panic 发散 / 版本化结构体 / 能力拒绝 | `#[panic_handler] fn p() !`；版本匹配正常读；`has_fs` 目标用 fs | `fn p() {}` 应报错（当前不报）；高版本传旧接收方应 `UnsupportedVersion`；`has_fs=false` 用 fs 应 `E-PLATFORM-NO-FS`（均未实现） |

### 6.4 边界情形

| 情形 | 规则 |
|---|---|
| 零长度 `read`/`write`；EOF | 返回 `Ok(0)`；不分配、不阻塞；EOF 不得 `Err` |
| 空路径 / 路径含 NUL / 超长路径参数；符号链接/junction | `Err(InvalidInput)`/平台错误映射，不截断、不上系统调用；符号链接默认跟随（与 OS 一致），`metadata` vs `symlink_metadata` 区分 |
| `Duration` 溢出 / `Instant` 回退 | 写死一种（建议 panic）；平台保证单调，不可用则编译期 `has_time=false` |
| `thread::join` 两次 / `process::exit` 之后 | 编译错误（move 后不可用）/ 不可达；不允许依赖 `Drop`（11 章） |
| 用户输入驱动 `str` 索引 | 必须 `get`/`is_char_boundary`；非法边界 = `None`，不 panic |

---

## 7. 实现落点

### 7.1 与既有章的落点

| 落点 | 本章要求 | 现状 |
|---|---|---|
| 13 章 §13.3.1/§13.3.2/§13.3.3/§13.3.5/§13.4.1/§13.6.2 | 分层、默认 core-only、无 libc 符号、分配器契约、能力×层矩阵、目标布局 | 契约已写；crate 不存在（13 章 §13.6.1）；符号审计缺测试 |
| 12 章 §12.3.4/§12.4.3/§12.3.6/§12.4.4 | C ABI/符号/入口；`TargetSpec`/Tier；`PlatformSpec` 从 `TargetSpec` 投影 | `extern "C"` 最小；版本化/回调 ⬜ GAP-10；`--target` 无白名单 GAP-16 |
| 14 章 §3.8.4/§3.9.5/§3.9.6/§3.9.8 | `MAN_STD`/`env --json`/doctor D3；full 包带 std；target 包带 std/sysroot/link.ld/target.json | `std` 字段存在但路径不存在；D3 skip；full/target 包未交付（GAP-12） |
| 07 章 §3.4/§4.2 | `mans.toml` std 开关、包可见性、`lib::f` | 只解析 package/dependencies/edition；`[workspace]` 被拒；`lib::f` 不可用 |
| 23 章（并发/内存模型/ISR 契约） | 线程 API 语义底座：数据竞争、happens-before、ISR 借用、`Send`/`Sync` | 未实现（GAP-03）；本章只定义 `has_threads` 与 API 形状 |

### 7.2 规划中的 crate（目标，⬜ 均未创建）

```text
lib/core/*.mans   # 无 OS：mem/atomic/volatile/maybe_uninit/cell/ffi
lib/alloc/*.mans  # Layout/Allocator/GlobalAlloc/Region/Pool/Box/Vec/String
lib/std/*.mans    # fs/process/env/thread/time/io/fmt/collections
Rust 侧（编译器仓库，规划名）：l-core / l-alloc / l-std（最终命名见 OQ-24-02；16 章 OQ-16-01 已登记）
```
规则：`l-std` **只**放"host 平台适配 + std 实现"，不得把 `lanc` 的 CLI/工具逻辑放进 std；`.mans` 与 Rust crate 的实现分工由 OQ-24-02 定。

### 7.3 编译器必须认的钩子（不能放库）

| 钩子 | 为什么必须编译器认 | 落点 | 状态 |
|---|---|---|---|
| `PlatformSpec` 校验 | 能力来自目标，源码不能伪造 | `lanc` 目标解析 + HIR/包检查 | ⬜ |
| std opt-in（包描述符） | 默认 core-only 要在解析期生效 | `pkg.rs`（07/14） | ⬜ |
| `#[global_allocator]` | 要确定默认分配后端 | HIR/MIR/链接 | ⬜（属性未实现） |
| `#[no_alloc]` 调用图 | 效果检查必须在编译期 | `l-main`（✅ 已有） | 🟡 覆盖 std 待补 |
| `#[panic_handler]` 发散检查 | 失败块签名是链接契约 | MIR 验证器 | ✅ 第 133 轮（GAP-01 关闭） |
| `extern "C"`/`repr(C)`/`no_mangle`、版本化结构体 | 符号与跨语言布局确定 | HIR+codegen（✅ 最小） | 🟡/⬜ |

---

## 8. 测试与验收

### 8.1 测试清单

| ID | 测试 | 断言 | 状态 |
|---|---|---|---|
| T-24-HS-01 | host std smoke（`lanc new` 工程） | 写文件→读回；`args`/`env`；`spawn`+`join`；`sleep`；stderr；Unicode 往返 | ⬜ |
| T-24-HS-02 | 无隐藏分配 | `#[no_alloc]`+`format_into` 通过；`#[no_alloc]`+`alloc` 失败；IR 无 `malloc`（`format` 的分配覆盖为目标，⬜） | 🟡 内建已测（`no_alloc_attribute_is_enforced`） |
| T-24-HS-03 | OOM 注入 | 失败分配器注入：默认 API abort/panic；`try_*` 返回 `Err`；无空串/UB | ⬜（当前反例未失败 = GAP-17） |
| T-24-FS-01 | freestanding 分配器 + 启动契约 | `Region::try_alloc` 预算内成功、超预算 `Err`；`llvm-nm -u` 为空；`_start` 先 `cld`、`.bss` 清零、`-mno-red-zone` 生效 | 🟡 启动契约 ✅（`BLM`/`cld`/red zone/ISR 浮点往返均已测）；`Region::try_alloc` ⬜ |
| T-24-ABI-01 | ABI 往返 | C 调 Man `extern "C"`；`repr(C)` 结构按值；错误码；版本不匹配返回定义错误 | ⬜ GAP-10 |
| T-24-PLAT-01 | 能力缺失编译期拒绝 | none 目标 `use std` / 用 `fs` → `E-PLATFORM-*`（计划码） | ⬜ |
| T-24-EDIT-01 | 编辑器前置检查 | 用 fs+thread+time+env+text 的 fixture 编译并运行；`lanc env --json` 的 `std` 路径存在 | ⬜ §9.2 |
| T-24-TXT-01 / T-24-SYM-01 | Unicode 边界 / 符号审计 | `get` 非字符边界 → `None`；`from_utf8` 非法字节 → `Err`；`chars` 不分配；`llvm-readelf -d` 无动态段、`llvm-nm -u` 空 | ⬜ / 🟡 部分（13 章 §13.3.3-c） |

### 8.2 验收命令（现状能跑的部分）

```powershell
cd 'C:\Users\20823\Desktop\Man语言开发'
cargo test -p lanc --test cli --test boot --test qemu   # 产物/QEMU 启动
cargo test -p lanc --test checks -- no_alloc            # #[no_alloc] 调用图
# 计划（⬜，文件不存在时不得写进验收脚本）：tests/platform.rs（HS-01/03、PLAT-01）、tests/abi.rs（ABI-01）
```

### 8.3 三层验证与编辑器前置

每个 ✅ 必须走 15 章的四层验证：① IR/接口形状断言；② `llvm-as` 或 `lanc --check` 契约；③ 产物结构（`llvm-readelf`/`llvm-nm`）；④ 真跑（宿主/QEMU）。**只有"编译通过"不算完成**；没有测试名的 ✅ 一律降 🟡/⬜。编辑器/Pure 前置（本章口径，**当前全部不可用**）：

| 检查 | 判据 | 当前 |
|---|---|---|
| file / thread / time / process+env | `fs::*` 读写；`spawn`+`join`（与 23 章一致）；`Instant`/`sleep`；`args`/`env::var`/`exit`；可展示的 `io::Error`（无堆） | ⬜ |
| string/text；安装 | `String` 增长 + `chars`/`get` 边界安全；`lanc doctor` D3 + `std` 路径有效 | 🟡 `String` 内建、文本 API ⬜；D3 现为 skip（14 章 §3.9.8） |

---

## 9. 现状与差距

### 9.1 逐条对应 22 章 GAP

| GAP | 与本章关系 | 现状 | 关闭条件（22 章） | 负责章 |
|---|---|---|---|---|
| **GAP-06** 内存代管/析构 | 要求 std 句柄 RAII（`File`/`Thread`）、dogfood 手动 free=0 | `drop(v)`/隐式 Drop 部分落地；`Drop` trait/泛型 move/`panic=abort` 规则未做；无 std 句柄 | Drop trait + move 状态机 + 析构顺序 + `vec_free`/`string_free` 降级 | 02/09/11/13 |
| **GAP-10** FFI/ABI | 要求 C ABI 子集 + 回调 + 版本化结构体 + 双向互测 | `extern "C"` 最小可用；无版本化/回调/互测；mangling 只有 `l.<name>` | C ABI 子集规范 + 版本化结构体规则 + Man↔C 互测 + mangling 落地 | 07/12 |
| **GAP-11** 增量/缓存/LSP | 受影响（**Gate-E 入口：仅 E0–E1 限时 waiver，E2 前必须关闭；A5/D500**），不属本章实现 | 无增量编译/缓存；LSP 每次 didOpen 全量 spawn | 增量或查询级缓存 + LSP 复用 + 10k 行 <200ms/次 | 07/14 |
| **GAP-17** OOM/分配边界 | 要求失败可见（abort/`Result`）、`try_alloc`、freestanding 分配器注入、null 负例 | CRT 直映射；`String::from` 静默空串；`push_str` 不查 null；无 `try_*` | OOM 语义三选一写死 + codegen 检查 + freestanding 禁止/注入 + 注入测试 | 11/12/13 |
| **GAP-20** 平台契约/host std | **本章即其规范正文**（17 章 **GL-08**；GL-09 的“生命周期/分配”地基项）：host std 最小 API + allocator/freestanding + `PlatformSpec` + 分层/`#[no_alloc]` 闭环 + 五项验收 | 全部 ⬜（无 std/allocator/`PlatformSpec`；OOM 另见 GAP-17） | 22 章 GAP-20 的 6 条关闭条件 | 13/14/24 |
| **GAP-23** 地址空间/syscall/`UserPtr` | 本章 §4.8-c 定义 `Cap`/`UserPtr` 安全边界（`UserPtr` 不可直接解引用、必须“校验+拷贝”）；GL-09“能力/地址空间”地基项；独立页表/CR3/syscall ABI 形状归 10/12 章 | 仅契约，`UserPtr` 类型与 syscall ABI 均未实现 | 22 章 GAP-23 关闭条件（三章联动） | 10/12/24 |
| **GAP-27** 服务器系统软件扩展 | **已删除（D108）**；仅保留 GL-11c/GL-08/host std/Pure 内部基础 | — | 19 D108；22 GAP-27 删除 |
| GAP-01/02/18（已关闭）及 GAP-03/07/12/16（相邻） | handler 发散（已关闭）；借用（已关闭）；线程语义（23 章）；`Cap`/`UserPtr` 隔离；安装/full 包；target 白名单；启动/ISR（已关闭） | 分别见 §4.4-d、§7.1、§4.8、§7.1、§3.3、§4.4-a | 见 22 章各条 | 见 22 章 |

### 9.2 为什么"现在写不了编辑器"

| 编辑器需要 | 依赖本章 | 现状 |
|---|---|---|
| 打开/保存工程文件、配置文件 | `fs::*`、`Path` | ⬜ |
| 后台检查/IO 不阻塞 UI | `thread::spawn`/`join`、23 章线程模型 | ⬜ |
| 定时器/防抖/时钟；调 `lanc`/LSP 子进程、读环境 | `Instant`/`sleep`；`process`/`env`（或 OS 层等价） | ⬜ |
| 编辑缓冲区/光标/搜索（Unicode）；错误展示 | `chars`/`char_indices`/`get`、`String` 增长；`io::Error` | 🟡 `String` 内建、文本/错误 API ⬜ |
| 大文件不卡；用户装到 std；不手写 free | 增量/LSP（GAP-11）；full 包 + doctor D3（GAP-12）；RAII/`Drop`（GAP-06） | ⬜/🟡 |

**结论**：本章定义的 host std 最小集**一条都未实现**；`String`/`Vec` 只是编译器内建子集且 OOM 不满足"安全默认"。按 **D72**，编辑器代码本身也要等 Gate-L；**"现在写不了编辑器"是能力事实，不是排期问题**。现在真实可用的只有：`print`/`format`/`format_into`/`kprint`（✅ 编译期内建）、`String`/`Vec` 子集与 `malloc/free` 直映射（🟡，GAP-17）、`extern "C"` 最小 ABI（🟡，GAP-10）、`--freestanding` 启动（✅ x86_64）、`#[no_alloc]` 调用图（✅ 限内建）、工具链 `lanc fmt/lsp/dap/doc/pkg`（✅，工具侧）。

> **Gate-E 入口 GAP（A5/D500）**：**GAP-21、GAP-22 是 Gate-E 入口硬条件**，在语言阶段（Gate-E 前）关闭，**不再允许通用 waiver**；**GAP-11 仅 E0–E1 允许限时 waiver**（仅当全量同步达到性能门；E0–E1 期间可记录），**E2 前必须关闭**，不接受长期 blanket waiver；**GAP-21/22 不是 Gate-L 新增必选，不改变 Gate-L 清单/定义**。

### 9.3 系统基础原语（D108；非服务器产品）

> 服务器产品线/完整栈/服务器 profile 已由 D108 删除；仅保留 **std/Pure/工具链/安全** 必需的系统基础；不新增 async 关键字、不加服务器方言。

| 保留的层 | 内容 | 归属 |
|---|---|---|
| 异步/事件循环 | 作为 Man 库；不新增 async 关键字；**当前 1.0 GL-11c（GAP-30）** | GL-11c |
| 线程/TLS | 线程/TLS 基础 **当前 1.0 GL-11c（GAP-30）**；主机会话/UI/服务事件循环需要 | GL-11c |
| host std | 文件/进程/线程/时间/allocator/`PlatformSpec` + 最小 FS/网络/TLS（工具链/包/Pure 内部/安全审计所需） | GL-08 / 本节保留项（非服务器产品） |
| 日志/可观测/崩溃转储 | 审计/安全事件、日志、崩溃转储/多帧栈（与 GAP-24、Pure 安全/可追踪目标衔接） | 系统基础/Pure |
| **不保留** | HTTP/DB C ABI 服务器栈、服务监管/部署/回滚产品化、服务器 SDK、服务器 profile、Web/后端/云原生 | —（D108 删除） |

**边界**：GL-08/GL-09/GL-10 是前置；不改语言核心；不新增服务器/Web/云原生关键字；与 Pure 内部系统服务（微内核/IPC/进程/FS/用户/AppReg/Rescue/审计）分开，不把 Pure 内部组件当服务器产品。

### 9.4 本地 AI 小模型与事件代理（1.0 内（D103），非 1.0；Pure A 轨道）

> 用户 2026-12-15 想法：Pure 集成**本地小模型**，在特定路径的新图片/文档变动时做识别/分类/打标；**路径限定、事件驱动、低资源、默认关、不联网、不进 TCB**。不是 1.0 承诺，**不改语言核心**；详见 Pure `08-本地AI小模型与事件代理.md`。

| 需要补的层 | 内容 | 归属 |
|---|---|---|
| FS 变化通知（A-API-01） | 目录/卷的 create/rename/move-in 事件；授权根白名单；去抖/过滤/去重；无通知时仅显式扫描、不默认周期全盘扫 | **1.0 内（D103）host API**（**不在 1.0 host std**；24 章后续扩展） |
| 线程/定时器/有界队列 | 低优先级 worker；按需加载/空闲卸载；暂停/恢复；资源上限 | GL-08 扩展 + GL-04c |
| 模型运行时（C ABI） | 本地小模型推理库的 C ABI 绑定；Man 侧服务/包装；不新增 AI 关键字/张量类型 | GAP-10 + 1.0 内（D103；阶段后置） |
| allocator/内存上限 | 模型内存/索引缓存上限；不 overcommit；超限停 AI 不拖系统 | GL-08/GAP-17 |
| 服务/IPC/权限 | AI 服务用户态；只拿授权路径读 + AI 卷/索引写；无网络能力；不进 TCB | 24 章 + Pure 08 |
| 模型槽/硬件档 | 固定槽位（image-classify/doc-classify/assistant）；manifest（任务/格式/算子/资源/许可/hash/版本）；导入校验/未签名警告/回滚；双层模型（小任务默认 + 4B/8B 可选）；S/M/L 硬件档 | 1.0 内（D103；阶段后置） + Pure 08 §7 |
| 安全/残余风险 | 开源=可审计≠绝对安全；路径逃逸/解析器/模型/提示注入/资源耗尽负例；不执行模型代码；不宣称绝对安全/100% 准确 | 1.0 内（D103）+ Pure 08 §6.1 |
| 可观测/配额 | CPU/内存/队列/暂停/错误计数；**空闲/事件/峰值/长期平均四口径**；本地日志；无遥测 | 1.0 内（D103；阶段后置） |

**边界**：AI 是用户态服务，不进内核；**不加 `model`/`tensor` 关键字、不改编译器核心**；A0–A4（A1a/A1b/A1c）为可选产品门（默认关），不阻塞 Gate-L/P1–P5；A3 GPU 依赖 guest/直通或后续 FFI；A1a CPU 路径不依赖 GPU；**4B/8B 默认关、不是低占用默认；开源≠绝对安全**。

### 9.5 多语言运行时区（1.0 内（D103），非 1.0；Pure MR 轨道/RZ）

> 用户 2026-12-15 明确：**不在 Man 语言核心/编译器内置其他语言**；而是让 Pure 能安装语言运行时并被应用/游戏调用。详见 Pure `10-多语言运行时区.md`；19 D85。

| 需要补的层 | 内容 | 归属 |
|---|---|---|
| C ABI/FFI、回调、符号导出/导入 | Man 调 C 库/被 C 调；运行时 C API；C++/COM 用 C shim/适配 | GAP-10 + 1.0 内（D103）强化（G8 扩展） |
| 动态加载/原生链接 | 运行时加载、版本化库、符号解析；不建全局 DLL 搜索/PATH | GAP-10 + 1.0 内（D103）host API |
| 线程/TLS/原子/同步 | 运行时线程/GC/JIT 线程；TLS；事件循环 | GL-04c + 23 章 + 1.0 内扩展（D103） |
| JIT/可执行内存 | W^X/能力化；按 provider 授权/审计；只在运行时沙箱；**不进内核** | 1.0 内（D103）Host API（安全审计） |
| FS/网络/时间/事件 | 文件门户/配额、网络能力/取消、事件/定时器/看门狗 | GL-08 + 1.0 内扩展（D103） |
| UI/GPU/音频/输入 | 窗口/合成器、2D Canvas、GPU（U4/可选）、音频/输入/剪贴板/通知 | UI 规划 + Pure Host API |
| 进程/服务/沙箱 | runtime 进程/沙箱、能力、配额、崩溃隔离、更新/回滚 | Pure 10（MR 轨道） |
| 供应链/许可 | 签名/hash/SBOM/许可/版本；不全局安装 | 1.0 内（D103；阶段后置） |
| 运行时提供者 | hosted/embedded/WASM/VM-backed；VM 显式标注 | Pure 10 + MR0–MR4 |

**边界**：**不改 Man 语言核心、不加 per-language 关键字、不把 POSIX/Win32/COM/注册表放进语言/内核**；Host API 是通用能力，不解释语言语义；运行时区可选、用户态、不进 TCB、无全局 PATH/注册表；**MR 属 P4 后/1.0 内（D103；阶段后置），不进 Gate-L/Gate-S/P1–P4，不阻塞 P1–P5**；不承诺全语言/现有应用/反作弊/DRM；**MR0–MR1/MR3 不依赖 VM；MR2 才需要 VM**。

---

## 10. 开放问题（OQ-24-##）

> 编号按本章属地（24 章）；若要进 19 章总表，按 D42 转 `OQ-U-##` 登记，不重编号本章。

| ID | 问题 | 选项 | 建议 | 影响章 |
|---|---|---|---|---|
| **OQ-24-01** | host std 错误模型：统一 `io::Error` 还是每 API 专用枚举？ | A 统一 `io::Error{kind,code}`（无堆）；B 每模块专用 | A（可组合、无堆、可比较） | 13/24 |
| **OQ-24-02** | 规划 crate/包命名与分工：`l-core`/`l-alloc`/`l-std` 与 `lib/*.mans` 谁是权威实现？ | A Rust 实现；B `.mans` 实现、Rust 只做胶水；C 双轨到自举 | B（D75：std 用 Man 写）；命名进 16 章 OQ-16-01 | 13/16/17 |
| **OQ-24-03** | 线程模型：1:1 OS 线程还是 green thread？`join` 返回与 panic 交互 | A 1:1（host）；B green；C 两套 | A 先做；`Send`/`Sync` 以 23 章为准 | 23/24 |
| **OQ-24-04** | 时间 API：只给单调钟还是同时给墙钟？`Duration` 溢出策略 | A 单调钟 + 1.0 内（D103）墙钟；B 两者；C 只墙钟 | A；溢出 panic（与 D70 一致） | 13/23/24 |
| **OQ-24-05** | `PlatformSpec` 来源与优先级（编译器 triple 表 / target 包 `target.json` / `mans.toml`，冲突谁优先）；UEFI 这类"有 fs/console/time 但无进程/线程"的目标是能力子集还是单独层？ | A 编译器权威、target 包只能收紧，能力子集；B target 包权威；C 源码声明/单独 uefi 层 | A（防伪造；矩阵已按能力表达）；冲突报 `E-PLATFORM-SPEC-CONFLICT` | 12/14/24 |
| **OQ-24-06** | freestanding 分配器注入形式：`#[global_allocator]` 静态 vs `#[entry]` 传参 `Region`；多 Region 如何选 | A 静态；B 进入点注入；C 两者 | A 做默认，B 做内核 `Region`（并存由 13 章定） | 13/24 |
| **OQ-24-07** | C 回调 ABI 何时进当前 1.0：函数指针类型 + 上下文指针；与 `dyn Fn` 的关系 | A 1.0 内（D103）随 GAP-10；B 当前 1.0（GL-11h）；C 不做 | **B（D88 GL-11h 当前 1.0 必过）**；`dyn Fn` 不能替代 C 回调 | 07/12/24 |
| **OQ-24-08** | OS 字符串/路径与 Unicode 版本：`Path`/`OsStr` 表示；Unicode 表版本；是否做 NFC | A `Path` 不透明 + `to_str` 失败；B 强制 UTF-8；C 字节串 | A；版本随工具链并在 04 章写清（GAP-08）；不隐式 NFC | 04/06/24 |

---

## 11. 交叉引用

| 章 | 关系 |
|---|---|
| **01** 定位/不变量 | S1（不依赖 libc）、S7（C ABI 稳定）、S9（编译器代管内存）、INV-04/06/07/09、C-02、§4.3 四条要求（D73/D75） |
| **02** 执行模型 | §4.3 内存区域（栈/静态/堆/Region/MMIO）、§7 四产品边界（本章不写 UI/驱动） |
| **12** 代码生成/ABI/目标 | §12.3.4 C ABI、§12.4.3 符号表、§12.3.6 `TargetSpec`、§12.4.4 Tier 矩阵；`PlatformSpec` 是 `TargetSpec` 的能力投影 |
| **13** 运行时/core/std | §13.3.1 分层、§13.3.2 默认 no_std、§13.3.3 无 libc 边界、§13.3.5 分配、§13.3.6 panic、§13.6.2 目标布局 |
| **14** 工具链/安装 | §3.8.4 `MAN_STD`/`env --json`、§3.9.5 full 包、§3.9.6 target 包、§3.9.8 doctor D3；§4.3 环境变量表 |
| **17** 路线图/Gate | L8（std 集合/字符串）、L9.5（GL-04a..f）、**GL-08 平台契约 + GL-09 地基硬化（24 章）**、Gate-L 与 1.0 门（§3.6.2）；D72 串行 |
| **22** GAP 台账 | **GAP-20/GAP-23（本章即规范正文）** + GAP-06/10/11/17（本章要求）+ GAP-01/02/18（已关闭）/GAP-03/07/12/16（相邻）；§1 承诺-前置表 |
| **23** 并发/内存模型/ISR 契约 | 线程 API 语义（数据竞争/happens-before/ISR 借用/`Send`/`Sync`）；本章只给 `has_threads` 与 API 形状 |
| 07/11/15/16/18/19 | 07 包/可见性；11 失败三分类；15 四层验证；16 crate 映射；18 诊断码单一源（`E-PLATFORM-*` 须登记）；19 D73–D75/D69 |

### 5.8 D103：全部设计清单项纳入 1.0（2026-12-22 用户决定）

- D102 的 7 类排除项（宏/L10、GPU/NPU/加速器、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线）**全部纳入 1.0**；无排除项；1.0 完整交付 = Gate-L + 全部设计清单项；主线先、其他后；D72 阶段不变；BOMB-01 既有清单不变。
- 硬平台/硬件边界保留：8/16 位、XT/AT、macOS host/target（**Xtensa 由 D109 改为 Tier 3 规划，不改变当前 Tier/未实现前不宣称支持**）、Windows 内核驱动/反作弊、WebView/Electron、C++ ABI/动态加载；通用宏/L10 纳入 1.0 但作为 L10 层、不塞入语言核心。
- C ABI/WASM/RZ/VM 不变；详见 19 §4.26。
