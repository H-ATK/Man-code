//! Man 语言前端。
//!
//! 设计红线（见 `docs/arch/architecture-v0.1.md` §3）：
//! - 本 crate 是**纯函数**：`&str` 进，AST + 诊断出。
//! - 不做 I/O、不读文件、不打印、不依赖 LLVM。
//! - 只有这样，`man-lsp` 才能高频调用它做增量诊断，将来也才可能用 Man 自举。

pub mod ast;
pub mod diag;
pub mod lexer;
pub mod parser;
pub mod source;
pub mod span;
pub mod token;

pub use ast::{
    AssignOp, BinaryOp, Block, CallStyle, Expr, ExprKind, Field, FnDecl, Item, Param, Place,
    Program, Stmt, StmtKind, StructDecl, Type, TypeName, UnaryOp,
};
pub use diag::{codes, Diagnostic, Severity};
pub use lexer::{lex, LexResult, Lexer};
pub use parser::{parse_expression, parse_program, parse_statements, Parser};
pub use source::SourceFile;
pub use span::Span;
pub use token::{StrPart, Token, TokenKind};
