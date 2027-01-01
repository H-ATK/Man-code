//! `man-core`：Man `core` 层的独立参考实现（GL-08 / 24 章 §4.1、§4.6）。
//!
//! 本 crate 是 host std 并行基础分片的一部分，**不是** Man 编译器可见的 `core` 模块，
//! 也尚未由 `lanc` 链接；它只把 core 层契约（无 OS、无 I/O、无堆分配）落成可独立
//! 编译测试的参照实现，供后续编译器接入与对照。
//!
//! 依赖方向（C-24-1）：`man-std → man-alloc → man-core`。本 crate 只依赖 Rust `core`，
//! 不依赖 `alloc`/`std`/OS，因此这里的文本 API 在结构上不可能隐式分配或做 I/O。

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod text {
    //! 基本 Unicode 文本契约（24 章 §4.3-f、§4.6）。
    //!
    //! Man `str` 是合法 UTF-8；跨 OS 边界的字节必须显式经 `from_utf8` 校验。迭代器借用、
    //! 不分配；无 locale、无归一化、无隐式替换。实现复用 Rust `core` 的 UTF-8 校验与
    //! 字符边界扫描，不引入额外状态或堆。

    use core::fmt;

    /// UTF-8 / OS 字符串转换失败（无堆、可比较）。
    ///
    /// 字节级校验失败时 `valid_up_to()` 给出合法前缀字节数，`error_len()` 给出非法序列长度
    /// （输入在字符中间截断时为 `None`）。`Path::to_str` 遇到非 Unicode OS 字符串（Windows
    /// 未配对 UTF-16 代理）时没有字节偏移，用 `os_string_not_unicode()` 哨兵表示。
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Utf8Error {
        valid_up_to: usize,
        error_len: Option<usize>,
    }

    impl Utf8Error {
        /// 第一个非法字节之前的合法 UTF-8 前缀字节数。
        #[inline]
        pub fn valid_up_to(&self) -> usize {
            self.valid_up_to
        }

        /// 非法 UTF-8 序列的长度；输入在字符中间结束时为 `None`。
        #[inline]
        pub fn error_len(&self) -> Option<usize> {
            self.error_len
        }

        /// OS 原生字符串不能按 UTF-8 借用时的哨兵错误：没有字节级偏移（`valid_up_to == 0`、
        /// `error_len == None`）。
        #[must_use]
        pub const fn os_string_not_unicode() -> Utf8Error {
            Utf8Error {
                valid_up_to: 0,
                error_len: None,
            }
        }
    }

    impl From<core::str::Utf8Error> for Utf8Error {
        fn from(err: core::str::Utf8Error) -> Utf8Error {
            Utf8Error {
                valid_up_to: err.valid_up_to(),
                error_len: err.error_len(),
            }
        }
    }

    impl fmt::Display for Utf8Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.error_len {
                Some(len) => write!(
                    f,
                    "invalid UTF-8 sequence of {len} byte(s) starting at byte {}",
                    self.valid_up_to
                ),
                None => write!(
                    f,
                    "incomplete UTF-8 sequence starting at byte {}",
                    self.valid_up_to
                ),
            }
        }
    }

    /// 显式校验 `&[u8]` 为 UTF-8 并借用为 `&str`；非法字节返回 `Utf8Error`（不替换、不截断）。
    #[inline]
    pub fn from_utf8(bytes: &[u8]) -> Result<&str, Utf8Error> {
        core::str::from_utf8(bytes).map_err(Utf8Error::from)
    }

    /// 字节下标 `index` 是否落在 UTF-8 字符边界上（`0` 与 `len` 恒为边界）。
    #[inline]
    pub fn is_char_boundary(text: &str, index: usize) -> bool {
        text.is_char_boundary(index)
    }

    /// 按字节区间 `[start, end)` 借用切片；越界、`start > end` 或任一端不在字符边界 → `None`。
    #[inline]
    pub fn get_range(text: &str, start: usize, end: usize) -> Option<&str> {
        if start > end {
            return None;
        }
        text.get(start..end)
    }

    /// 按 Unicode 标量值迭代（借用、不分配）。
    #[inline]
    pub fn chars(text: &str) -> core::str::Chars<'_> {
        text.chars()
    }

    /// 按 UTF-8 字节迭代（借用、不分配）。
    #[inline]
    pub fn bytes(text: &str) -> core::str::Bytes<'_> {
        text.bytes()
    }

    /// 按 `(字节下标, char)` 迭代（借用、不分配）。
    #[inline]
    pub fn char_indices(text: &str) -> core::str::CharIndices<'_> {
        text.char_indices()
    }
}

pub use text::Utf8Error;
