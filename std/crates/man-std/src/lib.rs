//! `man-std`：Man host std 层的独立参考实现 / host runtime 基础（GL-08 / G8-0 分片 1）。
//!
//! 本切片只落 G8-0 的 allocator 宿主适配与 OOM 策略；`fs`/`process`/`env`/`io` 等 host API
//! 在后续切片（G8-1）。**尚未接入 `lanc`**：Man 源码不能 `use std`，也没有 `std`/`E-PLATFORM-*`
//! 诊断、`#[global_allocator]` 或 freestanding 分配器注入。
//!
//! 分层（C-24-1）：`man-std → man-alloc → man-core`，只允许向下依赖。依赖 Rust `std` 只用于
//! 宿主 OS 适配（本切片：`std::alloc::System`）；`man-core`/`man-alloc` 仍是 `no_std`、无 OS 依赖。

pub use man_alloc as alloc;
pub use man_alloc::{
    alloc_or_oom, alloc_zeroed_or_oom, oom, realloc_or_oom, AllocError, AllocResult, Allocator,
    Layout, LayoutError, OomPolicy, Region, DEFAULT_OOM_POLICY,
};
pub use man_core as core;
pub use man_core::text;
pub use man_core::Utf8Error;

pub mod sys;
