//! 固定内存 `Region` bump 分配器（24 章 §4.2-g；GAP-17 独立基础）。

use crate::allocator::{dangling, AllocError, AllocResult};
use crate::layout::Layout;

/// `base + len + cursor` 的固定内存 Region（bump 分配、整体 `reset`、不返还 OS）。
///
/// 契约（24 章 §4.2-g）：
/// - 只按 `Layout.align` 对齐；空间不足 → `Err(AllocError::OutOfMemory)`，**不 overcommit、不部分提交**；
/// - 没有不可恢复分配版（只有 `try_alloc`）；不实现通用 `Allocator`/`GlobalAlloc`（无法单独释放或重分配）；
/// - `reset()` 整体回收（cursor 归零），不返还 OS；`reset` 后旧指针悬垂，调用方必须保证 reset 前无存活借用；
/// - `try_alloc` 不初始化内存（调用方负责写入）；零大小请求返回对齐非空悬挂指针且不消耗预算。
///
/// 典型用途：freestanding 下由 BSP 注入静态内存区域，分配失败可恢复；不依赖任何全局分配器。
#[derive(Debug)]
pub struct Region {
    base: *mut u8,
    len: usize,
    cursor: usize,
}

impl Region {
    /// 用一段由调用方保证的内存构造 Region（不拥有/不释放该内存）。
    ///
    /// # Safety
    /// - `base` 必须非空，且 `[base, base + len)` 在 Region 整个生命周期内可写、不与其它活引用别名；
    /// - 调用方负责保证该内存在 Region 存活期间不被释放/移动；
    /// - `base + len` 不得越过同一分配对象末尾（`len == 0` 允许，但 `base` 仍须非空）。
    pub unsafe fn from_raw_parts(base: *mut u8, len: usize) -> Region {
        assert!(!base.is_null(), "Region base must be non-null");
        Region {
            base,
            len,
            cursor: 0,
        }
    }

    /// 可失败分配：按 `layout.align()` 对齐、可写 `layout.size()` 字节；空间不足返回
    /// `Err(AllocError::OutOfMemory)`，且 cursor 不变（不部分提交）。
    ///
    /// 零大小布局不消耗预算，返回对齐非空悬挂指针。
    pub fn try_alloc(&mut self, layout: Layout) -> AllocResult<*mut u8> {
        if layout.size() == 0 {
            return Ok(dangling(layout.align()));
        }
        let base = self.base as usize;
        let align = layout.align();
        let start = base
            .checked_add(self.cursor)
            .ok_or(AllocError::OutOfMemory)?;
        let aligned = start
            .checked_add(align - 1)
            .map(|v| v & !(align - 1))
            .ok_or(AllocError::OutOfMemory)?;
        let offset = aligned.checked_sub(base).ok_or(AllocError::OutOfMemory)?;
        let end = offset
            .checked_add(layout.size())
            .ok_or(AllocError::OutOfMemory)?;
        if end > self.len {
            return Err(AllocError::OutOfMemory);
        }
        self.cursor = end;
        Ok(aligned as *mut u8)
    }

    /// 整体回收：cursor 归零（不返还 OS）；此后旧的已分配指针全部悬垂。
    pub fn reset(&mut self) {
        self.cursor = 0;
    }

    /// 区域总容量（字节）。
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.len
    }

    /// 已提交字节数（含块间对齐填充；失败请求不提交）。
    #[must_use]
    pub fn used(&self) -> usize {
        self.cursor
    }

    /// 剩余字节数（`capacity - used`）。
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.len - self.cursor
    }

    /// 容量是否为 0。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}
