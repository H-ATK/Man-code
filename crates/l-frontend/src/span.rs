//! 源码位置：字节偏移区间。
//!
//! 用字节偏移而不是字符偏移：与编辑器/LSP 的 UTF-8 视图一致，
//! 换算成 UTF-16 由 LSP 层负责（规划 §8.5）。

use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    /// 源文件 id（0 = 主文件；`.mans` 库从 1 起）
    pub file: u32,
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self {
            file: 0,
            start,
            end,
        }
    }

    /// 同一个偏移区间，但属于另一个源文件。
    pub fn with_file(mut self, file: u32) -> Self {
        self.file = file;
        self
    }

    /// 一个空区间（用于"没有具体位置"的诊断）。
    pub fn empty(at: usize) -> Self {
        Self {
            file: 0,
            start: at,
            end: at,
        }
    }

    pub fn merge(self, other: Span) -> Span {
        Span {
            // 正常情况只 merge 同一文件里的 token；跨文件时保留左侧文件。
            file: self.file,
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    pub fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}
