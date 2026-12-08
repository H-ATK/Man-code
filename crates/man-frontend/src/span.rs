//! 源码位置：一律用 **UTF-8 字节偏移**。
//!
//! 为什么用字节偏移而不是 (行, 列)：
//! - 词法器是顺序扫描的，字节偏移最便宜；
//! - (行, 列) 是渲染时才需要的信息，由 [`crate::source::SourceFile`] 换算；
//! - LSP 要的是 UTF-16 code unit，那是 `man-lsp` 的职责，不能混进编译器核心。

use std::fmt;

/// 源码中的半开区间 `[start, end)`，单位为字节偏移。
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        debug_assert!(start <= end, "Span::new: start 不能大于 end");
        Self {
            start: start as u32,
            end: end as u32,
        }
    }

    pub fn len(self) -> u32 {
        self.end.saturating_sub(self.start)
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// 合并两个区间，覆盖两者的最小跨度（用于「从 A 开头到 B 结尾」）。
    pub fn merge(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn len_is_half_open() {
        let s = Span::new(3, 7);
        assert_eq!(s.len(), 4);
        assert!(!s.is_empty());
        assert!(Span::new(5, 5).is_empty());
    }
}
