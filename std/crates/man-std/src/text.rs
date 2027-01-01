//! 文本：core 原语重导出 + alloc 层 `String`（`from_utf8` / `push_char` 最小面；G8-1）。
//!
//! `from_utf8`/`is_char_boundary`/`get_range`/`chars`/`bytes`/`char_indices` 来自 `man-core`（借用、
//! 无分配）；`String` 来自 `man-alloc`（校验非法 UTF-8 → `Utf8Error`；`push_char` 分配失败 →
//! `AllocError::OutOfMemory`，原内容不变）。

pub use man_alloc::String;
pub use man_core::text::{
    bytes, char_indices, chars, from_utf8, get_range, is_char_boundary, Utf8Error,
};
