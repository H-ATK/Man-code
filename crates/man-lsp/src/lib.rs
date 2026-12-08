//! `man-lsp` 的核心转换逻辑。
//!
//! 单独拆成 lib 是为了**能单测**——协议循环本身要起进程才能测，
//! 但“字节偏移 → LSP 位置”这个最容易出错的部分可以纯函数验证。

pub mod convert;

pub use convert::{position_of, to_lsp_diagnostic, to_lsp_diagnostics};
