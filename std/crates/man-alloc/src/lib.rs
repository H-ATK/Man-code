//! `man-alloc`：Man `alloc` 层的独立参考实现（GL-08 / G8-0；24 章 §4.2、§5.3）。
//!
//! 范围（本切片）：`Layout`、`Allocator` 原语、`Region` bump 分配器、`AllocError`、
//! 显式可恢复 `try_*` 入口、默认不可恢复 OOM 策略、确定性失败注入器。
//!
//! 边界：
//! - 本 crate 是 `no_std`（不依赖 OS/`std`），只依赖 `man-core`；
//! - **不是** Man 编译器内建的 `String`/`Vec`/`Box`，也未接入 `lanc`；`#[global_allocator]`
//!   与 freestanding 分配器注入属编译器/链接契约，尚未实现；
//! - 默认不可恢复路径只允许 **panic（Man `panic=abort` 下即 abort）**，显式可恢复路径只允许
//!   `try_*` 返回 `Err(AllocError::OutOfMemory)`；不存在返回 null/空串/部分写的第三种路径。

#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

mod allocator;
mod layout;
mod oom;
mod region;

pub mod injection;

pub use allocator::{
    dangling, dealloc, try_alloc, try_alloc_zeroed, try_realloc, AllocError, AllocResult, Allocator,
};
pub use layout::{Layout, LayoutError};
pub use oom::{
    alloc_or_oom, alloc_zeroed_or_oom, oom, realloc_or_oom, OomPolicy, DEFAULT_OOM_POLICY,
};
pub use region::Region;
