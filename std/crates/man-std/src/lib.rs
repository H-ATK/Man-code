//! `man-std`：Man host std 层的独立参考实现 / host runtime 基础（GL-08 / G8-0 + G8-1 分片 2）。
//!
//! 范围：
//! - 分片 1（G8-0）：allocator 宿主适配（`sys::SystemAllocator`）与 OOM 策略；
//! - 分片 2（G8-1）：`path`（`Path`/`OsStr`）、`io`（无堆 `Error`/`Write`）、`fs`（最小文件/目录、
//!   `File` RAII）、`process`（`args`/`exit`）、`env`（`var`/`vars`/`set_var`）、`text`（core 原语 +
//!   `String::from_utf8`/`push_char`）。
//! - 分片 3（G8-5 前置）：`platform` 重导出 `man-platform` 的 `PlatformSpec` 能力矩阵 /
//!   `E-PLATFORM-*` 计划码 / 能力门（纯运行时参考；**未接入编译器 `codes::ALL`/目标解析**）。
//!
//! 边界：**尚未接入 `lanc`**——Man 源码不能 `use std`，也没有 `std`/`E-PLATFORM-*` 诊断、
//! `#[global_allocator]` 或 freestanding 分配器注入；`thread`/`time`/`io::stdout`/`stderr` 属 G8-2，
//! 本切片未做。分层（C-24-1）：`man-std → man-alloc → man-core`，只允许向下依赖。依赖 Rust `std`
//! 只用于宿主 OS 适配；`man-core`/`man-alloc` 仍是 `no_std`、无 OS 依赖。

#![warn(missing_docs)]

pub use man_alloc as alloc;
pub use man_alloc::{
    alloc_or_oom, alloc_zeroed_or_oom, oom, realloc_or_oom, AllocError, AllocResult, Allocator,
    Layout, LayoutError, OomPolicy, Pool, Region, Slot, DEFAULT_OOM_POLICY,
};
pub use man_core as core;
pub use man_core::Utf8Error;
pub use man_platform as platform;

pub mod env;
pub mod fs;
pub mod io;
pub mod path;
pub mod process;
pub mod sys;
pub mod text;
