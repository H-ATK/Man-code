//! Token 定义。
//!
//! 三条词法层面的语言红线，在这里就能看出来：
//! 1. 没有分号 token —— 语句分隔符只有 [`TokenKind::Newline`]；
//! 2. 没有 `@` token —— `@` 只活在字符串内部的 [`StrPart::Interp`] 里；
//! 3. `print` 是关键字，不是普通标识符。

use crate::span::Span;

/// 字符串字面量的一段：普通文本，或一个 `@name` 插值。
///
/// 词法器就把 `"我在@a家里"` 切成
/// `[Text("我在"), Interp("a"), Text("家里")]`，
/// 这样 parser 和 sema 都不需要再跟 `@` 打交道。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StrPart {
    Text(String),
    Interp(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    // ---- 字面量 ----
    Int(i64),
    Float(f64),
    Str(Vec<StrPart>),

    // ---- 标识符与关键字 ----
    Ident(String),
    /// v0.3 预留字（`device` / `mmio` / `unsafe` …），出现即报 E0004。
    Reserved(String),

    Let,
    Mut,
    Fn,
    Return,
    If,
    Else,
    While,
    For,
    In,
    Break,
    Continue,
    Print,
    Budget,
    As,
    True,
    False,
    /// v0.2：空指针字面量
    Null,
    /// v0.2：危险操作的作用域标记
    Unsafe,
    /// v0.3：结构体声明
    Struct,
    /// v0.5：MMIO 访问块
    Volatile,
    /// v0.3：结构体声明
    // ---- 标点 ----
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    /// `..`，for 的区间
    DotDot,
    /// `->`
    Arrow,

    // ---- 运算符 ----
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    AndAnd,
    OrOr,
    Not,
    Amp,
    Pipe,
    Caret,
    Shl,
    Shr,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,

    // ---- 结构 ----
    /// 语句分隔符。Man 用换行断句，`;` 是非法字符。
    Newline,
    Eof,
}

impl TokenKind {
    /// token 的「长相」，用于诊断文案。
    pub fn symbol(&self) -> &'static str {
        use TokenKind::*;
        match self {
            Int(_) => "整数",
            Float(_) => "浮点数",
            Str(_) => "字符串",
            Ident(_) => "标识符",
            Reserved(_) => "保留字",

            Let => "let",
            Mut => "mut",
            Fn => "fn",
            Return => "return",
            If => "if",
            Else => "else",
            While => "while",
            For => "for",
            In => "in",
            Break => "break",
            Continue => "continue",
            Print => "print",
            Budget => "budget",
            As => "as",
            True => "true",
            False => "false",
            Null => "null",
            Unsafe => "unsafe",
            Struct => "struct",
            Volatile => "volatile",

            LParen => "(",
            RParen => ")",
            LBracket => "[",
            RBracket => "]",
            LBrace => "{",
            RBrace => "}",
            Comma => ",",
            Colon => ":",
            Dot => ".",
            DotDot => "..",
            Arrow => "->",

            Plus => "+",
            Minus => "-",
            Star => "*",
            Slash => "/",
            Percent => "%",
            Eq => "=",
            EqEq => "==",
            NotEq => "!=",
            Lt => "<",
            LtEq => "<=",
            Gt => ">",
            GtEq => ">=",
            AndAnd => "&&",
            OrOr => "||",
            Not => "!",
            Amp => "&",
            Pipe => "|",
            Caret => "^",
            Shl => "<<",
            Shr => ">>",
            PlusEq => "+=",
            MinusEq => "-=",
            StarEq => "*=",
            SlashEq => "/=",
            PercentEq => "%=",

            Newline => "换行",
            Eof => "文件末尾",
        }
    }

    /// 面向用户的描述，例如「标识符 `foo`」「`+`」。
    pub fn describe(&self) -> String {
        match self {
            TokenKind::Ident(name) => format!("标识符 `{name}`"),
            TokenKind::Reserved(name) => format!("保留字 `{name}`"),
            TokenKind::Int(v) => format!("整数 `{v}`"),
            TokenKind::Float(v) => format!("浮点数 `{v}`"),
            TokenKind::Str(_) => "字符串".to_string(),
            other => format!("`{}`", other.symbol()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}
