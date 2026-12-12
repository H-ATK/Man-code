//! Man(L) 前端。
//!
//! 架构位置（规划 §8.1）：
//!
//! ```text
//! lexer → parser → AST → 名字解析 → typed HIR(TyId) → MIR → ...
//! ^^^^^^^ 本 crate 从这里开始
//! ```
//!
//! **不依赖 LLVM**：LSP 可以直接用本 crate（规划 §8.5）。

pub mod ast;
pub mod diag;
pub mod dump;
pub mod lexer;
pub mod parser;
pub mod span;
pub mod token;

pub use diag::{codes, Diagnostic, Severity};
pub use dump::dump;
pub use lexer::{lex, LexResult};
pub use parser::{parse, parse_with_file, ParseResult};
pub use span::Span;
pub use token::{Token, TokenKind};
