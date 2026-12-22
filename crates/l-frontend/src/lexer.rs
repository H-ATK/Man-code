//! 词法分析。
//!
//! 设计要点（见 `docs/l1/slice-design.md` §6）：
//!
//! - **换行是语句分隔符**（规划 §7.1），因此产出 `Newline` token
//! - `#[` 由 `Hash` + `LBracket` 两个 token 组成，parser 拼
//! - `::` 必须最长匹配，不能拆成两个 `:`
//! - `!` 单独一个 token（never 类型 / 逻辑非 / `!=` 的前缀由最长匹配处理）
//! - 字符串里的 `@` 原样保留（插值在语法层处理，§7.7）
//!
//! **不吃未知字符**：每个非法字符都报诊断，不静默跳过。

use crate::diag::{codes, Diagnostic};
use crate::span::Span;
use crate::token::{Token, TokenKind, FLOAT_SUFFIXES, INT_SUFFIXES, KEYWORDS};

pub struct LexResult {
    pub tokens: Vec<Token>,
    pub diags: Vec<Diagnostic>,
}

impl LexResult {
    pub fn has_errors(&self) -> bool {
        self.diags.iter().any(Diagnostic::is_error)
    }
}

pub fn lex(src: &str) -> LexResult {
    // 容忍 UTF-8 BOM。
    //
    // Windows 记事本、VS、PowerShell 的 `Out-File -Encoding utf8` 默认都会写 BOM，
    // 不跳过的话第一行就是 `E-LEX-CHAR: 非法字符 `——用户会以为是文件坏了。
    // 只跳开头的 BOM，文件中间的 U+FEFF 仍然当非法字符（那是真错误）。
    //
    // 第 416 轮：**BOM 跳扫描、但字节偏移仍按原始 `src` 计**——旧代码 `strip_prefix` 后把 `src` 换成去 BOM 的
    // 文本，token 的 span 变成「去 BOM 后」的偏移；而调用方（诊断行列、`--hover --at`、`--hints`/inlay hint、
    // DAP 行表）都用**原始 src** 做 `byte_to_position` → BOM 文件所有位置左移 3 字节（实测 `--hints` 报
    // 1:6/2:6，无 BOM 是 1:9/2:9；诊断 JSON character 8→5；`--hover --at` 也整体错位）。现在不替换 `src`：
    // 从 BOM 之后（pos=3）开始扫描，token 的 byte offset 仍是原始字节偏移，`&src[span]` 等切片也自然正确。
    let start = if src.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    let mut lexer = Lexer {
        src,
        pos: start,
        // B3-R19（GAP-25 P0）：按源码长度预留 token 向量（readall 40k：520k token；旧 `Vec::new()`
        // 一路 realloc；`src.len()/4` 一次到位大部分，余下至多 1 次增长）。
        tokens: Vec::with_capacity(src.len() / 4 + 16),
        diags: Vec::new(),
    };
    lexer.run();
    LexResult {
        tokens: lexer.tokens,
        diags: lexer.diags,
    }
}

struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    tokens: Vec<Token>,
    diags: Vec<Diagnostic>,
}

impl Lexer<'_> {
    fn run(&mut self) {
        loop {
            self.skip_trivia();

            if self.at_end() {
                let at = self.pos;
                self.push(TokenKind::Eof, at);
                return;
            }

            // 文档注释 `///`：连续的 `///` 行合成一个 token（`lanc doc` 用）。
            // `////` 及以上的斜杠按普通注释处理（与 Rust 一致），避免把分隔线当文档。
            if self.peek() == Some('/')
                && self.peek2() == Some('/')
                && self.peek_nth(2) == Some('/')
                && self.peek_nth(3) != Some('/')
            {
                self.doc_comment();
                continue;
            }

            let start = self.pos;
            let Some(c) = self.bump() else { return };

            match c {
                '\n' => self.push(TokenKind::Newline, start),
                c if is_ident_start(c) => self.ident(start),
                c if c.is_ascii_digit() => self.number(start),
                '\'' => self.char_literal(start),
                '"' => self.string_literal(start),
                _ => self.punct(c, start),
            }
        }
    }

    /// 收集一段连续的 `///` 行。
    ///
    /// 规则（这就是"文档注释语法"的定义）：
    /// - 每行必须以 `///` 开头（允许前置缩进，由 `skip_trivia` 之外的空白吃掉）；
    /// - 去掉 `///` 后**最多去掉一个**前导空格（`/// 文字` 与 `///文字` 等价）；
    /// - 空行 / 非 `///` 行终止这一段；
    /// - 行间用 `\n` 连接，保留空行（`///` 单独一行 → 空串）。
    fn doc_comment(&mut self) {
        let start = self.pos;
        let mut lines: Vec<String> = Vec::new();
        loop {
            // 当前在 `///` 上
            self.bump();
            self.bump();
            self.bump();
            let mut text = String::new();
            while let Some(c) = self.peek() {
                if c == '\n' {
                    break;
                }
                text.push(c);
                self.bump();
            }
            let text = text.strip_prefix(' ').unwrap_or(&text).to_string();
            lines.push(text);

            // 吃掉行尾换行，看下一行（跳过缩进）是不是又是 `///`
            if self.peek() == Some('\n') {
                self.bump();
            } else {
                break;
            }
            let save = self.pos;
            while matches!(self.peek(), Some(' ') | Some('\t') | Some('\r')) {
                self.bump();
            }
            let is_doc = self.peek() == Some('/')
                && self.peek2() == Some('/')
                && self.peek_nth(2) == Some('/')
                && self.peek_nth(3) != Some('/');
            if !is_doc {
                self.pos = save;
                break;
            }
        }
        self.push(TokenKind::DocComment(lines.join("\n")), start);
    }

    // ------------------------------------------------------------------
    // 基础
    // ------------------------------------------------------------------

    fn at_end(&self) -> bool {
        self.pos >= self.src.len()
    }

    /// B3-R19（GAP-25 P0）：`lexer` 热路径（每次 `peek`/`bump` 都走 `chars().next()` 的 UTF-8 解码 +
    /// 切片边界；readall 40k 约 300 万次）→ **ASCII 字节快路径**：首字节 < 0x80 直接返回/前移 1 字节；
    /// 非 ASCII 才回落 `chars()`（多字节字符语义不变）。
    #[inline]
    fn peek(&self) -> Option<char> {
        let b = *self.src.as_bytes().get(self.pos)?;
        if b < 0x80 {
            Some(b as char)
        } else {
            self.src[self.pos..].chars().next()
        }
    }

    #[inline]
    fn peek2(&self) -> Option<char> {
        let bytes = self.src.as_bytes();
        let first = *bytes.get(self.pos)?;
        if first < 0x80 {
            let second = *bytes.get(self.pos + 1)?;
            if second < 0x80 {
                return Some(second as char);
            }
        }
        self.src[self.pos..].chars().nth(1)
    }

    /// 第 n 个字符（0 基）。文档注释要区 `///` 与 `////`。
    fn peek_nth(&self, n: usize) -> Option<char> {
        self.src[self.pos..].chars().nth(n)
    }

    #[inline]
    fn bump(&mut self) -> Option<char> {
        let b = *self.src.as_bytes().get(self.pos)?;
        if b < 0x80 {
            self.pos += 1;
            Some(b as char)
        } else {
            let c = self.src[self.pos..].chars().next()?;
            self.pos += c.len_utf8();
            Some(c)
        }
    }

    fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn push(&mut self, kind: TokenKind, start: usize) {
        let span = Span::new(start, self.pos);
        self.tokens.push(Token::new(kind, span));
    }

    fn error(&mut self, code: &'static str, span: Span, message: impl Into<String>) {
        self.diags.push(Diagnostic::error(code, span, message));
    }

    /// 跳过空白与注释（**不跳换行**：换行是语句分隔）。
    fn skip_trivia(&mut self) {
        loop {
            match self.peek() {
                Some(' ') | Some('\t') | Some('\r') => {
                    self.bump();
                }
                Some('/') if self.peek2() == Some('/') => {
                    // `///` 是**文档注释**（要变成 token 给 `lanc doc`），这里不能吞。
                    if self.peek_nth(2) == Some('/') && self.peek_nth(3) != Some('/') {
                        return;
                    }
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                Some('/') if self.peek2() == Some('*') => {
                    let start = self.pos;
                    self.bump();
                    self.bump();
                    let mut depth = 1usize;
                    while depth > 0 {
                        if self.at_end() {
                            let span = Span::new(start, self.pos);
                            self.error(codes::UNTERMINATED_COMMENT, span, "块注释没有闭合");
                            return;
                        }
                        if self.peek() == Some('/') && self.peek2() == Some('*') {
                            self.bump();
                            self.bump();
                            depth += 1;
                        } else if self.peek() == Some('*') && self.peek2() == Some('/') {
                            self.bump();
                            self.bump();
                            depth -= 1;
                        } else {
                            self.bump();
                        }
                    }
                }
                _ => return,
            }
        }
    }

    // ------------------------------------------------------------------
    // 标识符与关键字
    // ------------------------------------------------------------------

    fn ident(&mut self, start: usize) {
        while let Some(c) = self.peek() {
            if is_ident_continue(c) {
                self.bump();
            } else {
                break;
            }
        }

        let text = &self.src[start..self.pos];
        let kind = KEYWORDS
            .iter()
            .find(|(kw, _)| *kw == text)
            .map(|(_, kind)| kind.clone())
            .unwrap_or_else(|| TokenKind::Ident(text.to_string()));
        self.push(kind, start);
    }

    // ------------------------------------------------------------------
    // 数字
    // ------------------------------------------------------------------

    /// B2-R5：上一个已发出 token 是否是 `.`——`.` 后的数字一律按**整数字段下标**切分
    /// （`t.0.1` 应为 `t.0` 再 `.1`；否则词法成浮点 `0.1` → 嵌套元组字段无法访问）。
    fn prev_is_dot(&self) -> bool {
        self.tokens
            .last()
            .is_some_and(|t| matches!(t.kind, TokenKind::Dot))
    }

    fn number(&mut self, start: usize) {
        // 首字符（数字）已经被吃掉，所以 digits_start 指向它，
        // 否则十进制会把首位漏掉（`123` 变成 `23`——静默错值）
        let mut radix = 10u32;
        let mut digits_start = start;

        if self.src[start..].starts_with('0') {
            match self.peek() {
                Some('x') | Some('X') => {
                    radix = 16;
                    self.bump();
                    digits_start = self.pos;
                }
                Some('b') | Some('B') => {
                    radix = 2;
                    self.bump();
                    digits_start = self.pos;
                }
                Some('o') | Some('O') => {
                    radix = 8;
                    self.bump();
                    digits_start = self.pos;
                }
                _ => {}
            }
        }
        while let Some(c) = self.peek() {
            if c == '_' || c.is_digit(radix) {
                self.bump();
            } else {
                break;
            }
        }

        // B3-R19（GAP-25 P0）：无下划线时**直接从切片解析**（不再 `collect` 一份 `String`）；`raw` 只在
        // 错误消息/含下划线时需要（readall 40k：80k 个数字字面量 → 省 80k 次 String 分配 + 一次重复 parse）。
        let digits = &self.src[digits_start..self.pos];

        if digits.is_empty() {
            let span = Span::new(start, self.pos);
            self.error(codes::BAD_NUMBER, span, "数字字面量缺少数字部分");
            self.push(
                TokenKind::Int {
                    value: 0,
                    suffix: None,
                },
                start,
            );
            return;
        }
        let cleaned: Option<String> = if digits.contains('_') {
            Some(digits.chars().filter(|c| *c != '_').collect())
        } else {
            None
        };
        let raw: &str = cleaned.as_deref().unwrap_or(digits);

        // 浮点：`3.14`、`3.14f32`（规划 §3.8：浮点默认 `f64`）
        if radix == 10
            && !self.prev_is_dot()
            && self.peek() == Some('.')
            && self.peek2().is_some_and(|c| c.is_ascii_digit())
        {
            self.bump(); // '.'
            while let Some(c) = self.peek() {
                if c.is_ascii_digit() || c == '_' {
                    self.bump();
                } else {
                    break;
                }
            }
            let text: String = self.src[start..self.pos]
                .chars()
                .filter(|c| *c != '_')
                .collect();
            let value = text.parse::<f64>().unwrap_or(0.0);
            if text.parse::<f64>().is_err() {
                let span = Span::new(start, self.pos);
                self.error(
                    codes::BAD_NUMBER,
                    span,
                    format!("浮点字面量 `{text}` 解析失败"),
                );
            }
            // 后缀：f32 / f64
            let suffix_start = self.pos;
            if self.peek().is_some_and(is_ident_start) {
                while let Some(c) = self.peek() {
                    if is_ident_continue(c) {
                        self.bump();
                    } else {
                        break;
                    }
                }
                let suffix = &self.src[suffix_start..self.pos];
                if FLOAT_SUFFIXES.contains(&suffix) {
                    self.push(
                        TokenKind::Float {
                            value,
                            suffix: Some(suffix.to_string()),
                        },
                        start,
                    );
                } else {
                    let span = Span::new(start, self.pos);
                    self.error(
                        codes::BAD_NUMBER,
                        span,
                        format!("未知的浮点字面量后缀 `{suffix}`"),
                    );
                    self.push(
                        TokenKind::Float {
                            value,
                            suffix: None,
                        },
                        start,
                    );
                }
                return;
            }
            self.push(
                TokenKind::Float {
                    value,
                    suffix: None,
                },
                start,
            );
            return;
        }

        let value = match u64::from_str_radix(raw, radix) {
            Ok(v) => v,
            Err(_) => {
                let span = Span::new(start, self.pos);
                self.error(
                    codes::BAD_NUMBER,
                    span,
                    format!("整数字面量 `{raw}` 超出 u64 范围"),
                );
                0
            }
        };

        // 后缀
        let suffix_start = self.pos;
        if self.peek().is_some_and(is_ident_start) {
            while let Some(c) = self.peek() {
                if is_ident_continue(c) {
                    self.bump();
                } else {
                    break;
                }
            }
            let suffix = &self.src[suffix_start..self.pos];
            if INT_SUFFIXES.contains(&suffix) {
                self.push(
                    TokenKind::Int {
                        value,
                        suffix: Some(suffix.to_string()),
                    },
                    start,
                );
            } else {
                let span = Span::new(start, self.pos);
                self.error(
                    codes::BAD_NUMBER,
                    span,
                    format!("未知的整数字面量后缀 `{suffix}`"),
                );
                self.push(
                    TokenKind::Int {
                        value,
                        suffix: None,
                    },
                    start,
                );
            }
            return;
        }

        self.push(
            TokenKind::Int {
                value,
                suffix: None,
            },
            start,
        );
    }

    // ------------------------------------------------------------------
    // 字符与字符串
    // ------------------------------------------------------------------

    fn char_literal(&mut self, start: usize) {
        let c = match self.peek() {
            None | Some('\n') => {
                let span = Span::new(start, self.pos);
                self.error(codes::UNTERMINATED_CHAR, span, "字符字面量没有闭合");
                self.push(TokenKind::Char('\0'), start);
                return;
            }
            Some('\'') => {
                self.bump();
                let span = Span::new(start, self.pos);
                self.error(codes::EMPTY_CHAR, span, "字符字面量不能为空");
                self.push(TokenKind::Char('\0'), start);
                return;
            }
            Some('\\') => {
                self.bump();
                match self.escape(start) {
                    Some(c) => c,
                    None => {
                        self.push(TokenKind::Char('\0'), start);
                        return;
                    }
                }
            }
            Some(c) => {
                self.bump();
                c
            }
        };

        if !self.eat('\'') {
            let span = Span::new(start, self.pos);
            self.error(codes::UNTERMINATED_CHAR, span, "字符字面量必须以 `'` 结尾");
        }
        self.push(TokenKind::Char(c), start);
    }

    fn string_literal(&mut self, start: usize) {
        let mut text = String::new();
        loop {
            match self.peek() {
                None => {
                    let span = Span::new(start, self.pos);
                    self.error(codes::UNTERMINATED_STR, span, "字符串没有闭合");
                    break;
                }
                Some('\n') => {
                    let span = Span::new(start, self.pos);
                    self.error(codes::UNTERMINATED_STR, span, "字符串不能跨行");
                    break;
                }
                Some('"') => {
                    self.bump();
                    break;
                }
                Some('\\') => {
                    self.bump();
                    match self.escape(start) {
                        Some(c) => text.push(c),
                        None => break,
                    }
                }
                Some(c) => {
                    self.bump();
                    text.push(c);
                }
            }
        }
        self.push(TokenKind::Str(text), start);
    }

    /// 解析一个转义（反斜杠已吃掉）。失败时已报诊断。
    fn escape(&mut self, open: usize) -> Option<char> {
        let Some(c) = self.bump() else {
            let span = Span::new(open, self.pos);
            self.error(codes::BAD_ESCAPE, span, "转义符后面什么都没有");
            return None;
        };
        Some(match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '0' => '\0',
            '\\' => '\\',
            '\'' => '\'',
            '"' => '"',
            other => {
                let span = Span::new(open, self.pos);
                self.error(codes::BAD_ESCAPE, span, format!("未知的转义 `\\{other}`"));
                return None;
            }
        })
    }

    // ------------------------------------------------------------------
    // 标点
    // ------------------------------------------------------------------

    fn punct(&mut self, c: char, start: usize) {
        use TokenKind::*;
        let kind = match c {
            '(' => LParen,
            ')' => RParen,
            '{' => LBrace,
            '}' => RBrace,
            '[' => LBracket,
            ']' => RBracket,
            ',' => Comma,
            ';' => Semi,
            '@' => At,
            '#' => Hash,
            '+' => {
                if self.eat('=') {
                    PlusEq
                } else {
                    Plus
                }
            }
            '*' => {
                if self.eat('=') {
                    StarEq
                } else {
                    Star
                }
            }
            '/' => {
                if self.eat('=') {
                    SlashEq
                } else {
                    Slash
                }
            }
            '%' => {
                if self.eat('=') {
                    PercentEq
                } else {
                    Percent
                }
            }
            '^' => Caret,
            ':' => {
                if self.eat(':') {
                    ColonColon
                } else {
                    Colon
                }
            }
            '.' => {
                if self.eat('.') {
                    DotDot
                } else {
                    Dot
                }
            }
            '-' => {
                if self.eat('>') {
                    Arrow
                } else if self.eat('=') {
                    MinusEq
                } else {
                    Minus
                }
            }
            '=' => {
                if self.eat('=') {
                    EqEq
                } else if self.eat('>') {
                    FatArrow
                } else {
                    Eq
                }
            }
            '!' => {
                if self.eat('=') {
                    Ne
                } else {
                    Bang
                }
            }
            '?' => Question,
            '<' => {
                if self.eat('=') {
                    Le
                } else if self.eat('<') {
                    Shl
                } else {
                    Lt
                }
            }
            '>' => {
                if self.eat('=') {
                    Ge
                } else if self.eat('>') {
                    Shr
                } else {
                    Gt
                }
            }
            // 逻辑与/或：`&&` / `||`（P0-11）。两个字符必须一起吃掉，
            // 否则 `a && b` 会被分成 `&` + `&b`（位与 + 取地址，静默错值）。
            '&' => {
                if self.eat('&') {
                    AmpAmp
                } else {
                    Amp
                }
            }
            '|' => {
                if self.eat('|') {
                    PipePipe
                } else {
                    Pipe
                }
            }
            other => {
                let span = Span::new(start, self.pos);
                self.error(codes::UNEXPECTED_CHAR, span, format!("非法字符 `{other}`"));
                return;
            }
        };
        self.push(kind, start);
    }
}

fn is_ident_start(c: char) -> bool {
    if c.is_ascii() {
        c == '_' || c.is_ascii_alphabetic()
    } else {
        c == '_' || c.is_alphabetic()
    }
}

fn is_ident_continue(c: char) -> bool {
    if c.is_ascii() {
        c == '_' || c.is_ascii_alphanumeric()
    } else {
        c == '_' || c.is_alphanumeric()
    }
}
