//! 分配器原语与显式可恢复 `try_*` 入口（24 章 §4.2-b、§4.2-c）。
//!
//! 原语全部可失败。失败只以 `Err(AllocError::OutOfMemory)` 表示，**不返回 null 给安全代码**。
//! 默认不可恢复包装（`*_or_oom`，见 `oom` 模块）把失败转成 panic/abort；`try_*` 不 abort。

use core::fmt;
use core::ptr;

use crate::layout::Layout;

/// 分配失败（无堆、可比较；24 章 §5.3 的 `Err(OutOfMemory)`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocError {
    /// 分配器无法满足该布局的请求（空间/资源不足）。
    OutOfMemory,
}

impl fmt::Display for AllocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AllocError::OutOfMemory => f.write_str("out of memory"),
        }
    }
}

/// 可失败分配结果。
pub type AllocResult<T> = Result<T, AllocError>;

/// 零大小分配返回的对齐非空悬挂指针（不指向可解引用内存，不落堆）。
///
/// 对齐必须为 2 的幂；`align` 作为地址值天然按 `align` 对齐且非空。
#[inline]
pub fn dangling(align: usize) -> *mut u8 {
    debug_assert!(align.is_power_of_two() && align >= 1);
    align as *mut u8
}

/// 通用逐块分配器原语（24 章 §4.2-b）。
///
/// 实现与调用契约：
/// - `alloc`/`alloc_zeroed`：成功按 `layout.align()` 对齐、可写 `layout.size()` 字节；
///   `alloc_zeroed` 成功 = 全零；失败返回 `Err(AllocError::OutOfMemory)`，不得返回 null。
/// - 零大小布局（`layout.size() == 0`）：`alloc`/`alloc_zeroed` 返回对齐非空悬挂指针且**不分配**；
///   `dealloc` 接受同 `layout` 且为空操作。本 trait 的默认方法已按此处理；自研实现也须遵守。
/// - `dealloc`：`ptr` 必须来自同一分配器的成功分配、`layout` 相同且未释放；不满足 = 调用方 UB。
/// - `realloc`：成功返回按 `new.align()` 对齐、内容保留 `min(old.size(), new.size())` 的新块并释放旧块；
///   失败时**旧块保持有效且内容不变**。默认实现通过 `alloc` + 拷贝 + `dealloc` 满足该规则。
pub trait Allocator {
    /// 分配一块按 `layout` 对齐的内存；失败返回 `Err(AllocError::OutOfMemory)`。
    fn alloc(&mut self, layout: Layout) -> AllocResult<*mut u8>;

    /// 分配并按 `layout.size()` 全零初始化；失败语义同 `alloc`。
    fn alloc_zeroed(&mut self, layout: Layout) -> AllocResult<*mut u8> {
        let ptr = self.alloc(layout)?;
        if layout.size() != 0 {
            // SAFETY: `alloc` 成功返回可写 `layout.size()` 字节的块；`ptr` 非空且有效。
            unsafe { ptr::write_bytes(ptr, 0, layout.size()) };
        }
        Ok(ptr)
    }

    /// 释放此前由同一分配器按 `layout` 分配、且尚未释放的块。
    ///
    /// # Safety
    /// `ptr`/`layout` 必须满足 trait 契约（同分配器、同布局、未释放）；零大小布局为空操作。
    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout);

    /// 把旧块调整为新布局；失败时旧块保持有效且内容不变。
    ///
    /// # Safety
    /// `ptr`/`old` 必须满足 trait 的 `dealloc` 前置条件（同一分配器、同一布局、未释放）。
    unsafe fn realloc(&mut self, ptr: *mut u8, old: Layout, new: Layout) -> AllocResult<*mut u8> {
        if new.size() == 0 {
            // SAFETY: 调用方保证 `ptr`/`old` 有效；零大小 `dealloc` 契约为空操作。
            unsafe { self.dealloc(ptr, old) };
            return Ok(dangling(new.align()));
        }
        let new_ptr = self.alloc(new)?;
        let copy_len = core::cmp::min(old.size(), new.size());
        if copy_len != 0 {
            // SAFETY: 旧块有效可读 `old.size()`；新块有效可写 `new.size()`；两块互不重叠
            // （新块由 `alloc` 新分配且旧块尚未释放）。
            unsafe { ptr::copy_nonoverlapping(ptr, new_ptr, copy_len) };
        }
        if old.size() != 0 {
            // SAFETY: 旧块仍有效且未释放；按原布局释放。
            unsafe { self.dealloc(ptr, old) };
        }
        Ok(new_ptr)
    }
}

/// 显式可恢复分配（用户面 `try_*` 的运行时原语；失败返回 `Err(OutOfMemory)`，不 abort）。
#[inline]
pub fn try_alloc<A: Allocator + ?Sized>(allocator: &mut A, layout: Layout) -> AllocResult<*mut u8> {
    allocator.alloc(layout)
}

/// 显式可恢复全零分配；失败返回 `Err(OutOfMemory)`，不 abort。
#[inline]
pub fn try_alloc_zeroed<A: Allocator + ?Sized>(
    allocator: &mut A,
    layout: Layout,
) -> AllocResult<*mut u8> {
    allocator.alloc_zeroed(layout)
}

/// 显式可恢复重分配；失败时旧块保持有效且内容不变。
///
/// # Safety
/// `ptr`/`old` 必须满足 `Allocator::realloc` 的前置条件。
#[inline]
pub unsafe fn try_realloc<A: Allocator + ?Sized>(
    allocator: &mut A,
    ptr: *mut u8,
    old: Layout,
    new: Layout,
) -> AllocResult<*mut u8> {
    // SAFETY: 由调用方保证 `ptr`/`old` 的前置条件，原样转发给分配器。
    unsafe { allocator.realloc(ptr, old, new) }
}

/// 释放一个块（不可失败）。
///
/// # Safety
/// `ptr`/`layout` 必须满足 `Allocator::dealloc` 的前置条件。
#[inline]
pub unsafe fn dealloc<A: Allocator + ?Sized>(allocator: &mut A, ptr: *mut u8, layout: Layout) {
    // SAFETY: 由调用方保证 `ptr`/`layout` 的前置条件，原样转发给分配器。
    unsafe { allocator.dealloc(ptr, layout) };
}
