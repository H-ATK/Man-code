//! Token 种类。
//!
//! 关键字表来自规划 §7.2（27 个，≤40 的预算内）：
//! ```text
//! let mut fn return if else while for in loop break continue
//! struct enum match impl trait use mod const static
//! unsafe extern asm as true false
//! ```
//!
//! **`@` / `#` 不是关键字**，是标点（§7.7 明确）。

use crate::span::Span;
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    // ---- 标识符与字面量 ----
    Ident(String),
    /// 整数：值 + 可选后缀（`u16`/`i64`/...）
    Int {
        value: u64,
        suffix: Option<String>,
    },
    /// 浮点：值（按 f64 存）+ 可选后缀（32/64）
    Float {
        value: f64,
        suffix: Option<String>,
    },
    Char(char),
    /// 字符串原文（插值在语法层处理，见 §7.7）
    Str(String),

    // ---- 关键字（27）----
    Let,
    Mut,
    Fn,
    Return,
    If,
    Else,
    While,
    For,
    In,
    Loop,
    Break,
    Continue,
    Struct,
    Enum,
    Match,
    Impl,
    Trait,
    Use,
    Mod,
    Const,
    Static,
    Unsafe,
    Extern,
    Asm,
    As,
    True,
    False,

    // ---- 标点 ----
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    ColonColon,
    Semi,
    Dot,
    DotDot,
    Arrow,    // `->`（v1 不用，但 lexer 要认出来并报错，见 parser）
    FatArrow, // `=>`（match 分支）
    Amp,
    /// `&&`（逻辑与）；单个 `&` 是位与
    AmpAmp,
    Pipe,
    /// `||`（逻辑或）；单个 `|` 是位或
    PipePipe,
    Caret,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Bang,
    /// `?`（L8c G3：错误提前返回）
    Question,
    Eq,
    EqEq,
    /// `+=` / `-=` / `*=` / `/=` / `%=`
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Shl,
    Shr,
    At,   // `@`：只在字符串内有意义
    Hash, // `#`：属性起始

    // ---- 结构 ----
    /// 换行：语句分隔符（规划 §7.1 不用分号）
    Newline,
    /// 文档注释 `///`（L6 余项 `lanc doc`）：
    /// 连续的 `///` 行合成**一个** token，`String` 是去掉前缀后的正文（行间用 `\n`）。
    /// 普通 `//` 注释仍然被词法器丢弃——只有 `///` 会作为语法成分保留。
    DocComment(String),
    Eof,
}

impl TokenKind {
    /// 给诊断用的可读描述。
    pub fn describe(&self) -> String {
        match self {
            TokenKind::Ident(name) => format!("标识符 `{name}`"),
            TokenKind::Int { value, suffix } => match suffix {
                Some(s) => format!("整数字面量 `{value}{s}`"),
                None => format!("整数字面量 `{value}`"),
            },
            TokenKind::Float { value, suffix } => match suffix {
                Some(s) => format!("浮点字面量 `{value}{s}`"),
                None => format!("浮点字面量 `{value}`"),
            },
            TokenKind::Char(c) => format!("字符字面量 `'{c}'`"),
            TokenKind::Str(_) => "字符串字面量".to_string(),
            TokenKind::Newline => "换行".to_string(),
            TokenKind::DocComment(_) => "文档注释".to_string(),
            TokenKind::Eof => "文件结尾".to_string(),
            other => format!("`{}`", other.symbol()),
        }
    }

    fn symbol(&self) -> &'static str {
        use TokenKind::*;
        match self {
            Let => "let",
            Mut => "mut",
            Fn => "fn",
            Return => "return",
            If => "if",
            Else => "else",
            While => "while",
            For => "for",
            In => "in",
            Loop => "loop",
            Break => "break",
            Continue => "continue",
            Struct => "struct",
            Enum => "enum",
            Match => "match",
            Impl => "impl",
            Trait => "trait",
            Use => "use",
            Mod => "mod",
            Const => "const",
            Static => "static",
            Unsafe => "unsafe",
            Extern => "extern",
            Asm => "asm",
            As => "as",
            True => "true",
            False => "false",
            LParen => "(",
            RParen => ")",
            LBrace => "{",
            RBrace => "}",
            LBracket => "[",
            RBracket => "]",
            Comma => ",",
            Colon => ":",
            ColonColon => "::",
            Semi => ";",
            Dot => ".",
            DotDot => "..",
            Arrow => "->",
            FatArrow => "=>",
            Amp => "&",
            AmpAmp => "&&",
            Pipe => "|",
            PipePipe => "||",
            Caret => "^",
            Plus => "+",
            Minus => "-",
            Star => "*",
            Slash => "/",
            Percent => "%",
            Bang => "!",
            Question => "?",
            Eq => "=",
            EqEq => "==",
            PlusEq => "+=",
            MinusEq => "-=",
            StarEq => "*=",
            SlashEq => "/=",
            PercentEq => "%=",
            Ne => "!=",
            Lt => "<",
            Le => "<=",
            Gt => ">",
            Ge => ">=",
            Shl => "<<",
            Shr => ">>",
            At => "@",
            Hash => "#",
            // 上面全部列完，剩下两类单独处理
            Ident(_)
            | Int { .. }
            | Float { .. }
            | Char(_)
            | Str(_)
            | Newline
            | DocComment(_)
            | Eof => "?",
        }
    }
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.describe())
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

/// 关键字表（单一源：规范 §7.2）。
pub const KEYWORDS: &[(&str, TokenKind)] = &[
    ("let", TokenKind::Let),
    ("mut", TokenKind::Mut),
    ("fn", TokenKind::Fn),
    ("return", TokenKind::Return),
    ("if", TokenKind::If),
    ("else", TokenKind::Else),
    ("while", TokenKind::While),
    ("for", TokenKind::For),
    ("in", TokenKind::In),
    ("loop", TokenKind::Loop),
    ("break", TokenKind::Break),
    ("continue", TokenKind::Continue),
    ("struct", TokenKind::Struct),
    ("enum", TokenKind::Enum),
    ("match", TokenKind::Match),
    ("impl", TokenKind::Impl),
    ("trait", TokenKind::Trait),
    ("use", TokenKind::Use),
    ("mod", TokenKind::Mod),
    ("const", TokenKind::Const),
    ("static", TokenKind::Static),
    ("unsafe", TokenKind::Unsafe),
    ("extern", TokenKind::Extern),
    ("asm", TokenKind::Asm),
    ("as", TokenKind::As),
    ("true", TokenKind::True),
    ("false", TokenKind::False),
];

/// 合法的整数/浮点后缀。
pub const INT_SUFFIXES: &[&str] = &[
    "i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize",
];

/// 合法的**浮点**后缀（规划 §3.8：浮点默认 `f64`）。
pub const FLOAT_SUFFIXES: &[&str] = &["f32", "f64"];
