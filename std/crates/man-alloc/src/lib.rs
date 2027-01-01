//! `man-alloc`：Man `alloc` 层的独立参考实现（GL-08 / G8-0；24 章 §4.2、§5.3）。
//!
//! 范围（本切片）：`Layout`、`Allocator` 原语、`Region` bump 分配器、`AllocError`、
//! 显式可恢复 `try_*` 入口、默认不可恢复 OOM 策略、确定性失败注入器、owned UTF-8 `String`
//! 的 `from_utf8`/`push_char` 最小面（G8-1 文本）、`Pool<T, N>`/`Slot<T>` 固定池（GAP-17 运行时参考）。
//!
//! 边界：
//! - 本 crate 是 `no_std`（不依赖 OS/`std`），只依赖 `man-core` + Rust 内建 `alloc`（`String` 用；
//!   最终二进制需全局分配器，host 下由 Rust `std` 提供；freestanding 注入待 `#[global_allocator]`）；
//! - **不是** Man 编译器内建的 `String`/`Vec`/`Box`，也未接入 `lanc`；`#[global_allocator]`
//!   与 freestanding 分配器注入属编译器/链接契约，尚未实现；
//! - 默认不可恢复路径只允许 **panic（Man `panic=abort` 下即 abort）**，显式可恢复路径只允许
//!   `try_*` 返回 `Err(AllocError::OutOfMemory)`；不存在返回 null/空串/部分写的第三种路径。

#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

extern crate alloc;

mod allocator;
mod layout;
mod oom;
mod pool;
mod region;
mod string;

pub mod injection;

pub use allocator::{
    dangling, dealloc, try_alloc, try_alloc_zeroed, try_realloc, AllocError, AllocResult, Allocator,
};
pub use layout::{Layout, LayoutError};
pub use oom::{
    alloc_or_oom, alloc_zeroed_or_oom, oom, realloc_or_oom, OomPolicy, DEFAULT_OOM_POLICY,
};
pub use pool::{Pool, Slot};
pub use region::Region;
pub use string::String;
