//! 宿主系统分配器适配：把 Rust `std::alloc::System` 接入 `man_alloc::Allocator` 原语。
//!
//! 仅提供**可失败原语**（`Result<_, AllocError>`）；默认不可恢复包装在 `man_alloc::*_or_oom`
//! （策略写死 panic/abort）。这是 host 默认分配器的运行时适配（24 章 §4.2-d “host 默认由 std
//! 提供”），**不是** `#[global_allocator]` 的编译器/链接实现（尚未接入）。

use std::alloc::{GlobalAlloc as _, System};

use man_alloc::{dangling, AllocError, AllocResult, Allocator, Layout};

/// 宿主系统分配器（Windows/Linux 宿主；底层为进程堆 / 系统 malloc 系）。
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemAllocator;

impl SystemAllocator {
    /// 构造系统分配器（无状态）。
    #[must_use]
    pub const fn new() -> SystemAllocator {
        SystemAllocator
    }
}

impl Allocator for SystemAllocator {
    fn alloc(&mut self, layout: Layout) -> AllocResult<*mut u8> {
        if layout.size() == 0 {
            return Ok(dangling(layout.align()));
        }
        let rust_layout = std::alloc::Layout::from_size_align(layout.size(), layout.align())
            .map_err(|_| AllocError::OutOfMemory)?;
        // SAFETY: `rust_layout` 由已校验的 `Layout` 构造（size≠0、align 为 2 的幂）；
        // `System::alloc` 成功返回非空、按对齐可写 `size` 字节的块；null 映射为 Err（不交给安全代码）。
        let ptr = unsafe { System.alloc(rust_layout) };
        if ptr.is_null() {
            Err(AllocError::OutOfMemory)
        } else {
            Ok(ptr)
        }
    }

    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        if layout.size() == 0 {
            return;
        }
        let rust_layout = std::alloc::Layout::from_size_align(layout.size(), layout.align())
            .expect("Layout invariant: size/align validated at construction");
        // SAFETY: 调用方保证 `ptr` 来自同一 SystemAllocator 的 `alloc(layout)` 且未释放；
        // `rust_layout` 与分配时一致（`Layout.size` 已取整到 align，往返 `from_size_align` 不变）。
        unsafe { System.dealloc(ptr, rust_layout) };
    }
}
