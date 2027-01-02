# 24 平台契约与 host std


> **当前口径（D505/D507/D508）**：除 Pure 外全部 MITNC-1.0；Pure/Man-App 私有；路线/门况见 19 与 `status`。**省 token**：非规范/历史/证据已归档（见文末/节内指针），正文只留规范；默认按任务 grep，不整读。
> 性质：规范正文（平台契约与 host std 的目标形态；实现现状逐条标注）
> 状态源：status/manifest.json + HANDOFF.md（本文校准 2026-12-14）
> 本次新增：2026-12-14（用户要求：编译器代管内存 + 为编辑器/Pure 铺垫）

> **本章地位**：13 章给运行时分层骨架；本章把"语言/运行时 ↔ 平台"这一层写成可验收契约：host std 最小 API、分配器/`Region`、freestanding 能力、FFI/ABI、Unicode 边界、`PlatformSpec` 与安全边界。
> **现状边界（先读）**：`core`/`alloc`/`std` crate **不存在**（13 章 §13.6.1、16 章 §7）；本章 API 全部是**目标形态**；当前能用的只有编译器内建（`print`/`format`/`format_into`/`kprint`、`String`/`Vec` 子集、`malloc/free` 直映射、`extern "C"` 最小 ABI、`--freestanding`）与未关闭缺陷（OOM 静默 = GAP-17）。**不得把本章任何一条读成"已实现"。**

| 项 | 值 |
|---|---|
| 章节状态 | 🟡 契约已写（17 章 **GL-08** 与 **GL-09** 的“能力/地址空间”“生命周期/分配”两项地基、22 章 **GAP-20/GAP-23** 的规范正文）；host std / allocator 契约（`#[global_allocator]`/`Region`/`try_*`）**部分实现**（v1 `Option` 返回）；`PlatformSpec` 投影与 `use std`/分配/stdio 能力门已部分落地（G8-5a/G8-5b/NO-STDIO；§4.7、§9 逐条对 GAP）；**2027-01-02 起 Man 可见内建 `std` 命名空间（core/alloc 面：`std::str/String/Vec/HashMap/Box/mem`，与 2 段路径别名同实现；`use std::<module>::<name>` 可导入；host 裸 `use std` 合法）** + `E-PLATFORM-NO-{THREADS,FS,TIME}` 能力门（全限定 `std::thread/fs/time::*` 调用；6/9 码已接）；fs/process/env/thread/time/io 运行时仍未接入（明确 `E-UNSUPPORTED`/`E-LIB-NOT-FOUND`）；**2027-01-02 起 host std 运行时首切片已接（仅 64 位有 OS）：`std::env::var` / `std::fs::read_to_string` / `std::fs::write_string` / `std::time::unix_seconds` / `std::process::exit`（codegen libc helper；读取先 UTF-8 校验、缺失/失败 → None；受平台能力门与 `has_alloc` 约束）；同批另有 `std::env::set_var` / `std::fs::remove` / `std::fs::rename` / `std::io::print` / `std::io::eprint`；`lanc doctor` D3 改为如实报告内建 std（不再 skip）；再扩 `std::env::remove_var` / `std::fs::append_string` / `std::fs::exists` / `std::time::sleep_ms`；`lanc env --json` 增 `stdBuiltin: true`；再扩 `std::fs::create_dir` / `std::fs::remove_dir` / `std::time::unix_millis` / `std::env::current_dir` / `std::env::set_current_dir` / `std::io::flush`；再扩 `std::process::args` / `std::env::args`（Windows `GetCommandLineW`+`CommandLineToArgvW`+UTF-16→UTF-8、Linux `/proc/self/cmdline` 按 NUL 切分；返回带存活位图的 `Vec<String>`）；再扩 `std::fs::read` / `std::fs::write` 字节 API（`Option<Vec<u8>>` / `&[u8]`，不做 UTF-8 校验，`Vec<u8>` 含存活位图）；再扩 `std::env::vars`（Windows `GetEnvironmentStringsW`+`WideCharToMultiByte(CP_UTF8)`、Linux 遍历 `environ` + UTF-8 校验；返回含存活位图的 `Vec<(String, String)>`）；再扩 v1 `File`/`Path` 过渡面（`File`=i64 句柄、`Path`=str 别名；`fs::{open,create,read_some,write_some,flush_file,close_file}` 返回 Option/bool、显式关闭；RAII/io::Error/OpenMode 待续）；再扩 v1 `stdout`/`stderr` 句柄与 `io::write_all`（`Stdout`/`Stderr`=i64 句柄、Windows `__acrt_iob_func`/Linux `@stdout`/`@stderr`；写满循环+`ferror`；`io::flush_file` 复用 `fs::flush_file`）**；阶段 9（GL-08）主线收口（2027-01-02 第 12 轮；GL-08/GAP-20 不关闭，余项移交 GL-11c/11h/11i）；依赖 01/02/07/12/13/23 → 本章 → 14/17/22 |
| 状态标记 | ✅ 有测试/证据 · 🟡 部分实现或仅编译器内建 · ⬜ 计划（目标形态） · ⛔ 不做 |
| 计划码 | `E-PLATFORM-*` 部分仍是**计划码**；已登记并发射 `E-PLATFORM-STD-UNAVAILABLE`（G8-5a）、`E-PLATFORM-NO-ALLOC`（G8-0/G8-5b）、`E-PLATFORM-NO-STDIO`（2027-01-01，`print` 的 stdio 门）与 `E-PLATFORM-NO-{THREADS,FS,TIME}`（2027-01-02，全限定 `std::thread/fs/time::*` 调用的能力门；6/9 码已接）与 `E-PLATFORM-SPEC-CONFLICT`（2027-01-02，`target.toml` 的 `has_*` 能力声明比 triple 基底更宽；7/9 码已接）；其余（`ALLOC-NOT-INJECTED` 由 NO-ALLOC 承载、`DEP-DIRECTION`）实现前按 18 章流程登记（`codes::ALL` + 18 章表 + 契约测试） |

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
| D2 | 分配失败可见（abort/`Result`），无 null→空串/UB；`#[no_alloc]` 覆盖 std 分配 API | ⬜ GAP-17（内建 `alloc/free` 与分配 API 能力门 G8-0/G8-5b 已查；OOM 可见性未做） |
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
| panic/属性/ABI/启动 | handler 发散检查已落（第 133 轮 GAP-01 关闭）；`#[global_allocator]` v1 已落地（方法契约，见 R12 段；13 章 §13.2.3）；ABI 无版本化/回调（GAP-10）；启动契约已落地：`cld`/`-mno-red-zone`/ISR 保存 x87+XMM（GAP-18 已关闭，12 §12.3.5.1） | §4.2/§4.4/§4.5 | 🟡 |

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
- **R-24.2-d（必须）`#[global_allocator]` 是链接契约。** 目标形态 `#[global_allocator] static A: MyAllocator = MyAllocator::new();`；全程序至多一个；host 默认由 `std` 提供（用户可覆盖）；freestanding **必须显式注入**（§4.4-c）；未注入且有分配点 → 编译错误（目标）/链接期未定义符号（当前）。⚠️ 现状：`#[global_allocator]` v1 已接（方法/trait 契约、Layout 已补、固定 align=16；见 R12 段）。**R-24.2-e（必须）OOM 必须可见**：分配点是可见构造（`Box::new`/`Vec::with_capacity`/`push`/`format`），运算符/`print`/`format_into`/循环/字符串比较**不分配**（13 章 R-13.3.5-b）；`try_*` 返回 `Err`，默认路径 abort/panic，**安全代码不得观察到 null/部分写/空串**。当前违反：GAP-17。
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

**R-24.3-f（必须）基本 Unicode 文本（`core` 层，无能力要求）。** `str::chars/bytes/char_indices`（迭代 `char`/`u8`/`(byte_index,char)`）、`str::is_char_boundary`、`str::get(r) -> Option<&str>`、`String::push_char(c) -> Result<(), AllocError>`、`String::from_utf8(bytes) -> Result<String, Utf8Error>`；迭代器**借用不分配**；`str` 下标只按字节范围且必须走边界检查；非法 UTF-8 只能经 `from_utf8` 显式校验；`char` 是 Unicode 标量（4 字节），与 `u8`/`u32` 不混用（13 章 C-9）。**2027-01-02 现状**：`str_is_char_boundary(s, i) -> bool` 与 `str_get(s, start, end) -> Option<&str>` 已落地（v1 内建名；不分配；字符边界/范围检查失败返回 false/None；支持 `&String` 隐式转与 `&mut str` 只读重借）；`str_from_utf8(bytes: &[u8]) -> Option<&str>`/`str::from_utf8` 已落地（严格 UTF-8、失败 None、返回输入借用视图、不分配）；`string_from_utf8(bytes: Vec<u8>) -> Option<String>`/`String::from_utf8` 已落地（v1：严格校验 UTF-8，合法则复制为 String 并释放输入 Vec 缓冲，非法/分配失败 None；目标 `Result<String, Utf8Error>` 尚未达到）；`str_trim_start`/`str_trim_end` 亦已落地（只去一端 ASCII 空白；返回原串子视图，不分配；支持 `&String` 隐式转与 `&mut str` 只读重借）；`string_try_push_char(s, ch) -> bool` 亦已落地（v1：可失败追加一个 UTF-8 字符，溢出/分配失败返回 false 且 String 不变、不 panic；目标 `String::push_char(c) -> Result<(), AllocError>` 尚未达到）；`string_try_push_str(s, &str) -> bool` 亦已落地（v1：可失败追加字节串，溢出/分配失败返回 false 且 String 不变、不 panic；源视图与目标缓冲重叠时按偏移重算源地址）；`string_try_with_capacity(n) -> Option<String>` 亦已落地（v1：`Some` 为空串且容量 n，n==0 不分配；malloc 失败返回 `None`、不 panic）；`string_with_capacity(n) -> String` 亦已落地（v1：预分配 n 字节容量，n==0 不分配，malloc 失败 panic，与 `alloc`/`vec_with_capacity` 一致）；`String::new`/`String::from`/`String::with_capacity`/`String::try_with_capacity` 路径别名可用；`String::push_str`/`push_char`/`try_push_char`/`len`/`capacity`/`truncate`/`pop`/`remove`/`insert`/`clear`/`reserve`/`shrink_to_fit`/`eq_str`/`replace`/`reverse` 等操作路径别名亦可用；`Vec::new`/`Vec::with_capacity`/`Vec::try_with_capacity`、`HashMap::new`/`HashMap::with_capacity`/`HashMap::try_with_capacity` 路径别名亦可用；`vec_try_push(v, x) -> bool` 已落地（v1：仅 Copy/纯数据元素；溢出/分配失败返回 false 且 Vec 不变，不 panic）；`hashmap_try_insert(m, k, v) -> bool` 已落地（v1：先 try_reserve(1) 再插入；失败表不变、不 panic）；`string_try_truncate(s, new_len) -> bool` 亦已落地（越界/非 UTF-8 字符边界返回 false 且 String 不变；成功改 len 返回 true；不分配）；`str::is_char_boundary`/`str::get`/`str::trim`/`str::trim_start`/`str::trim_end`/`str::contains`/`str::starts_with`/`str::ends_with`/`str::find`/`str::rfind` 路径别名亦可用；`str::chars/bytes/char_indices` 等仍未做。

> **实现现状（2027-01-02 GL-08 G8-1 首切片，64 位有 OS 目标）**：Man 已可用 `std::env::var(name: &str) -> Option<String>`、`std::fs::read_to_string(path: &str) -> Option<String>`、`std::fs::write_string(path: &str, text: &str) -> bool`、`std::time::unix_seconds() -> i64`、`std::process::exit(code: i64) -> !`、`std::env::set_var(name: &str, value: &str) -> bool`（POSIX `setenv` / Windows `_putenv_s`，成功后本进程 `getenv` 可见；启动期/单线程约束见 R-24.3-b）、`std::fs::remove(path: &str) -> bool`、`std::fs::rename(from: &str, to: &str) -> bool`（libc `remove`/`rename`，返回 0 成功）、`std::io::print(text: &str) -> bool`、`std::io::eprint(text: &str) -> bool`（`fwrite`+`fflush` 到 stdout/stderr，写满全部字节才 true）、`std::env::remove_var(name: &str) -> bool`（POSIX `unsetenv` / Windows `_putenv_s(name, "")`）、`std::fs::append_string(path: &str, text: &str) -> bool`（`fopen("ab")`+`fwrite`+`fclose`）、`std::fs::exists(path: &str) -> bool`（`fopen("rb")` 能打开即 true）、`std::time::sleep_ms(ms: i64) -> bool`（Windows `Sleep` / POSIX `nanosleep` 重试剩余时间；负值 false、0ms true）、`std::fs::create_dir(path) -> bool` / `std::fs::remove_dir(path) -> bool`（Windows `_mkdir`/`_rmdir`、POSIX `mkdir`/`rmdir`）、`std::time::unix_millis() -> i64`（Windows `_timespec64_get`、POSIX `timespec_get` 的毫秒墙钟）、`std::env::current_dir() -> Option<String>`（Windows `_getcwd`、POSIX `getcwd` 4096 缓冲 + UTF-8 校验） / `std::env::set_current_dir(path) -> bool`（Windows `_chdir`、POSIX `chdir`）、v1 `File` 句柄与 `Path` 类型（过渡）：`File` = i64 句柄（C `FILE*`，0=失败）、`Path` = `str` 别名（`&Path` = `&str`），`use std::fs::File`/`use std::path::Path` 可导入；`std::fs::open(path: &Path) -> Option<File>`（`fopen("rb")`）、`std::fs::create(path: &Path) -> Option<File>`（`fopen("wb")`，创建/截断）、`std::fs::read_some(file: File, buf: &mut [u8]) -> Option<i64>`（`fread`+`ferror`：成功返回读到字节数、EOF 返回 Some(0)、读错 None）、`std::fs::write_some(file: File, data: &[u8]) -> Option<i64>`（`fwrite`+`ferror`：返回实写字节数，短写不静默当成功、调用方需循环）、`std::fs::flush_file(file: File) -> bool`（`fflush`）、`std::fs::close_file(file: File) -> bool`（`fclose`；v1 显式关闭，RAII/Drop、`io::Error`/`Result`/`OpenMode` 仍待续）、`std::env::vars() -> Vec<(String, String)>`（Windows 用 `GetEnvironmentStringsW` 取 UTF-16 环境块转 UTF-8、Linux 遍历 `environ` 并校验 UTF-8；按首个 `=` 切分为 Key/Value 两个 String，跳过无 `=`/空键/非法 UTF-8 项；返回的 `Vec` 按内建布局含存活位图）、`std::io::flush() -> bool`（stdout/stderr `fflush`）、v1 `std::io::stdout() -> Stdout` / `std::io::stderr() -> Stderr`（`Stdout`/`Stderr` 与 `File` 同为 i64 `FILE*` 句柄；Windows `__acrt_iob_func(1/2)`、Linux 读 `@stdout`/`@stderr` 全局）、`std::io::write_all(file: File, data: &[u8]) -> bool`（循环 `fwrite` 直到写完；`ferror` 或 0 进展 → false）、`std::io::flush_file(file: File) -> bool`（与 `fs::flush_file` 共用 helper，对 stdout/stderr 句柄可用）、`std::fs::read(path: &str) -> Option<Vec<u8>>`（原始字节读取，不做 UTF-8 校验；满 4096 扩容读入后按内建 `Vec<u8>` 布局分配元素区 + 存活位图；空文件 Some(len 0)、缺失/读失败/分配失败 None）、`std::fs::write(path: &str, data: &[u8]) -> bool`（`fopen("wb")`+`fwrite`+`fclose`，写满全部字节才 true；接受 `&[u8]`、`&[u8; N]` 与 `&Vec<u8>` 实参强转）、`std::process::args() -> Vec<String>`（别名 `std::env::args()`；argv[0] 为程序路径；Windows 用 `GetCommandLineW`+`CommandLineToArgvW`（shell32 仅在本模块用到 args 时经 `!llvm.linker.options` 链入）再 `WideCharToMultiByte(CP_UTF8)` 转成 UTF-8；Linux 读 `/proc/self/cmdline` 按 NUL 切分；转换/校验失败或分配失败的项跳过；返回的 `Vec<String>` 按内建布局含存活位图）（全限定 `std::` 路径或 `use std::<module>::<name>` 导入；`std::str/String/Vec/HashMap/Box/mem` 为内建 core/alloc 别名）。实现：`Callee::Lib{lib:"std"}` → codegen 按需发 libc helper（getenv/strlen/fopen/fread/fwrite/fclose/time/exit + 现有 malloc/free；Windows 先 `setlocale(LC_ALL=0, ".UTF-8")`；读取先 UTF-8 校验，失败/缺失/读失败 → None；write 写满全部字节才 true）；受 `PlatformSpec` 能力门与 `has_alloc`（`env.var`/`read_to_string` 分配）约束；仅 64 位有 OS 目标，32 位/裸机仍显式 `E-UNSUPPORTED`/平台码。**未做到完整 G8-1**：`File` 的 RAII/Drop、`OpenMode` 与 `io::Error`/`Result` 错误面（v1 为 i64 句柄 + `Option`/`bool` + 显式 `close_file`）、平台原生 `Path` 表示、`io::Write` trait 与 stdout 行缓冲/无缓冲语义契约（v1 为 `Stdout`/`Stderr`=i64 句柄 + `io::write_all` 自由函数、沿用 libc 默认缓冲）、`thread`（G8-2）、Unicode 迭代器、`#[global_allocator]`/Region 仍缺。`lanc/tests/std_runtime.rs` **19 tests**；`lanc/tests/std_module.rs` 3 tests；`lanc doctor` D3 报告内建 std（`checks.rs doctor_*` 9 tests）；`lanc env --json` 增 `stdBuiltin: true`（`std` 路径仍为 MAN_HOME 安装目录）。

> **阶段 9（GL-08）主线收口（2027-01-02，goal 第 12 轮）**：本轮为阶段 9 收口自检轮，无新 API；回归 `std_runtime` 14/14、`std_module` 3/3、`platform` 19/19、`target_capabilities` 5/5、`env_platform` 2/2、`oom_injection` 2/2、`checks doctor` 9/9、`checks env_json` 1/1；顺带修复 `env_platform` 旧负例（`use std::fs::read` 已实现 → 改 `use std::fs::read_dir`，仍断言 host use 未接入成员报 `E-LIB-NOT-FOUND`）。阶段 9 已交付：内建 std 命名空间（core/alloc 面 + `use std::<module>::<name>` 导入 + host 裸 `use std`）、平台能力门（`E-PLATFORM-STD-UNAVAILABLE` / `NO-{THREADS,FS,TIME,ALLOC,STDIO}` / `SPEC-CONFLICT`；`ALLOC-NOT-INJECTED` v1 由 `NO-ALLOC` 覆盖、`DEP-DIRECTION` 无包依赖检查，均未登记未发射）、`PlatformSpec` 与 target.toml 能力收窄、`try_*`/OOM 注入测试（`oom_injection` 2/2）、std 独立 CI job（ISS-02 部分：std 独立 workspace + CI；根工作区未纳入）、host std 运行时（env/fs/time/process/io 的 Option/bool v1 API、字节 API、env::args/vars、v1 `File`/`Path`/`Stdout`/`Stderr` 句柄与显式 close、`io::write_all`）、`lanc doctor` D3 与 `env --json` 的 `stdBuiltin`。**未做（明确移交，不关闭 GL-08/GAP-20）**：G8-1 余项（`io::Error`/`Result` 错误面、`File` RAII/Drop 与 `OpenMode`、平台原生 `Path`、`io::Write` trait 与 stdout 缓冲语义、Unicode 迭代器）→ 阶段 11（GL-11c：std/allocator/TLS/threads/async）、阶段 17（GL-11i：Drop/RAII）与阶段 16（GL-11h：FFI/ABI/host std/PlatformSpec/allocator/C 库链接）；`G8-2` 线程（依赖用户泛型/闭包）→ GL-11c/GL-11j；`G8-4` FFI/ABI → GL-11h；`#[global_allocator]`/Region/`ALLOC-NOT-INJECTED` → GL-11c；`DEP-DIRECTION` 包依赖检查 → GL-11h（07 章包描述符）；Linux 实跑复核 → 最终验证阶段 32。**GL-08/GAP-17/GAP-20 仍 OPEN；Gate-L NOT_PASSED；阶段 9 收口 ≠ GL 关闭。**

> **GL-11c 进度（2027-01-02，goal 第 14 轮）**：新增 `std::alloc::try_alloc(size: usize, align: usize) -> Option<*mut u8>` 与 `std::alloc::try_alloc_zeroed(size: usize, align: usize) -> Option<*mut u8>`（仅 64 位有 OS 的 host std 运行时；无 OS → `E-PLATFORM-STD-UNAVAILABLE`、`has_alloc=false` → `E-PLATFORM-NO-ALLOC`；`try_alloc` 调 `malloc`，`try_alloc_zeroed` 调 `malloc` 后由 IR 循环显式清零（不依赖 libc `calloc`，OOM 注入可控）；OOM → `None` 不 panic；对齐须编译期整数字面量、2 的幂、≤16；`#[no_alloc]`/ISR 的分配效果分类已含此二者）。测试 `std_runtime` **18 tests**（正例、多个平台/类型/元数负例与 `#[no_alloc]` 负例）、`oom_injection` **3 tests**（注入 malloc 失败 → `try_alloc*` 返回 None 后恢复）。**2027-01-02 goal 第 15 轮续**：再扩 `std::io::stdin() -> Stdin`（`Stdin`=i64 `FILE*`，Windows `__acrt_iob_func(0)` / Linux `@stdin`）、`std::io::read_some(file, buf: &mut [u8]) -> Option<i64>`（复用 `fs.read_some` helper，对 stdin 或文件句柄均可）、`IoError`=i64 errno 别名、`std::io::last_error() -> IoError`（Windows `_errno()` / Linux `__errno_location()`）、`std::io::error_message(code) -> Option<String>`（`strerror` + UTF-8 校验；空指针/非法 UTF-8/分配失败 → None）。**goal 第 16 轮续**：再扩 `std::fs::file_size(path: &Path) -> Option<i64>`、`std::fs::is_dir(path) -> bool`、`std::fs::is_file(path) -> bool`（Windows `_stat64`（struct 56B，mode@6/size@24）、Linux `stat`（144B，mode@24/size@48）；`stat` 失败 → None/false；`std_runtime` 增至 **18 tests**）。**goal 第 17 轮续**：再扩 `std::io::read_line() -> Option<String>`（从 stdin 用 `fgetc` 逐字节读到 `\n`/EOF；返回不含行尾换行的 String；EOF 且无字节 → None；非法 UTF-8/分配失败 → None；`std_runtime` 增至 **19 tests**）。**仍未做**：`GlobalAlloc`/`#[global_allocator]`、`Region`/`try_alloc(&mut Region)`、`Result<T, AllocError>`、TLS/threads/async（→ 后续阶段）；GL-11c/GAP-17/GAP-30 不关闭。**阶段 11（GL-11c）主线收口（2027-01-02，goal 第 18 轮；回归 box_heap 6/box_field_move 8/box_pattern 2/box_try_new 3/hashmap 5/hashmap_for_each 4/hashmap_try_insert 4/hashmap_try_with_capacity 4/std_runtime 19/oom_injection 3/std_module 3/platform 19 全绿；深水余项移交阶段 16/17/29/最终验证）**。

> **GL-08 G8-1 新增（2027-01-02，Round 38/40；GL-08 未关闭）**：`std::fs::read_dir(path: &str) -> Option<Vec<String>>`（64 位有 OS 的 host；返回目录项名字，排除 `.`/`..`；空目录 → `Some` 且 len=0；缺失/不可读 → `None`；Windows 用 `FindFirstFileW/FindNextFileW` + UTF-16→UTF-8，POSIX 用 `opendir/readdir/closedir` 并跳过非法 UTF-8 条目；沿用 v1 `Option` 约定，尚不返回 `io::Error`）。测试：`std_runtime` 新增正例（条目/空目录/缺失目录）与负例（freestanding `E-PLATFORM-NO-FS`、arity、类型）；`env_platform`/`platform` 的“未接入成员”负例样本由 `read_dir` 改为仍未实现的 `set_permissions`。**GL-08/GAP-20 仍未关闭**（`threads`/`io::Write`/allocator/`Region` 等未做）。 2027-01-02 Round 23/40 新增 `std::fs::is_symlink(path: &Path) -> bool`：POSIX `lstat` 的 `S_IFLNK`；Windows `GetFileAttributesW` reparse point + `FindFirstFileW` 的 `dwReserved0 == IO_REPARSE_TAG_SYMLINK`（junction 不算）；缺失/普通文件/目录/junction → false；`std_runtime` 21 tests（Unix 上用真实符号链接测 true，Windows 本机无建符号链接权限故只验证 false/junction 负例）。 2027-01-02 Round 24/40 新增 `std::fs::metadata(path: &Path) -> Option<Metadata>`：内建 `std::fs::Metadata { len: i64, is_dir: bool, is_symlink: bool }`（Option Some/None 匹配与字段读取可用）；codegen 复用 `__man_std_fs_file_size`/`is_dir`/`is_symlink` helpers；缺失路径 → None；`std_runtime` 22 tests。 2027-01-02 Round 25/40 新增 v1 扩展 `std::fs::copy(from: &str, to: &str) -> bool`（源可读、目标可写/覆盖、逐块 fread/fwrite 完整拷贝；短写/读错/关闭失败 → false；源缺失 → false；`std_runtime` 23 tests）。2027-01-02 Round 28/40 新增 `std::fs::OpenMode`（`Read`/`Write`/`Append`/`ReadWrite` 无载荷枚举）与双参数 `std::fs::open(path: &Path, mode: OpenMode) -> Option<File>`：Write 创建/截断、Append 创建/追加、Read 只读、ReadWrite 创建且不截断（`r+b` 失败时回退 `w+b`）；单参数 `open(path)` 保持只读旧行为；`use std::fs::OpenMode`/`use std::fs::open` 可导入；`std_runtime` 24 tests（含 2 个负例）；`File` RAII/`io::Error`/`Result` 仍未实现。2027-01-02 Round 29/40 新增 v1 `std::alloc::Region`（内建 `{base,len,cursor}`，非 Copy、`needs_drop` 仅用于 move 追踪）及 `region_new(base: *mut u8, len: usize) -> Region`、`region_alloc(&mut Region, size: usize, align: usize) -> Option<*mut u8>`、`region_reset(&mut Region)`：绝对地址对齐、bump 不 overcommit、耗尽/非法对齐/零长度返回 None、reset 回收复用；`#[no_alloc]`/ISR 允许这三个纯计算内建；64 位目标（含 freestanding；不依赖 OS/分配器）可用，`std::alloc` 总门仅对 Region 家族放行，`try_alloc*` 能力门不变；`std_runtime` 27 tests；`#[global_allocator]`/`Allocator`/`Pool`/`Result<_, AllocError>` 仍缺。2027-01-02 Round 30/40 新增 v1 `std::io::ErrorKind`（NotFound/PermissionDenied/AlreadyExists/InvalidInput/InvalidData/TimedOut/Interrupted/UnexpectedEof/WriteZero/Unsupported/OutOfMemory/Other 共 12 类）与 `std::io::Error {kind: ErrorKind, code: u32}`，以及 `std::io::error_from_code(code: IoError) -> Error`：按 errno 分类（2→NotFound、13→PermissionDenied、17→AlreadyExists、22→InvalidInput、4→Interrupted、110/138→TimedOut、12→OutOfMemory、其它→Other；InvalidData/UnexpectedEof/WriteZero/Unsupported 为库内类别，目前不从 errno 产生）；`use std::io::Error`/`ErrorKind`/`error_from_code` 可导入；缺失文件 `open` 后 `last_error()` 经分类为 NotFound；`std_runtime` 28 tests（含 4 个新负例）；现有 Option/bool v1 API 签名不变，File RAII、`io::Write` trait 与操作返回 `Result<_, io::Error>` 的错误面仍待续。2027-01-02 Round 31/40 新增 v1 `std::fs::open_result(path: &Path, mode: OpenMode) -> Result<File, Error>`：复用 `fs::open` 的四态 OpenMode 语义，成功为 `Result::Ok(File)`，失败为 `Result::Err(Error)`（errno 经 `ErrorKind` 分类并保留 `code`；缺失文件判 NotFound）；旧 `fs::open`/`fs::create` Option API 不变；`std_runtime` 29 tests（含 4 个新负例）。2027-01-02 Round 32/40 新增 v1 `std::fs::read_result(path: &Path) -> Result<Vec<u8>, Error>`：成功 Result::Ok(Vec<u8>) 原始字节（含 NUL/0xFF），失败 Result::Err(Error)（errno 分类并保留 code；缺失文件 NotFound）；复用 `fs::read` 的 Option<Vec<u8>> helper；旧 `fs::read` Option API 不变；`std_runtime` 30 tests（含 3 个新负例）。2027-01-02 Round 33/40 新增 v1 `std::fs::write_result(path: &Path, data: &[u8]) -> Result<(), Error>`：成功 Result::Ok(()) 写入全部字节，失败 Result::Err(Error) 保留 errno 并分类；复用 `__man_std_fs_write_string` 并补 `fclose` 结果校验；旧 `fs::write` bool API 不变；`std_runtime` 31 tests（含 4 个新负例）。2027-01-02 Round 34/40 新增 v1 `std::fs::metadata_result(path: &Path) -> Result<Metadata, Error>`：Ok 返回 Metadata 字段（len/is_dir/is_symlink），缺失路径 Err 保留 errno 并分类 NotFound；复用 `fs::metadata` 的 Option<Metadata> helper；旧 `fs::metadata` Option API 不变；`std_runtime` 32 tests（含 3 个新负例）。2027-01-02 Round 35/40 新增 v1 `std::fs::remove_result(path: &Path) -> Result<(), Error>` 与 `std::fs::rename_result(from: &Path, to: &Path) -> Result<(), Error>`：成功 Result::Ok(())，失败 Result::Err(Error) 保留 errno 并分类；复用 `fs::remove`/`fs::rename` helper；旧 bool API 不变；`std_runtime` 33 tests（含 6 个新负例）。2027-01-02 Round 36/40 新增 v1 `std::fs::copy_result(from, to)`、`std::fs::create_dir_result(path)`、`std::fs::remove_dir_result(path)`，均返回 `Result<(), Error>`；成功 Result::Ok(())，失败 Result::Err(Error)（errno 分类并保留 code）；复用 `fs::copy`/`fs::create_dir`/`fs::remove_dir` helper；旧 bool API 不变；`std_runtime` 34 tests（含 9 个新负例）。2027-01-02 Round 37/40 新增 v1 `std::fs::read_dir_result(path: &Path) -> Result<Vec<String>, Error>` 与 `std::fs::append_string_result(path: &Path, text: &str) -> Result<(), Error>`：成功 Result::Ok(值)，失败 Result::Err(Error)（errno 分类并保留 code）；Windows read_dir 失败路径补 GetLastError→errno（缺失路径 2、拒绝访问 13）；复用 `fs::read_dir`/`fs::append_string` helper；旧 Option/bool API 不变；`std_runtime` 35 tests（含 6 个新负例）。2027-01-02 Round 38/40 新增 v1 `std::fs::read_to_string_result(path: &Path) -> Result<String, Error>` 与 `std::fs::write_string_result(path: &Path, text: &str) -> Result<(), Error>`：成功 Result::Ok(值)，失败 Result::Err(Error)（errno 分类并保留 code）；复用 `fs::read_to_string`/`fs::write_string` helper（含字符串 helper 按需发射补全）；旧 Option/bool API 不变；`std_runtime` 36 tests（含 6 个新负例）。2027-01-02 Round 39/40 新增 v1 `std::fs::file_size_result(path: &Path) -> Result<i64, Error>` 与 `std::io::error_from_last() -> Error`：前者复用 file_size Option<i64> helper，成功返回大小，缺失路径 Err 分类 NotFound；后者读取当前 errno 并构造 Error；旧 `fs::file_size` Option API 不变；`std_runtime` 37 tests（含 5 个新负例）。

> **2027-01-02 GL-11c R8 host std Result 面 + 32 位 Region**：`std::fs::{read_some_result, write_some_result, flush_file_result, close_file_result}`、`std::io::{read_some_result, write_all_result, flush_result, flush_file_result, print_result, eprint_result}`、`std::env::{set_var_result, remove_var_result, current_dir_result, set_current_dir_result}` 已接（64 位有 OS host）：成功 `Ok(...)`，失败 `Err(io::Error{kind, code})`（保留 errno，`NotFound` 等可分类）；`read_some_result` 的 EOF 为 `Ok(0)`，`write_some_result` 返回实际写入字节数且短写不静默成功；`io::{read_some_result, flush_file_result}` 与 `fs::*` 共用 helper。`std_runtime` 新增正例与 10 个负例（元数、类型、freestanding 平台门）。`Region` 家族在 32 位 freestanding 目标放行：字段随 `usize` 为 `{ptr,i32,i32}`，helper 按 i32 读取 len/cursor（偏移 4/8）并以 i64 做地址对齐/余量算术；riscv32 IR 经 `llvm-as` 验证（未跑 QEMU）。`std::str::{chars,char_indices,bytes}` 已接为 v1 **Vec 快照**（`Vec<char>` / `Vec<(usize,char)>` / `Vec<u8>`；按 UTF-8 解码，空串空 Vec，受 `has_alloc`/注入门约束；**偏离 R-24.3-f 的借用式零分配迭代器目标**）。`std::alloc::{alloc,alloc_zeroed} -> Result<*mut u8, AllocError>`（`AllocError` 自 R12 起为无载荷枚举 `OutOfMemory`/`InvalidLayout`；失败路径写入真实错误标签）、`realloc(ptr,old_size,align,new_size) -> Result<*mut u8, AllocError>`（保留 min(old,new) 字节；分配失败时原块不变）与 `dealloc(ptr,size,align)` 已接（64 位 host；OOM 注入下返回 `Err` 不 panic；align 须编译期字面量、2 的幂且 ≤16）。`File` 已转 RAII（内建 `std::fs::File { handle: i64 }`，非 Copy、`needs_drop`；文件 API 参数改为 `&mut File`，显式关闭后 handle 置 0；作用域退出 drop 自动 `fclose`，空句柄 read/write/flush/close 安全失败）。`std::alloc::Pool` v1 固定槽内存池：`pool_new(base,len,slot_size) -> Option<Pool>`、`pool_alloc(&mut Pool) -> Option<*mut u8>`、`pool_free(&mut Pool,ptr) -> bool`（64 位，含 freestanding；不依赖 OS/分配器，不拥有/不释放底层内存；要求基址 8 字节对齐、slot_size 为 8 的倍数且 ≥8；耗尽返回 None，重复释放/非槽地址返回 false 且不破坏链表）。**仍未完成（不关闭 GL-08/GAP-17/GAP-20）**：`io::Write` trait 与缓冲语义、平台原生 `Path`、`GlobalAlloc`/`Allocator`/泛型 `Pool<T,N>`、借用式零分配 Unicode 迭代器；全量门/conformance/QEMU/CI 留最终验证。

> **2027-01-02 GL-11c R12 allocator error + Region Result v1**：`std::alloc::AllocError` 从零尺寸类型升级为无载荷枚举 `OutOfMemory`/`InvalidLayout`；`alloc`/`alloc_zeroed` 在 OOM 时返回 `Err(AllocError::OutOfMemory)`；`realloc` 的 `new_size=0` 返回 `Err(AllocError::InvalidLayout)` 且旧块保持有效，`malloc` 失败仍为 `OutOfMemory`；新增 `std::alloc::region_try_alloc(region: &mut Region, size: usize, align: usize) -> Result<*mut u8, AllocError>`：成功按绝对地址对齐 bump，预算不足 `OutOfMemory`，align 0/非 2 的幂 `InvalidLayout`，失败不推进 cursor；旧 `region_alloc -> Option<*mut u8>` 保持不变。证据：`host_std_alloc_region_try_alloc_error_variants`（Region 两种错误/恢复/对齐）、`oom_injection_alloc_error_variants_are_observable`（OOM 注入下 `OutOfMemory` 与 `realloc(0)` 的 `InvalidLayout`）、`oom_injection` 6/6、既有 alloc/realloc 回归。**仍未完成**：`#[global_allocator]`/`GlobalAlloc`/`Allocator` trait/泛型 `Pool<T,N>` 与 `#[global_allocator]` 链接契约仍缺，GAP-17 不关闭。
>
> **2027-01-02 GL-11c R12 `#[global_allocator]` v1**：`#[global_allocator] static A: MyAlloc = MyAlloc(...)` 已接（全程序至多一个、必须不可变 static、属性无参数）；v1 采用**方法契约**而非目标 trait/Layout：分配器类型需提供 `alloc(&self, size: usize, align: usize) -> *mut u8` 与 `dealloc(&self, ptr: *mut u8)`。lanc 在解析后合成 `#[no_mangle] extern "C" fn malloc/free` 转发 shim（`malloc` 调 `(*A).alloc(n, 16usize)`，`free` 调 `(*A).dealloc(p)`），复用既有用户分配器注入路径，使 `std::alloc::*`、`String`/`Vec` 等内部 `malloc/free` 调用全部走用户分配器；freestanding 下生成的 malloc/free 也令分配门放行。证据：`host_std_global_allocator_routes_alloc_and_dealloc`（自建 bump 分配器计数验证 `std::alloc::alloc`、`String::from` 走用户 alloc 且 dealloc 走用户 dealloc）、`global_allocator_freestanding_satisfies_alloc_gate`（`--check --freestanding` 通过，不断言裸机运行已验证）、`global_allocator_attribute_validation`（函数/const/struct/enum、static mut、带参数、重复共 7 负例）；回归 `oom_injection` 6/6、`host_std_alloc` 6/6、`l-hir visibility` 13/13。**v1 边界**（已被后续 Layout 升级与 `GlobalAlloc` trait 段更新）：`Layout`/`GlobalAlloc` trait 已补；分配固定 align=16、头部 16B，`Allocator` trait 仍缺；暂不承诺毒化/失败策略。
>
> **2027-01-02 GL-11c R12 GlobalAlloc Layout 升级**：新增内建 `std::alloc::Layout { size: usize, align: usize }` 与 `std::alloc::layout_new(size: usize, align: usize) -> Layout`（64 位；v1 只做字段装载，不校验非法 align/溢出，调用方保证合法；类型与入口走 portable 门，freestanding/32 位规则保持）。`#[global_allocator]` v1 方法契约升级为 `alloc(&self, layout: Layout) -> *mut u8` 与 `dealloc(&self, ptr: *mut u8, layout: Layout)`；lanc 仍合成 `malloc/free` 转发，但 `malloc` 额外分配 16 字节头部存 `total = size + 16`，返回 `raw+16`；`free` 回退 16 字节读取 total，再以 `Layout(total, 16)` 调用户 dealloc（v1 仅 64 位 host；固定 align=16）。证据：`host_std_global_allocator_routes_alloc_and_dealloc` 断言 `alloc(16,8)` 的 dealloc 收到 `Layout {size=32, align=16}` 且分配/释放计数走用户分配器、`String::from` 也走该路径；`global_allocator_freestanding_satisfies_alloc_gate` 1/1、`global_allocator_attribute_validation` 1/1、`oom_injection` 6/6、`host_std_alloc` 6/6。**仍缺**：`Allocator` trait 接口（`GlobalAlloc` trait 已补，见下段；同时保留结构性方法契约）；对齐固定 16、头部有 16B 额外开销、`layout_new` 仍不校验（校验入口见 `layout_try_new`）；这些仍属 R12 后续，GAP-17 不关闭。
>
> **2027-01-02 GL-11c R12 `layout_try_new` v1**：新增 `std::alloc::layout_try_new(size: usize, align: usize) -> Result<Layout, AllocError>`——align 为 0、非 2 的幂，或 `size > usize::MAX - (align - 1)` 时返回 `Err(InvalidLayout)`；否则返回 `Ok(Layout { size, align })`。不分配、沿用便携 alloc 门；`layout_new` 仍为不校验的纯字段装载。证据：`host_std_alloc_layout_try_new_validates`（合法 Layout、size=0/align=1、align=0、align=3、max usize/align=2 溢出五种情形）与 freestanding `--check`；负例套件新增 arity/type 两例。**边界**：64 位 host 已实跑；32 位 helper 按 i32 字段宽度生成但未实跑；`layout_new` 本身仍不校验，调用方可改用 `layout_try_new` 显式检查。GAP-17 不关闭。
>
> **2027-01-02 GL-11c R12 `GlobalAlloc` trait**：`std::alloc::GlobalAlloc` 现为编译器内置 trait——源码 `use std::alloc::GlobalAlloc` 时 lanc 注入声明 `trait GlobalAlloc { unsafe fn alloc(&self, layout: Layout) *mut u8; unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) }`（方法均为 `unsafe fn`；Round 8 起另含默认方法 `unsafe fn alloc_zeroed(&self, layout: Layout) *mut u8` 与 `unsafe fn realloc(&self, ptr: *mut u8, old: Layout, new: Layout) *mut u8`；impl 必须同样标 `unsafe fn`，标记不一致报 `E-TYPE-MISMATCH`）。用户可写 `impl GlobalAlloc for MyAlloc { ... }`，`#[global_allocator]` 的 shim 静态分派到该 trait impl；同时保留按方法名的结构性契约兼容。证据：`host_std_global_allocator_routes_alloc_and_dealloc`（unsafe fn impl 形式）、`allocator_trait_unsafe_fn_impl_mismatch`（安全 fn impl 被拒）、`unsafe_fn_call_requires_unsafe_context`（安全上下文直接/trait 调用被 `E-UNSAFE-REQUIRED` 拦截）、`function_pointer_unsafe_marker_enforced`（`unsafe fn(...)` 函数指针类型与间接调用检查）均通过；freestanding gate/属性负例/Layout 回归保持。**仍缺**：泛型容器接入；GAP-17 不关闭。
>
> **2027-01-02 GL-11c R12 `Allocator` trait**：`std::alloc::Allocator` 现为编译器内置 trait——导入时注入 `trait Allocator { unsafe fn alloc(&mut self, layout: Layout) Result<*mut u8, AllocError>; unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) }`（方法均为 `unsafe fn`；Round 7 起 `alloc_zeroed`/`realloc` 有默认实现；无关联类型）；`Layout`/`AllocError` 为该 trait 的便携依赖。泛型 `A: Allocator` 可直接调用两方法（用户可写 `alloc_with<A: Allocator>`）；用户 impl 可委托 `Region`/`region_try_alloc` 等。证据：`host_std_alloc_allocator_trait_with_region`（`unsafe fn` trait impl + 泛型 alloc_with/dealloc_with，验证对齐成功分配、写入读回，预算耗尽返回 `Err(OutOfMemory)`；并 `--check --freestanding` 通过）、既有 GlobalAlloc trait/Layout 回归保持。另注入 `impl Allocator for Region`（`unsafe fn` alloc 委托 `region_try_alloc`，dealloc 无操作），泛型 `A: Allocator` 可直接传 `&mut Region`；证据：`host_std_alloc_allocator_region_impl`（对齐分配/写入读回/预算耗尽 OutOfMemory/非法对齐 InvalidLayout，freestanding `--check` 通过）。mono 已将 `region_new` 的返回类型推断为 `Region`，`let mut r = region_new(...)` 可直接传给泛型 `A: Allocator`（测试 `host_std_alloc_allocator_region_impl` 无类型标注通过）；`layout_new`/`layout_try_new` 分别推断为 `Layout`/`Result<Layout, AllocError>`（`host_std_alloc_layout_builtin_inference` 经泛型 `id<T>` 验证）。**仍缺**：泛型容器 `Vec<T,A>`/`Box<T,A>` 接线、`Pool<T,N>`、关联类型；GAP-17 不关闭。
>
> **2027-01-02 GL-11c R12 `std::io::BufWriter` v1**：导入 `std::io::BufWriter` 时注入泛型 `struct BufWriter<W: Write> { inner: W, buf: Vec<u8> }` 与 `BufWriter::new(inner: W) -> BufWriter<W>`；另有 `BufWriter::with_capacity(cap: usize, inner: W) -> BufWriter<W>`（cap 为自动 flush 触发阈值：write 后缓冲长度 ≥ cap 即 flush，cap=0 为无界，`new` 默认 0），并通过 `vec_with_capacity(cap)` 预分配缓冲；`capacity()` 返回当前缓冲容量；实现 `Write` 四方法（write/write_all/write_vectored 追加到内存缓冲，flush 调 `inner.write_all(&buf)` 成功后清空、失败保留缓冲并返回 Err），并实现泛型 `Drop` 自动 flush（忽略错误），另有 `buffered(&self) -> usize` 返回待 flush 字节数。证据：`host_std_io_bufwriter_flushes_and_drop_flush`、`host_std_io_bufwriter_buffered_count`（先写 hello 显式 flush，再写 world 依赖作用域退出 Drop flush，文件读回 `hello world`）、`host_std_io_bufwriter_capacity_flush`（cap=4 预分配 `capacity()>=4` 与自动 flush）、`host_std_io_bufwriter_flush_failure_retains_buffer`（内层 String 拒非法 UTF-8，flush Err 后 buffered 仍保留）。**边界**：`new`/cap=0 为无界缓冲，`with_capacity` 的 cap 是自动 flush 触发阈值而非硬上限（单次写入仍可超过 cap），预分配失败沿 `vec_with_capacity`；flush 失败时缓冲保留；`get_ref`/`get_mut`/`into_inner` 未提供（v1 无生命周期不能返回引用），分配失败返回错误码 12 且已追加的前缀保留；mono 已能从 `BufWriter::new(f)` 推断返回类型并传播给泛型函数调用（`fix_type` 实例化推断类型 + 已改写实例关联路径的返回类型推断，无需显式标注）；Drop 的 flush 错误被忽略，flush 失败后重试可能重复底层已部分写入的数据；需要 alloc。GAP-17 不关闭。

> **2027-01-02 GL-11c R12 `io::Write` trait v1**：导入 `std::io::Write` 时编译器注入 `trait Write { fn write(&mut self, data: &[u8]) Result<usize, Error>; fn write_all(&mut self, data: &[u8]) Result<(), Error>; fn write_vectored(&mut self, bufs: &[&[u8]]) Result<usize, Error>; fn flush(&mut self) Result<(), Error> }`，并注入 `impl Write for File`：`write` 委托 `std::fs::write_some_result` 并把 `i64` 结果转 `usize`（短写返回实际字节数），`flush` 委托 `std::fs::flush_file_result`；泛型 `W: Write` 可调用四方法；`write_vectored` 自 Round 6 起为默认方法（逐缓冲调用 `write_all` 并累加长度）：顺序对每个 `&[u8]` 完整写入并返回总字节数（File/i64 保留专用 override 用 `write_all_result`，Vec/String 继承默认）；出错时返回 `Err`，此前已写入的缓冲区保留。证据：`host_std_io_write_trait_write_vectored`（Vec/String/File/Stdout 写入 hi!、String 非法 UTF-8 返回 Err）。`write_all` 自 Round 6 起为默认方法（基于 `write` 的逐字节循环；`write` 返回 0 时返回 Err），四个内置实现仍保留专用/等价实现：File/i64 委托 `std::io::write_all_result`，Vec 循环 `vec_try_push`，String 复用 `write` 的 UTF-8 校验。证据：`host_std_io_write_trait_write_all`（Vec/String/File 完整写入与非法 UTF-8）。证据：`host_std_io_write_trait_file_roundtrip`（create File → 泛型 write/flush → close → read_to_string 得到 hello）。**内存后端**：另注入 `impl Write for Vec<u8>`（逐字节 `vec_try_push`，失败返回 ENOMEM 类 `Error`）与 `impl Write for String`（严格 UTF-8；非法输入返回 `Err` 且原串不变；改用 `str_from_utf8(data) -> Option<&str>` 借用校验后直接 `string_try_push_str`，不再复制输入）。新增内置 `str_from_utf8(bytes: &[u8]) -> Option<&str>`（严格 UTF-8、失败 None、不分配；`str::from_utf8` 同义），证据：`str_from_utf8_run_and_freestanding_check`（ASCII/emoji/空串/非法 UTF-8 与 freestanding `--check`）。新增 `std::io::ok_result() -> Result<(), Error>` 作为成功值构造器（自定义 Write 的 flush 可用；Man 源语言直接返回 `Result<(), Error>` 成功值仍受既有 codegen 限制）。证据：`host_std_io_write_trait_string_and_vec`、`host_std_io_write_trait_file_roundtrip` 回归、负例 ok_result arity/freestanding。**Stdout/Stderr 后端**：v1 中 `Stdout`/`Stderr` 是 `i64` 句柄别名，因此另注入 `impl Write for i64`：`write` 委托 `fs::write_some_result(*self, data)` 并转 `usize`，`flush` 委托 `fs::flush_file_result(*self)`。证据：`host_std_io_write_trait_stdout_and_stderr`（泛型 `W: Write` 写入并 flush stdout/stderr，真实输出含 wr-out/wr-err）；同时修正 `impl_ty_label` 对内建类型共用 `anon` 导致的重复符号。**边界**：该 impl 也适用于裸 `i64` 句柄；mono 阶段已将 `Stdout`/`Stderr`/`Stdin`/`IoError`/`Thread`/`Mutex`/`Condvar`/`EventLoop` 规范化为 `i64`、`Path` 规范化为 `str`，并识别 `stdout()`/`stderr()`/`stdin()`（含 `std::io::` 全限定与裸调用）返回 i64，因此 `let mut o = stdout()` 无需标注即可经泛型 `W: Write` 推断（证据：`host_std_io_write_trait_stdout_and_stderr` 移除 `Stdout`/`Stderr` 标注与 turbofish 后通过、`host_std_io_bufwriter_over_stdout_inferred` 验证 `BufWriter::new(stdout())` 无标注构造）；独立句柄类型未做；用户自定义 writer 需自行 `impl Write`（四方法；证据：`host_std_io_write_trait_custom_writer` 自定义 Acc 经泛型 write_vectored 累加 3 字节）；不引入额外用户态缓冲层，`write_all`/`write_vectored` 均为必需方法而非默认方法；错误面沿用 `std::io::Error`。GAP-17 不关闭。
>
> **2027-01-02 GL-11c R12 TLS 析构器 v1**：新增 `std::thread::tls_alloc_dtor(dtor: fn(i64)) -> Option<i64>`（host 线程平台）。当模块使用该 API 时，TLS 键统一切换为单元表示 `{value:i64, dtor:ptr}`：Windows 用 FLS（`FlsAlloc(callback)`/`FlsSetValue`/`FlsGetValue`/`FlsFree`）并在回调中取出 dtor；Linux 用 `pthread_key_create(callback)`，同样由线程退出回调执行 dtor。线程退出时调用 `dtor(value)` 后释放单元；普通 `tls_alloc` 也以单元是否存在区分“未设置”与值 0（不再用值+1 hack）。`tls_free` 先清空当前线程槽、释放当前线程单元，再删除键并把 dtor 表项清零；对无效/超大键安全返回 false。证据：`host_std_thread_tls_destructor_runs_on_thread_exit`（工作线程设 TLS=42，join 返回前析构函数被调用 1 次且收到 42；同时验证析构器启用后普通 TLS 键的 0 值读写与释放）、负例套件新增 arity/type/freestanding 3 例、既有 TLS 隔离与 spawn/join/value/detach 回归 4/4。**边界**：Windows 路径已实跑；Linux pthread 路径已生成但本轮未在 Linux 实跑；`tls_free` 不触发其他线程的析构回调（这些线程的单元可能滞留到进程退出）；不支持析构顺序/异常保证，dtor 应为 `extern "C" fn(i64)`。GAP-03/GAP-30 不关闭。
>
> **2027-01-02 GL-11c R9 threads v1**：`std::thread::{spawn,join}` 已接（64 位有 OS host；`Thread` 为 i64 不透明句柄）。`spawn(f: fn()) -> Option<Thread>` 用堆上 8 字节参数保存工作函数指针；Windows `CreateThread` + `WaitForSingleObject`/`CloseHandle`，Linux `pthread_create`/`pthread_join`；`join(thread: Thread) -> bool` 等待并回收。`std::thread::{tls_alloc,tls_set,tls_get,tls_free}` 已接（i64 key/值；Windows `TlsAlloc/TlsSetValue/TlsGetValue/TlsFree`，Linux `pthread_key_create/pthread_setspecific/pthread_getspecific/pthread_key_delete`；内部以值+1 存指针，因而能区分未设置与值 0；`tls_alloc -> Option<i64>`、`tls_get -> Option<i64>`；v1 原无析构器，R12 新增 `tls_alloc_dtor`（见下方 TLS 析构器段））。`spawn_value(f: fn() -> i64) -> Option<i64>` / `join_value(handle) -> Option<i64>` 已接（i64 返回值；内部堆块保存原生句柄与参数块，join 读取结果并释放；返回句柄与普通 Thread 不可混用）；`detach(Thread) -> bool` 已接（Windows CloseHandle / Linux pthread_detach）。当前普通 `spawn/join` 仍只支持无参无返回值工作函数；线程取消仍待续。`std::sync::{mutex_new,mutex_lock,mutex_unlock,mutex_free}` v1 已接（64 位 host；i64 不透明句柄，Windows `InitializeCriticalSection`/`EnterCriticalSection`/`LeaveCriticalSection`/`DeleteCriticalSection`，Linux `pthread_mutex_init/lock/unlock/destroy`；手动 free；毒化/递归语义仍不承诺（另提供 `MutexGuard` RAII，见 R13 段）；无效/0 句柄返回 false）。`std::sync::{condvar_new,condvar_wait,condvar_signal,condvar_broadcast,condvar_free}` v1 已接（64 位 host；i64 不透明句柄；Windows `InitializeConditionVariable`/`SleepConditionVariableCS`/`WakeConditionVariable`/`WakeAllConditionVariable`，Linux `pthread_cond_init/wait/signal/broadcast/destroy`；`condvar_wait(condvar,mutex) -> bool` 需调用方持有 mutex，无效/0 句柄返回 false；手动 free）。R8 剩余架构项（`io::Write` trait/缓冲语义、平台原生 `Path`、`GlobalAlloc`/`Allocator`、泛型 `Pool<T,N>`、借用式零分配 Unicode 迭代器）记入 backlog，不关闭 GL-08/GAP-17/GAP-20。

> **2027-01-02 GL-11c R10 event loop v1**：`std::event::{loop_new,loop_post,loop_poll,loop_try_poll,loop_close,loop_free}` 已接（64 位 host；`EventLoop` 为 i64 不透明句柄）。内部为 16 槽 i64 事件环形队列 + Mutex/Condvar：`loop_post` 满/已关闭返回 false，`loop_try_poll` 非阻塞，`loop_poll` 队列空时阻塞并在关闭时返回 None，`loop_close` 置关闭态并广播唤醒，`loop_free` 在无使用者后销毁并释放。**边界**：这不是 async/await 或 I/O readiness 多路复用；无 Future/Executor、无文件/网络事件源、定时事件与 poll 超时；无析构器/RAII。接入线程与同步原语的实跑证据为 `host_std_event_loop_post_poll_close`。

> **2027-01-02 GL-11c R13 MutexGuard RAII v1**：`std::sync::MutexGuard`（内建 `{handle:i64}`）非 Copy、非 Send、非 Sync、`needs_drop=true`；`std::sync::mutex_lock_guard(mutex: Mutex) -> Option<MutexGuard>` 成功获取后返回守卫，作用域退出由 drop glue 调用 `mutex_unlock` 自动释放；无效/0 句柄返回 None；手动 `mutex_lock`/`mutex_unlock`/`mutex_free` API 保留。证据：`host_std_sync_mutex_guard_drop_unlocks_for_other_thread`（主线程持有 guard、竞争线程等待 READY 后阻塞在 lock，guard 离开作用域后竞争线程取得锁并置 DONE，主线程 join 成功；不解锁则超时失败）；`l-types` `send_sync` 11/11（含 MutexGuard 非 Copy/!Send/!Sync/needs_drop）、既有 mutex/condvar/spawn 回归；新增 3 个负例（arity/type/非 Copy）。**边界**：Mutex 仍为 i64 非泛型句柄；毒化、递归锁语义未承诺；GAP-03/GAP-30 不关闭。
>
> **2027-01-02 GL-11h R11 FFI v1**：新增 C/FFI 基础类型别名 `c_char = i8`、`c_schar = i8`、`c_uchar = u8`、`c_int = i32`、`c_uint = u32`、`c_long`/`c_ulong`（随 `Target.long_bits`：Windows LLP64 = 32 位；LP64/ILP32 = 指针宽度）、`c_longlong = i64`、`c_ulonglong = u64`、`c_float = f32`、`c_double = f64`、`c_void = ()`、`size_t = usize`、`ssize_t = isize`、`intptr_t = isize`、`uintptr_t = usize`（`std::ffi::*` 可导入，类型位置内建解析）。`std::ffi::{cstr_len,cstr_to_string}` 已接：`cstr_len(p: *const u8) -> usize` 纯循环数 NUL（null → 0）；`cstr_to_string(p: *const u8) -> Option<String>` 扫描 NUL、严格校验 UTF-8 后复制为 String（null/非法 UTF-8/分配失败 → None），受 `has_alloc`/注入门约束，64 位与 freestanding 路径均按便携 helper 生成。`#[link(name = "库名")]` 已接：只允许写在无函数体的 host `extern "C"` 声明上（定义/const/static/freestanding 均报错；库名限单个安全 ASCII 名，拒绝路径与空名），去重后由宿主链接阶段传 `-l<name>`；库目录来自链接器标准目录与 `LIBRARY_PATH`（显式库存在时 lanc 把 `LIBRARY_PATH` 逐项转为 `-L`，覆盖 Windows clang/lld-link 不自动转 `/libpath:` 的差异）；属性本身不接受路径。证据：自建 C 静态库（clang 编译 + llvm-ar 归档）上 Man→C `man_ffi_apply`→Man `extern "C"` 回调的往返 exit 0，`--check` 负例覆盖定义上链接/缺参数/非法库名/freestanding/const。既有 `extern "C"` 声明/定义、C 回调、`#[repr(C)]` 结构体返回测试保留。**ABI 版本化结构体 v1**：`#[abi_versioned]` 只允许 struct，且必须有显式 `#[repr(C)]`（不得 `repr(packed)`）、首字段必须是普通 `abi_version: u32`（缺字段/改名/改类型/位域均报 `E-ATTR-VALUE`；用在 enum/函数/const/static 报 `E-ATTR-UNSUPPORTED`）。`std::ffi::AbiError::{UnsupportedVersion}` 与 `std::ffi::abi_check(version: u32, supported: u32) -> Result<(), AbiError>` 已接：`version <= supported` 返回 `Ok(())`，否则返回 `Err(UnsupportedVersion)`，不读取高版本新增字段。C 侧按同一 `sizeof`/`offsetof` 读取的证据为 `abi_versioned_struct_matches_c_and_rejects_newer_version`（自建 C 库核对版本字段偏移与结构大小，C 接收端对 `abi_version > 1` 返回不支持，Man 端 `abi_check(2,1)` 匹配 `UnsupportedVersion`）。**约定边界**：编译器不做跨版本源码 diff；"新字段只能追加到末尾、不得改旧字段类型/语义/顺序，改语义=新接口+新版本号" 仍是协议约束，需由接收端按版本分支与 C 布局测试共同保证。**errno 约定 v1**：`std::ffi::errno() -> i32` 与 `std::ffi::set_errno(code: i32)` 已接（host；Windows `_errno()` / Linux `__errno_location()`，读写线程局部 C errno；无 OS/freestanding 报 `E-PLATFORM-STD-UNAVAILABLE`，导入与调用同门）。errno 只是 C 运行库“最近一次失败”的线程局部状态：只在失败调用后立即读取才有意义，后续成功调用可覆盖；Man 自己的错误面仍用显式返回码/`Result`/`Error`，不把 errno 作为唯一规范来源。证据：`ffi_errno_roundtrips_through_c_runtime` 验证 C 设置 errno 后 Man 立即读到、Man `set_errno` 后 C 再读到同值。**仍未完成（GAP-10 不关闭）**：通用回调 ABI（当前为函数指针形参与 `extern "C"` 回调的最小往返）、可变参数 C 函数、Man↔C 全表面双向互测与独立复核。

> **2027-01-03 GL-11c R12 trait 默认方法 v1**：trait 内 `fn ... { ... }` 可带默认实现；v1 仅支持非泛型 trait，在 AST 单态化前由 `expand_default_trait_methods` 展开——把默认方法注入缺少同名方法的 `impl`，显式 override 优先，注入方法走既有 impl 方法与 `&dyn Trait` vtable 路径。证据：`trait_default_methods_expanded_into_impls`（默认方法调用必需/另一默认方法、带参、override、泛型 impl、`&dyn Greet`；缺必需方法报 `E-TRAIT-METHOD-MISSING`）；trait 13 项、coherence 2 项、Write 6/6、alloc 10/10、负例套件 1/1 保持。**边界**：泛型 trait 的默认方法见下条（已补齐）；关联类型/关联常量未做；`GlobalAlloc` 默认方法见 Round 8 条目；`Allocator` 默认方法见 Round 7 条目、`Write` 默认方法见 Round 6 条目；GAP-17 不关闭。

> **2027-01-03 GL-11c R12 泛型 trait 默认方法（Round 5/40）**：泛型 trait 的默认方法在 mono 实例化时注入——具体 impl（`rewrite_impl`）与泛型 impl 模板（`instantiate_impls_for`）两路按 trait 形参→实参替换签名与 body（类型形参进类型 map、const 形参进 `cur_consts`），显式 override 优先；模板期缺失方法检查跳过默认方法但仍要求所有无默认方法。证据：`generic_trait_default_methods_instantiate` 1/1（具体 impl、泛型 impl `Wrap<U>`、体内 `let x: T`、override、const 泛型 `Scale<const K>` 默认方法；泛型 impl 模板缺必需方法报 `E-TRAIT-METHOD-MISSING`）；generics 47/47、const_generics 20/20、trait 13/13、coherence 2/2、非泛型默认方法 1/1、Write 6/6、alloc 10/10、负例套件 1/1 保持。**边界**：仅注入无方法级类型参数的默认方法（方法级泛型 trait 默认方法未覆盖）；关联类型/关联常量未做；`GlobalAlloc` 默认方法见 Round 8 条目；`Allocator` 默认方法见 Round 7 条目、`Write` 默认方法见 Round 6 条目；GAP-17 不关闭。

> **2027-01-03 GL-11c R12 `io::Write` 默认方法（Round 6/40）**：`Write` trait 的 `write_all`、`write_vectored`、`flush` 提供默认实现（`write` 仍为唯一必需方法）——`write_all` 逐字节调用 `write`（单字节数组 `as &[u8]`；`write` 返回 0 → Err），`write_vectored` 逐缓冲调用 `write_all` 累加长度，`flush` 默认 `ok_result()`；File/i64 保留专用 override，BufWriter 保留缓冲 flush；Vec/String 删除等价 `write_vectored`/`flush` override 并继承默认。证据：`host_std_io_write_trait_default_methods` 1/1（仅实现 `write` 的 Acc 继承三默认方法、`write` 返回 0 的 Stuck 报 Err）；`host_std_io_write_trait_` 7/7、`host_std_io_bufwriter_` 回归、负例套件 1/1 保持；cargo check/fmt/doc_budget failures=0。**边界**：默认 `write_all` 为逐字节 fallback（内置实现保留高效路径）；仍无 `write_fmt`/`write_all_fmt`；GAP-17 不关闭。

> **2027-01-03 GL-11c R12 `Allocator` 默认 `alloc_zeroed`/`realloc`（Round 7/40）**：`Allocator` trait 新增 `unsafe fn alloc_zeroed(...)`（`alloc` 成功后清零 `layout.size` 字节）与 `unsafe fn realloc(...)`（先 `alloc(new)`，成功复制 `min(old.size,new.size)` 字节并 `dealloc(old)`；失败返回 Err 且旧块不改动）两个默认方法；用户 impl 与 `impl Allocator for Region` 只需实现 `alloc`/`dealloc` 即可继承。证据：`host_std_alloc_allocator_zeroed_realloc_defaults` 1/1（MyAlloc 经泛型 A 调用默认方法：reset 后清零、成功 realloc 复制 8 字节前缀且对齐、1000 字节 OOM 后旧块仍可读；freestanding --check 通过）；`host_std_alloc_` 11/11、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：默认 realloc 为 alloc+逐字节 copy+dealloc（Region bump 旧块空间不回收）；零大小 Layout 的 dangling 语义未专项测试；关联类型未做；GAP-17 不关闭。

> **2027-01-03 GL-11c R12 `GlobalAlloc` 默认 `alloc_zeroed`/`realloc`（Round 8/40）**：`GlobalAlloc` trait 新增 `unsafe fn alloc_zeroed(&self, layout: Layout) *mut u8`（alloc 非空后清零 layout.size 字节；alloc 失败返回空指针）与 `unsafe fn realloc(&self, ptr: *mut u8, old: Layout, new: Layout) *mut u8`（先 alloc(new)，成功复制 min(old.size,new.size) 字节并 dealloc(old)；失败返回空指针且旧块不改动）两个默认方法；alloc/dealloc 仍为必需方法，用户 impl 只实现两者即可继承，`#[global_allocator]` shim 仍静态分派 alloc/dealloc。证据：`host_std_global_allocator_default_methods` 1/1（DirtyAlloc 只实现 alloc/dealloc；预填 0xAA 的脏块被清零、成功 realloc 复制 8 字节前缀且对齐、1000 字节失败返回空且旧块保留、alloc_zeroed(1000) 为空；freestanding --check 通过）；`host_std_global_allocator` 2/2、`global_allocator_attribute_validation` 1/1、`host_std_alloc_` 11/11、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：默认 realloc 为 alloc+逐字节 copy+dealloc（实现者可 override）；零大小 Layout 语义未专项测试；泛型容器/Pool、关联类型未做；GAP-17 不关闭。

> **2027-01-03 GL-11c R13 `std::cell::{Cell, RefCell}` v1（Round 9/40）**：导入时注入泛型 `Cell<T>`/`RefCell<T>`/`Ref<T>`/`RefMut<T>`；`Cell<T: Copy>` 提供 `new`/`get`/`set`/`replace`（`&self`）；`RefCell<T>` 以 borrow 计数 + guard Drop 实现运行期借用检查（冲突返回 None）；guard 以 `with::<U>`/`with_mut::<U>` 回调访问值（无生命周期，不返回引用）；`Cell`/`RefCell` 恒 `!Sync`、Send 随 T、非 Copy，`static Cell` 报 `E-STATIC-NOT-SYNC`。证据：`std_cell_and_refcell_interior_mutability` 1/1（含 freestanding `--check` 与 static 负例）、`l-types` `send_sync` 12/12、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：v1 仅 `std::cell` 导入路径；guard 仅回调访问；`Cell` 仅 `T: Copy` 提供方法；RACE/HB/SMP 等其他 R13 项未做；GAP-17 不关闭。**（Round 10 安全修正：guard 已移除，改为作用域回调）**

> **2027-01-03 GL-11c R13 `RefCell` 安全修正（Round 10/40）**：Round 9 的 `Ref`/`RefMut` guard 保存指向 `RefCell` 的裸指针，无生命周期下移动/析构会悬垂；Round 10 移除 guard，`RefCell::borrow<U>(f: fn(&T, &RefCell<T>) -> U) Option<U>` / `borrow_mut<U>(f: fn(&mut T, &RefCell<T>) -> U) Option<U>` 以作用域回调做借用检查（冲突 None；不逃逸 guard/引用），`Cell` API 与静态契约不变。证据：`std_cell_and_refcell_interior_mutability` 1/1（嵌套共享/共享拒独占/独占拒共享/计数归零/值更新/static 负例/freestanding 通过）、`l-types` send_sync 12/12、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：借用不能带出回调；Cell 仅 T: Copy；RACE/HB/SMP 等其他 R13 项未做；GAP-17 不关闭。

> **2027-01-03 GL-11c R13 `ManuallyDrop<T>`/`mem::forget` v1（Round 11/40）**：导入 `std::mem::{ManuallyDrop, forget}` 注入泛型 `ManuallyDrop<T>` 与 `unsafe fn forget<T>`；`ManuallyDrop$...` 类型层 `needs_drop=false` 抑制内部析构，`into_inner` 恢复所有权后正常析构，`forget` 在 unsafe 下显式泄漏；Send/Sync/Copy 跟随 T。证据：`std_mem_manually_drop_and_forget` 1/1（Drop 计数基线/包装/into_inner/forget 行为、freestanding `--check`、安全上下文 forget 报 E-UNSAFE-REQUIRED）；`l-types` send_sync 13/13、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：取回仅 `ManuallyDrop::into_inner(m)`；forget 需 unsafe；RACE/HB/SMP 等其他 R13 项未做；GAP-17 不关闭。

> **2027-01-03 GL-11c R13 `AtomicU8`/`AtomicU16` 宽度扩展（Round 12/40）**：新增 8/16 位原子类型内建与 `atomic_*_u8/u16` 的 load/store/fetch_add/xchg/cmpxchg，checker 按位宽选择 u8/u16/u32/u64 值类型，复用既有按位宽 codegen。证据：`atomic_u8_u16_operations_run` 1/1（AtomicU8/AtomicU16 全套操作端到端）、`l-types` send_sync 13/13（含 atomic(8)/(16)）、atomics 既有 6 项回归、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：AtomicUsize/AtomicPtr/Atomic<T,Ordering> 泛型与 Ordering 枚举未做；RACE/HB/SMP 等其他 R13 项未做；GAP-17 不关闭。

> **2027-01-03 GL-11c R13 `std::sync::Ordering` 枚举（Round 13/40）**：`use std::sync::Ordering` 注入 `enum Ordering { Relaxed, Acquire, Release, AcqRel, SeqCst }`；原子内建与 `fence` 的 order 同时接受 u32 编译期字面量与 Ordering 变体（0..4；load/store/RMW 允许集校验不变）；checker 识别 `Ordering::Variant`，lowering 读取变体序号。证据：`atomic_ordering_enum_operations_run` 1/1（Release/Acquire/AcqRel/SeqCst/Relaxed 的 store/load/fetch_add/xchg/cmpxchg/fence 端到端；load 用 Release 被拒）、`atomics` 8/8、`l-types` send_sync 13/13、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：经 `std::sync::Ordering` 导入，无独立 core 路径；AtomicUsize/AtomicPtr/Atomic<T, Ordering> 泛型未做；RACE/HB/SMP 等其他 R13 项未做；GAP-17 不关闭。

> **2027-01-03 GL-11c R13 `AtomicUsize`（Round 14/40）**：`AtomicUsize` 类型按目标指针位宽映射到同宽原子整数；新增 `atomic_load/store/fetch_add/xchg/cmpxchg_usize` 内建（bits=0 sentinel），checker 解析为目标位宽原子类型且值类型为 usize，lowering 按目标位宽做对齐检查。证据：`atomic_usize_operations_run` 1/1（store/load/fetch_add/xchg/cmpxchg 端到端，值类型 usize）；`atomics` 9/9、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：`AtomicPtr<T>`、`Atomic<T, Ordering>` 泛型未做；`AtomicUsize` 在类型层映射为同宽 `AtomicU*`；RACE/HB/SMP 等其他 R13 项未做；GAP-17 不关闭。

> **2027-01-03 GL-11c R13 类型化 `Pool<T,N>`/`Slot<T>` 手工归还 v1（Round 15/40）**：导入 `std::alloc::{Pool, Slot}` 注入泛型 `Pool<T, const N: usize>` + `Slot<T>`；固定 `[u8;N]` 空闲位图 + used 计数，`Pool::<T,N>::new()`、capacity/used/available/is_empty/is_full、`alloc(value)->Option<Slot<T>>`（池空 None）、`release(slot)->T`；Slot 仅存 value+index（无 Pool 指针，移动 Pool 安全）；v1 无生命周期，Slot 不自动 Drop 归还，需显式 release（忘释放仅容量丢失，不 UB）。旧无类型 `Pool` + pool_new/alloc/free 仍兼容（裸 `Pool` 保留旧内建）。证据：`host_std_alloc_typed_pool_manual_release` 1/1（含 freestanding `--check`、移动 Pool 后 release）、`host_std_alloc_pool_reuses_slots_and_rejects_bad_free` 回归、负例套件 1/1、cargo check/fmt/doc_budget failures=0。**边界**：RAII 自动归还待生命周期；Pool 导入 64 位门；GAP-17 不关闭。

### 4.4 freestanding 契约

- **R-24.4-a（必须）启动/入口。** 无 CRT、无 `__libc_start_main`；入口是链接脚本 `ENTRY(_start)` + `#[entry]`；`_start` 桩：建栈 → 清 `.bss` → 跳真入口（12 章 §12.3.5-a）。启动状态契约（**本章定契约、12 章落实现、23 章引用**）：① 进入 `_start` 时 DF 未定义 → 桩**必须先 `cld`**（GAP-18 第 131 轮实现）；② 栈来自链接脚本（当前 64 KiB），无 guard 页；③ freestanding 必须 `-mno-sse/-mno-sse2/-mno-mmx`（12 章 R-12.3.9-c），x86_64 必须 `-mno-red-zone`（GAP-18 第 131 轮实现）；④ 浮点/SSE 初始状态不保证，使用前必须 BSP 初始化（x86 `_start` 已开 CR4.OSFXSR/OSXMMEXCPT）；⑤ ISR 保存集含 x87/XMM（x86_64；GAP-18 第 141 轮往返测试）。
- **R-24.4-b（必须）内存区域。** freestanding 只有四类区域：栈（链接脚本）、静态区（`.bss`/`.data`）、`Region`/固定池（BSP 注入物理内存）、MMIO（`Cap<Mmio<T>>`，volatile）。任何"堆"都必须由上述之一构造，**不得**假设 OS 分配器存在。
- **R-24.4-c（必须）分配器注入。** freestanding 默认**没有**分配器；启用 `alloc` 层必须显式注入（目标形态 `#[global_allocator]` 或传 `Region`；`Region` v1 与 `region_try_alloc` 已落地，`#[global_allocator]` v1（方法契约，见 R12 段）已落地）。**未注入 + 有分配点 → 编译错误**：2027-01-01 GL-08 G8-5b 起，`has_alloc=false` 且未注入时，`alloc`/`free` 内建与分配 API（`format`/`String`/`Vec`/`HashMap` 的分配方法、`Box::new`/`box_new`；完整清单见 §4.7 R-24.7-d）→ 编译期 `E-PLATFORM-NO-ALLOC`；不分配的内建（`string_new`/`vec_new`/`hashmap_new`/`format_into`/`print`/`kprint`/len/capacity 等）放行（其中 `print` 另受 stdio 能力门：`has_stdio=false` → `E-PLATFORM-NO-STDIO`，见 §4.7 R-24.7-d）。**v1 注入形态**：源码顶层定义 `#[no_mangle] extern "C" fn malloc/free`（须两者都定义，与 codegen `user_sym`、`target32_heap` 测试一致）→ 分配 API 与 `alloc`/`free` 内建放行，运行时走用户分配器。**因此 `String`/`Vec` 在 freestanding 未注入时不可用（分配点编译期拒绝），注入后可用**（13 章 §13.3.3-a）；`#[global_allocator]` v1 已落地（方法契约，见 R12 段），`Layout`/`layout_new` 与 `GlobalAlloc`/`Allocator` trait 已补；`Region`/`region_try_alloc` 与 `AllocError::{OutOfMemory,InvalidLayout}` 已部分落地（见 R12 段；v1 已有 `Option` 返回的 `vec_try_with_capacity`/`hashmap_try_with_capacity`/`string_try_from`/`box_try_new`）（13 章 §13.2.3、GAP-17）。检测：`#[no_alloc]` 调用图（✅）+ 目标能力/注入门（✅ G8-5b）。
- **R-24.4-d（必须）panic/abort。** 有可达失败路径就必须有 `#[panic_handler]`（`E-NO-PANIC-HANDLER`，✅）；handler **必须发散（`!`）**——返回型 handler 报 `E-PANIC-HANDLER-RET`（第 133 轮关闭 GAP-01，✅）；`panic=abort`：不展开、不保证 `Drop`、不生成 `.eh_frame`；内核默认动作 = 打印诊断（UART）→ `hlt`/`cli; hlt`（13 章 §13.3.6-c）。
- **R-24.4-e（必须）无 libc 符号要求。** freestanding 产物只允许：① 用户代码与 `#[panic_handler]`；② LLVM intrinsics（`llvm.*`）；③ BSP/链接脚本符号（`_start`/`__stack_top`/`__bss_start`/`__bss_end`/`_kernel_blob`）。禁止 `memcpy/memset/memcmp/memmove/printf/puts/malloc/free/__libc_start_main/__stack_chk_fail/_Unwind_*`。验收：`llvm-readelf -d` 无动态段、`llvm-nm -u` 为空（⬜ 无自动化符号审计，13 章 §13.3.3-c）；未注入分配器时 `String`/`Vec`/`alloc` 分配点由 G8-5b 编译期拦截（`E-PLATFORM-NO-ALLOC`）；v1 注入 `malloc/free` 的 freestanding 程序由用户分配器提供 `malloc/free`（helper 仍引 `memcpy` 等，用户需自备，GAP-17）。2027-01-01 起 `print` 在 `has_stdio=false` 目标由编译期 `E-PLATFORM-NO-STDIO` 拦截（不再落到链接期 undefined `stdout`/`fwrite`），`format_into`/`kprint` 不受此门影响。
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

- **R-24.6-a（必须）`str` 是合法 UTF-8。** 跨 OS 边界读入的字节是 `Vec<u8>`/`&[u8]`，转文本必须经 `String::from_utf8`（`Result`）；`from_utf8_lossy` 必须显式调用，不得隐式替换。**R-24.6-b（必须）`char` 是 Unicode 标量值**：4 字节；与 `u8`/`u32` 无隐式转换；`as char` 对非法标量值（代理区/越界）语义已写死（2027-01-01 GL-04f）：整数→char 显式转换，运行期 panic、常量上下文编译期报错（13 章 OQ-13-07 已闭）；`char`/`bool`/浮点→char 仍 `E-CAST-INVALID`。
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
| `has_stdio` | 有标准输出/错误（当前唯一 stdio 消费内建 = `print`；`stdout`/`stderr` 尚未实现） | `print`（及后续 `stdout`/`stderr`）= 编译错误 `E-PLATFORM-NO-STDIO`（2027-01-01 已发射） |
| `has_time` | 有单调时钟/睡眠 | `Instant`/`sleep` = 编译错误 `E-PLATFORM-NO-TIME` |

- **R-24.7-b（必须）来源与防伪造。** `PlatformSpec` 由**构建目标**决定（编译器内置 triple 能力表；**2027-01-02 起已装 target 包的 `target.toml` 可用可选 `has_*` 键提供更窄声明**：`has_os`/`has_threads`/`has_fs`/`has_alloc`/`has_stdio`/`has_time`；缺省沿用基底；比基底更宽 → `E-PLATFORM-SPEC-CONFLICT`；`lanc` 读取 `MAN_HOME/targets/<triple>/target.toml`），**源码不得声明/覆盖**（C-24-6）；冲突 → `E-PLATFORM-SPEC-CONFLICT`。理由：否则"用 std 编到裸机"会变成运行期崩溃而不是编译错误。
- **R-24.7-c（必须）与 12 章 `E-TARGET-*` 分工。** **目标不存在/无后端** = `E-TARGET-*`（12 章）；**目标存在但能力不足** = `E-PLATFORM-*`（本章）；两族不互借、不合并。
- **R-24.7-d（🟡 7/9 已接）编译期拒绝计划码**（13 章曾建议 `E-STD-NOT-AVAILABLE`，最终只保留一族，不并存）：`E-PLATFORM-STD-UNAVAILABLE`（`has_os=false` 时 `use std`）——**2027-01-01 GL-08 G8-5a 已进 `codes::ALL` 并发射**（`l-hir::resolve_use`；`PlatformSpec::from_triple`）；`E-PLATFORM-NO-ALLOC`（`has_alloc=false` 且未注入用户分配器时）——**G8-0（2027-01-01）** 覆盖 `alloc`/`free` 内建，**G8-5b（2027-01-01）** 扩到全部分配 API（`format`、`String` 的 `from`/`push_str`/`push_char`/`reserve`/`try_reserve`/`shrink_to_fit`/`insert`/`replace`/`reverse`、`Vec` 的 `push`/`extend`/`insert`/`reserve`/`try_reserve`/`shrink_to_fit`/`with_capacity`/`try_with_capacity`、`HashMap` 的 `insert`/`with_capacity`/`try_with_capacity`/`reserve`/`try_reserve`/`keys`/`values`/`entries`/`get_or_insert`/`shrink_to_fit`、`Box::new`/`box_new`；见 §4.4-c）；`E-PLATFORM-NO-STDIO`（`has_stdio=false` 时 `print`）——**2027-01-01 GL-08 已进 `codes::ALL` 并发射**（`l-hir::resolve_callee` 的 `print` 分支；freestanding/wasm32/thumbv8m 编译期拦截，host/UEFI 放行；`kprint`/`format_into` 不依赖 stdio；`stdout`/`stderr` 尚未实现）；不分配的内建（`string_new`/`vec_new`/`hashmap_new`/`format_into`/`print`/`kprint`/len/capacity/str 查询等）放行；v1 注入形态为顶层 `#[no_mangle] extern "C" fn malloc/free` 定义（两者同时定义才计注入），注入后上述分配 API 与 `alloc`/`free` 放行；freestanding/wasm32/thumbv8m 等 `has_alloc=false` 目标生效，UEFI/host 放行；`lanc/tests/platform.rs` **19 tests** + `l-types/tests/platform.rs` 7 tests；**2027-01-02 GL-08**：Man 可见内建 `std` 命名空间（core/alloc 面：`std::str`/`std::String`/`std::Vec`/`std::HashMap`/`std::Box`/`std::mem`（`drop`/`replace`/`swap`），与 2 段路径别名 `String::from`/`str::get`/`Vec::new`… 同一映射；`use std::<module>::<name>` 可导入裸名；host 上裸 `use std` 合法）；**再进 3 码并发射**：`E-PLATFORM-NO-THREADS` / `NO-FS` / `NO-TIME`（全限定调用 `std::thread::*` / `std::fs::*` / `std::time::*` 时按 `PlatformSpec` 对应能力位为假拒绝；`std::io::*` 复用 `NO-STDIO`；`env`/`process` 依赖 `has_os` → `STD-UNAVAILABLE`；能力满足但运行时尚未接入 → 明确 `E-UNSUPPORTED`，不假称可用）；host `use std::fs::...` 等未接入模块仍走 `E-LIB-NOT-FOUND`（use 形式；能力门先于它）。`lanc/tests/std_module.rs` **3 tests**；`lanc/tests/platform.rs` 19 tests + `l-types/tests/platform.rs` 7 tests 仍绿；**2027-01-02 GL-08 target 包能力收窄**：`MAN_HOME/targets/<triple>/target.toml` 新增可选 `has_os`/`has_threads`/`has_fs`/`has_alloc`/`has_stdio`/`has_time` 键，只能更窄（`Some(false)` 收窄、缺省沿用 triple 基底）；声明基底没有的能力 → `E-PLATFORM-SPEC-CONFLICT`（进 `codes::ALL`、编译期拒绝；7/9 码已接）；收窄后的 `PlatformSpec` 驱动所有能力门（`lanc/tests/target_capabilities.rs` 5 tests；`l-types/tests/platform.rs` 8 tests）。其余 2 码仍未进 `codes::ALL`、未发射（**不登记未发射的码**）：`E-PLATFORM-ALLOC-NOT-INJECTED`（v1 复用 `NO-ALLOC` 覆盖全部未注入分配点，不另登记）、`E-PLATFORM-DEP-DIRECTION`（分层依赖倒置；无包依赖检查）。**平台能力矩阵见 §5.2。**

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
| 6 | `Layout`/`Allocator`/`GlobalAlloc`/`Region`/`Pool`/`try_alloc`/`#[global_allocator]` | alloc/`has_alloc` | 🟡 | `Layout`/`layout_new`、`Region`、`Region::try_alloc`、`#[global_allocator]` v1 方法契约已落；`GlobalAlloc`/`Allocator` trait 已落；泛型容器接线与 `Pool<T,N>` 仍 ⬜（13 章 §13.3.5-e、§13.2.3） |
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
| host：Windows x64 / Linux x64 | 真 | 真 | 真 | 真（默认） | 真 | 真 | 可（目标） | ⬜ std 不存在；`lanc env --json` 已留 `std` 字段但路径不存在（14 章 §3.8.4）；G8-5a：`PlatformSpec` 投影已进编译器（host 全真），`use std` 仍 `E-LIB-NOT-FOUND`；2027-01-01 `lanc env --json` 增 `platform` 子对象（六能力 + `stdAvailable`；仅目标能力，std crate 仍无）；G8-5b：host `has_alloc=true`，分配 API 不被 `E-PLATFORM-NO-ALLOC` 拦 |
| freestanding x86_64（Tier 1） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 QEMU 启动 `BLM`；G8-5a：`use std` → `E-PLATFORM-STD-UNAVAILABLE`；G8-0/G8-5b：`alloc`/`free` 与分配 API（`format`/`String`/`Vec`/`HashMap`/`Box::new`）未注入 → `E-PLATFORM-NO-ALLOC`（已强制）；v1 注入 `#[no_mangle] extern "C" fn malloc/free` 后放行（32 位 QEMU 堆测试覆盖）；`#[global_allocator]` v1（方法契约）/`Region` v1 已落地；2027-01-01：`print` → `E-PLATFORM-NO-STDIO`（编译期；`has_stdio=false`） |
| freestanding aarch64/riscv64（Tier 1） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 交叉 QEMU 实跑；data layout 硬编码 x86_64（GAP-16）；2027-01-01：`print` → `E-PLATFORM-NO-STDIO`（`has_stdio=false`） |
| UEFI（Tier 2） | 假 | 假 | 真（目标） | 真（目标） | 真（目标） | 真（目标） | ⛔（v1） | 🟡 编译/链接 COFF+PE32+，不启动（12 章 §12.4.4）；G8-5a：`use std` → `E-PLATFORM-STD-UNAVAILABLE`（has_os=false）；G8-5b：`has_alloc=true`，`alloc`/`free` 与分配 API 不被 NO-ALLOC 拦（OOM 等仍 GAP-17）；2027-01-01：`has_stdio=true`，`print` 不被 NO-STDIO 拦（UEFI 链接/运行期未验证） |
| wasm32（Tier 2） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 编译级只产 WASM object（12 章 §12.4.4）；G8-5a：`use std` 已拒；G8-0/G8-5b：`alloc`/`free` 与分配 API → `E-PLATFORM-NO-ALLOC`（v1 注入后放行）；2027-01-01：`print` → `E-PLATFORM-NO-STDIO`（编译期） |
| thumbv8m（Tier 2） | 假 | 假 | 假 | 仅注入后 | 假 | 假 | ⛔ | 🟡 编译级 `EM_ARM`，无启动验收；G8-5a：`use std` 已拒；G8-0/G8-5b：`alloc`/`free` 与分配 API → `E-PLATFORM-NO-ALLOC`（v1 注入后放行）；2027-01-01：`print` → `E-PLATFORM-NO-STDIO`（编译期） |

> 本表是**目标能力设计**，现状列才是实现状态。"真"= 规范上该目标族拥有该能力；"仅注入"= 只有显式提供分配器才为真；"std 可用"= 目标形态允许 `use std`（2027-01-02 起内建 std 的 core/alloc 面可用；host std 运行时 fs/thread/time/io/process/env 尚未接入）。UEFI 归 freestanding 家族（固件环境，无进程/线程模型），能力按固件协议单列。

> **D94 兼容目标不改变本表**：32/64 位冷门/DIY 架构的 AOT 兼容（MIR→C/LLVM/胖包）是 1.0 兼容批次（19 §4.17），需目标 profile/BSP/证据；未实现/未验证不计入支持。8/16 位仍非目标。**A6/D500：D94 不阻塞 Gate-L/Gate-E；排在 Gate-E 后，与四驱动库/嵌入式通用内核并行（Pure 最后且搁置，D503），BOMB-01 前完成**。

### 5.3 allocator 失败策略表

| 构造 | 默认（不可恢复） | 显式可恢复（`try_*`） | `#[no_alloc]` 内 | 当前实现 |
|---|---|---|---|---|
| `Box::new` | abort/panic | `Box::try_new` → `Err` | 编译错误 | 🟡 `Box::new` 已落；`Box::try_new` v1 返回 `Option<Box<T>>`（`None`=malloc 失败并析构已移入值，不 panic）；GAP-17 未关闭 |
| `Vec::with_capacity`/`push` | abort/panic | `try_with_capacity`/`try_reserve` → `Err` | 编译错误 | 🟡 内建 + G8-0 首刀 OOM→panic；`vec_try_with_capacity`（2027-01-01）v1 返回 `Option<Vec<T>>`（`None`=溢出/分配失败，不 panic）；GAP-17 未关闭 |
| `String::from`/`push_str` | abort/panic | `String::try_from`/`try_reserve` → `Err` | 编译错误 | 🟡 `try_from` 已返 `Option::None`（v1，不 panic）；默认 API 失败语义与 GAP-17 仍未全回填 |
| `format` | abort/panic | `try_format` → `Err` | 编译错误 | 🟡 内建；`try_format` 不存在（13 章 §13.3.5-i） |
| `Region::try_alloc` / `Pool::alloc` | —（没有不可恢复版） | `Err(OutOfMemory)` / `None` | 允许（预分配） | ⬜ 无 `Region`/`Pool` |

> **2027-01-01 现状补记（GL-11c）**：`vec_try_with_capacity(n) -> Option<Vec<T>>` 与 `hashmap_try_with_capacity(n) -> Option<HashMap<i64,i64>>` 已作为 v1 内建可失败入口落地（`Some` 成功、`None` = 容量/表容量溢出或 malloc 失败，不 panic；13 章 §13.4、09 手册）；`try_format`/`Region`/`Pool` 仍未做；2027-01-02 起 `string_try_from`/`String::try_from` 已落地（返回 `Option<String>`，`None`=溢出或 malloc 失败，不 panic），`box_try_new`/`Box::try_new` 已落地（返回 `Option<Box<T>>`，`None`=malloc 失败并析构已移入值，不 panic）；2027-01-02 起 `alloc_zeroed(size, align) -> *mut u8` 已作为 host 内建落地（零初始化；对齐规则/失败语义同 `alloc`：对齐须编译期字面量、2 的幂、<=16，OOM panic；目标 `Result<*mut u8, AllocError>` 尚未达到）；上表「当前实现」列的其他历史口径未在本轮全面回填；GAP-17/GAP-30 仍 OPEN。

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

- 应用/嵌入式/驱动/ISO/库只能使用 `requires` 满足的目标能力；目标 `has_os=false` 时 FS/网络/线程/TLS/宿主进程 API 不可用；`has_alloc=false` 时 `String`/`Vec`/`format`/`malloc` 不可用，除非显式注入 allocator（v1 注入形态：顶层 `#[no_mangle] extern "C" fn malloc/free`；G8-5b 编译期门）；`has_threads=false` 时线程/阻塞 API 不可用；无 MMU 目标不提供页表/用户态隔离，仅 Cap/域/审计/板级约束；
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
| 未注入分配器却有分配 / 目标无能力却用 std API | 【报错】 | 编译错误 `E-PLATFORM-*`（v1 注入形态 `malloc/free` 定义后放行分配；`#[global_allocator]` v1/`Region` v1 已落） | 无能力目标：`E-PLATFORM-STD-UNAVAILABLE`/`E-PLATFORM-NO-ALLOC`/`E-PLATFORM-NO-STDIO`（G8-5a/G8-5b/2027-01-01，✅ 已强制）；host `use std` 仍 `E-LIB-NOT-FOUND` | 🟡 GAP-20/GAP-17 |
| panic handler 返回（不发散） | 【报错】 | `E-PANIC-HANDLER-RET`（第 133 轮实际码名；12 章 §12.4.9 的 `E-ABI-PANIC-NO-RETURN` 为建议名，以 18 章码表为准） | 报错（MIR 验证器） | ✅ GAP-01 已关闭 |

### 6.2 "不隐藏"检查清单

| # | 检查 | 判定方法 | 当前 |
|---|---|---|---|
| 1 | 无隐藏分配 | `#[no_alloc]` 调用图闭包检查；`--emit-ir` 断言函数内无 `malloc` 调用 | ✅ 内建 `alloc/free` 已查；分配 API 能力门（G8-5b）；std 未覆盖 |
| 2 | `print`/`format_into` 不建中间 `String`；`format` 分配点可见 | IR/汇编断言调用点分配；`format` 外无分配调用 | ✅ `print_writes_formatted_output`、`format_into` 已测；🟡 OOM 缺陷 GAP-17 |
| 3 | 无隐藏线程/锁 | API 表只有 `thread::spawn` 建线程；内部锁写入契约且提供可判形态（`try_*`/结果） | ⬜ 无 API |
| 4 | 无隐藏阻塞 | 每个可能阻塞的 API 必须写"阻塞点 + 有无超时版本"；safe API 不得无超时阻塞 | ⬜ 无 API |
| 5 | OOM 可见 | null 分配器注入：默认 abort、`try_*` 返回 `Err` | 🔴 GAP-17 |
| 6 | 无隐藏格式化/平台调用 | `print`/`kprint` 只接受 `Format`；每个安全 API 列出其 syscall/BSP 集合 | ✅ 格式化内建（13 章 §13.3.7-c）；平台调用 ⬜ |

### 6.3 正例 / 反例（反例必须能失败）

| 规则 | 正例 | 反例（当前应失败/已失败） |
|---|---|---|
| std 默认不链 | core-only 程序编到 `x86_64-unknown-none` | `use std` 编到 none 目标 → `E-PLATFORM-STD-UNAVAILABLE`（✅ GL-08 G8-5a 已强制；`lanc/tests/platform.rs` 17 tests） |
| OOM 可见 | 注入 null 分配器后默认 API abort | 当前 `String::from` 返回空串（**反例未失败** = GAP-17） |
| freestanding 无 libc | 聚合搬运用整体 load/store；`String`/`Vec` 经 v1 注入 `malloc/free` 使用用户分配器 | freestanding 未注入 `String`/`Vec`/`format` 等分配 API → 编译期 `E-PLATFORM-NO-ALLOC`（✅ G8-5b；不再等到链接期）；注入后 `--emit-ir` 走用户 `define ptr @malloc` |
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


> **D508 省 token 归档（非规范，默认不读）**：原 §7–§11（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 原文见 [archive/token-slim-2027-01-01/24-平台契约与host std.md](../docs/l9.5/archive/token-slim-2027-01-01/24-平台契约与host std.md)。规范正文见上文；当前口径见 19 D505/D507/D508。
