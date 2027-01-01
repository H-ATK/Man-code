//! 分配布局（24 章 §4.2-a）：`Layout` 是分配的唯一定义。

use core::fmt;

/// 一次分配的布局：`size` 已向上取整到 `align`，`align` 是 2 的幂且 ≥ 1。
///
/// `size` 向上取整到 `align` 由 `Layout::from_size_align` 保证，因此“可写 `size` 字节”与
/// “分配到 `size` 字节”不会出现尾部对齐空洞；`size == 0` 也是合法布局（零大小分配不落堆）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    size: usize,
    align: usize,
}

/// `Layout::from_size_align` 的失败原因（非法输入不得静默截断/取整错）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutError {
    /// `align` 为 0 或不是 2 的幂。
    InvalidAlign,
    /// 向上取整到 `align` 后超出可表示上限（`isize::MAX`）或发生算术溢出。
    SizeOverflow,
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::InvalidAlign => f.write_str("layout alignment must be a power of two"),
            LayoutError::SizeOverflow => f.write_str("layout size overflow"),
        }
    }
}

impl Layout {
    /// 校验并构造布局：`align` 必须为 2 的幂且 ≥ 1；`size` 向上取整到 `align`。
    ///
    /// 非法对齐 → `Err(LayoutError::InvalidAlign)`；取整后超过 `isize::MAX` 或算术溢出 →
    /// `Err(LayoutError::SizeOverflow)`。`size == 0` 合法（零大小分配不分配真实内存）。
    pub fn from_size_align(size: usize, align: usize) -> Result<Layout, LayoutError> {
        if align == 0 || !align.is_power_of_two() {
            return Err(LayoutError::InvalidAlign);
        }
        let max = isize::MAX as usize;
        if size > max {
            return Err(LayoutError::SizeOverflow);
        }
        let rounded = size
            .checked_add(align - 1)
            .map(|v| v & !(align - 1))
            .ok_or(LayoutError::SizeOverflow)?;
        if rounded > max {
            return Err(LayoutError::SizeOverflow);
        }
        Ok(Layout {
            size: rounded,
            align,
        })
    }

    /// 已向上取整到 `align` 的字节数。
    #[inline]
    pub const fn size(&self) -> usize {
        self.size
    }

    /// 对齐（2 的幂，≥ 1）。
    #[inline]
    pub const fn align(&self) -> usize {
        self.align
    }
}
