//! G8-0 的 OOM 策略（24 章 §4.2-c、§5.3）：默认不可恢复路径**写死为 panic/abort**。
//!
//! 策略表（只有这两条，不允许并存第三/第四种）：
//! - 默认安全 API（未来 `Box::new`/`Vec::push`/`String::push_str` 等）→ 分配失败 panic；
//!   Man `panic=abort` 下即 abort；本模块的 `*_or_oom` 是该路径的运行时入口；
//! - 显式 `try_*`（`try_alloc`/`try_alloc_zeroed`/`try_realloc`）→ 返回
//!   `Err(AllocError::OutOfMemory)`，不 abort。
//!
//! 本模块不提供“返回 null / 返回空值 / 部分写”的路径，也不把策略做成运行时可配置开关。
//! Rust 宿主测试里 panic 默认可被测试框架捕获；接入 Man 后 `panic=abort` 把它变成有定义 abort，
//! 两者都是“有定义失败”，不改变本策略。

use crate::allocator::{AllocError, Allocator};
use crate::layout::Layout;

/// 默认不可恢复 OOM 策略的唯一取值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OomPolicy {
    /// 分配失败 → panic（Man `panic=abort` 下即 abort）。
    Panic,
}

/// 默认 OOM 策略常量（G8-0 写死一种；测试断言其取值）。
pub const DEFAULT_OOM_POLICY: OomPolicy = OomPolicy::Panic;

/// 默认不可恢复 OOM 出口：**永不返回**，不返回 null/空值。
#[cold]
#[inline(never)]
pub fn oom() -> ! {
    panic!("man-alloc: out of memory (default policy: panic/abort; use try_* to recover)");
}

/// 默认不可恢复分配：失败 → `oom()`（panic/abort）。
#[must_use]
pub fn alloc_or_oom<A: Allocator + ?Sized>(allocator: &mut A, layout: Layout) -> *mut u8 {
    match allocator.alloc(layout) {
        Ok(ptr) => ptr,
        Err(AllocError::OutOfMemory) => oom(),
    }
}

/// 默认不可恢复全零分配：失败 → `oom()`（panic/abort）。
#[must_use]
pub fn alloc_zeroed_or_oom<A: Allocator + ?Sized>(allocator: &mut A, layout: Layout) -> *mut u8 {
    match allocator.alloc_zeroed(layout) {
        Ok(ptr) => ptr,
        Err(AllocError::OutOfMemory) => oom(),
    }
}

/// 默认不可恢复重分配：失败 → `oom()`（panic/abort）；绝不返回 null。
///
/// # Safety
/// `ptr`/`old` 必须满足 `Allocator::realloc` 的前置条件。
#[must_use]
pub unsafe fn realloc_or_oom<A: Allocator + ?Sized>(
    allocator: &mut A,
    ptr: *mut u8,
    old: Layout,
    new: Layout,
) -> *mut u8 {
    // SAFETY: 由调用方保证 `ptr`/`old` 的前置条件，原样转发给分配器。
    match unsafe { allocator.realloc(ptr, old, new) } {
        Ok(ptr) => ptr,
        Err(AllocError::OutOfMemory) => oom(),
    }
}
