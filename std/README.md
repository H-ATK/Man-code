# `std/` — Man host std 独立运行时基础（GL-08 并行车道）

> 状态：**G8-0 分片 1 + G8-1 分片 2 + G8-5 前置分片 3 + G8-0 Pool 分片 4 运行时参考已落**（新文件、独立 Cargo 工作区；55 tests）；
> **不是**已实现 host std，**未接入 `lanc`**，Man 源码当前**不能** `use std`；
> GL-08 / GAP-17 / GAP-20 **不因此关闭**。
> 验证口径：本机 Windows 实跑 55/55；Linux 仅 `cargo check --target x86_64-unknown-linux-musl --all-targets`
> 编译检查通过，**未在 Linux 主机/CI 实跑**（不称双宿主验收）。
> 规范：`设计文档/24-平台契约与host std.md` §4.1/§4.2/§4.3/§4.6/§5.3；计划：`docs/l9.5/gl-08-platform-contract-plan.md`。
> 实施记录：`docs/l9.5/gl-08-host-std-slice{1,2,3,4}-2027-01-01.md`；Design §4.7/§5.2 对应 `man-platform`。

## 1. 这是什么 / 不是什么

**是**：可独立离线构建、独立测试的 Rust **运行时参考实现**，把 24 章 G8-0/G8-1 的运行时不变量先落成代码：

- G8-0：`Layout`（size 取整到 align、非法对齐/溢出报错）、`Allocator` 原语（全部可失败）、
  `Region` 固定内存 bump 分配器、`AllocError`、显式 `try_*`、写死的默认 OOM 策略、确定性失败注入器。
- G8-1：`Path`/`OsStr`（显式 UTF-8 转换、非 Unicode 不替换/不截断）、无堆 `io::Error{kind,code}`、
  `fs::read/write/open/remove/metadata/read_dir`、`File::read/write/write_all`（RAII）、
  `process::args/exit`、`env::var/vars/set_var`、`core` 文本原语与 `String::from_utf8`/`push_char`。
- G8-5 前置（`man-platform`）：`PlatformSpec` 能力投影、§5.2 能力矩阵、`E-PLATFORM-*` 9 个计划码字符串、
  能力门（`allows`/`require_allocation`）、来源规则（源码不得声明/覆盖；target 只能更窄）。
- G8-0 余项（`Pool<T,N>`/`Slot<T>`）：N 槽 + 空闲表、全满/零容量 → `None`（不 panic）、`Slot` Drop 归还、
  操作零堆分配、不实现通用 `Allocator`/`GlobalAlloc`；零 `unsafe`。

**不是**：
- 不是 Man 编译器可见的 `core`/`alloc`/`std` 模块；`use std`、`std::fs`、`lanc env --json` 的
  `std` 路径、`PlatformSpec` 进 TargetSpec/`E-PLATFORM-*` 进 `codes::ALL` 与编译期拒绝、
  `#[global_allocator]`、freestanding 分配器注入均未实现（PlatformSpec 仅有独立运行时参考）；
- 不是 `String`/`Vec`/`Box` 的编译器内建实现（`text::String` 是 alloc 层独立的 owned UTF-8 参照；
  `Vec<u8>` 仍是 Rust host Vec 占位；内建 `String`/`Vec`/`alloc` 仍直连 `malloc`+`l.panic`）；
- 不是 GL-08/Gate-L 的关闭证据；本工作区未改根 `Cargo.toml`/`Cargo.lock`，也未被根工作区/CI 纳入；
- 未做 G8-2（`thread`/`Instant`/`sleep`/`io::stdout`/`stderr`）、G8-5 编译器侧（`TargetSpec`/`codes::ALL`/诊断发射）、
  G8-4 FFI/ABI。

## 2. 分层与依赖方向（C-24-1）

```text
man-std（host：Rust std 仅用于 OS 适配；模块 env/fs/io/path/process/platform/sys/text）
   └─ man-alloc（no_std：Layout / Allocator / Region / AllocError / OOM / 注入 / String）
        └─ man-core（no_std + forbid(unsafe_code)：Unicode 文本原语；无 OS/无 I/O/无分配）
   └─ man-platform（no_std + forbid(unsafe_code)、零依赖：PlatformSpec/E-PLATFORM 计划码/能力门；目标能力层）
```

- 四个 crate 无 crates.io 外部依赖（离线可构建）；`man-core`/`man-alloc`/`man-platform` 带
  `#![cfg_attr(not(test), no_std)]`；`man-alloc` 额外使用 Rust 内建 `alloc` crate 实现 `String`
  （不依赖 OS/Rust `std`，但最终二进制需要全局分配器：host 由 Rust `std` 提供；freestanding 注入待实现）。
- `man-std` 依赖方向只向下（core/alloc/platform）；`tests/layering.rs` 自检依赖方向、`no_std`、模块存在与重导出。

## 3. OOM 策略（写死；24 章 §4.2-c/§5.3）

| 路径 | 契约 | 本工作区落点 |
|---|---|---|
| 默认不可恢复（未来 `Box::new`/`Vec::push`/`String::push_str` 等） | 分配失败 → **panic**；Man `panic=abort` 下即 abort；绝不返回 null/空串/部分写 | `man_alloc::{alloc_or_oom, alloc_zeroed_or_oom, realloc_or_oom}`；`DEFAULT_OOM_POLICY = OomPolicy::Panic`；`oom()` 永不返回 |
| 显式可恢复 `try_*` | 返回 `Err(AllocError::OutOfMemory)`，不 abort | `man_alloc::{try_alloc, try_alloc_zeroed, try_realloc}`；`String::push_char` 也是 `Result<(), AllocError>`（失败不改原内容） |
| 编译期禁止（`#[no_alloc]`） | 调用链内出现分配 = 编译错误 | 属编译器；本工作区不涉及（既有 `no_alloc` 测试未动） |

策略不是运行时可配置项；`Region::try_alloc` 只有可失败版。Rust 宿主测试中 panic 可被测试框架捕获；
接进 Man 后 `panic=abort` 把它变成有定义 abort——两者都是“有定义失败”，不改变策略。

## 4. 已完成 / 未完成（按计划测试名映射；均为**运行时层**证据，非 Man 端到端验收）

| 计划测试 / 交付 | 状态 | 本工作区证据 |
|---|---|---|
| `core`/`alloc`/`std` 分层与向下依赖 | 🟡 独立 Rust 工作区已落（未接编译器/根工作区） | `tests/layering.rs` |
| `alloc_failure_is_defined` | ✅ 运行时层 | `man-std/tests/oom_policy.rs`；`man-alloc/tests/alloc_contract.rs` 默认路径 panic 负例 |
| `try_alloc_returns_err_not_null` | ✅ 运行时层 | `man-alloc/tests/alloc_contract.rs`、`man-std/tests/oom_policy.rs` |
| `freestanding_region_try_alloc_budget` | ✅ 运行时层（栈上 Region、no_std、无全局分配器） | `man-alloc/tests/region_contract.rs` |
| `freestanding_without_alloc_rejects_allocation` | ⬜ 编译期 | 需 `lanc --freestanding` + 分配点/注入检查（compiler core） |
| `no_alloc_still_enforced` | ⬜ 既有编译器测试；未动/未跑 | 最终验证阶段回归 |
| `fs_read_write_roundtrip` | ✅ 运行时层（真实临时目录） | `man-std/tests/fs_contract.rs` |
| `fs_invalid_path_is_err_not_ub` | ✅ 运行时层 | `man-std/tests/fs_contract.rs`（空路径/NUL/不存在/目录） |
| `file_short_write_not_silent_success` | ✅ 运行时层 | `man-std/tests/fs_contract.rs`（实写计数/只读 Err）+ `man_std::io` 单测（短写循环、零进展 `WriteZero`） |
| `args_env_roundtrip` | ✅ 运行时层（父子进程 + 进程内） | `man-std/tests/process_env.rs`、`man-std/tests/env_roundtrip.rs` |
| `unicode_boundary_get_none` | ✅ core 层 | `man-core/tests/text_contract.rs` |
| `from_utf8_invalid_is_err` | ✅ core 层 + `String` 层 | `man-core/tests/text_contract.rs`、`man-std/tests/text_string.rs` |
| `string_push_char_alloc_error_defined` | ✅ 运行时层（测试用可失败全局分配器注入） | `man-std/tests/string_alloc.rs` |
| `Path::to_str` 非 Unicode 显式失败 | ✅ 运行时层 | `man-std/tests/path_contract.rs` |
| `process::exit` 退出码透传 | ✅ 运行时层（子进程实测 42） | `man-std/tests/process_env.rs` |
| `String`/`Vec`/`Box` 的 `try_*`/`AllocError` 接入编译器内建 | ⬜ 未做 | 属 compiler core（b29 写域） |
| `#[global_allocator]` / freestanding 分配器注入 | ⬜ 未做 | 编译器/链接契约；本工作区只提供原语/Region |
| `Pool<T,N>`/`Slot<T>` 固定池（GAP-17） | ✅ 运行时参考（零 unsafe；容量/空闲表/`None`/Drop 归还/零堆分配） | `man-alloc/tests/pool_contract.rs`、`pool_no_alloc.rs` |
| Man 可见 `Pool<T,N>`/`Slot<T>`/`Cap<Region>`/ISR 语义 | ⬜ 未做 | 依赖 GL-04b/RAII、GAP-07、23 章；属 compiler 层 |
| `thread`/`time`/`io::stdout`/`stderr`（G8-2） | ⬜ 未做 | 本切片不包含 |
| `platform_spec_from_target`（G8-5 前置） | 🟡 运行时参考（profile→能力投影；非真实 triple 解析） | `man-platform/tests/platform_contract.rs` |
| `platform_spec_cannot_be_overridden`（G8-5 前置） | 🟡 运行时参考（源码声明恒 `SpecConflict`；target 只能更窄） | 同上 |
| `none_target_use_std_rejected` / `none_target_fs_rejected`（G8-5 前置） | 🟡 运行时参考（能力门/计划码；**非编译期拒绝**） | 同上 |
| 能力矩阵 / 注入后 alloc / 9 个计划码 | 🟡 运行时参考 | `platform_capability_matrix_matches_24_5_2`、`freestanding_alloc_requires_injection`、`platform_error_codes_are_planned` |
| `PlatformSpec` 进 TargetSpec / `E-PLATFORM-*` 进 `codes::ALL` / 编译期拒绝 | ⬜ 未做 | 属 compiler/target 层（G8-5 后续） |
| Man 源码端到端 / `use std` | ⬜ 未做 | 需 compiler core 接入（`open-issues` ISS-20270101-02） |

## 5. G8-1 API 摘要与已知偏差（诚实口径）

- `path`：`Path::new(&str) -> Result<Path, Error>`（空/NUL → `InvalidInput`）、`Path::from_os_string`、
  `as_os_str`、`to_str() -> Result<&str, Utf8Error>`；`OsStr`/`OsString` 重导出（平台原生、不透明）。
  `Utf8Error` 为自有零堆类型；Unix 非 UTF-8 字节给字节级 `valid_up_to`/`error_len`，Windows 未配对
  UTF-16 代理无字节偏移，用 `Utf8Error::os_string_not_unicode()` 哨兵；不替换/不截断。
- `io`：`Error { kind, code }`（零堆、可比较；OS 错误保留原始 `raw_os_error`，自行校验 code=0）；
  `ErrorKind` 为稳定子集，未列出的 OS 错误归 `Other` 并保留 code；`Write::write_all` 契约 +
  `File::write_all` 循环。`stdout`/`stderr` 属 G8-2；`print`/`kprint` 是编译器平台门面（不建中间
  `String`、失败 abort/panic），内核只有 `kprint`/UART sink（24 章 R-24.3-e）。
- `fs`：`OpenMode::{Read, Write, Append, ReadWrite}`（语义见源码文档）；`File` RAII（Drop 关闭）；
  `File::write` 返回实写字节数、`write_all` 处理短写/`Interrupted`/零进展；`metadata` 用
  `symlink_metadata`（`is_symlink` 反映链接本身）；`remove` 只删文件/符号链接；`read_dir` 迭代
  `Result<DirEntry, Error>`；`fs::read` 返回 Rust `Vec<u8>` 占位。
- `process`：`args()` 逐项 owned `OsString`（Rust `std::env::args_os`；目标形态“借用启动块不分配”
  未达成，不转 UTF-8、不丢非 Unicode）；`exit(u8) -> !` 不返回、不保证析构。
- `env`：`var`/`vars` 返回 owned `String`（目标形态借用启动块未达成）；非 Unicode → `NotUnicode`；
  名空/含 `=`/NUL 或值含 NUL → `InvalidName`；`set_var` 是进程全局副作用，**只允许单线程启动期**
  调用（本 shim 不做线程同步保证；测试只在独立测试进程/单测试二进制内修改 env）。
- `text`：`String::from_utf8(Vec<u8>) -> Result<String, Utf8Error>`（校验后复用缓冲区）；
  `push_char(c) -> Result<(), AllocError>`（`try_reserve` 先于写入；失败内容不变、不 panic）。
- `platform`（`man-platform` 重导出）：`PlatformSpec::{HOST, FREESTANDING, UEFI, WASM32, THUMB_V8M}`、
  `Profile::{HostX64, Freestanding, Uefi, Wasm32, ThumbV8m}`、`Capability`、`PlatformError`（9 个计划码
  `code()`；**未进编译器 `codes::ALL`**）、`with_alloc_injected`、`allows`、`require_allocation`、
  `apply_target_narrowing`、`reject_source_override`。`Profile` 是 §5.2 能力族的运行时参考，不是 `--target`
  语法；真实目标解析/诊断发射/包依赖检查均未实现；UEFI 的 fs/stdio 等按 §5.2 目标列取真，不代表已实现。
- `Pool<T, N>`/`Slot<'a, T>`（`man-alloc`，`man-std` 重导出）：固定容量 N + 空闲表；`alloc(&self, value) -> Option<Slot<'_, T>>`
  池满/零容量返回 `None`，**失败时传入值随调用丢弃**（按值所有权语义）；`Slot` RAII Drop 归还槽位；
  `Deref`/`DerefMut`；无堆分配；`Pool` 为 `!Sync`（`Cell` 空闲表，单线程/ISR 预分配）。偏差：`Slot` 直接拥有值
  （不做池内 `MaybeUninit` 内联存储/未初始化槽 API）；`Cap<Region>`/ISR 约束/Man 可见 Pool 未做（GL-04b/GAP-07）。

## 6. `unsafe` 账本（R-24.8-e）

| 位置 | unsafe 操作 | 前置/后置条件与测试 |
|---|---|---|
| `man-core` | 无 | `#![forbid(unsafe_code)]` |
| `man-platform` | 无 | `#![forbid(unsafe_code)]`；纯数据/能力门；`platform_contract.rs` |
| `man-alloc`（库） | `alloc_zeroed` 清零、`realloc` 拷贝/释放、`try_*`/`dealloc` 转发、`Region::from_raw_parts`/`try_alloc`、`FailureInjector::dealloc` | 同分片 1：`SAFETY:` 说明 + `deny(unsafe_op_in_unsafe_fn)`；`alloc_contract.rs`/`region_contract.rs` |
| `man-alloc::pool`（库） | 无（`Pool`/`Slot` 纯安全 Rust：`Cell` 空闲表 + `Drop` 归还；`#![deny(unsafe_op_in_unsafe_fn)]` 下无新增 unsafe） | `pool_contract.rs`、`pool_no_alloc.rs` |
| `man-alloc::string`（库） | 无（Rust `alloc::String::try_reserve`/`push_str` 安全 API） | `from_utf8_invalid_is_err`、`string_push_char_*` |
| `man-std`（库） | `sys::SystemAllocator::alloc`/`dealloc` 调用 Rust `std::alloc::System` | 构造自校验 Layout、同分配器/同布局/未释放；`oom_policy.rs` |
| `man-std` G8-1 库（`env/fs/io/path/process/text`） | 无裸 `unsafe`；仅安全 std/平台扩展（`OsStrExt::as_bytes`/`encode_wide`） | 入口校验空路径/NUL、短写循环、非 Unicode 显式错误；`fs_contract.rs`、`path_contract.rs`、`process_env.rs` |
| `man-std/tests/string_alloc.rs` | **仅测试二进制**的可切换失败全局分配器（`unsafe impl GlobalAlloc` 转发 `System`） | 注入窗口仅覆盖 `String::push_char` 的 `try_reserve` 失败路径；单测试、独立进程 |
| `man-alloc/tests/pool_no_alloc.rs` | **仅测试二进制**的计数全局分配器（`unsafe impl GlobalAlloc` 转发 `System`） | 测量窗口内 Pool alloc/Drop/None 路径堆分配数 = 0；单测试、独立进程 |

## 7. 本地命令（轻量；不跑根全量门/CI）

```powershell
cargo fmt --manifest-path std/Cargo.toml --all -- --check
cargo test --manifest-path std/Cargo.toml            # 55 tests（G8-0 31 + G8-1 16 + G8-5 前置 8；child 进程重跑不计入）
cargo clippy --manifest-path std/Cargo.toml --all-targets -- -D warnings
cargo check --manifest-path std/Cargo.toml --target x86_64-unknown-linux-musl --all-targets   # Linux 仅编译检查
```

## 8. 接入待办（需 compiler core / 根 Cargo；已报 Lead）

见 `docs/l9.5/open-issues-2027-01-01.md` ISS-20270101-02：`std/` 尚未进根工作区/CI；Man 可见
`std` 模块、`PlatformSpec` 进 TargetSpec/`E-PLATFORM-*` 进 `codes::ALL` 与编译期拒绝、`try_*`/`AllocError` 接入内建 helper、
`#[global_allocator]`/freestanding 注入都需 compiler core（b29 写域）或 Lead 排期。本工作区不改
`crates/**`、根 `Cargo.toml`/`Cargo.lock`。

本线独立运行时切片（G8-0/G8-1/G8-5 前置，55 tests）已告一段落：无更多不依赖 compiler 的独立运行时项，
等 ISS-20270101-02 接入（b29 GL-04b 稳定后 core writer）；G8-2 thread/time/stdio、G8-4 FFI/ABI 待依赖/compiler 支持。
