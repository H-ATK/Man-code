//! Man 语言词法分析器（任务 2.1）。
//!
//! 职责边界：只做 `&str → Vec<Token>`，不建符号表、不做类型、不碰文件。
//!
//! 三条硬规矩在这里落地：
//! - `@` 出了字符串就是 E0003（不是「宽容地当变量前缀」）；
//! - 字符串里的 `@name` 在词法阶段就被切成 [`StrPart::Interp`]；
//! - `;` 是非法字符，因为 Man 用换行断句。

use crate::diag::{codes, Diagnostic};
use crate::span::Span;
use crate::token::{StrPart, Token, TokenKind};

/// 词法分析结果。
#[derive(Clone, Debug, Default)]
pub struct LexResult {
    pub tokens: Vec<Token>,
    pub diags: Vec<Diagnostic>,
}

impl LexResult {
    pub fn has_errors(&self) -> bool {
        self.diags.iter().any(Diagnostic::is_error)
    }

    /// 只要 error 级诊断（警告不阻断编译）。
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diags.iter().filter(|d| d.is_error())
    }
}

/// 对一段源码做词法分析。永远返回结果，出错也不 panic。
pub fn lex(src: &str) -> LexResult {
    Lexer::new(src).tokenize()
}

/// v0.3 预留字：现在用会报 E0004，但占用标识符空间。
///
/// 注意：`unsafe` 已从这张表里移出——它在 v0.2 是**真关键字**（见语法 §3）。
const RESERVED: &[&str] = &[
    "device", "mmio", "cpu", "task", "arena", "region", "import", "match",
];

pub struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    tokens: Vec<Token>,
    diags: Vec<Diagnostic>,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            tokens: Vec::new(),
            diags: Vec::new(),
        }
    }

    pub fn tokenize(mut self) -> LexResult {
        loop {
            self.skip_trivia();
            let start = self.pos;
            let Some(c) = self.peek() else { break };

            let token = match c {
                '\n' => {
                    self.bump();
                    Some(self.finish(TokenKind::Newline, start))
                }
                '\r' => {
                    self.bump();
                    if self.peek() == Some('\n') {
                        self.bump();
                    }
                    Some(self.finish(TokenKind::Newline, start))
                }
                '"' => Some(self.string()),
                '0'..='9' => Some(self.number(start)),
                _ if is_ident_start(c) => Some(self.ident(start)),
                _ => self.punct(start),
            };

            if let Some(t) = token {
                self.tokens.push(t);
            }
            // 防御：任何路径都必须推进，绝不在这里死循环
            if self.pos == start {
                self.bump();
            }
        }

        self.tokens
            .push(Token::new(TokenKind::Eof, Span::new(self.pos, self.pos)));
        LexResult {
            tokens: self.tokens,
            diags: self.diags,
        }
    }

    // ---------- 基础扫描 ----------

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn peek_at(&self, nth: usize) -> Option<char> {
        self.src[self.pos..].chars().nth(nth)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn finish(&self, kind: TokenKind, start: usize) -> Token {
        Token::new(kind, Span::new(start, self.pos))
    }

    /// 跳掉空白、BOM 和注释。注意：**不跳换行**，换行是 token。
    fn skip_trivia(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\t') | Some('\u{feff}') => {
                    self.bump();
                }
                Some('#') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' || c == '\r' {
                            break;
                        }
                        self.bump();
                    }
                }
                _ => break,
            }
        }
    }

    // ---------- 各类 token ----------

    fn ident(&mut self, start: usize) -> Token {
        while let Some(c) = self.peek() {
            if is_ident_continue(c) {
                self.bump();
            } else {
                break;
            }
        }
        let name = self.src[start..self.pos].to_owned();

        if RESERVED.contains(&name.as_str()) {
            self.diags.push(
                Diagnostic::error(
                    codes::RESERVED_WORD,
                    Span::new(start, self.pos),
                    format!("`{name}` 是 v0.3 的保留字，v0.1 还不能用"),
                )
                .with_help("换个名字；设备/MMIO 这类能力要等 v0.3"),
            );
            return Token::new(TokenKind::Reserved(name), Span::new(start, self.pos));
        }

        let kind = match name.as_str() {
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "fn" => TokenKind::Fn,
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "print" => TokenKind::Print,
            "budget" => TokenKind::Budget,
            "as" => TokenKind::As,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "null" => TokenKind::Null,
            "unsafe" => TokenKind::Unsafe,
            "struct" => TokenKind::Struct,
            "volatile" => TokenKind::Volatile,
            _ => TokenKind::Ident(name),
        };
        Token::new(kind, Span::new(start, self.pos))
    }

    fn number(&mut self, start: usize) -> Token {
        if self.peek() == Some('0') {
            match self.peek_at(1) {
                Some('x') | Some('X') => {
                    self.bump();
                    self.bump();
                    self.eat_number_body(|c| c.is_ascii_hexdigit());
                    return self.int_token(start, 16);
                }
                Some('b') | Some('B') => {
                    self.bump();
                    self.bump();
                    self.eat_number_body(|c| c == '0' || c == '1');
                    return self.int_token(start, 2);
                }
                _ => {}
            }
        }

        self.eat_number_body(|c| c.is_ascii_digit());
        let mut is_float = false;

        // 小数点：必须“点 + 数字”，否则 `0..10` 会被误判成浮点
        if self.peek() == Some('.') && self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
            is_float = true;
            self.bump();
            self.eat_number_body(|c| c.is_ascii_digit());
        }

        // 指数：1e10 / 1.5e-3
        if matches!(self.peek(), Some('e') | Some('E')) {
            let plain = self.peek_at(1).is_some_and(|c| c.is_ascii_digit());
            let signed = matches!(self.peek_at(1), Some('+') | Some('-'))
                && self.peek_at(2).is_some_and(|c| c.is_ascii_digit());
            if plain || signed {
                is_float = true;
                self.bump();
                if matches!(self.peek(), Some('+') | Some('-')) {
                    self.bump();
                }
                self.eat_number_body(|c| c.is_ascii_digit());
            }
        }

        if is_float {
            self.float_token(start)
        } else {
            self.int_token(start, 10)
        }
    }

    fn eat_number_body<F: Fn(char) -> bool>(&mut self, pred: F) {
        while let Some(c) = self.peek() {
            if c == '_' || pred(c) {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn int_token(&mut self, start: usize, radix: u32) -> Token {
        let cleaned: String = self.src[start..self.pos]
            .chars()
            .filter(|c| *c != '_')
            .collect();
        let digits = if radix == 10 {
            cleaned.as_str()
        } else {
            &cleaned[2..]
        };
        let kind = match i64::from_str_radix(digits, radix) {
            Ok(v) => TokenKind::Int(v),
            Err(_) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::BAD_NUMBER,
                        Span::new(start, self.pos),
                        format!("整数字面量非法或超出 i64 范围：`{cleaned}`"),
                    )
                    .with_help("Man 的整型字面量默认是 i64；更大的数请等 v0.2 的 u64 字面量后缀"),
                );
                TokenKind::Int(0)
            }
        };
        Token::new(kind, Span::new(start, self.pos))
    }

    fn float_token(&mut self, start: usize) -> Token {
        let cleaned: String = self.src[start..self.pos]
            .chars()
            .filter(|c| *c != '_')
            .collect();
        let kind = match cleaned.parse::<f64>() {
            Ok(v) => TokenKind::Float(v),
            Err(_) => {
                self.diags.push(Diagnostic::error(
                    codes::BAD_NUMBER,
                    Span::new(start, self.pos),
                    format!("浮点字面量非法：`{cleaned}`"),
                ));
                TokenKind::Float(0.0)
            }
        };
        Token::new(kind, Span::new(start, self.pos))
    }

    fn string(&mut self) -> Token {
        let start = self.pos;
        let quote_span_start = start;
        self.bump(); // 开引号

        let mut parts: Vec<StrPart> = Vec::new();
        let mut text = String::new();

        loop {
            let Some(c) = self.peek() else {
                flush(&mut parts, &mut text);
                self.unterminated(quote_span_start);
                return Token::new(TokenKind::Str(parts), Span::new(start, self.pos));
            };

            match c {
                '"' => {
                    self.bump();
                    flush(&mut parts, &mut text);
                    return Token::new(TokenKind::Str(parts), Span::new(start, self.pos));
                }
                // 字符串不跨行：遇到换行就地报错，不吞掉换行（让外层继续正常走）
                '\n' | '\r' => {
                    flush(&mut parts, &mut text);
                    self.unterminated(quote_span_start);
                    return Token::new(TokenKind::Str(parts), Span::new(start, self.pos));
                }
                '\\' => {
                    self.bump();
                    self.escape(&mut text);
                }
                '@' => {
                    self.bump();
                    self.interp(&mut parts, &mut text);
                }
                _ => {
                    self.bump();
                    text.push(c);
                }
            }
        }
    }

    fn unterminated(&mut self, start: usize) {
        self.diags.push(
            Diagnostic::error(
                codes::UNTERMINATED_STRING,
                Span::new(start, self.pos),
                "字符串未闭合",
            )
            .with_help("字符串不能跨行，在行尾补一个 `\"`"),
        );
    }

    /// 已经吃掉 `@`，这里处理 `@@` / `@name` / 非法插值。
    fn interp(&mut self, parts: &mut Vec<StrPart>, text: &mut String) {
        if self.eat('@') {
            text.push('@');
            return;
        }
        match self.peek() {
            Some(c) if is_ident_start(c) => {}
            _ => {
                self.bad_interp();
                text.push('@');
                return;
            }
        }

        let name_start = self.pos;
        while let Some(c) = self.peek() {
            if is_ident_continue(c) {
                self.bump();
            } else {
                break;
            }
        }
        let name = self.src[name_start..self.pos].to_owned();
        flush(parts, text);
        parts.push(StrPart::Interp(name));
    }

    fn bad_interp(&mut self) {
        self.diags.push(
            Diagnostic::error(
                codes::AT_OUTSIDE_STRING,
                Span::new(self.pos.saturating_sub(1), self.pos),
                "`@` 后面必须紧跟一个变量名",
            )
            .with_help("插值写成 \"...@name...\"；想输出 @ 本身请写 @@"),
        );
    }

    /// 已经吃掉反斜杠。
    fn escape(&mut self, text: &mut String) {
        let start = self.pos.saturating_sub(1);
        match self.bump() {
            None => {}
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some('r') => text.push('\r'),
            Some('0') => text.push('\0'),
            Some('\\') => text.push('\\'),
            Some('"') => text.push('"'),
            Some('x') => {
                let mut value: u32 = 0;
                let mut ok = true;
                for _ in 0..2 {
                    match self.peek().and_then(|c| c.to_digit(16)) {
                        Some(d) => {
                            self.bump();
                            value = value * 16 + d;
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    if let Some(ch) = char::from_u32(value) {
                        text.push(ch);
                    }
                } else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::AT_OUTSIDE_STRING,
                            Span::new(start, self.pos),
                            "非法的 `\\x` 转义",
                        )
                        .with_help("`\\x` 后面必须跟两位十六进制数字，例如 `\\x41`"),
                    );
                }
            }
            Some(other) => {
                self.diags.push(
                    Diagnostic::error(
                        codes::AT_OUTSIDE_STRING,
                        Span::new(start, self.pos),
                        format!("未知的转义 `\\{other}`"),
                    )
                    .with_help("支持：\\n \\t \\r \\0 \\\\ \\\" \\xHH"),
                );
                text.push(other);
            }
        }
    }

    fn punct(&mut self, start: usize) -> Option<Token> {
        let c = self.bump()?;
        let kind = match c {
            '+' => {
                if self.eat('=') {
                    TokenKind::PlusEq
                } else {
                    TokenKind::Plus
                }
            }
            '-' => {
                if self.eat('>') {
                    TokenKind::Arrow
                } else if self.eat('=') {
                    TokenKind::MinusEq
                } else {
                    TokenKind::Minus
                }
            }
            '*' => {
                if self.eat('=') {
                    TokenKind::StarEq
                } else {
                    TokenKind::Star
                }
            }
            '/' => {
                if self.eat('=') {
                    TokenKind::SlashEq
                } else {
                    TokenKind::Slash
                }
            }
            '%' => {
                if self.eat('=') {
                    TokenKind::PercentEq
                } else {
                    TokenKind::Percent
                }
            }
            '=' => {
                if self.eat('=') {
                    TokenKind::EqEq
                } else {
                    TokenKind::Eq
                }
            }
            '!' => {
                if self.eat('=') {
                    TokenKind::NotEq
                } else {
                    TokenKind::Not
                }
            }
            '<' => {
                if self.eat('=') {
                    TokenKind::LtEq
                } else if self.eat('<') {
                    TokenKind::Shl
                } else {
                    TokenKind::Lt
                }
            }
            '>' => {
                if self.eat('=') {
                    TokenKind::GtEq
                } else if self.eat('>') {
                    TokenKind::Shr
                } else {
                    TokenKind::Gt
                }
            }
            '&' => {
                if self.eat('&') {
                    TokenKind::AndAnd
                } else {
                    TokenKind::Amp
                }
            }
            '|' => {
                if self.eat('|') {
                    TokenKind::OrOr
                } else {
                    TokenKind::Pipe
                }
            }
            '^' => TokenKind::Caret,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            '.' => {
                if self.eat('.') {
                    TokenKind::DotDot
                } else {
                    TokenKind::Dot
                }
            }
            ';' => {
                self.diags.push(
                    Diagnostic::error(
                        codes::ILLEGAL_CHAR,
                        Span::new(start, self.pos),
                        "Man 不需要分号",
                    )
                    .with_help("换行就是语句结束，把 `;` 删掉即可"),
                );
                return None;
            }
            '@' => {
                self.diags.push(
                    Diagnostic::error(
                        codes::AT_OUTSIDE_STRING,
                        Span::new(start, self.pos),
                        "`@` 只能出现在字符串里",
                    )
                    .with_help("变量插值要写成 \"...@name...\"，不能裸写在字符串外面"),
                );
                return None;
            }
            other => {
                self.diags.push(Diagnostic::error(
                    codes::ILLEGAL_CHAR,
                    Span::new(start, self.pos),
                    format!("非法字符 `{other}`"),
                ));
                return None;
            }
        };
        Some(self.finish(kind, start))
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// 把攒着的普通文本落成一个 Text 段（空的就不落）。
fn flush(parts: &mut Vec<StrPart>, text: &mut String) {
    if !text.is_empty() {
        parts.push(StrPart::Text(std::mem::take(text)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_yields_eof() {
        let r = lex("");
        assert_eq!(r.tokens.len(), 1);
        assert_eq!(r.tokens[0].kind, TokenKind::Eof);
        assert!(r.diags.is_empty());
    }

    #[test]
    fn interpolation_splits_on_ascii_boundary() {
        let r = lex("\"我在@a家里\"");
        assert!(r.diags.is_empty(), "{:?}", r.diags);
        assert_eq!(
            r.tokens[0].kind,
            TokenKind::Str(vec![
                StrPart::Text("我在".into()),
                StrPart::Interp("a".into()),
                StrPart::Text("家里".into()),
            ])
        );
    }

    #[test]
    fn float_does_not_eat_range() {
        let r = lex("0..10");
        assert!(r.diags.is_empty());
        let kinds: Vec<_> = r.tokens.iter().map(|t| t.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Int(0),
                TokenKind::DotDot,
                TokenKind::Int(10),
                TokenKind::Eof
            ]
        );
    }

    #[test]
    fn recursion_guard_progresses() {
        // 一堆乱七八糟的字符不能让词法器卡死
        let r = lex("￥$@;%");
        assert!(r.has_errors());
        assert_eq!(r.tokens.last().unwrap().kind, TokenKind::Eof);
    }
}
