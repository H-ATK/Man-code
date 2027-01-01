# GL-08 host std 并行基础：分片 2（G8-1 fs/process/env/io/Path/text 运行时参考）

> 日期：2027-01-01（D515 并行车道 std-host）｜状态：**G8-1 运行时参考已落；GL-08 未关闭**
> 写域：仅 `std/**`（新文件/自有工程）+ 本报告 + `open-issues` ISS-20270101-02 回填；
> **未改** `crates/**`、根 `Cargo.toml`/`Cargo.lock`、设计文档/状态/共享文件；未跑全量门/CI/探针/性能。

## 1. 范围与可独立边界

G8-1 交付（24 章 §4.3/§4.6；计划 `gl-08-platform-contract-plan.md` §G8-1）：`Path`/`OsStr`、`fs` 最小集、
`io::Error` 无堆错误、`process::args/exit`、`env::var/vars/set_var`、文本 `String::from_utf8/push_char`、
`print`/`kprint` 与 `io::stdout/stderr` 分工。**可独立部分** = 运行时层语义与 Windows/Linux 宿主参考实现
（独立 Cargo 工作区，自测）；**不可独立部分** = Man 源码可见 `std`/`use std`、内建 `String`/`Vec` 接线、
`PlatformSpec`/`E-PLATFORM-*`、`#[global_allocator]`/freestanding 注入（compiler core / 根工作区，见 §5）。
与分片 1 相比，本片把 `String` 的 `from_utf8`/`push_char` 与 `Path`/`Utf8Error` 也落成运行时可测契约。

## 2. 交付物（新增/修改，均在 `std/`）

```text
std/crates/man-core/src/lib.rs            自有零堆 Utf8Error（字节级字段 + OS 字符串哨兵；From<core::str::Utf8Error>）
std/crates/man-alloc/src/{lib,string}.rs   owned UTF-8 String（no_std+alloc：from_utf8/push_char/as_str/len/capacity…）
std/crates/man-std/src/{lib,io,path,fs,env,process,text}.rs
std/crates/man-std/tests/{support/mod,fs_contract,path_contract,env_roundtrip,process_env,text_string,string_alloc}.rs
std/crates/man-std/tests/layering.rs       更新：alloc 允许 Rust alloc crate（无 std/OS）；G8-1 模块存在/重导出
std/README.md                              状态/API 摘要/偏差/unsafe 账本/命令更新
```

要点：
- `path`：`Path::new`（空/NUL → `InvalidInput`）、`from_os_string`（不校验、不替换/不截断）、`to_str() -> Result<&str, Utf8Error>`；
  `OsStr`/`OsString` 重导出；Unix 保留字节级 UTF-8 错误，Windows 非 Unicode 代理给 `Utf8Error::os_string_not_unicode()` 哨兵。
- `io`：`Error { kind, code }` 无堆可比较；`ErrorKind` 稳定子集 + `Other`（保留原始 OS code）；`io::Write::write_all` 契约与
  内部 `write_all_loop`（短写循环、`Interrupted` 重试、`Ok(0)` → `WriteZero`、超量写 → `InvalidData`）。
- `fs`：`OpenMode::{Read,Write,Append,ReadWrite}`；`fs::read/write/open/remove/metadata/read_dir`；`File` RAII；
  `File::read` 实读、`File::write` 实写字节数、`File::write_all` 循环短写；`metadata` 用 `symlink_metadata`
  （`is_symlink` 真实、`is_dir` 对链接为 false）；`remove` 仅文件/符号链接；`read_dir` 迭代 `Result<DirEntry, Error>`。
- `process`：`args()`（`args_os`，owned `OsString`，不转 UTF-8）；`exit(u8) -> !`（不返回、不保证 Drop）。
- `env`：`var`/`vars` 显式 UTF-8（非 Unicode → `NotUnicode`）；空名/名含 `=`/NUL 或值含 NUL → `InvalidName`；
  `set_var` 文档写死“仅单线程启动期”约束（本 shim 不做线程同步保证）。
- `text`：core 原语重导出 + `String::from_utf8`（非法 → `Utf8Error`，不替换/截断；合法复用缓冲）+ `push_char`
  （`try_reserve` 先于写入；OOM → `Err(AllocError::OutOfMemory)`，原内容不变、不 panic）。
- `print`/`kprint` 与 `io::stdout`/`stderr` 分工写入 `io.rs`/README：前者是编译器平台门面（无中间 String、失败 abort/panic），
  后者是显式句柄（失败 `Err`，G8-2 实现）；内核只有 `kprint`/UART sink。`stdout`/`stderr` 本片未实现（G8-2）。

## 3. 已知偏差（诚实口径，非“已完成 host std”）

1. **owned 分配**：`process::args()` 用 Rust `args_os`（每项 owned `OsString`）、`env::var/vars` 返回 owned `String`；
   目标“借用启动块、不隐式分配”未达成（Rust host 适配限制；后续 Man 运行时改借用）。
2. **`String` 位置**：`String` 在 `man-alloc`（owned UTF-8 最小面），底层 Rust `alloc::String`；`no_std` + `alloc` crate，
   最终二进制需全局分配器（host 由 Rust `std` 提供；freestanding 注入待 `#[global_allocator]`）。**不是**内建 `String`
   的替换，未接入编译器；`Vec<u8>` 仍是 Rust host Vec 占位。
3. **`set_var`**：仅文档约束“单线程启动期”；无编译器/运行期并发检查（23 章线程模型/GL-04c 后置）。
4. **`metadata`/`remove`**：`metadata` 为 symlink_metadata 语义；`remove` 仅文件/符号链接（目录报错，不递归）。
5. **`ErrorKind`**：稳定子集 + `Other`；`IsADirectory`/`NotADirectory`/`DirectoryNotEmpty` 等未细分（落 `Other`，code 保留）。
6. **平台验证**：本机 Windows 实跑 42/42；Linux 仅做 `cargo check --target x86_64-unknown-linux-musl --all-targets`（编译通过），
   **未在 Linux 主机/CI 实跑**；不称 Windows/Linux 双宿主已验收。
7. **Man 端到端**：全部为独立 Rust 运行时层证据；`use std`/`lanc` 链接/Man 测试尚未接（compiler core，ISS-20270101-02）。

## 4. 验证（本次实跑；轻量）

```text
cargo fmt --manifest-path std/Cargo.toml --all -- --check                 → exit 0
cargo test --manifest-path std/Cargo.toml                                 → exit 0；42 tests passed / 0 failed
  man-alloc  alloc_contract 10 + region_contract 4                        = 14
  man-core   text_contract 3                                              =  3
  man-std    lib unit (io write_all) 3 + env_roundtrip 1 + fs_contract 3
             + layering 4 + oom_policy 6 + path_contract 1
             + process_env 4 + string_alloc 1 + text_string 2              = 25
  （`process_env` 内部 spawn 子进程重跑 `args_env_child` 的 1 条为子进程输出，不重复计入 42）
cargo clippy --manifest-path std/Cargo.toml --all-targets -- -D warnings   → exit 0
cargo check --manifest-path std/Cargo.toml --target x86_64-unknown-linux-musl --all-targets → exit 0（仅编译，未运行）
```

映射 G8-1 计划测试（运行时层；与分片 1 合计 42 tests）：

| 计划测试 | 证据（文件::测试） | 状态 |
|---|---|---|
| `fs_read_write_roundtrip` | `man-std/tests/fs_contract.rs::fs_read_write_roundtrip`（真实临时目录；Read/Write/Append/ReadWrite；read_dir/remove/metadata） | ✅ 本机 Windows 实跑 |
| `fs_invalid_path_is_err_not_ub` | `fs_contract.rs::fs_invalid_path_is_err_not_ub`（空路径/NUL/缺失/目录） | ✅ 本机 Windows 实跑 |
| `file_short_write_not_silent_success` | `fs_contract.rs::file_short_write_not_silent_success`（实写计数/只读 Err）+ `io::tests::write_all_{loops_on_short_writes_and_retries_interrupted,rejects_zero_progress,propagates_non_interrupted_errors}` | ✅ 本机 Windows 实跑 |
| `args_env_roundtrip` | `process_env.rs::args_env_roundtrip`（父子往返）+ `env_roundtrip.rs::env_var_vars_set_var_roundtrip` | ✅ 本机 Windows 实跑 |
| `unicode_boundary_get_none` / `from_utf8_invalid_is_err` | `man-core/tests/text_contract.rs` + `man-std/tests/text_string.rs::from_utf8_invalid_is_err` | ✅ |
| `string_push_char_alloc_error_defined` | `man-std/tests/string_alloc.rs::string_push_char_alloc_error_defined`（测试用可失败全局分配器；失败后内容不变、恢复可用） | ✅ 本机 Windows 实跑 |
| `Path::to_str` 非 Unicode | `path_contract.rs::path_to_str_is_explicit_for_non_unicode`（Windows 未配对 UTF-16 本机实跑；Unix 非 UTF-8 分支编译检查通过） | 🟡 Linux 分支未实跑 |
| `process::exit` | `process_env.rs::process_exit_passes_through_code` + `exit_child_entrypoint`（子进程 42 透传） | ✅ 本机 Windows 实跑 |
| 其余 G8-1 项（`thread`/`time`/`stdout`/`stderr`/`PlatformSpec`/FFI） | — | ⬜ 不在本片 / G8-2/G8-4/G8-5 |

## 5. 剩余 / 阻塞 / 需协调（不关闭 GL-08 / GAP-17 / GAP-20）

1. **compiler core 接入（b29 写域，待 Lead 排期；ISS-20270101-02）**：Man 可见 `std`/`use std`、内建
   `String`/`Vec` 的 `try_*`/`AllocError` 与 OOM 注入、`#[global_allocator]`/freestanding 注入、
   `PlatformSpec`/`E-PLATFORM-*` 进 `codes::ALL`、`lanc env --json` 的 `std` 路径。Lead 已记录：等 b29 GL-04b
   稳定后由 core writer 接 `std/` 进 `lanc`/根工作区；本线不抢写。
2. **根工作区/CI**：`std/` 仍为独立工作区（未改根 Cargo/CI）；接入方式待 Lead 定。
3. **G8-2**：`thread`（依赖 GL-04b/c）、`Instant`/`Duration`/`sleep`、`io::stdout`/`stderr` 未做；本片不提供半成品。
4. **Linux 实跑**：需 Linux 主机/CI 跑 `cargo test --manifest-path std/Cargo.toml`（musl 目标已编译通过；本机仅 Windows 实跑）。
5. **平台契约后续**：`PlatformSpec` 能力矩阵/E-PLATFORM 计划码可先做独立运行时层参考（下一可独立切片，待续）；
   GL-08/GAP-17/GAP-20 仍未关闭。
6. 不称 clean/1.0/已实现 host std；未跑全量门/完整 conformance/QEMU/CI；`tests` 计数/manifest 未改（由 Lead 统一）。
