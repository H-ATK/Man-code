//! 确定性 OOM 失败注入器（G8-0 / T-24-HS-03 的运行时基础）。
//!
//! 用于在不真实耗尽内存的前提下验证：
//! - `try_*` 返回 `Err(AllocError::OutOfMemory)` 而不是 null；
//! - 默认路径 panic/abort（有定义失败）；
//! - `realloc` 失败时旧块保持有效且内容不变（默认 `realloc` 经注入后的 `alloc`/`dealloc`）。
//!
//! 它不是生产分配器，也不改变默认 OOM 策略；只包装任意 `Allocator`，按成功计数放行/失败。

use crate::allocator::{dangling, AllocError, AllocResult, Allocator};
use crate::layout::Layout;

/// 包装任意 `Allocator`：前 `successes_before_failure` 次非零分配成功，之后一律失败。
///
/// 零大小请求不计数、不触碰内层分配器（按契约直接返回对齐悬挂指针）。
#[derive(Debug)]
pub struct FailureInjector<A> {
    inner: A,
    successes_left: usize,
    alloc_attempts: usize,
}

impl<A> FailureInjector<A> {
    /// 构造注入器；`successes_before_failure = 0` 表示下一次非零分配即失败。
    pub fn new(inner: A, successes_before_failure: usize) -> Self {
        FailureInjector {
            inner,
            successes_left: successes_before_failure,
            alloc_attempts: 0,
        }
    }

    /// 已观察到的非零分配尝试次数（含被注入失败的尝试）。
    #[must_use]
    pub fn alloc_attempts(&self) -> usize {
        self.alloc_attempts
    }

    /// 仍会放行的成功次数。
    #[must_use]
    pub fn successes_left(&self) -> usize {
        self.successes_left
    }

    /// 取回内层分配器（注入器自身不额外持有资源）。
    pub fn into_inner(self) -> A {
        self.inner
    }
}

impl<A: Allocator> Allocator for FailureInjector<A> {
    fn alloc(&mut self, layout: Layout) -> AllocResult<*mut u8> {
        if layout.size() == 0 {
            return Ok(dangling(layout.align()));
        }
        self.alloc_attempts += 1;
        if self.successes_left == 0 {
            return Err(AllocError::OutOfMemory);
        }
        let ptr = self.inner.alloc(layout)?;
        self.successes_left -= 1;
        Ok(ptr)
    }

    unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        if layout.size() == 0 {
            return;
        }
        // SAFETY: 由调用方保证 `ptr`/`layout` 满足内层分配器的释放前置条件。
        unsafe { self.inner.dealloc(ptr, layout) };
    }
}
