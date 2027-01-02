//! 语法分析（递归下降 + 优先级爬升）。
//!
//! 范围：**垂直切片需要的子集**（`docs/l1/slice-design.md`）。
//! 切片不用的语法（struct/enum/match/泛型/trait）暂不实现——
//! 但遇到时要报**明确错误**，不能静默跳过。

use crate::ast::*;
use crate::diag::{codes, Diagnostic};
use crate::lexer::{lex, LexResult};
use crate::span::Span;
use crate::token::{Token, TokenKind};

pub struct ParseResult {
    pub program: Program,
    pub diags: Vec<Diagnostic>,
    /// 与 `program.items` **一一对应**的文档注释（`///`，L6 余项 `lanc doc`）。
    /// 没有文档注释的项是 `None`。
    pub docs: Vec<Option<String>>,
}

/// 只解析一个表达式（给 `@{expr}` 用）。
pub fn parse_expr_only(src: &str) -> Option<Expr> {
    let lexed = crate::lexer::lex(src);
    let mut p = Parser {
        src,
        tokens: lexed.tokens,
        pos: 0,
        docs: Vec::new(),
        diags: lexed.diags.clone(),
        pending_gt: 0,
        depth: 0,
        const_arg_parens: 0,
    };
    p.skip_newlines();
    let e = p.parse_expr();
    p.skip_newlines();
    // `@{}` 里必须恰好是一个完整表达式：不能是 `a += b` / `a = b` 这种语句，
    // 也不能有 `a b` 之类的尾随内容。旧实现只看 parse_expr 是否报错，
    // 会把 `@{a += b}` 解析成 `a` 并静默丢掉 `+= b`（P0 静默错误）。
    if p.diags.is_empty() && p.at_end() {
        Some(e)
    } else {
        None
    }
}

/// 2027-01-01 GL-04f：拆分 `@{expr:spec}` 的表达式与格式说明符。
/// 只认**顶层**（不在 `()`/`[]`/`{}` 内、不在字符串/字符字面量内、不是 `::` 路径）的最后一个 `:`；
/// 返回 `(expr_src, Option<spec_src>)`（无顶层 `:` → 整个是表达式，无说明符）。
fn split_interp_spec(inner: &str) -> (String, Option<String>) {
    let chars: Vec<(usize, char)> = inner.char_indices().collect();
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut esc = false;
    let mut last_colon: Option<usize> = None;
    let mut i = 0usize;
    while i < chars.len() {
        let (byte_idx, c) = chars[i];
        if let Some(q) = quote {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ':' if depth == 0 => {
                if i + 1 < chars.len() && chars[i + 1].1 == ':' {
                    i += 2;
                    continue;
                }
                last_colon = Some(byte_idx);
            }
            _ => {}
        }
        i += 1;
    }
    if let Some(pos) = last_colon {
        (inner[..pos].to_string(), Some(inner[pos + 1..].to_string()))
    } else {
        (inner.to_string(), None)
    }
}

/// 2027-01-01 GL-04f：解析 `@{}` 格式说明符 v1——`[<|>][宽度][x|X|b]`（仅整数）。
/// 宽度 1..=64、空格填充；零填充/居中/自定义填充与 `Display` 未做（显式报错，不静默）。
fn parse_format_spec(src: &str) -> Result<crate::ast::FormatSpec, String> {
    use crate::ast::{FormatAlign, FormatRadix, FormatSpec};
    if src.is_empty() {
        return Err(
            "空格式说明符（`@{...:}`）；v1 支持 `[填充][<|>|^][0][宽度][.精度][x|X|b]`（整数/浮点）"
                .to_string(),
        );
    }
    let bytes = src.as_bytes();
    let mut i = 0usize;
    let mut fill = b' ';
    // 自定义填充：单字符 + 紧跟对齐说明符（Rust 风格 `:*^8` / `:0>5`）。
    if bytes.len() >= 2
        && matches!(bytes[1], b'<' | b'>' | b'^')
        && !matches!(bytes[0], b'<' | b'>' | b'^')
    {
        let c = bytes[0];
        if !(0x20..=0x7e).contains(&c) || c == b'{' || c == b'}' {
            return Err(format!(
                "填充字符必须是可打印 ASCII 且不能是花括号：`:{src}`"
            ));
        }
        fill = c;
        i = 1;
    }
    let mut align = FormatAlign::Right;
    match bytes.get(i) {
        Some(b'<') => {
            align = FormatAlign::Left;
            i += 1;
        }
        Some(b'>') => {
            i += 1;
        }
        Some(b'^') => {
            align = FormatAlign::Center;
            i += 1;
        }
        _ => {}
    }
    let mut zero = false;
    if i < bytes.len() && bytes[i] == b'0' {
        zero = true;
        i += 1;
    }
    let dstart = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let width = if i > dstart {
        let ds = &src[dstart..i];
        if ds.starts_with('0') {
            return Err(format!("格式宽度不能以 0 开头：`:{src}`"));
        }
        let w: u32 = ds
            .parse()
            .map_err(|_| format!("格式宽度不合法：`:{src}`"))?;
        if w == 0 || w > 64 {
            return Err(format!("格式宽度必须在 1..=64：`:{src}`"));
        }
        Some(w)
    } else {
        None
    };
    let mut precision = None;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let pstart = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == pstart {
            return Err(format!("精度说明符需要数字：`:{src}`"));
        }
        let ps = &src[pstart..i];
        if ps.len() > 1 && ps.starts_with('0') {
            return Err(format!("精度不能以 0 开头（`:.0` 除外）：`:{src}`"));
        }
        let pp: u32 = ps.parse().map_err(|_| format!("精度不合法：`:{src}`"))?;
        if pp > 9 {
            return Err(format!("精度必须在 0..=9：`:{src}`"));
        }
        precision = Some(pp);
    }
    let radix = match &src[i..] {
        "" => FormatRadix::Dec,
        "x" => FormatRadix::HexLower,
        "X" => FormatRadix::HexUpper,
        "b" => FormatRadix::Bin,
        _ => {
            return Err(format!(
                "未知格式说明符 `:{src}`（v1 支持 `[填充][<|>|^][0][宽度][.精度][x|X|b]`；整数仅进制/宽度/对齐/零填充/自定义填充，浮点仅 `.精度`；`Display` 未做）"
            ));
        }
    };
    if align != FormatAlign::Right && width.is_none() {
        return Err(format!("对齐说明符需要配合宽度：`:{src}`"));
    }
    if zero && width.is_none() {
        return Err(format!("零填充 `0` 需要配合宽度：`:{src}`"));
    }
    if zero && align != FormatAlign::Right {
        return Err(format!("零填充 `0` 只支持右对齐：`:{src}`"));
    }
    if zero && fill != b' ' {
        return Err(format!("自定义填充不能与零填充同时使用：`:{src}`"));
    }
    Ok(FormatSpec {
        radix,
        width,
        align,
        zero,
        fill,
        precision,
    })
}

pub fn parse(src: &str) -> ParseResult {
    parse_with_file(src, 0)
}

/// 与 [`parse`] 相同，但把所有 token/span 标成 `file`。
/// `.mans` 库用它把"库内偏移"和主文件区分开。
pub fn parse_with_file(src: &str, file: u32) -> ParseResult {
    let LexResult {
        mut tokens,
        mut diags,
    } = lex(src);
    for t in &mut tokens {
        t.span.file = file;
    }
    let mut parser = Parser {
        src,
        tokens,
        pos: 0,
        docs: Vec::new(),
        diags: Vec::new(),
        pending_gt: 0,
        depth: 0,
        const_arg_parens: 0,
    };
    let program = parser.parse_program();
    diags.extend(parser.diags);
    ParseResult {
        program,
        diags,
        docs: parser.docs,
    }
}

struct Parser<'a> {
    src: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    /// 顶层的文档注释，跟着下一个 item 走
    docs: Vec<Option<String>>,
    diags: Vec<Diagnostic>,
    /// `Cap<Mmio<u32>>` 的 `>>` 被词法拆成 `Shr` 后，多出来的 `>` 先记在这里
    pending_gt: usize,
    /// 当前块嵌套深度（D66 H3：防止递归下降打爆进程栈）
    depth: usize,
    /// OQ-U-06（2027-01-01）：const 泛型表达式括号深度——仅括号内启用比较与 `>>`，
    /// 避免与泛型闭合 `>`/`>>` 歧义（`Buffer<(N > 2) as usize>`、`Buffer<(N >> 1)>`）。
    const_arg_parens: usize,
}

impl<'a> Parser<'a> {
    // ------------------------------------------------------------------
    // 基础
    // ------------------------------------------------------------------

    fn peek(&self) -> &TokenKind {
        &self.tokens[self.pos.min(self.tokens.len() - 1)].kind
    }

    fn peek_at(&self, n: usize) -> &TokenKind {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)].kind
    }

    fn span(&self) -> Span {
        self.tokens[self.pos.min(self.tokens.len() - 1)].span
    }

    fn prev_span(&self) -> Span {
        self.tokens[self.pos.saturating_sub(1)].span
    }

    /// 吃掉一个 `>`；遇到 `>>`（嵌套泛型闭合）时拆开：吃掉一个、余下一个记 pending。
    fn eat_gt(&mut self) -> bool {
        if self.pending_gt > 0 {
            self.pending_gt -= 1;
            return true;
        }
        if self.eat(&TokenKind::Gt) {
            return true;
        }
        if self.at(&TokenKind::Shr) {
            self.bump();
            self.pending_gt += 1;
            return true;
        }
        false
    }

    /// B5-R16（GAP-25）：`bump` 改为**移动**当前 token 的 `kind`（`mem::replace` 占位 `Eof`，`span` 保留给
    /// `prev_span`）——旧实现每次 `self.peek().clone()`：readall 40k ≈ 数十万 token，其中 `Ident(String)` 每次
    /// 消费都克隆一份堆串。解析器只前进/不回溯（`self.pos` 仅 `+= 1`；`peek_at(n)` 只看 `n>=1` 的未来 token；
    /// 进度守卫用 `before = self.pos` 比较），故已消费 token 的 kind 之后不会再读。错误计数/诊断/输入校验不变。
    fn bump(&mut self) -> TokenKind {
        let idx = self.pos.min(self.tokens.len() - 1);
        let kind = std::mem::replace(&mut self.tokens[idx].kind, TokenKind::Eof);
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        kind
    }

    fn at(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(self.peek()) == std::mem::discriminant(kind)
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokenKind, what: &str) -> bool {
        if self.eat(kind) {
            return true;
        }
        let span = self.span();
        let got = self.peek().describe();
        self.diags.push(
            Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                format!("这里需要{what}，却看到{got}"),
            )
            .with_help("检查括号/冒号是否配对"),
        );
        false
    }

    fn at_end(&self) -> bool {
        matches!(self.peek(), TokenKind::Eof)
    }

    /// 跳过换行与文档注释。
    ///
    /// 顶层 item 的文档注释由 `parse_program` **先**收走；走到这里说明它出现在
    /// 别的层级（函数体里、`use` 之间），`lanc doc` 不为那些位置生成文档，直接丢。
    fn skip_newlines(&mut self) {
        while matches!(self.peek(), TokenKind::Newline | TokenKind::DocComment(_)) {
            self.bump();
        }
    }

    /// 越过换行看下一个有效 token 是不是 `}`。
    ///
    /// 尾表达式后面通常跟着换行再 `}`，不能只看紧邻 token。
    fn at_rbrace_after_newlines(&self) -> bool {
        let mut i = self.pos;
        while i + 1 < self.tokens.len() {
            match &self.tokens[i].kind {
                TokenKind::Newline => i += 1,
                TokenKind::RBrace => return true,
                _ => return false,
            }
        }
        false
    }

    /// 跳过到下一个换行（语句级错误恢复：一个手误只报一条）。
    fn recover_to_newline(&mut self) {
        while !self.at_end() && !self.at(&TokenKind::Newline) {
            self.bump();
        }
        self.skip_newlines();
    }

    /// 属性名：标识符，**或允许作为属性名的关键字**。
    ///
    /// 规划 §5.4 / §17.8-23 要求内核 `unsafe` 带 `#[unsafe(reason = "...")]`，
    /// 而 `unsafe` 是关键字，普通 `ident()` 解析不了（见测试 I-04）。
    fn attr_name(&mut self) -> Option<String> {
        if matches!(self.peek(), TokenKind::Unsafe) {
            self.bump();
            return Some("unsafe".to_string());
        }
        self.ident("属性名")
    }

    fn ident(&mut self, what: &str) -> Option<String> {
        // B5-R17：先判种类再 `bump()` 移动（避免克隆 `Ident(String)`）。
        if matches!(self.peek(), TokenKind::Ident(_)) {
            if let TokenKind::Ident(name) = self.bump() {
                return Some(name);
            }
        }
        {
            let span = self.span();
            let got = self.peek().describe();
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                format!("这里需要{what}，却看到{got}"),
            ));
            None
        }
    }

    /// GL-11a（2027-01-02）：`offset_of` 字段路径段。`0.1` 在表达式词法里是一个 Float token；
    /// 在路径位置按源码原文拆成数字段（保留 `1.0` 的尾 `.0`，不能用 f64 反推）。仅接受
    /// 纯整数 `.` 数字（可多段）且无后缀；其他 Float 交给调用方报字段名错误。
    fn offset_path_segment(&mut self) -> Option<String> {
        match self.peek().clone() {
            TokenKind::Ident(name) => {
                self.bump();
                Some(name)
            }
            TokenKind::Int {
                value,
                suffix: None,
            } => {
                self.bump();
                Some(value.to_string())
            }
            TokenKind::Float { suffix: None, .. } => {
                let span = self.span();
                let raw = self.src[span.start..span.end].to_string();
                let parts: Vec<&str> = raw.split('.').collect();
                let valid = parts.len() >= 2
                    && parts.iter().all(|p| {
                        !p.is_empty()
                            && p.bytes().all(|b| b.is_ascii_digit())
                            && p.parse::<u64>().is_ok()
                    });
                if valid {
                    self.bump();
                    Some(parts.join("."))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    // ------------------------------------------------------------------
    // 项
    // ------------------------------------------------------------------

    fn parse_program(&mut self) -> Program {
        let mut items = Vec::new();
        let mut docs: Vec<Option<String>> = Vec::new();
        let mut pending_doc: Option<String> = None;
        loop {
            // 先收文档注释（`///`）：它们跟着**下一个** item 走。
            // 这里显式看 token，不能靠 `skip_newlines()`——那里会把文档注释当噪声丢掉。
            loop {
                match self.peek().clone() {
                    TokenKind::DocComment(text) => {
                        self.bump();
                        pending_doc = Some(match pending_doc {
                            Some(prev) => format!("{prev}\n{text}"),
                            None => text,
                        });
                    }
                    TokenKind::Newline => {
                        self.bump();
                    }
                    _ => break,
                }
            }
            self.skip_newlines();
            if self.at_end() {
                break;
            }

            let before = self.pos;
            let attrs = self.parse_attrs();
            // 属性通常独占一行：`#[entry]` 换行后才是 `fn`
            self.skip_newlines();

            if self.at(&TokenKind::Use) {
                items.push(Item::Use(self.parse_use()));
            } else if self.at(&TokenKind::Const) && matches!(self.peek_at(1), TokenKind::Fn) {
                // GL-11a 主线 R11（2026-12-19）：`const fn`（受限常量函数；05/08 §5.7）。
                self.bump(); // `const`
                items.push(Item::Fn(self.parse_fn(attrs, true)));
            } else if self.at(&TokenKind::Const) {
                items.push(Item::Const(self.parse_const(attrs)));
            } else if self.at(&TokenKind::Static) {
                let start = self.span();
                self.bump();
                let mut mutable = false;
                if self.at(&TokenKind::Mut) {
                    self.bump();
                    mutable = true;
                }
                let name = self.ident("static 的名字").unwrap_or_default();
                self.expect(&TokenKind::Colon, "`:`");
                let ty = self.parse_type();
                self.expect(&TokenKind::Eq, "`=`");
                let init = self.parse_expr();
                let span = start.merge(self.prev_span());
                self.skip_newlines();
                items.push(Item::Static {
                    name,
                    ty,
                    init,
                    mutable,
                    attrs,
                    span,
                });
            } else if self.at(&TokenKind::Struct) {
                items.push(Item::Struct(self.parse_struct(attrs)));
            } else if self.at(&TokenKind::Enum) {
                items.push(Item::Enum(self.parse_enum(attrs)));
            } else if self.at(&TokenKind::Trait) {
                items.push(Item::Trait(self.parse_trait(attrs)));
            } else if self.at(&TokenKind::Impl) {
                items.push(Item::Impl(self.parse_impl(attrs)));
            } else if self.extern_block_ahead() {
                let mut decls = self.parse_extern_block();
                items.append(&mut decls);
            } else if self.starts_fn() {
                items.push(Item::Fn(self.parse_fn(attrs, false)));
            } else {
                let span = self.span();
                let got = self.peek().describe();
                self.diags.push(
                    Diagnostic::error(
                        codes::EXPECTED_ITEM,
                        span,
                        format!("这里需要 `fn` / `use` / `const`，却看到{got}"),
                    )
                    .with_help("L1 只实现了切片的语法子集"),
                );
                self.recover_to_newline();
                items.push(Item::Error);
            }

            // 文档注释按 item 对齐：每 push 一个 item 就 push 一条 doc（没有则 None）
            while docs.len() < items.len() {
                docs.push(pending_doc.take());
            }

            if self.pos == before {
                self.bump();
            }
        }
        self.docs = docs;
        Program { items }
    }

    /// `struct Name { a: T, b: U }`——逗号或换行分隔，两种都收。
    /// L8c G1：声明里的类型参数列表 `<T, U>`（只收集名字；语义留给 resolver）
    /// 解析 `Trait<A, B>` 的泛型实参（当前 token 为 `<` 时消费到 `>`；否则返回空）。
    fn parse_generic_type_args(&mut self) -> Vec<Type> {
        let mut args = Vec::new();
        if !self.at(&TokenKind::Lt) {
            return args;
        }
        self.bump();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Gt) || self.at_end() {
                break;
            }
            args.push(self.parse_generic_arg());
            if self.pending_gt > 0 {
                break;
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        if !self.eat_gt() {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                self.span(),
                "这里需要 `>`",
            ));
        }
        args
    }

    /// 当前位于 `<`：解析 turbofish 类型/const 实参列表直到 `>`。
    fn parse_turbofish_args(&mut self) -> Vec<Type> {
        let mut args = Vec::new();
        if !self.eat(&TokenKind::Lt) {
            return args;
        }
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Gt) || self.at_end() {
                break;
            }
            args.push(self.parse_generic_arg());
            if self.pending_gt > 0 {
                break;
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        if !self.eat_gt() {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                self.span(),
                "这里需要 `>`",
            ));
        }
        args
    }

    fn parse_type_params(&mut self) -> Vec<TypeParam> {
        let mut params = Vec::new();
        if !self.at(&TokenKind::Lt) {
            return params;
        }
        self.bump();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::Gt) || self.at_end() {
                break;
            }
            // OQ-U-06：const 泛型参数 `const N: usize`（v1 只支持 usize；值参与类型身份与单态化）
            if self.at(&TokenKind::Const) {
                let pspan = self.span();
                self.bump(); // const
                let pname = self.ident("const 参数名").unwrap_or_default();
                if !self.eat(&TokenKind::Colon) {
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        self.span(),
                        "`const` 类型参数需要类型标注，例如 `const N: usize`",
                    ));
                }
                let ty_span = self.span();
                let ty = self.parse_type();
                // 2027-01-01 GL-11a：const 参数类型扩到 `usize`/`bool`/`char`；2027-01-02 起含
                // 无符号/有符号整数与浮点 `f32`/`f64`（值参与类型身份与单态化）。
                let supported = matches!(
                    &ty,
                    Type::Scalar(ScalarTy::Usize)
                        | Type::Scalar(ScalarTy::U8)
                        | Type::Scalar(ScalarTy::U16)
                        | Type::Scalar(ScalarTy::U32)
                        | Type::Scalar(ScalarTy::U64)
                        | Type::Scalar(ScalarTy::I8)
                        | Type::Scalar(ScalarTy::I16)
                        | Type::Scalar(ScalarTy::I32)
                        | Type::Scalar(ScalarTy::I64)
                        | Type::Scalar(ScalarTy::Isize)
                        | Type::Scalar(ScalarTy::F32)
                        | Type::Scalar(ScalarTy::F64)
                        | Type::Scalar(ScalarTy::Bool)
                        | Type::Scalar(ScalarTy::Char)
                ) || matches!(&ty, Type::Named(n) if !matches!(n.as_str(), "i128" | "u128"));
                if !supported {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            ty_span,
                            "const 泛型参数目前只支持 `usize`/`isize`/`u8`/`u16`/`u32`/`u64`/`i8`/`i16`/`i32`/`i64`/`f32`/`f64`/`bool`/`char` 或用户结构体/枚举类型（`const E: K`）（OQ-U-06）",
                        )
                        .with_help(
                            "写成 `const N: usize`、`const S: isize`、`const U: u8`/`u16`/`u32`/`u64`、`const I: i8`/`i16`/`i32`/`i64`、`const F: f32`/`f64`、`const B: bool`、`const C: char` 或 `const E: K`（K 为结构体/枚举类型）",
                        ),
                    );
                }
                // GL-11a（2027-01-01）：const 泛型默认值 `const N: usize = 4`（缺实参时由 mono 求值填入）。
                let mut default = None;
                if self.eat(&TokenKind::Eq) {
                    default = Some(self.parse_const_arg_expr());
                }
                params.push(TypeParam {
                    name: pname,
                    bounds: Vec::new(),
                    is_const: true,
                    const_ty: Some(ty),
                    default_ty: None,
                    default,
                    span: pspan,
                });
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                continue;
            }
            let pspan = self.span();
            match self.ident("类型参数名") {
                Some(n) => {
                    // GL-04b：`T: Copy + Send`（v1 约束名 Copy/Send/Sync；未知约束由 mono 报）
                    let mut bounds = Vec::new();
                    if self.eat(&TokenKind::Colon) {
                        loop {
                            self.skip_newlines();
                            match self.ident("约束名") {
                                Some(b) => {
                                    let bspan = self.prev_span();
                                    let args = self.parse_generic_type_args();
                                    bounds.push(TraitBound {
                                        name: b,
                                        args,
                                        span: bspan,
                                    });
                                }
                                None => break,
                            }
                            if !self.eat(&TokenKind::Plus) {
                                break;
                            }
                        }
                    }
                    // GL-11a（2027-01-01）：类型参数默认值 `T = i64`/`U = T`/`V = Buf<T>`（缺实参时由 mono 绑定；
                    // 可引用前面已绑定的类型参数/const 参数）。函数/impl 的类型参数默认值由 mono 明确拒绝。
                    let default_ty = if self.eat(&TokenKind::Eq) {
                        Some(self.parse_type())
                    } else {
                        None
                    };
                    params.push(TypeParam {
                        name: n,
                        bounds,
                        is_const: false,
                        const_ty: None,
                        default_ty,
                        default: None,
                        span: pspan,
                    });
                }
                None => break,
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        if !self.eat_gt() {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                self.span(),
                "这里需要 `>`",
            ));
        }
        params
    }
    fn parse_struct(&mut self, attrs: Vec<Attr>) -> StructDecl {
        let start = self.span();
        self.bump(); // struct

        let name = self.ident("结构体名").unwrap_or_default();
        let type_params = self.parse_type_params();

        let mut fields = Vec::new();
        // B2-R8：元组结构体 `struct Pair(T1, T2)`——按位置字段名为 `"0"`/`"1"`…（≥1 项；可尾逗号）。
        // 之后 `Pair(a, b)` 构造、`p.0` 字段访问/赋值/借用/move/drop 全部走既有结构体路径（字段名即数字串）。
        if self.at(&TokenKind::LParen) {
            self.bump();
            let mut idx = 0usize;
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RParen) || self.at_end() {
                    break;
                }
                let fstart = self.span();
                let ty = self.parse_type();
                let span = fstart.merge(self.prev_span());
                fields.push(FieldDecl {
                    name: idx.to_string(),
                    ty,
                    bit_width: None,
                    span,
                });
                idx += 1;
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "`)`");
            if fields.is_empty() {
                let span = start.merge(self.prev_span());
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    span,
                    "元组结构体至少需要 1 个字段（`struct S(T1, T2)`）",
                ));
            }
        } else if self.expect(&TokenKind::LBrace, "`{`") {
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RBrace) || self.at_end() {
                    break;
                }

                let fstart = self.span();
                let Some(fname) = self.ident("字段名") else {
                    break;
                };
                self.expect(&TokenKind::Colon, "`:`");
                let ty = self.parse_type();
                // OQ-U-05：位域字段 `name: u8 : N`（显式基类型 + 位宽；v1 仅无符号整数基类型）
                let mut bit_width = None;
                if self.eat(&TokenKind::Colon) {
                    let w = self.parse_const_arg_expr();
                    match &ty {
                        Type::Scalar(sk)
                            if matches!(
                                sk,
                                ScalarTy::U8 | ScalarTy::U16 | ScalarTy::U32 | ScalarTy::U64
                            ) =>
                        {
                            let bits = match sk {
                                ScalarTy::U8 => 8u64,
                                ScalarTy::U16 => 16,
                                ScalarTy::U32 => 32,
                                _ => 64,
                            };
                            match &w {
                                Expr::Int { value, .. } => {
                                    if *value == 0 || *value > bits {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::UNSUPPORTED,
                                                w.span(),
                                                format!(
                                                    "位域 `{fname}` 的宽度 `{value}` 必须在 1..={bits}（基类型 `{}`）",
                                                    sk.as_str()
                                                ),
                                            )
                                            .with_help("位宽为 0 或超过基类型位宽都不合法；OQ-U-05 v1 只支持 u8/u16/u32/u64 基类型"),
                                        );
                                    }
                                }
                                Expr::Unary { op: UnOp::Neg, .. } => {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            w.span(),
                                            format!(
                                                "位域 `{fname}` 的宽度必须是非负整数（1..={bits}）"
                                            ),
                                        )
                                        .with_help("位宽为 0 或负数不合法"),
                                    );
                                }
                                _ => {}
                            }
                        }
                        _ => {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    fstart.merge(self.prev_span()),
                                    format!(
                                        "位域 `{fname}` 的基类型必须是无符号整数 `u8`/`u16`/`u32`/`u64`"
                                    ),
                                )
                                .with_help("写成 `field: u8 : 3`；有符号/浮点/引用/结构体等基类型不支持"),
                            );
                        }
                    }
                    bit_width = Some(w);
                }
                let span = fstart.merge(self.prev_span());
                fields.push(FieldDecl {
                    name: fname,
                    ty,
                    bit_width,
                    span,
                });

                // 逗号可选：换行也能分隔
                let _ = self.eat(&TokenKind::Comma);
            }
            self.expect(&TokenKind::RBrace, "`}`");
        }

        let span = start.merge(self.prev_span());
        StructDecl {
            attrs,
            name,
            type_params,
            fields,
            span,
        }
    }

    /// `enum E { A, B(u32), C(u64, bool) }`
    fn parse_enum(&mut self, attrs: Vec<Attr>) -> EnumDecl {
        let start = self.span();
        self.bump(); // enum

        let name = self.ident("枚举名").unwrap_or_default();
        let type_params = self.parse_type_params();

        let mut variants = Vec::new();
        if self.expect(&TokenKind::LBrace, "`{`") {
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RBrace) || self.at_end() {
                    break;
                }

                let vstart = self.span();
                let Some(vname) = self.ident("变体名") else {
                    break;
                };

                let mut fields = Vec::new();
                if self.at(&TokenKind::LParen) {
                    self.bump();
                    loop {
                        self.skip_newlines();
                        if self.at(&TokenKind::RParen) || self.at_end() {
                            break;
                        }
                        fields.push(self.parse_type());
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RParen, "`)`");
                }

                let span = vstart.merge(self.prev_span());
                variants.push(VariantDecl {
                    name: vname,
                    fields,
                    span,
                });

                let _ = self.eat(&TokenKind::Comma);
            }
            self.expect(&TokenKind::RBrace, "`}`");
        }

        let span = start.merge(self.prev_span());
        EnumDecl {
            attrs,
            name,
            type_params,
            variants,
            span,
        }
    }

    fn starts_fn(&self) -> bool {
        match self.peek() {
            TokenKind::Fn => true,
            // GL-11a R11：`const fn`（仅 `const` 后紧跟 `fn`；`const NAME: ...` 仍走常量声明）
            TokenKind::Const => matches!(self.peek_at(1), TokenKind::Fn),
            TokenKind::Unsafe => matches!(self.peek_at(1), TokenKind::Fn),
            TokenKind::Extern => true,
            _ => false,
        }
    }

    fn parse_attrs(&mut self) -> Vec<Attr> {
        let mut attrs = Vec::new();
        while self.at(&TokenKind::Hash) {
            let start = self.span();
            self.bump();
            if !self.expect(&TokenKind::LBracket, "`[`") {
                self.recover_to_newline();
                break;
            }

            let Some(name) = self.attr_name() else {
                self.recover_to_newline();
                break;
            };

            let mut args = Vec::new();
            if self.at(&TokenKind::LParen) {
                self.bump();
                self.parse_attr_args(&mut args);
                self.expect(&TokenKind::RParen, "`)`");
            }

            self.expect(&TokenKind::RBracket, "`]`");
            let span = start.merge(self.prev_span());
            attrs.push(Attr { name, args, span });
            // 属性可以叠写（每行一个）：`#[unsafe(reason = "...")]` + `#[interrupt(0)]`
            // 需要同时出现在一个 handler 上（ISR-9）。属性之间允许换行。
            self.skip_newlines();
        }
        attrs
    }

    fn parse_attr_args(&mut self, out: &mut Vec<AttrArg>) {
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RParen) || self.at_end() {
                return;
            }

            let start = self.span();
            // 位置参数允许整数字面量：`#[interrupt(0)]`（设计文档 docs/l5b §3、§4）。
            // 属性参数只存文本，不需要完整表达式求值。
            let name = if let TokenKind::Int { value, .. } = self.peek().clone() {
                self.bump();
                value.to_string()
            } else if let TokenKind::Str(s) = self.peek().clone() {
                // 位置字符串：`#[link_section(".data")]`
                self.bump();
                s
            } else {
                let Some(name) = self.ident("属性参数") else {
                    return;
                };
                name
            };

            let mut value = None;

            if self.at(&TokenKind::LParen) {
                // 嵌套：`align(16)`
                self.bump();
                let mut inner = Vec::new();
                self.parse_attr_args(&mut inner);
                self.expect(&TokenKind::RParen, "`)`");
                if let Some(first) = inner.first() {
                    value = Some(first.name.clone());
                }
            } else if self.at(&TokenKind::Eq) {
                self.bump();
                value = self.attr_value();
            }

            let span = start.merge(self.prev_span());
            out.push(AttrArg { name, value, span });

            if !self.eat(&TokenKind::Comma) {
                return;
            }
        }
    }

    fn attr_value(&mut self) -> Option<String> {
        match self.peek().clone() {
            TokenKind::Str(s) => {
                self.bump();
                Some(s)
            }
            TokenKind::Ident(s) => {
                self.bump();
                Some(s)
            }
            TokenKind::Int { value, suffix } => {
                self.bump();
                Some(match suffix {
                    Some(s) => format!("{value}{s}"),
                    None => value.to_string(),
                })
            }
            TokenKind::True => {
                self.bump();
                Some("true".to_string())
            }
            TokenKind::False => {
                self.bump();
                Some("false".to_string())
            }
            other => {
                let span = self.span();
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    span,
                    format!("属性值需要字面量，却看到{}", other.describe()),
                ));
                None
            }
        }
    }

    /// `if` / `if let` 共用的 `else` 解析：`else if ...` → 嵌套 `parse_stmt`（可为 `If`/`IfLet`）；
    /// `else { ... }` → 包成 `If { cond: true, then: block }`（AST 无 Block 语句）。
    fn parse_else_tail(&mut self) -> Option<Box<Stmt>> {
        if !self.at(&TokenKind::Else) {
            return None;
        }
        let estart = self.span();
        self.bump();
        self.skip_newlines();
        if self.at(&TokenKind::If) {
            return Some(Box::new(self.parse_stmt()));
        }
        let block = self.parse_block();
        let span = estart.merge(self.prev_span());
        Some(Box::new(Stmt::If {
            cond: Expr::Bool(true, estart),
            then: block,
            otherwise: None,
            span,
        }))
    }

    fn parse_use(&mut self) -> UseDecl {
        let start = self.span();
        self.bump(); // use
        let mut path = Vec::new();

        if let Some(first) = self.ident("库名") {
            path.push(first);
            while self.eat(&TokenKind::ColonColon) {
                match self.ident("路径段") {
                    Some(seg) => path.push(seg),
                    None => break,
                }
            }
        }

        let span = start.merge(self.prev_span());
        UseDecl { path, span }
    }

    fn parse_const(&mut self, attrs: Vec<Attr>) -> ConstDecl {
        let start = self.span();
        self.bump(); // const

        let name = self.ident("常量名").unwrap_or_default();
        self.expect(&TokenKind::Colon, "`:`");
        let ty = self.parse_type();

        let value = if self.eat(&TokenKind::Eq) {
            self.parse_expr()
        } else {
            let span = self.span();
            self.diags.push(
                Diagnostic::error(codes::EXPECTED_TOKEN, span, "`const` 需要初始值")
                    .with_help("写成 `const NAME: T = expr`"),
            );
            Expr::Error(span)
        };

        let span = start.merge(self.prev_span());
        ConstDecl {
            attrs,
            name,
            ty,
            value,
            span,
        }
    }

    /// `extern "C" { fn ... }`：块里全是**声明**（没有函数体）。
    fn extern_block_ahead(&self) -> bool {
        self.at(&TokenKind::Extern)
            && matches!(self.peek_at(1), TokenKind::Str(_))
            && matches!(self.peek_at(2), TokenKind::LBrace)
    }

    fn parse_extern_block(&mut self) -> Vec<Item> {
        self.bump(); // extern
        self.bump(); // "C"
        self.expect(&TokenKind::LBrace, "`{`");
        let mut out = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RBrace) || self.at_end() {
                break;
            }
            let attrs = self.parse_attrs();
            self.skip_newlines();
            let start = self.span();
            if !self.eat(&TokenKind::Fn) {
                let span = self.span();
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_ITEM,
                    span,
                    "`extern \"C\" { ... }` 里只能放 `fn` 声明",
                ));
                self.recover_to_newline();
                continue;
            }
            let name = self.ident("函数名").unwrap_or_default();
            let mut params = Vec::new();
            if self.expect(&TokenKind::LParen, "`(`") {
                loop {
                    self.skip_newlines();
                    if self.at(&TokenKind::RParen) || self.at_end() {
                        break;
                    }
                    let pstart = self.span();
                    let Some(pname) = self.ident("参数名") else {
                        break;
                    };
                    self.expect(&TokenKind::Colon, "`:`");
                    let ty = self.parse_type();
                    let pspan = pstart.merge(self.prev_span());
                    params.push(Param {
                        name: pname,
                        ty,
                        span: pspan,
                    });
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "`)`");
            }
            let ret = if self.at(&TokenKind::LBrace)
                || self.at(&TokenKind::Newline)
                || self.at(&TokenKind::RBrace)
                || self.at_end()
            {
                None
            } else {
                Some(self.parse_type())
            };
            let span = start.merge(self.prev_span());
            out.push(Item::Fn(FnDecl {
                attrs,
                type_params: Vec::new(),
                is_const: false,
                is_unsafe: false,
                abi: Some("C".to_string()),
                name,
                receiver: None,
                params,
                ret,
                body: Block {
                    stmts: Vec::new(),
                    tail: None,
                    span,
                },
                is_decl: true,
                span,
            }));
        }
        self.expect(&TokenKind::RBrace, "`}`");
        out
    }

    fn parse_fn(&mut self, attrs: Vec<Attr>, is_const: bool) -> FnDecl {
        let start = self.span();

        let is_unsafe = self.eat(&TokenKind::Unsafe);

        let mut abi = None;
        if self.eat(&TokenKind::Extern) {
            if let TokenKind::Str(s) = self.peek().clone() {
                self.bump();
                abi = Some(s);
            } else {
                let span = self.span();
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    span,
                    "`extern` 后面需要 ABI 字符串，例如 `extern \"C\"`",
                ));
            }
        }

        self.expect(&TokenKind::Fn, "`fn`");
        let name = self.ident("函数名").unwrap_or_default();
        let type_params = self.parse_type_params();

        let (receiver, params) = self.parse_params();

        // 返回类型：紧跟参数表；`{`、换行、`}` 或 EOF 表示没有
        // （`extern "C" fn exit(code: i32)` 作为块/文件最后一项时，后面直接是 `}`/EOF）
        let ret = if self.at(&TokenKind::LBrace)
            || self.at(&TokenKind::Newline)
            || self.at(&TokenKind::RBrace)
            || self.at_end()
        {
            None
        } else {
            Some(self.parse_type())
        };

        // `extern "C" fn f(...) Ret` 可以只有声明、没有 `{}`。
        // 找下一个非换行 token：是 `{` 才算有函数体。
        let mut k = 0usize;
        while matches!(self.peek_at(k), TokenKind::Newline) {
            k += 1;
        }
        let has_body = matches!(self.peek_at(k), TokenKind::LBrace);
        let is_decl = abi.is_some() && !has_body;
        let body = if is_decl {
            Block {
                stmts: Vec::new(),
                tail: None,
                span: start.merge(self.prev_span()),
            }
        } else {
            self.parse_block()
        };
        let span = start.merge(self.prev_span());

        FnDecl {
            attrs,
            type_params,
            is_const,
            is_unsafe,
            abi,
            name,
            receiver,
            params,
            ret,
            body,
            is_decl,
            span,
        }
    }

    /// 解析参数表 `(` ... `)`；顺带识别方法接收者 `self` / `&self` / `&mut self`（D19/D65）。
    ///
    /// 返回 `(receiver, 普通参数)`。接收者只允许出现在参数表第一个位置。
    fn parse_params(&mut self) -> (Option<Receiver>, Vec<Param>) {
        let mut receiver = None;
        let mut params = Vec::new();
        if !self.expect(&TokenKind::LParen, "`(`") {
            return (receiver, params);
        }
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RParen) || self.at_end() {
                break;
            }

            let pstart = self.span();
            // `&self` / `&mut self`
            if self.at(&TokenKind::Amp) {
                self.bump();
                let mutable = self.eat(&TokenKind::Mut);
                if matches!(self.peek(), TokenKind::Ident(n) if n == "self") {
                    self.bump();
                    if receiver.is_some() {
                        self.diags.push(Diagnostic::error(
                            codes::EXPECTED_ITEM,
                            pstart.merge(self.prev_span()),
                            "方法只能有一个接收者（`self` / `&self` / `&mut self`）",
                        ));
                    } else {
                        receiver = Some(if mutable {
                            Receiver::RefMut
                        } else {
                            Receiver::Ref
                        });
                    }
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                    continue;
                }
                let span = pstart.merge(self.prev_span());
                self.diags.push(
                    Diagnostic::error(
                        codes::EXPECTED_ITEM,
                        span,
                        "参数必须写成 `名字: 类型`；接收者只能是 `self` / `&self` / `&mut self`",
                    )
                    .with_help("例如 `fn len(&self) -> usize`；普通参数写 `x: i64`"),
                );
                break;
            }

            let Some(pname) = self.ident("参数名") else {
                break;
            };
            // 裸 `self`（按值接收者）
            if pname == "self" {
                if receiver.is_some() {
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_ITEM,
                        pstart.merge(self.prev_span()),
                        "方法只能有一个接收者（`self` / `&self` / `&mut self`）",
                    ));
                } else {
                    receiver = Some(Receiver::Value);
                }
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
                continue;
            }
            self.expect(&TokenKind::Colon, "`:`");
            let ty = self.parse_type();
            let pspan = pstart.merge(self.prev_span());
            params.push(Param {
                name: pname,
                ty,
                span: pspan,
            });

            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)`");
        (receiver, params)
    }

    /// `trait Name { fn m(&self, ...) Ret ... }`（D65：v1 只有方法签名）
    fn parse_trait(&mut self, attrs: Vec<Attr>) -> TraitDecl {
        let start = self.span();
        self.bump(); // trait
        let name = self.ident("trait 名字").unwrap_or_default();
        let type_params = self.parse_type_params();
        let mut methods = Vec::new();
        if self.expect(&TokenKind::LBrace, "`{`") {
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RBrace) || self.at_end() {
                    break;
                }
                let before = self.pos;
                if self.starts_fn() {
                    methods.push(self.parse_method_sig());
                } else {
                    let span = self.span();
                    let got = self.peek().describe();
                    self.diags.push(
                        Diagnostic::error(
                            codes::EXPECTED_ITEM,
                            span,
                            format!("`trait` 里目前只支持 `fn` 方法（可带默认实现），却看到{got}"),
                        )
                        .with_help(
                            "v1 的 trait 暂不支持关联类型/关联常量；默认方法仅支持非泛型 trait",
                        ),
                    );
                    self.recover_to_newline();
                }
                if self.pos == before {
                    self.bump();
                }
            }
            self.expect(&TokenKind::RBrace, "`}`");
        }
        TraitDecl {
            attrs,
            name,
            type_params,
            methods,
            span: start.merge(self.prev_span()),
        }
    }

    /// trait 里的一条方法签名（没有函数体）。
    fn parse_method_sig(&mut self) -> MethodSig {
        let start = self.span();
        let is_unsafe = self.eat(&TokenKind::Unsafe);
        self.expect(&TokenKind::Fn, "`fn`");
        let name = self.ident("方法名").unwrap_or_default();
        let type_params = self.parse_type_params();
        let (receiver, params) = self.parse_params();
        let ret = if self.at(&TokenKind::LBrace)
            || self.at(&TokenKind::Newline)
            || self.at(&TokenKind::RBrace)
        {
            None
        } else {
            Some(self.parse_type())
        };
        let mut k = 0usize;
        while matches!(self.peek_at(k), TokenKind::Newline) {
            k += 1;
        }
        let body = if matches!(self.peek_at(k), TokenKind::LBrace) {
            for _ in 0..k {
                self.bump();
            }
            Some(self.parse_block())
        } else {
            None
        };
        MethodSig {
            name,
            is_unsafe,
            body,
            type_params,
            receiver,
            params,
            ret,
            span: start.merge(self.prev_span()),
        }
    }

    /// `impl Trait for Type { ... }` / `impl Type { ... }`（D65：语法先落地）
    fn parse_impl(&mut self, attrs: Vec<Attr>) -> ImplDecl {
        let start = self.span();
        self.bump(); // impl
        let type_params = self.parse_type_params();
        self.skip_newlines();
        let first = self.ident("trait 名或类型名").unwrap_or_default();
        self.skip_newlines();
        let (trait_name, trait_args, self_ty) = if self.eat(&TokenKind::For) {
            (Some(first), Vec::new(), self.parse_type())
        } else if self.at(&TokenKind::Lt) {
            // `impl<T> Pair<T>`（固有泛型）或 `impl<T> Show<T> for Pair<T>`（泛型 trait impl）
            let args = self.parse_generic_type_args();
            self.skip_newlines();
            if self.eat(&TokenKind::For) {
                (Some(first), args, self.parse_type())
            } else {
                (None, Vec::new(), Type::Generic { name: first, args })
            }
        } else {
            (None, Vec::new(), Type::Named(first))
        };
        self.skip_newlines();
        let mut methods = Vec::new();
        if self.expect(&TokenKind::LBrace, "`{`") {
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RBrace) || self.at_end() {
                    break;
                }
                let before = self.pos;
                let mattrs = self.parse_attrs();
                self.skip_newlines();
                if self.starts_fn() {
                    // 2027-01-02 GL-11a：`impl` 内 `const fn` 方法（`const` 后紧跟 `fn`）。
                    let is_const = self.at(&TokenKind::Const);
                    if is_const {
                        self.bump();
                    }
                    methods.push(self.parse_fn(mattrs, is_const));
                } else {
                    let span = self.span();
                    let got = self.peek().describe();
                    self.diags.push(
                        Diagnostic::error(
                            codes::EXPECTED_ITEM,
                            span,
                            format!("`impl` 里目前只支持 `fn` 方法，却看到{got}"),
                        )
                        .with_help("v1 的 impl 没有关联类型/关联常量/嵌套 impl"),
                    );
                    self.recover_to_newline();
                }
                if self.pos == before {
                    self.bump();
                }
            }
            self.expect(&TokenKind::RBrace, "`}`");
        }
        ImplDecl {
            attrs,
            type_params,
            trait_name,
            trait_args,
            self_ty,
            methods,
            span: start.merge(self.prev_span()),
        }
    }

    // ------------------------------------------------------------------
    // 类型
    // ------------------------------------------------------------------

    /// OQ-U-06：泛型实参里的常量表达式（整数/bool/字符 / const 名 / `N` / 算术/位运算/移位 / `!` / 比较/逻辑（括号内） / `as` / 括号）。
    fn parse_const_arg_atom(&mut self) -> Expr {
        let start = self.span();
        match self.peek().clone() {
            TokenKind::Int { value, suffix } => {
                self.bump();
                Expr::Int {
                    value,
                    suffix,
                    span: start,
                }
            }
            // 2027-01-01 GL-11a：浮点字面量作 const 泛型实参（`(3.7 as usize)`/`F as usize`；顶层仍须 as usize）。
            TokenKind::Float { value, suffix } => {
                self.bump();
                Expr::Float {
                    value,
                    suffix,
                    span: start,
                }
            }
            TokenKind::Minus => {
                self.bump();
                let e = self.parse_const_arg_atom();
                Expr::Unary {
                    op: UnOp::Neg,
                    expr: Box::new(e),
                    span: start.merge(self.prev_span()),
                }
            }
            TokenKind::True => {
                self.bump();
                Expr::Bool(true, start)
            }
            TokenKind::False => {
                self.bump();
                Expr::Bool(false, start)
            }
            // 2027-01-01 GL-11a：字符常量作 const 泛型实参（`'A' as usize`/比较；顶层字符仍须 `as usize`）。
            TokenKind::Char(c) => {
                self.bump();
                Expr::Char(c, start)
            }
            TokenKind::Bang => {
                self.bump();
                let e = self.parse_const_arg_atom();
                Expr::Unary {
                    op: UnOp::Not,
                    expr: Box::new(e),
                    span: start.merge(self.prev_span()),
                }
            }
            TokenKind::LParen => {
                self.bump();
                self.const_arg_parens += 1;
                let e = self.parse_const_arg_expr();
                self.const_arg_parens -= 1;
                self.expect(&TokenKind::RParen, "`)`");
                e
            }
            TokenKind::Ident(n) => {
                self.bump();
                // 2027-01-02 GL-11a：布局内建作 const 泛型实参/默认值（`size_of::<u64>()` 等）。
                if matches!(n.as_str(), "size_of" | "align_of")
                    && self.at(&TokenKind::ColonColon)
                    && matches!(self.peek_at(1), TokenKind::Lt)
                {
                    self.bump(); // `::`
                    self.bump(); // `<`
                    let ty = self.parse_type();
                    if !self.eat_gt() {
                        let span = self.span();
                        self.diags.push(Diagnostic::error(
                            codes::EXPECTED_TOKEN,
                            span,
                            "`size_of::<T>()`/`align_of::<T>()` 需要一个类型实参并以 `>` 结束",
                        ));
                    }
                    self.expect(&TokenKind::LParen, "`(`");
                    self.expect(&TokenKind::RParen, "`)`");
                    let span = start.merge(self.prev_span());
                    let kind = if n == "size_of" {
                        LayoutKind::SizeOf
                    } else {
                        LayoutKind::AlignOf
                    };
                    return Expr::Layout {
                        kind,
                        ty,
                        field: None,
                        span,
                    };
                }
                if n == "offset_of" && self.at(&TokenKind::LParen) {
                    self.bump(); // `(`
                    let ty = self.parse_type();
                    self.expect(&TokenKind::Comma, "`,`");
                    let mut field = match self.offset_path_segment() {
                        Some(seg) => seg,
                        None => self.ident("字段名").unwrap_or_default(),
                    };
                    while self.eat(&TokenKind::Dot) {
                        let seg = match self.offset_path_segment() {
                            Some(seg) => seg,
                            None => match self.ident("字段名") {
                                Some(seg) => seg,
                                None => break,
                            },
                        };
                        field.push('.');
                        field.push_str(&seg);
                    }
                    self.expect(&TokenKind::RParen, "`)`");
                    let span = start.merge(self.prev_span());
                    return Expr::Layout {
                        kind: LayoutKind::OffsetOf,
                        ty,
                        field: Some(field),
                        span,
                    };
                }
                // GL-11a（2027-01-01）：const 表达式里的聚合字段/数组下标访问
                // `T.1`/`S.x`/嵌套 `T.0.1`/`A[1]`/`S.arr[0]`/`A[0].x`/`NEST[1][0]`
                // （解析后由 mono 的 const 实参求值器解析；下标表达式按 const 表达式解析）。
                // 2027-01-02 GL-11a：const 泛型实参/默认值里的显式泛型调用（`tw::<3usize>(x)`）
                // 与泛型枚举路径（`Enum::<T>::Variant`）——与普通表达式同形解析为 `GenericPath`。
                let mut base = if self.at(&TokenKind::ColonColon)
                    && matches!(self.peek_at(1), TokenKind::Lt)
                {
                    self.bump(); // `::`
                    self.bump(); // `<`
                    let mut type_args = Vec::new();
                    loop {
                        self.skip_newlines();
                        if self.at(&TokenKind::Gt) || self.at_end() {
                            break;
                        }
                        type_args.push(self.parse_generic_arg());
                        if self.pending_gt > 0 {
                            break;
                        }
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    if !self.eat_gt() {
                        self.diags.push(Diagnostic::error(
                            codes::EXPECTED_TOKEN,
                            self.span(),
                            "这里需要 `>`",
                        ));
                    }
                    let mut rest = Vec::new();
                    let mut method_type_args = Vec::new();
                    while self.eat(&TokenKind::ColonColon) {
                        if self.at(&TokenKind::Lt) {
                            method_type_args = self.parse_turbofish_args();
                            break;
                        }
                        match self.ident("变体名") {
                            Some(seg) => rest.push(seg),
                            None => break,
                        }
                    }
                    let span = start.merge(self.prev_span());
                    Expr::GenericPath {
                        name: n,
                        type_args,
                        rest,
                        method_type_args,
                        span,
                    }
                } else if self.at(&TokenKind::ColonColon) {
                    // 2027-01-02 GL-11a：无 turbofish 的枚举变体路径作 const 表达式
                    // （`pick(K::A)`/`pick(K::B(3))`）；按普通表达式同形解析为 `Variant`。
                    let mut path = vec![n];
                    let mut method_type_args = Vec::new();
                    let mut has_method_turbofish = false;
                    while self.eat(&TokenKind::ColonColon) {
                        if self.at(&TokenKind::Lt) {
                            method_type_args = self.parse_turbofish_args();
                            has_method_turbofish = true;
                            break;
                        }
                        match self.ident("变体名") {
                            Some(seg) => path.push(seg),
                            None => break,
                        }
                    }
                    let span = start.merge(self.prev_span());
                    if has_method_turbofish {
                        let name = path.remove(0);
                        Expr::GenericPath {
                            name,
                            type_args: Vec::new(),
                            rest: path,
                            method_type_args,
                            span,
                        }
                    } else {
                        Expr::Variant { path, span }
                    }
                } else {
                    Expr::Path(n, start)
                };
                loop {
                    // 2027-01-02 GL-11a：const 泛型实参里的 const fn 调用（`double(2)`）。
                    if matches!(
                        base,
                        Expr::Path(..) | Expr::GenericPath { .. } | Expr::Variant { .. }
                    ) && self.at(&TokenKind::LParen)
                    {
                        let callee = base.clone();
                        self.bump(); // `(`
                        let mut args = Vec::new();
                        loop {
                            self.skip_newlines();
                            if self.at(&TokenKind::RParen) || self.at_end() {
                                break;
                            }
                            args.push(self.parse_const_arg_expr());
                            if !self.eat(&TokenKind::Comma) {
                                break;
                            }
                        }
                        self.expect(&TokenKind::RParen, "`)`");
                        let span = start.merge(self.prev_span());
                        base = Expr::Call {
                            callee: Box::new(callee),
                            args,
                            span,
                        };
                        continue;
                    }
                    if self.at(&TokenKind::Dot) {
                        let dot = self.span();
                        self.bump();
                        let (fname, fspan) = match self.peek().clone() {
                            TokenKind::Int {
                                value,
                                suffix: None,
                            } => {
                                let s = self.span();
                                self.bump();
                                (value.to_string(), s)
                            }
                            TokenKind::Ident(name) => {
                                let s = self.span();
                                self.bump();
                                (name, s)
                            }
                            _ => {
                                self.diags.push(Diagnostic::error(
                                    codes::EXPECTED_EXPR,
                                    dot,
                                    "`const` 字段访问需要字段名或元组下标（如 `T.1`/`S.x`）",
                                ));
                                break;
                            }
                        };
                        let span = start.merge(fspan);
                        base = Expr::Field {
                            base: Box::new(base),
                            name: fname,
                            span,
                        };
                    } else if self.at(&TokenKind::LBracket) {
                        self.bump();
                        let idx = self.parse_const_arg_expr();
                        self.expect(&TokenKind::RBracket, "`]`");
                        let span = start.merge(self.prev_span());
                        base = Expr::Index {
                            base: Box::new(base),
                            index: Box::new(idx),
                            span,
                        };
                    } else {
                        break;
                    }
                }
                base
            }
            _ => {
                let got = self.peek().describe();
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_EXPR,
                    start,
                    format!(
                        "const 泛型实参需要常量表达式（整数 / bool / 字符 / 浮点 / const 名 / `N` / 聚合字段 `T.1`·`S.x` / 数组下标 `A[1]` / 算术 / 位运算 / `!` / 比较/逻辑（顶层可用） / `as`），却看到{got}"
                    ),
                ));
                Expr::Error(start)
            }
        }
    }

    fn parse_const_arg_mul(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_cast();
        loop {
            let op = match self.peek() {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Percent => BinOp::Rem,
                _ => break,
            };
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_cast();
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 2027-01-01 OQ-U-06：常量表达式里的 `as` 转换（仅无符号整数类型；语义由 mono 求值检查）。
    fn parse_const_arg_cast(&mut self) -> Expr {
        let mut e = self.parse_const_arg_atom();
        while self.at(&TokenKind::As) {
            let start = self.span();
            self.bump();
            let ty = self.parse_type();
            e = Expr::Cast {
                expr: Box::new(e),
                ty,
                span: start.merge(self.prev_span()),
            };
        }
        e
    }

    /// 加/减（`+ -`）：优先级低于 `* / %`、高于移位（与 Rust 一致）。
    fn parse_const_arg_add(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_mul();
        loop {
            let op = match self.peek() {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_mul();
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 移位（`<<`/`>>`）：优先级高于 `& | ^`、低于 `+ -`（与 Rust 一致）。
    /// 2027-01-01：`>>` 仅在括号内启用（`(N >> 1)`）——顶层 `>>` 与嵌套泛型闭合 `>>` 歧义
    /// （`Buffer<8 >> 1>>`），仍不支持；`<<` 无歧义，始终可用。
    fn parse_const_arg_shift(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_add();
        loop {
            let op = match self.peek() {
                TokenKind::Shl => BinOp::Shl,
                TokenKind::Shr if self.const_arg_parens > 0 => BinOp::Shr,
                // 2027-01-02 GL-11a：顶层右移（右操作数起始明确时；`8 >> 1` 与
                // 嵌套泛型闭合 `>>` 由后继 token 区分）。
                TokenKind::Shr if Self::const_arg_token_starts_rhs(self.peek_at(1)) => BinOp::Shr,
                _ => break,
            };
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_add();
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 位与 `&`（高于 `^`/`|`，低于移位）。
    fn parse_const_arg_bitand(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_shift();
        while self.at(&TokenKind::Amp) {
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_shift();
            lhs = Expr::Binary {
                op: BinOp::BitAnd,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 位异或 `^`（高于 `|`，低于 `&`）。
    fn parse_const_arg_bitxor(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_bitand();
        while self.at(&TokenKind::Caret) {
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_bitand();
            lhs = Expr::Binary {
                op: BinOp::BitXor,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 位或 `|`（高于比较、低于 `^`/`&`）。
    fn parse_const_arg_bitor(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_bitxor();
        while self.at(&TokenKind::Pipe) {
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_bitxor();
            lhs = Expr::Binary {
                op: BinOp::BitOr,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 比较（`== != < <= > >=`）：2027-01-01 起支持；2027-01-02 起顶层可直接写 `==`/`!=`
    /// （与泛型闭合无歧义），`>`/`>=`/`<`/`<=` 仍**仅在括号内**启用——顶层与泛型闭合/泛型实参
    /// 有歧义；比较结果是 bool，可经 `as usize` 转回 usize（如 `(N > 2) as usize`）。
    fn parse_const_arg_cmp(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_bitor();
        loop {
            let op = match self.peek() {
                TokenKind::EqEq => BinOp::Eq,
                TokenKind::Ne => BinOp::Ne,
                // 2027-01-02 GL-11a：顶层 `<`/`<=`/`>=` 无闭合歧义，直接支持。
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Le => BinOp::Le,
                TokenKind::Ge => BinOp::Ge,
                TokenKind::Gt if self.const_arg_parens > 0 => BinOp::Gt,
                // 顶层 `>`：仅当后继 token 明确开始右操作数（非 `()` 调用括号）时按比较。
                TokenKind::Gt if Self::const_arg_token_starts_rhs(self.peek_at(1)) => BinOp::Gt,
                _ => break,
            };
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_bitor();
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 逻辑与 `&&`（低于比较、高于 `||`）：2027-01-02 起顶层与括号内均可用（与泛型闭合无歧义）。
    fn parse_const_arg_and(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_cmp();
        while self.at(&TokenKind::AmpAmp) {
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_cmp();
            lhs = Expr::Binary {
                op: BinOp::And,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// 逻辑或 `||`（最低优先级，短路语义由 mono 求值保证）：2027-01-02 起顶层与括号内均可用。
    fn parse_const_arg_or(&mut self) -> Expr {
        let mut lhs = self.parse_const_arg_and();
        while self.at(&TokenKind::PipePipe) {
            let start = self.span();
            self.bump();
            let rhs = self.parse_const_arg_and();
            lhs = Expr::Binary {
                op: BinOp::Or,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span: start.merge(self.prev_span()),
            };
        }
        lhs
    }

    /// const 泛型表达式入口（`||` → `&&` → 比较 → 位运算 → 移位 → 加减 → 乘除 → `as` → 原子）。
    fn parse_const_arg_expr(&mut self) -> Expr {
        self.parse_const_arg_or()
    }

    /// const 表达式里可出现在标识符后的运算符/`as`/比较/逻辑 token（括号判定用）。
    fn const_arg_is_op(k: &TokenKind) -> bool {
        matches!(
            k,
            TokenKind::Plus
                | TokenKind::Minus
                | TokenKind::Star
                | TokenKind::Slash
                | TokenKind::Percent
                | TokenKind::Amp
                | TokenKind::Pipe
                | TokenKind::Caret
                | TokenKind::Shl
                | TokenKind::Shr
                | TokenKind::As
                | TokenKind::EqEq
                | TokenKind::Ne
                | TokenKind::Lt
                | TokenKind::Le
                | TokenKind::Gt
                | TokenKind::Ge
                | TokenKind::AmpAmp
                | TokenKind::PipePipe
        )
    }

    /// 2027-01-02 GL-11a：顶层比较/右移运算符的右操作数起始判定（用于区分泛型实参
    /// 列表的闭合 `>`/`>>` 与比较/移位运算）。`(` 不在此列——`f::<T>()` 的调用括号与
    /// `N > (…)` 无法局部区分，右操作数带括号仍须整体加括号。
    fn const_arg_token_starts_rhs(k: &TokenKind) -> bool {
        matches!(
            k,
            TokenKind::Int { .. }
                | TokenKind::Float { .. }
                | TokenKind::True
                | TokenKind::False
                | TokenKind::Char(_)
                | TokenKind::Minus
                | TokenKind::Bang
                | TokenKind::Ident(_)
        )
    }

    /// 2027-01-02 GL-11a：判断 `Ident<…` 是 const 比较表达式（`N < M`）还是泛型类型应用
    /// （`Holder<i64>`）。扫描到候选类型实参闭合后，只有外层实参列表能合法接续（`>` 或
    /// `,`）才按类型；否则按 const 比较表达式。偏保守：歧义时按类型，保持既有程序不变。
    fn generic_arg_lt_is_cmp(&self) -> bool {
        let mut depth = 1usize;
        let mut j = 2usize;
        let mut steps = 0usize;
        while steps < 256 {
            match self.peek_at(j) {
                TokenKind::Eof => return false,
                TokenKind::Lt => depth += 1,
                TokenKind::Gt => {
                    if depth == 1 {
                        // 候选类型在此闭合；外层列表须紧跟 `>` 或 `,` 才可能是类型。
                        return !matches!(self.peek_at(j + 1), TokenKind::Gt | TokenKind::Comma);
                    }
                    depth -= 1;
                }
                TokenKind::Shr => {
                    if depth == 1 {
                        // `>>` 同时闭合候选类型与外层实参列表 → 类型。
                        return false;
                    }
                    if depth == 2 {
                        return !matches!(self.peek_at(j + 1), TokenKind::Gt | TokenKind::Comma);
                    }
                    depth -= 2;
                }
                // 这些 token 不可能出现在类型实参里 → 只能是比较表达式。
                TokenKind::EqEq
                | TokenKind::Ne
                | TokenKind::Plus
                | TokenKind::Star
                | TokenKind::Slash
                | TokenKind::Percent
                | TokenKind::AmpAmp
                | TokenKind::PipePipe
                | TokenKind::Caret
                | TokenKind::Shl
                | TokenKind::Dot => return true,
                _ => {}
            }
            j += 1;
            steps += 1;
        }
        false
    }

    /// 判断泛型实参里的 `(` 是 const 表达式括号还是类型括号/元组。
    /// 跳过开头嵌套 `(` 后看首个 token：整数/`-` 直接按表达式；标识符后跟运算符/`as`/比较按表达式
    /// （`(N + 1)`、`(N & 3)`、`(N as usize)`、`(N > 2)`）；`(Foo<...>)`（同层有 `>`/`>>`）按类型；
    /// `(i64, T)` 元组、`(&T)`、`(fn() -> T)` 按类型；`(N)` 仍按类型括号（旧行为）。
    fn const_arg_paren_is_expr(&self) -> bool {
        let mut i = 0usize;
        let mut depth = 0usize;
        while let TokenKind::LParen = self.peek_at(i) {
            depth += 1;
            i += 1;
            if i > 256 {
                return false;
            }
        }
        match self.peek_at(i) {
            TokenKind::Int { .. }
            | TokenKind::Float { .. }
            | TokenKind::Minus
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Char(_)
            | TokenKind::Bang => return true,
            TokenKind::Ident(n) => {
                let is_layout = (matches!(n.as_str(), "size_of" | "align_of")
                    && matches!(self.peek_at(i + 1), TokenKind::ColonColon)
                    && matches!(self.peek_at(i + 2), TokenKind::Lt))
                    || (n == "offset_of" && matches!(self.peek_at(i + 1), TokenKind::LParen));
                if is_layout {
                    return true;
                }
            }
            _ => return false,
        }
        let next = self.peek_at(i + 1);
        if matches!(next, TokenKind::RParen) {
            // `((N) as usize)`、`((N) + 1)`：首原子是括号内标识符，闭合后跟运算符 → 表达式；
            // `((i64))`/`((N))` 闭合后无运算符 → 仍按类型括号。
            let mut j = i + 1;
            let mut d = depth;
            while d > 0 && matches!(self.peek_at(j), TokenKind::RParen) {
                d -= 1;
                j += 1;
            }
            return Self::const_arg_is_op(self.peek_at(j));
        }
        if matches!(next, TokenKind::Lt) {
            // `(Foo<...>)` 类型 vs `(N < ...)` 比较：扫描到最内层 `)` 前，同层出现 `>`/`>>` 视为泛型类型。
            let mut j = i + 1;
            let mut d = depth;
            while j < i + 256 {
                match self.peek_at(j) {
                    TokenKind::LParen => d += 1,
                    TokenKind::RParen => {
                        d = d.saturating_sub(1);
                        if d < depth {
                            return true;
                        }
                    }
                    TokenKind::Gt | TokenKind::Shr if d == depth => return false,
                    TokenKind::Eof => return false,
                    _ => {}
                }
                j += 1;
            }
            return false;
        }
        if matches!(next, TokenKind::LParen) {
            // `(pick(K::A))`/`(double(2) + 1)`：标识符后接实参只能是表达式，不可能是类型。
            return true;
        }
        if matches!(next, TokenKind::ColonColon) && matches!(self.peek_at(i + 2), TokenKind::Lt) {
            return self.const_turbofish_is_expr_at(i);
        }
        Self::const_arg_is_op(next)
    }

    /// 2027-01-02 GL-11a：`Ident::<...>` turbofish 后紧跟调用/字段/下标（`(`/`.`/`[`）时，
    /// 它只能是 const 表达式（`tw::<2>(x)` / `mk::<3>().a`），而不是泛型类型路径。
    fn const_turbofish_is_expr_at(&self, ident: usize) -> bool {
        let mut i = ident + 2;
        let mut depth = 0usize;
        loop {
            match self.peek_at(i) {
                TokenKind::Lt => depth += 1,
                TokenKind::Gt => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                    if depth == 0 {
                        i += 1;
                        break;
                    }
                }
                TokenKind::Shr => {
                    if depth <= 1 {
                        return false;
                    }
                    depth -= 2;
                    if depth == 0 {
                        i += 1;
                        break;
                    }
                }
                TokenKind::Eof => return false,
                _ => {}
            }
            i += 1;
            if i > 512 {
                return false;
            }
        }
        matches!(
            self.peek_at(i),
            TokenKind::LParen | TokenKind::Dot | TokenKind::LBracket
        )
    }

    /// OQ-U-06：泛型实参（类型或 const 表达式）。单名先记为 `Type::Named`（由 mono 按参数种类解析）；
    /// 字面量/`-`/算术/位运算/左移/`as`/聚合字段 `T.1`·`S.x` 表达式 → `Type::Const`；其余走类型解析。
    fn parse_generic_arg(&mut self) -> Type {
        match self.peek().clone() {
            TokenKind::Int { .. } => Type::Const(Box::new(self.parse_const_arg_expr())),
            // 2027-01-01 GL-11a：浮点字面量按 const 表达式交给 mono（顶层仍需 usize → 明确 E-TYPE-MISMATCH）。
            TokenKind::Float { .. } => Type::Const(Box::new(self.parse_const_arg_expr())),
            TokenKind::Minus => Type::Const(Box::new(self.parse_const_arg_expr())),
            // 2027-01-01：裸 bool 字面量按 const 表达式交给 mono（顶层仍需 usize → 明确 E-TYPE-MISMATCH）。
            TokenKind::True | TokenKind::False => {
                Type::Const(Box::new(self.parse_const_arg_expr()))
            }
            // 2027-01-01：字符字面量按 const 表达式交给 mono（顶层仍需 usize → 明确 E-TYPE-MISMATCH）。
            TokenKind::Char(_) => Type::Const(Box::new(self.parse_const_arg_expr())),
            // `!` 不可能开始类型；按 const 表达式解析（结果为 bool；顶层再由 mono 报需要 usize）。
            TokenKind::Bang => Type::Const(Box::new(self.parse_const_arg_expr())),
            TokenKind::LParen => {
                if self.const_arg_paren_is_expr() {
                    Type::Const(Box::new(self.parse_const_arg_expr()))
                } else {
                    self.parse_type()
                }
            }
            TokenKind::Ident(n)
                if (matches!(n.as_str(), "size_of" | "align_of")
                    && matches!(self.peek_at(1), TokenKind::ColonColon)
                    && matches!(self.peek_at(2), TokenKind::Lt))
                    || (n == "offset_of" && matches!(self.peek_at(1), TokenKind::LParen)) =>
            {
                Type::Const(Box::new(self.parse_const_arg_expr()))
            }
            TokenKind::Ident(_) => {
                if matches!(self.peek_at(1), TokenKind::ColonColon)
                    && matches!(self.peek_at(2), TokenKind::Lt)
                    && self.const_turbofish_is_expr_at(0)
                {
                    Type::Const(Box::new(self.parse_const_arg_expr()))
                } else {
                    match self.peek_at(1) {
                        // 2027-01-02 GL-11a：顶层比较/右移作 const 实参（`N < M`/`N > M`/
                        // `N >= M`/`N >> 1`）；`<`/`>`/`>>` 由后继 token 与类型应用区分。
                        TokenKind::Lt if self.generic_arg_lt_is_cmp() => {
                            Type::Const(Box::new(self.parse_const_arg_expr()))
                        }
                        TokenKind::Le | TokenKind::Ge => {
                            Type::Const(Box::new(self.parse_const_arg_expr()))
                        }
                        TokenKind::Gt | TokenKind::Shr
                            if Self::const_arg_token_starts_rhs(self.peek_at(2)) =>
                        {
                            Type::Const(Box::new(self.parse_const_arg_expr()))
                        }
                        TokenKind::Plus
                        | TokenKind::Minus
                        | TokenKind::Star
                        | TokenKind::Slash
                        | TokenKind::Percent
                        | TokenKind::Amp
                        | TokenKind::Pipe
                        | TokenKind::Caret
                        | TokenKind::Shl
                        | TokenKind::EqEq
                        | TokenKind::Ne
                        | TokenKind::AmpAmp
                        | TokenKind::PipePipe
                        | TokenKind::Dot
                        | TokenKind::LBracket
                        | TokenKind::LParen
                        | TokenKind::As => Type::Const(Box::new(self.parse_const_arg_expr())),
                        // 2027-01-02 GL-11a：枚举变体作 const 泛型实参（`K::A`/`K::B(5)`）。
                        TokenKind::ColonColon => Type::Const(Box::new(self.parse_const_arg_expr())),
                        _ => self.parse_type(),
                    }
                }
            }
            _ => self.parse_type(),
        }
    }

    fn parse_type(&mut self) -> Type {
        match self.peek().clone() {
            // 2027-01-03 GL-11c R12：`unsafe fn(A, B) -> R` 函数指针类型。
            TokenKind::Unsafe if matches!(self.peek_at(1), TokenKind::Fn) => {
                self.bump(); // unsafe
                self.bump(); // fn
                self.expect(&TokenKind::LParen, "`(`");
                let mut params = Vec::new();
                loop {
                    self.skip_newlines();
                    if self.at(&TokenKind::RParen) || self.at_end() {
                        break;
                    }
                    params.push(self.parse_type());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "`)`");
                let ret = if self.eat(&TokenKind::Arrow) {
                    Box::new(self.parse_type())
                } else {
                    Box::new(Type::Tuple(Vec::new()))
                };
                Type::Fn {
                    params,
                    ret,
                    is_unsafe: true,
                }
            }

            // L9a：函数指针类型 `fn(A, B) -> R`（`-> ()` 可省略）
            TokenKind::Fn => {
                self.bump();
                self.expect(&TokenKind::LParen, "`(`");
                let mut params = Vec::new();
                loop {
                    self.skip_newlines();
                    if self.at(&TokenKind::RParen) || self.at_end() {
                        break;
                    }
                    params.push(self.parse_type());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "`)`");
                let ret = if self.eat(&TokenKind::Arrow) {
                    Box::new(self.parse_type())
                } else {
                    Box::new(Type::Tuple(Vec::new()))
                };
                Type::Fn {
                    params,
                    ret,
                    is_unsafe: false,
                }
            }

            TokenKind::Bang => {
                self.bump();
                Type::Never
            }

            TokenKind::Amp => {
                self.bump();
                let mutable = self.eat(&TokenKind::Mut);
                let inner = self.parse_type();
                Type::Ref {
                    mutable,
                    inner: Box::new(inner),
                }
            }
            // 2027-01-02 GL-04f：类型位置 `&&T` / `&&mut T`（词法把 `&&` 合成逻辑与 token，
            // 类型位置解释为两层不可变引用；`&&mut T` = `& (&mut T)`，与 `& &T` 完全等价）。
            TokenKind::AmpAmp => {
                self.bump();
                let inner_mutable = self.eat(&TokenKind::Mut);
                let inner = self.parse_type();
                Type::Ref {
                    mutable: false,
                    inner: Box::new(Type::Ref {
                        mutable: inner_mutable,
                        inner: Box::new(inner),
                    }),
                }
            }

            TokenKind::Star => {
                self.bump();
                // `*const T` / `*mut T`
                let mutable = if self.eat(&TokenKind::Mut) {
                    true
                } else {
                    let _ = self.eat(&TokenKind::Const);
                    false
                };
                let inner = self.parse_type();
                Type::Ptr {
                    mutable,
                    inner: Box::new(inner),
                }
            }

            TokenKind::LBracket => {
                self.bump();
                let elem = self.parse_type();
                // `[T]`：L8 切片类型（`[T; N]` 才是数组）
                if !self.at(&TokenKind::Semi) {
                    self.expect(&TokenKind::RBracket, "`]`");
                    return Type::Slice {
                        elem: Box::new(elem),
                    };
                }
                self.expect(&TokenKind::Semi, "`;`");
                // GL-11a R4：数组长度 = 常量表达式（`[u8; LEN]`、`[u8; LEN + 1]`、`[u8; 1 << 4]`）。
                // parser 只收表达式 AST；常量性/整数性/非负性/溢出在 resolve 的数组长度求值里检查。
                let len = Box::new(self.parse_expr());
                self.expect(&TokenKind::RBracket, "`]`");
                Type::Array {
                    elem: Box::new(elem),
                    len,
                }
            }

            TokenKind::LParen => {
                self.bump();
                let mut items = Vec::new();
                let mut trailing = false;
                loop {
                    if self.at(&TokenKind::RParen) || self.at_end() {
                        break;
                    }
                    items.push(self.parse_type());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                    trailing = true;
                }
                self.expect(&TokenKind::RParen, "`)`");
                // B2-R15：`(T,)` 单元素元组（尾逗号）→ Tuple([T])；`(T)` 仍是括号类型；`()` → unit。
                if items.len() == 1 && !trailing {
                    items.pop().unwrap()
                } else {
                    Type::Tuple(items)
                }
            }

            TokenKind::Ident(name) => {
                self.bump();

                // `Name<A, B>`：`Cap<T>`（能力）或泛型类型应用（L8c：Result/Option）
                if self.at(&TokenKind::Lt) {
                    self.bump();
                    let mut args = Vec::new();
                    loop {
                        self.skip_newlines();
                        args.push(self.parse_generic_arg());
                        // B2-R14：内层 `Box<Box<Q>>` 的 `>>` 拆出一个 pending `>` 属于本层闭合——
                        // 此时紧跟的 `,`（如结构体字段分隔 `b: Box<Box<Q>>, k: i64`）不是泛型实参分隔符。
                        if self.pending_gt > 0 {
                            break;
                        }
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    if !self.eat_gt() {
                        self.diags.push(Diagnostic::error(
                            codes::EXPECTED_TOKEN,
                            self.span(),
                            "这里需要 `>`",
                        ));
                    }
                    if name == "Cap" && args.len() == 1 {
                        if let Some(inner) = args.pop() {
                            return Type::Cap(Box::new(inner));
                        }
                    }
                    return Type::Generic { name, args };
                }

                // D67：`dyn Trait` / `dyn Fn(A) -> R`（语法先落地，语义 S2/S3 待做）
                if name == "dyn" {
                    let trait_name = self.ident("trait 名").unwrap_or_default();
                    // `dyn Fn(A, B) -> R`（D67 S3）
                    if trait_name == "Fn" && self.at(&TokenKind::LParen) {
                        self.bump();
                        let mut params = Vec::new();
                        loop {
                            self.skip_newlines();
                            if self.at(&TokenKind::RParen) || self.at_end() {
                                break;
                            }
                            params.push(self.parse_type());
                            if !self.eat(&TokenKind::Comma) {
                                break;
                            }
                        }
                        self.expect(&TokenKind::RParen, "`)`");
                        let ret = if self.eat(&TokenKind::Arrow) {
                            Box::new(self.parse_type())
                        } else {
                            Box::new(Type::Tuple(Vec::new()))
                        };
                        return Type::DynFn { params, ret };
                    }
                    let trait_args = self.parse_generic_type_args();
                    return Type::Dyn {
                        trait_name,
                        trait_args,
                    };
                }

                match ScalarTy::from_keyword(&name) {
                    Some(scalar) => Type::Scalar(scalar),
                    None => {
                        // L8b：原子整数的内建类型名（当前支持无符号 8/16/32/64）
                        match name.as_str() {
                            "str" => Type::Str,
                            "String" => Type::String,
                            "AtomicU8" => Type::Atomic { bits: 8 },
                            "AtomicU16" => Type::Atomic { bits: 16 },
                            "AtomicU32" => Type::Atomic { bits: 32 },
                            "AtomicU64" => Type::Atomic { bits: 64 },
                            _ => Type::Named(name),
                        }
                    }
                }
            }

            other => {
                let span = self.span();
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TYPE,
                    span,
                    format!("这里需要类型，却看到{}", other.describe()),
                ));
                Type::Error
            }
        }
    }

    // ------------------------------------------------------------------
    // 块与语句
    // ------------------------------------------------------------------

    /// D66 H3：**嵌套深度上限**。递归下降/递归遍历对深度很敏感；超过上限时
    /// 报 `E-NEST-DEPTH` 并跳到配对的 `}`，而不是把进程栈打爆（状态码 0xC00000FD）。
    /// 64 MiB 编译线程栈（见 `lanc` 的 `main`）下这个上限远早于栈耗尽。
    const MAX_BLOCK_DEPTH: usize = 128;

    fn parse_block(&mut self) -> Block {
        if self.depth >= Self::MAX_BLOCK_DEPTH {
            let span = self.span();
            self.diags.push(
                Diagnostic::error(
                    codes::NEST_DEPTH,
                    span,
                    format!("嵌套超过 {} 层（编译器上限）", Self::MAX_BLOCK_DEPTH),
                )
                .with_help("拆成多个函数或提前 return；不要用机器生成的超深嵌套"),
            );
            // 吃掉 `{` 并跳过配对的 `}`，让后续解析还能继续（不静默吞错）。
            if self.eat(&TokenKind::LBrace) {
                let mut depth = 1usize;
                while self.pos < self.tokens.len() && depth > 0 {
                    if self.eat(&TokenKind::LBrace) {
                        depth += 1;
                    } else if self.eat(&TokenKind::RBrace) {
                        depth -= 1;
                    } else {
                        self.bump();
                    }
                }
            }
            return Block {
                stmts: Vec::new(),
                tail: None,
                span,
            };
        }
        self.depth += 1;
        let block = self.parse_block_inner();
        self.depth -= 1;
        block
    }

    fn parse_block_inner(&mut self) -> Block {
        let start = self.span();
        if !self.expect(&TokenKind::LBrace, "`{`") {
            return Block {
                stmts: Vec::new(),
                tail: None,
                span: start,
            };
        }

        let mut stmts: Vec<Stmt> = Vec::new();
        let mut tail = None;

        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RBrace) || self.at_end() {
                break;
            }

            let before = self.pos;
            let mut stmt = self.parse_stmt();

            // **先看有没有分号**，再决定它是"块尾值"还是"被丢弃的语句"。
            // 顺序反了会让最后一个语句永远算成 Expr（分号被吃掉了才判断）。
            let had_semi = self.at(&TokenKind::Semi);

            // 块尾表达式：`{ f() }`——无分号、紧跟 `}`
            if !had_semi && matches!(stmt, Stmt::Expr(_)) && self.at_rbrace_after_newlines() {
                self.skip_newlines();
                if let Stmt::Expr(expr) = stmt {
                    tail = Some(expr);
                    break;
                }
            }

            if had_semi {
                // 规划 D38：Man 不用分号，出现就报错（以前是静默 `bump()` 吞掉，
                // 于是 `let x = 1;` 能编过——违反"一种写法"的简洁预算，P0-17）。
                let span = self.span();
                self.diags.push(
                    Diagnostic::error(codes::PARSE_SEMI, span, "Man 不用分号：语句之间靠换行分隔")
                        .with_help("删掉这个 `;`"),
                );
                self.bump();
            }
            self.skip_newlines();

            // 其余表达式语句：值被丢弃（语义层会检查是否该用返回值）
            if matches!(stmt, Stmt::Expr(_)) {
                stmt = match stmt {
                    Stmt::Expr(expr) => Stmt::Semi(expr),
                    other => other,
                };
            }

            stmts.push(stmt);

            if self.pos == before {
                self.bump();
            }
        }

        self.expect(&TokenKind::RBrace, "`}`");
        let span = start.merge(self.prev_span());
        Block { stmts, tail, span }
    }

    /// 解析模式元素（调用方已消费可选的 `mut`）：`[mut] 变量` / `_` / 元组 / `Box(..)` /
    /// 元组结构体 / 结构体模式（2027-01-02 GL-04f 支持嵌套结构体解构）。
    fn parse_pat_elem(&mut self, outer_mut: bool, saw_mut: bool) -> Pat {
        let elem_mut = outer_mut || saw_mut;
        match self.peek().clone() {
            TokenKind::Ident(n) if n == "_" => {
                self.bump();
                Pat::Wild
            }
            TokenKind::Ident(n) if n == "Box" && matches!(self.peek_at(1), TokenKind::LParen) => {
                if saw_mut && !outer_mut {
                    let span = self.span();
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        span,
                        "嵌套模式前不能写 `mut`（`mut` 只能加在变量名前）",
                    ));
                }
                self.parse_box_pat(outer_mut)
            }
            TokenKind::Ident(_) if matches!(self.peek_at(1), TokenKind::LParen) => {
                if saw_mut && !outer_mut {
                    let span = self.span();
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        span,
                        "嵌套模式前不能写 `mut`（`mut` 只能加在变量名前）",
                    ));
                }
                self.parse_tuple_struct_pat(outer_mut)
            }
            TokenKind::Ident(_) if matches!(self.peek_at(1), TokenKind::LBrace) => {
                if saw_mut && !outer_mut {
                    let span = self.span();
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        span,
                        "嵌套模式前不能写 `mut`（`mut` 只能加在变量名前）",
                    ));
                }
                self.parse_struct_pat(outer_mut)
            }
            TokenKind::Ident(n) => {
                self.bump();
                Pat::Ident {
                    name: n,
                    mutable: elem_mut,
                }
            }
            TokenKind::LParen => {
                if saw_mut && !outer_mut {
                    let span = self.span();
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        span,
                        "嵌套模式前不能写 `mut`（`mut` 只能加在变量名前）",
                    ));
                }
                self.parse_tuple_pat(outer_mut)
            }
            other => {
                let span = self.span();
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    span,
                    format!(
                        "模式元素需要变量名、`_`、元组、`Box(...)` 或结构体模式，却看到{}",
                        other.describe()
                    ),
                ));
                Pat::Error
            }
        }
    }

    /// B2-R6：元组解构模式 `(a, b, ...)`——≥2 项；元素 = `[mut]` 变量 / `_` / 嵌套模式。
    /// 顶层 `let mut (a, b)` 时 `outer_mut` 使所有绑定可变；`mut` 不能加在嵌套模式前。
    fn parse_tuple_pat(&mut self, outer_mut: bool) -> Pat {
        let start = self.span();
        self.bump(); // `(`
        let mut elems: Vec<Pat> = Vec::new();
        let mut trailing = false;
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RParen) || self.at_end() {
                break;
            }
            let saw_mut = self.eat(&TokenKind::Mut);
            let pat = self.parse_pat_elem(outer_mut, saw_mut);
            let is_err = matches!(pat, Pat::Error);
            elems.push(pat);
            if is_err
                && !self.at(&TokenKind::Comma)
                && !self.at(&TokenKind::RParen)
                && !self.at_end()
            {
                self.bump();
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            trailing = true;
        }
        self.expect(&TokenKind::RParen, "`)`");
        let span = start.merge(self.prev_span());
        // B2-R15：单元素元组模式必须带尾逗号 `(a,)`；`(a)` 仍是错误（歧义/单值）。
        if elems.len() == 1 && !trailing {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                "元组模式至少需要 2 项（`(a, b)`）；单元素元组写 `(a,)`；单值请直接写 `let a`",
            ));
        }
        Pat::Tuple { elems, span }
    }

    /// GL-04f：`let` 后可反驳模式（`E::V(..)`/字面量/`-` 负整数字面量）的起始判定；普通
    /// `let x`/`let mut x`/`let _`/`let (a, b)` 仍走既有不可反驳 `let` 路径。
    /// GL-11c（2027-01-01）：`let Box(...)` 不可反驳解构模式的起始判定。
    fn at_box_pat(&self) -> bool {
        matches!(self.peek(), TokenKind::Ident(n) if n == "Box")
            && matches!(self.peek_at(1), TokenKind::LParen)
    }

    /// GL-11c（2027-01-01）：`Box(pat)` 模式——`pat` = `[mut] x` / `_` / `(a, b)` / 嵌套 `Box(...)`。
    /// `let mut Box(x)` 使所有绑定可变；`mut` 只能加在变量名前（同元组模式）。
    fn parse_box_pat(&mut self, outer_mut: bool) -> Pat {
        let start = self.span();
        self.bump(); // `Box`
        self.bump(); // `(`
        self.skip_newlines();
        let saw_mut = self.eat(&TokenKind::Mut);
        let inner = if self.at(&TokenKind::RParen) || self.at_end() {
            let span = self.span();
            let got = self.peek().describe();
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                format!(
                    "`Box(...)` 模式里需要变量名、`_`、元组、`Box(...)` 或结构体模式，却看到{got}"
                ),
            ));
            Pat::Error
        } else {
            self.parse_pat_elem(outer_mut, saw_mut)
        };
        self.skip_newlines();
        self.expect(&TokenKind::RParen, "`)`");
        let span = start.merge(self.prev_span());
        Pat::Box {
            inner: Box::new(inner),
            span,
        }
    }

    /// 2027-01-01 GL-04f：`let P(a, b) = p` 元组结构体解构模式（元素 `[mut] ident` / `_` /
    /// 嵌套元组、Box、结构体、元组结构体；不支持 `..`）。
    fn parse_tuple_struct_pat(&mut self, outer_mut: bool) -> Pat {
        let start = self.span();
        let name = match self.bump() {
            TokenKind::Ident(n) => n,
            _ => String::new(),
        };
        self.bump(); // `(`
        let mut elems: Vec<Pat> = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RParen) || self.at_end() {
                break;
            }
            let saw_mut = self.eat(&TokenKind::Mut);
            let pat = self.parse_pat_elem(outer_mut, saw_mut);
            let is_err = matches!(pat, Pat::Error);
            elems.push(pat);
            if is_err
                && !self.at(&TokenKind::Comma)
                && !self.at(&TokenKind::RParen)
                && !self.at_end()
            {
                self.bump();
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)`");
        let span = start.merge(self.prev_span());
        if elems.is_empty() {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TOKEN,
                span,
                format!("元组结构体模式 `{name}(...)` 至少需要 1 个元素（v1 不支持 `..`/空模式）"),
            ));
        }
        Pat::Struct {
            name,
            tuple: true,
            elems,
            span,
        }
    }

    /// 2027-01-01 GL-04f：`let S { x, y } = s` 具名结构体解构模式（字段简写 `[mut] 字段名` 或
    /// `字段: 模式` 重命名/嵌套；完整列出；v1 不支持 `..`）。
    fn parse_struct_pat(&mut self, outer_mut: bool) -> Pat {
        let start = self.span();
        let name = match self.bump() {
            TokenKind::Ident(n) => n,
            _ => String::new(),
        };
        self.bump(); // `{`
        let mut elems: Vec<Pat> = Vec::new();
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RBrace) || self.at_end() {
                break;
            }
            let saw_mut = self.eat(&TokenKind::Mut);
            let elem_mut = outer_mut || saw_mut;
            match self.peek().clone() {
                TokenKind::Ident(n) if n == "_" => {
                    self.bump();
                    elems.push(Pat::Wild);
                }
                TokenKind::Ident(n) => {
                    let field_start = self.span();
                    self.bump();
                    if self.at(&TokenKind::Colon) {
                        if saw_mut && !outer_mut {
                            let sp = self.span();
                            self.diags.push(Diagnostic::error(
                                codes::EXPECTED_TOKEN,
                                sp,
                                "字段名前的 `mut` 不能用于 `字段: 模式`；把 `mut` 写到冒号后的绑定前",
                            ));
                        }
                        self.bump(); // `:`
                        self.skip_newlines();
                        let inner_saw_mut = self.eat(&TokenKind::Mut);
                        let pat = self.parse_pat_elem(outer_mut, inner_saw_mut);
                        let is_err = matches!(pat, Pat::Error);
                        let field_span = field_start.merge(self.prev_span());
                        elems.push(Pat::Field {
                            name: n,
                            pat: Box::new(pat),
                            span: field_span,
                        });
                        if is_err
                            && !self.at(&TokenKind::Comma)
                            && !self.at(&TokenKind::RBrace)
                            && !self.at_end()
                        {
                            self.bump();
                        }
                    } else {
                        elems.push(Pat::Ident {
                            name: n,
                            mutable: elem_mut,
                        });
                    }
                }
                other => {
                    let span = self.span();
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        span,
                        format!(
                            "具名结构体模式 `{name} {{ ... }}` 需要字段名（简写 `[mut] 字段名` 或 `字段: 模式`；v1 不支持 `..`），却看到{}",
                            other.describe()
                        ),
                    ));
                    elems.push(Pat::Error);
                    if !self.at(&TokenKind::Comma) && !self.at(&TokenKind::RBrace) && !self.at_end()
                    {
                        self.bump();
                    }
                }
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "`}`");
        let span = start.merge(self.prev_span());
        Pat::Struct {
            name,
            tuple: false,
            elems,
            span,
        }
    }

    fn at_refutable_let_pat(&self) -> bool {
        match self.peek() {
            TokenKind::Int { .. } | TokenKind::Char(_) => true,
            TokenKind::True | TokenKind::False => true,
            TokenKind::Minus => matches!(self.peek_at(1), TokenKind::Int { .. }),
            TokenKind::Ident(n) => {
                (n == "true" || n == "false") || matches!(self.peek_at(1), TokenKind::ColonColon)
            }
            _ => false,
        }
    }

    fn parse_stmt(&mut self) -> Stmt {
        let start = self.span();
        // B5-R17：先判「消费型语句起始 token」再 `bump()` 移动匹配（旧 `match self.peek().clone()` 对每个
        // 语句克隆当前 token；`v_i = ...` 的 `Ident(String)` 每次克隆堆串）。非消费型走表达式/赋值尾部。
        let take = matches!(
            self.peek(),
            TokenKind::Let
                | TokenKind::Unsafe
                | TokenKind::If
                | TokenKind::While
                | TokenKind::For
                | TokenKind::Loop
                | TokenKind::Break
                | TokenKind::Continue
                | TokenKind::Return
        ) || (matches!(self.peek(), TokenKind::Ident(n) if n == "unchecked")
            && matches!(self.peek_at(1), TokenKind::LBrace));
        if !take {
            return self.parse_stmt_expr_tail(start);
        }
        let stmt_tok = self.bump();
        match stmt_tok {
            TokenKind::Let => {
                let mutable = self.eat(&TokenKind::Mut);
                // GL-04f（GAP-19 条件 3）：`let <可反驳模式> = <expr> else { <发散块> }`。
                // 模式 = `match` 单层模式（`E::V(...)` / 字面量）；`mut` 只属普通 `let` 单绑定，不支持。
                if !mutable && self.at_refutable_let_pat() {
                    let pat = self.parse_match_pat();
                    if !self.eat(&TokenKind::Eq) {
                        let sp = self.span();
                        self.diags.push(
                            Diagnostic::error(
                                codes::EXPECTED_TOKEN,
                                sp,
                                "`let <模式>` 需要 `= 初值 else { ... }`（可反驳模式必须处理失败分支）",
                            )
                            .with_help("写成 `let Option::Some(x) = o else { return ... }`"),
                        );
                    }
                    let init = self.parse_expr();
                    // GL-04f（2027-01-02）：`let P = e if cond else { ... }`——可选守卫；
                    // 守卫可读模式绑定，false 走 else（与 if let/while let 守卫同语义）。
                    let guard = if self.eat(&TokenKind::If) {
                        Some(self.parse_expr())
                    } else {
                        None
                    };
                    self.skip_newlines();
                    if self.eat(&TokenKind::Else) {
                        self.skip_newlines();
                    } else {
                        let sp = self.span();
                        self.diags.push(
                            Diagnostic::error(
                                codes::EXPECTED_TOKEN,
                                sp,
                                "`let <可反驳模式> = …` 需要 `else { ... }` 处理不匹配的分支",
                            )
                            .with_help("写成 `let Option::Some(x) = o else { return 0i64 }`"),
                        );
                    }
                    let else_block = self.parse_block();
                    let span = start.merge(self.prev_span());
                    return Stmt::LetElse {
                        pat,
                        init,
                        guard,
                        else_block,
                        span,
                    };
                }
                // B2-R6：元组解构 `let (a, b) = ...`（可嵌套、元素可 `mut`）；顶层/元素 `mut` 都生效。
                // GL-11c：`let Box(pat) = ...` 盒解构（移动盒内值 + 释放外壳）。
                let pat = if self.at(&TokenKind::LParen) {
                    self.parse_tuple_pat(mutable)
                } else if self.at_box_pat() {
                    self.parse_box_pat(mutable)
                } else if let TokenKind::Ident(n) = self.peek().clone() {
                    // 2027-01-01 GL-04f：`let P(a, b) = p` 元组结构体解构 / `let S { x, y } = s` 具名结构体解构。
                    if matches!(self.peek_at(1), TokenKind::LParen) {
                        self.parse_tuple_struct_pat(mutable)
                    } else if matches!(self.peek_at(1), TokenKind::LBrace) {
                        self.parse_struct_pat(mutable)
                    } else {
                        self.bump();
                        if n == "_" {
                            Pat::Wild
                        } else {
                            Pat::Ident { name: n, mutable }
                        }
                    }
                } else {
                    let got = self.peek().describe();
                    let span = self.span();
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        span,
                        format!("`let` 后面需要变量名，却看到{got}"),
                    ));
                    Pat::Error
                };

                let ty = if self.eat(&TokenKind::Colon) {
                    Some(self.parse_type())
                } else {
                    None
                };

                let init = if self.eat(&TokenKind::Eq) {
                    Some(self.parse_expr())
                } else {
                    None
                };

                let span = start.merge(self.prev_span());
                Stmt::Let {
                    pat,
                    ty,
                    init,
                    span,
                }
            }

            TokenKind::Unsafe => {
                let body = self.parse_block();
                let span = start.merge(self.prev_span());
                Stmt::Unsafe { body, span }
            }

            // 上下文关键字：只有 `unchecked {` 才当块（`take` 已判定 Ident+LBrace；`let unchecked = 1` 走尾部）。
            TokenKind::Ident(_) => {
                let body = self.parse_block();
                let span = start.merge(self.prev_span());
                Stmt::Unchecked { body, span }
            }

            TokenKind::If => {
                // GL-04f（GAP-19 条件 3）：`if let <pat> = <scrutinee> { ... } [else ...]`
                // 与普通 `if` 共用 else/else-if 结构；只把条件换成「模式 = 表达式」。
                let let_pat = if self.at(&TokenKind::Let) {
                    self.bump(); // let
                    let pat = self.parse_match_pat();
                    self.expect(&TokenKind::Eq, "`=`");
                    let scrutinee = self.parse_expr();
                    // GL-04f（2027-01-02）：可选守卫 `if let P = e if cond { ... }`。
                    let guard = if self.eat(&TokenKind::If) {
                        Some(self.parse_expr())
                    } else {
                        None
                    };
                    Some((pat, scrutinee, guard))
                } else {
                    None
                };
                let cond = match &let_pat {
                    Some(_) => None,
                    None => Some(self.parse_expr()),
                };
                let then = self.parse_block();
                self.skip_newlines();

                let otherwise = self.parse_else_tail();
                let span = start.merge(self.prev_span());
                if let Some((pat, scrutinee, guard)) = let_pat {
                    Stmt::IfLet {
                        pat,
                        scrutinee,
                        guard,
                        then,
                        otherwise,
                        span,
                    }
                } else {
                    Stmt::If {
                        cond: cond.expect("非 let 分支必有条件"),
                        then,
                        otherwise,
                        span,
                    }
                }
            }

            TokenKind::While => {
                // GL-04f（GAP-19 条件 3）：`while let <pat> = <scrutinee> { body }`
                // 语义 = `loop { if let <pat> = <scrutinee> { body } else { break } }`（每轮重新求值 scrutinee）。
                if self.at(&TokenKind::Let) {
                    self.bump(); // let
                    let pat = self.parse_match_pat();
                    self.expect(&TokenKind::Eq, "`=`");
                    let scrutinee = self.parse_expr();
                    // GL-04f（2027-01-02）：`while let P = e if cond { body }`——守卫失败退出循环。
                    let guard = if self.eat(&TokenKind::If) {
                        Some(self.parse_expr())
                    } else {
                        None
                    };
                    let body = self.parse_block();
                    let span = start.merge(self.prev_span());
                    let iflet = Stmt::IfLet {
                        pat,
                        scrutinee,
                        guard,
                        then: body,
                        otherwise: Some(Box::new(Stmt::Break(span))),
                        span,
                    };
                    let loop_body = Block {
                        stmts: vec![iflet],
                        tail: None,
                        span,
                    };
                    return Stmt::Loop {
                        body: loop_body,
                        span,
                    };
                }
                let cond = self.parse_expr();
                let body = self.parse_block();
                let span = start.merge(self.prev_span());
                Stmt::While { cond, body, span }
            }

            // `for i in <start>..<end> { }`（D21：v1 = 整数范围内建遍历）
            TokenKind::For => {
                // B2-R13（GL-04f）：`for (a, b) in xs` 元组解构遍历——解析元组模式，遍历体前插入
                // `let (a, b) = __man_for$<file>_<start>_<end>`（复用 R6 元组解构 resolve 去糖）。
                let target_pat = if self.at(&TokenKind::LParen) {
                    Some(self.parse_tuple_pat(false))
                } else {
                    None
                };
                let var = if target_pat.is_some() {
                    String::new()
                } else {
                    match self.peek().clone() {
                        TokenKind::Ident(n) => {
                            self.bump();
                            n
                        }
                        other => {
                            let span = self.span();
                            self.diags.push(
                                Diagnostic::error(
                                    codes::EXPECTED_TOKEN,
                                    span,
                                    format!("`for` 后面需要循环变量名，却看到{}", other.describe()),
                                )
                                .with_help(
                                    "写成 `for i in 0..n { ... }` 或 `for (a, b) in xs { ... }`",
                                ),
                            );
                            self.recover_to_newline();
                            return Stmt::Error;
                        }
                    }
                };
                if let Some(Pat::Tuple { elems, span }) = &target_pat {
                    if elems.is_empty() {
                        self.diags.push(
                            Diagnostic::error(
                                codes::EXPECTED_TOKEN,
                                *span,
                                "`for` 元组解构至少需要 1 项（`for (a,) in xs` / `for (a, b) in xs`）",
                            )
                            .with_help("单变量遍历直接写 `for x in xs`"),
                        );
                    }
                }
                if !self.expect(&TokenKind::In, "`in`") {
                    self.recover_to_newline();
                    return Stmt::Error;
                }
                let start_expr = self.parse_expr();
                // `for i in a..b` = 整数范围；`for x in xs` = 切片遍历（D62/D63）
                if self.eat(&TokenKind::DotDot) {
                    if let Some(pat) = target_pat {
                        let span = match &pat {
                            Pat::Tuple { span, .. } => *span,
                            _ => self.prev_span(),
                        };
                        self.diags.push(
                            Diagnostic::error(
                                codes::EXPECTED_TOKEN,
                                span,
                                "范围循环 `for i in a..b` 只能绑定单个变量，不能写元组解构",
                            )
                            .with_help(
                                "元组解构用于集合遍历：`for (a, b) in xs`；范围循环写 `for i in a..b`",
                            ),
                        );
                        self.recover_to_newline();
                        return Stmt::Error;
                    }
                    let end_expr = self.parse_expr();
                    let body = self.parse_block();
                    let span = start.merge(self.prev_span());
                    Stmt::For {
                        var,
                        start: start_expr,
                        end: end_expr,
                        body,
                        span,
                    }
                } else {
                    let body = self.parse_block();
                    let span = start.merge(self.prev_span());
                    if let Some(Pat::Tuple { elems, span: pspan }) = target_pat {
                        let tmp = format!("__man_for${}_{}_{}", pspan.file, pspan.start, pspan.end);
                        let init = Expr::Path(tmp.clone(), pspan);
                        let let_stmt = Stmt::Let {
                            pat: Pat::Tuple { elems, span: pspan },
                            ty: None,
                            init: Some(init),
                            span: pspan,
                        };
                        let mut stmts = Vec::with_capacity(body.stmts.len() + 1);
                        stmts.push(let_stmt);
                        stmts.extend(body.stmts);
                        let new_body = Block {
                            stmts,
                            tail: body.tail,
                            span: body.span,
                        };
                        Stmt::ForEach {
                            var: tmp,
                            iter: start_expr,
                            body: new_body,
                            span,
                        }
                    } else {
                        Stmt::ForEach {
                            var,
                            iter: start_expr,
                            body,
                            span,
                        }
                    }
                }
            }

            TokenKind::Loop => {
                let body = self.parse_block();
                let span = start.merge(self.prev_span());
                Stmt::Loop { body, span }
            }

            TokenKind::Break => Stmt::Break(start),

            TokenKind::Continue => Stmt::Continue(start),

            TokenKind::Return => {
                let value = if self.at(&TokenKind::Newline)
                    || self.at(&TokenKind::RBrace)
                    || self.at(&TokenKind::Semi)
                    || self.at_end()
                {
                    None
                } else {
                    Some(self.parse_expr())
                };
                let span = start.merge(self.prev_span());
                Stmt::Return { value, span }
            }

            _ => self.parse_stmt_expr_tail(start),
        }
    }

    /// B5-R17：表达式/赋值语句尾部（旧 `parse_stmt` 的 `_` 分支；不消费语句起始 token；逻辑原样搬出）。
    fn parse_stmt_expr_tail(&mut self, start: Span) -> Stmt {
        let expr = self.parse_expr();
        // `=` / `+=` 是语句级的（不支持 `a = b = c` 链式）
        let compound = match self.peek() {
            TokenKind::PlusEq => Some(BinOp::Add),
            TokenKind::MinusEq => Some(BinOp::Sub),
            TokenKind::StarEq => Some(BinOp::Mul),
            TokenKind::SlashEq => Some(BinOp::Div),
            TokenKind::PercentEq => Some(BinOp::Rem),
            _ => None,
        };
        if let Some(op) = compound {
            self.bump();
            let value = self.parse_expr();
            let span = start.merge(self.prev_span());
            Stmt::AssignOp {
                place: expr,
                op,
                value,
                span,
            }
        } else if self.at(&TokenKind::Eq) {
            self.bump();
            let value = self.parse_expr();
            let span = start.merge(self.prev_span());
            Stmt::Assign {
                place: expr,
                value,
                span,
            }
        } else {
            Stmt::Expr(expr)
        }
    }

    // ------------------------------------------------------------------
    // 表达式（优先级爬升）
    // ------------------------------------------------------------------

    fn parse_expr(&mut self) -> Expr {
        self.parse_binary(0)
    }

    fn parse_binary(&mut self, min_prec: u8) -> Expr {
        let mut lhs = self.parse_cast();

        while let Some((op, prec)) = self.binary_op() {
            if prec < min_prec {
                break;
            }
            self.bump();
            let rhs = self.parse_binary(prec + 1);
            let span = lhs.span().merge(rhs.span());
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                span,
            };
        }

        lhs
    }

    fn binary_op(&self) -> Option<(BinOp, u8)> {
        Some(match self.peek() {
            TokenKind::PipePipe => (BinOp::Or, 1),
            TokenKind::Pipe => (BinOp::BitOr, 3),
            TokenKind::AmpAmp => (BinOp::And, 2),
            TokenKind::Amp => (BinOp::BitAnd, 4),
            TokenKind::EqEq => (BinOp::Eq, 3),
            TokenKind::Ne => (BinOp::Ne, 3),
            TokenKind::Lt => (BinOp::Lt, 3),
            TokenKind::Le => (BinOp::Le, 3),
            TokenKind::Gt => (BinOp::Gt, 3),
            TokenKind::Ge => (BinOp::Ge, 3),
            TokenKind::Caret => (BinOp::BitXor, 5),
            TokenKind::Shl => (BinOp::Shl, 7),
            TokenKind::Shr => (BinOp::Shr, 7),
            TokenKind::Plus => (BinOp::Add, 8),
            TokenKind::Minus => (BinOp::Sub, 8),
            TokenKind::Star => (BinOp::Mul, 9),
            TokenKind::Slash => (BinOp::Div, 9),
            TokenKind::Percent => (BinOp::Rem, 9),
            _ => return None,
        })
    }

    /// `as` 的优先级：**低于一元前缀、高于二元运算**。
    ///
    /// `-x as i64` = `(-x) as i64`，`*p as i64` = `(*p) as i64`。
    /// 之前 `as` 放在 `parse_postfix` 里，会解析成 `-(x as i64)` / `*(p as i64)`（见测试 I-03）。
    fn parse_cast(&mut self) -> Expr {
        let mut expr = self.parse_unary();
        while self.at(&TokenKind::As) {
            self.bump();
            let ty = self.parse_type();
            let span = expr.span().merge(self.prev_span());
            expr = Expr::Cast {
                expr: Box::new(expr),
                ty,
                span,
            };
        }
        expr
    }

    fn parse_unary(&mut self) -> Expr {
        let start = self.span();
        // B5-R17：一元运算前缀先判再移动 token 匹配（旧 `peek().clone()` 对每个表达式克隆当前 token）。
        if !matches!(
            self.peek(),
            TokenKind::Bang | TokenKind::Minus | TokenKind::Star | TokenKind::Amp
        ) {
            return self.parse_postfix();
        }
        let tok = self.bump();
        match tok {
            TokenKind::Bang => {
                let expr = self.parse_unary();
                let span = start.merge(self.prev_span());
                Expr::Unary {
                    op: UnOp::Not,
                    expr: Box::new(expr),
                    span,
                }
            }
            TokenKind::Minus => {
                let expr = self.parse_unary();
                let span = start.merge(self.prev_span());
                Expr::Unary {
                    op: UnOp::Neg,
                    expr: Box::new(expr),
                    span,
                }
            }
            TokenKind::Star => {
                let expr = self.parse_unary();
                let span = start.merge(self.prev_span());
                Expr::Unary {
                    op: UnOp::Deref,
                    expr: Box::new(expr),
                    span,
                }
            }
            TokenKind::Amp => {
                let op = if self.eat(&TokenKind::Mut) {
                    UnOp::RefMut
                } else {
                    UnOp::Ref
                };
                let expr = self.parse_unary();
                let span = start.merge(self.prev_span());
                Expr::Unary {
                    op,
                    expr: Box::new(expr),
                    span,
                }
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Expr {
        let mut expr = self.parse_primary();

        loop {
            // B5-R17：先判继续符再移动 token 匹配（旧实现每轮 `peek().clone()`：表达式原子 token 被克隆
            // 多次（unary/postfix/primary），`Ident(String)` 每次克隆堆串）。
            if !matches!(
                self.peek(),
                TokenKind::LParen | TokenKind::Dot | TokenKind::LBracket | TokenKind::Question
            ) {
                break;
            }
            let tok = self.bump();
            match tok {
                TokenKind::LParen => {
                    let mut args = Vec::new();
                    loop {
                        self.skip_newlines();
                        if self.at(&TokenKind::RParen) || self.at_end() {
                            break;
                        }
                        args.push(self.parse_expr());
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RParen, "`)`");
                    let span = expr.span().merge(self.prev_span());
                    expr = Expr::Call {
                        callee: Box::new(expr),
                        args,
                        span,
                    };
                }

                TokenKind::Dot => {
                    // B2-R5：`t.0`/`t.1` 元组字段——`.` 后是整数字面量时按数字字段名（`Field{name:"0"}`）。
                    let mut is_numeric = false;
                    let name = if matches!(self.peek(), TokenKind::Int { .. }) {
                        let value = match self.bump() {
                            TokenKind::Int { value, .. } => value,
                            _ => 0,
                        };
                        is_numeric = true;
                        value.to_string()
                    } else {
                        let Some(n) = self.ident("字段名或方法名") else {
                            break;
                        };
                        n
                    };
                    // `recv.method(args)` / `recv.method::<T>(args)`：后面紧跟 `(` 就是方法调用（D65）
                    let mut type_args = Vec::new();
                    if !is_numeric
                        && self.at(&TokenKind::ColonColon)
                        && matches!(self.peek_at(1), TokenKind::Lt)
                    {
                        self.bump(); // `::`
                        self.bump(); // `<`
                        loop {
                            self.skip_newlines();
                            if self.at(&TokenKind::Gt) || self.at_end() {
                                break;
                            }
                            type_args.push(self.parse_generic_arg());
                            if self.pending_gt > 0 {
                                break;
                            }
                            if !self.eat(&TokenKind::Comma) {
                                break;
                            }
                        }
                        if !self.eat_gt() {
                            self.diags.push(Diagnostic::error(
                                codes::EXPECTED_TOKEN,
                                self.span(),
                                "这里需要 `>`",
                            ));
                        }
                    }
                    if !is_numeric && (self.at(&TokenKind::LParen) || !type_args.is_empty()) {
                        let has_lparen = self.at(&TokenKind::LParen);
                        if !has_lparen {
                            self.diags.push(Diagnostic::error(
                                codes::EXPECTED_TOKEN,
                                self.span(),
                                "方法级泛型实参后需要 `(`",
                            ));
                        }
                        let mut args = Vec::new();
                        if has_lparen {
                            self.bump();
                            loop {
                                self.skip_newlines();
                                if self.at(&TokenKind::RParen) || self.at_end() {
                                    break;
                                }
                                args.push(self.parse_expr());
                                if !self.eat(&TokenKind::Comma) {
                                    break;
                                }
                            }
                            self.expect(&TokenKind::RParen, "`)`");
                        }
                        let span = expr.span().merge(self.prev_span());
                        expr = Expr::MethodCall {
                            recv: Box::new(expr),
                            method: name,
                            type_args,
                            args,
                            span,
                        };
                        continue;
                    }
                    let span = expr.span().merge(self.prev_span());
                    expr = Expr::Field {
                        base: Box::new(expr),
                        name,
                        span,
                    };
                }

                TokenKind::LBracket => {
                    // 2027-01-01 GL-04f（GAP-33 F8）：开区间切片——`s[i..]`/`s[..j]`/`s[..]`。
                    if self.eat(&TokenKind::DotDot) {
                        let end = if self.at(&TokenKind::RBracket) {
                            None
                        } else {
                            Some(Box::new(self.parse_expr()))
                        };
                        self.expect(&TokenKind::RBracket, "`]`");
                        let span = expr.span().merge(self.prev_span());
                        expr = Expr::Slice {
                            base: Box::new(expr),
                            start: None,
                            end,
                            span,
                        };
                    } else {
                        let index = self.parse_expr();
                        // 第 237 轮：`v[a..b]` —— Vec 切片（`..` 后解析结束表达式）。
                        if self.eat(&TokenKind::DotDot) {
                            let end = if self.at(&TokenKind::RBracket) {
                                None
                            } else {
                                Some(Box::new(self.parse_expr()))
                            };
                            self.expect(&TokenKind::RBracket, "`]`");
                            let span = expr.span().merge(self.prev_span());
                            expr = Expr::Slice {
                                base: Box::new(expr),
                                start: Some(Box::new(index)),
                                end,
                                span,
                            };
                        } else {
                            self.expect(&TokenKind::RBracket, "`]`");
                            let span = expr.span().merge(self.prev_span());
                            expr = Expr::Index {
                                base: Box::new(expr),
                                index: Box::new(index),
                                span,
                            };
                        }
                    }
                }

                // L8c G3：`expr?` —— 错误提前返回
                TokenKind::Question => {
                    let span = expr.span().merge(self.prev_span());
                    expr = Expr::Try {
                        expr: Box::new(expr),
                        span,
                    };
                }

                _ => break,
            }
        }

        expr
    }

    /// 把一个字符串字面量变成 `Str` 或 `FormatStr`（规划 §7.7）。
    ///
    /// - 没有 `@` → `Str`
    /// - `@@` → 字面量 `@`
    /// - `@name` → `Named`
    /// - `@{expr}` → `Interp`
    fn string_literal(&mut self, text: String, span: Span) -> Expr {
        if !text.contains('@') {
            return Expr::Str(text, span);
        }
        let bytes: Vec<char> = text.chars().collect();
        let mut parts: Vec<FormatPart> = Vec::new();
        let mut lit = String::new();
        let mut i = 0;
        while i < bytes.len() {
            let ch = bytes[i];
            if ch != '@' {
                lit.push(ch);
                i += 1;
                continue;
            }
            // `@@` → 字面量 `@`
            if i + 1 < bytes.len() && bytes[i + 1] == '@' {
                lit.push('@');
                i += 2;
                continue;
            }
            if !lit.is_empty() {
                parts.push(FormatPart::Lit(std::mem::take(&mut lit)));
            }
            // `@{expr}`
            if i + 1 < bytes.len() && bytes[i + 1] == '{' {
                let mut depth = 0usize;
                let mut j = i + 1;
                let mut inner = String::new();
                while j < bytes.len() {
                    if bytes[j] == '{' {
                        depth += 1;
                        if depth == 1 {
                            j += 1;
                            continue;
                        }
                    } else if bytes[j] == '}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    inner.push(bytes[j]);
                    j += 1;
                }
                // 2027-01-01 GL-04f：`@{expr:spec}`——顶层（非 `::`、非字符串内）最后一个 `:` 后为说明符。
                let (expr_src, spec_src) = split_interp_spec(&inner);
                let spec = match spec_src.as_deref() {
                    None => crate::ast::FormatSpec::plain(),
                    Some(sp) => match parse_format_spec(sp) {
                        Ok(s) => s,
                        Err(msg) => {
                            self.diags
                                .push(Diagnostic::error(codes::FORMAT_MISUSE, span, msg));
                            crate::ast::FormatSpec::plain()
                        }
                    },
                };
                match parse_expr_only(&expr_src) {
                    Some(e) => parts.push(FormatPart::Interp {
                        expr: Box::new(e),
                        spec,
                    }),
                    None => self.diags.push(Diagnostic::error(
                        codes::EXPECTED_EXPR,
                        span,
                        format!("`@{{...}}` 里的表达式无法解析：`{expr_src}`"),
                    )),
                }
                i = j + 1;
                continue;
            }
            // `@name`
            let mut j = i + 1;
            let mut name = String::new();
            while j < bytes.len() && (bytes[j].is_alphanumeric() || bytes[j] == '_') {
                name.push(bytes[j]);
                j += 1;
            }
            if name.is_empty() {
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_EXPR,
                    span,
                    "`@` 后面必须是标识符或 `{`；只想输出 `@` 请写 `@@`",
                ));
                i += 1;
                continue;
            }
            parts.push(FormatPart::Named(name));
            i = j;
        }
        if !lit.is_empty() {
            parts.push(FormatPart::Lit(lit));
        }
        // 全是字面量（例如只有 `@@` 转义）→ 还是普通 `str`，不是 `Format`
        if parts.iter().all(|p| matches!(p, FormatPart::Lit(_))) {
            let mut s = String::new();
            for p in parts {
                if let FormatPart::Lit(x) = p {
                    s.push_str(&x);
                }
            }
            return Expr::Str(s, span);
        }
        Expr::FormatStr { parts, span }
    }

    /// L9b：`|x: i64, y: i64| -> i64 { ... }`（零参用 `||`）。
    /// v1 必须写参数类型和返回类型：语义层要立刻得到 `fn(...) -> R` 做函数指针。
    fn parse_closure(&mut self) -> Expr {
        let start = self.span();
        let mut params: Vec<(String, Type)> = Vec::new();
        if matches!(self.peek(), TokenKind::PipePipe) {
            self.bump(); // `||`
        } else {
            self.bump(); // `|`
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::Pipe) || self.at_end() {
                    break;
                }
                let Some(name) = self.ident("闭包参数名") else {
                    break;
                };
                self.expect(&TokenKind::Colon, "`:`");
                let ty = self.parse_type();
                params.push((name, ty));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::Pipe, "`|`");
        }
        let ret = if self.eat(&TokenKind::Arrow) {
            Box::new(self.parse_type())
        } else {
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_TYPE,
                self.span(),
                "闭包必须写返回类型：`|x: i64| -> i64 { ... }`",
            ));
            Box::new(Type::Error)
        };
        let body = Box::new(self.parse_block());
        let span = start.merge(self.prev_span());
        Expr::Closure {
            params,
            ret,
            body,
            span,
        }
    }

    fn parse_primary(&mut self) -> Expr {
        let start = self.span();
        // B5-R17：不消费 token 的入口先判（闭包 `|`/`||`、`asm`、`match`）；其余 `bump()` 移动 token 匹配，
        // 避免每原子 `peek().clone()` 克隆 `Ident(String)`/`Str(String)`（readall 40k 解析主要开销之一）。
        if matches!(self.peek(), TokenKind::Pipe | TokenKind::PipePipe) {
            return self.parse_closure();
        }
        if matches!(self.peek(), TokenKind::Asm) {
            return self.parse_asm();
        }
        if matches!(self.peek(), TokenKind::Match) {
            return self.parse_match();
        }
        // 2027-01-02 GL-04f：块表达式（`match` 分支体 `pat => { ... }` 等）；块尾仍须 `()`/`!`。
        if matches!(self.peek(), TokenKind::LBrace) {
            let block = self.parse_block();
            let span = start.merge(self.prev_span());
            return Expr::Block {
                block: Box::new(block),
                span,
            };
        }
        let known = matches!(
            self.peek(),
            TokenKind::Str(_)
                | TokenKind::Int { .. }
                | TokenKind::Float { .. }
                | TokenKind::Char(_)
                | TokenKind::True
                | TokenKind::False
                | TokenKind::Ident(_)
                | TokenKind::LBracket
                | TokenKind::LParen
        );
        if !known {
            let got = self.peek().describe();
            self.diags.push(Diagnostic::error(
                codes::EXPECTED_EXPR,
                start,
                format!("这里需要表达式，却看到{got}"),
            ));
            return Expr::Error(start);
        }
        let tok = self.bump();
        match tok {
            // L9b：闭包 `|x: i64| -> i64 { ... }`（v1 只支持不捕获环境的闭包）
            TokenKind::Pipe | TokenKind::PipePipe => self.parse_closure(),
            TokenKind::Str(s) => self.string_literal(s, start),
            TokenKind::Int { value, suffix } => Expr::Int {
                value,
                suffix,
                span: start,
            },
            TokenKind::Float { value, suffix } => Expr::Float {
                value,
                suffix,
                span: start,
            },
            TokenKind::Char(c) => Expr::Char(c, start),

            TokenKind::True => Expr::Bool(true, start),
            TokenKind::False => Expr::Bool(false, start),
            TokenKind::Ident(name) => {
                // GL-11a 主线 R8（2026-12-19）：布局内建（BI-12/13/14；06 §3.3.6）。
                // `size_of::<T>()` / `align_of::<T>()`：`::<` 是内建形式的 turbofish（不是路径）。
                if matches!(name.as_str(), "size_of" | "align_of")
                    && self.at(&TokenKind::ColonColon)
                    && matches!(self.peek_at(1), TokenKind::Lt)
                {
                    self.bump(); // `::`
                    self.bump(); // `<`
                    let ty = self.parse_type();
                    if !self.eat_gt() {
                        let span = self.span();
                        self.diags.push(Diagnostic::error(
                            codes::EXPECTED_TOKEN,
                            span,
                            "`size_of::<T>()`/`align_of::<T>()` 需要一个类型实参并以 `>` 结束",
                        ));
                    }
                    self.expect(&TokenKind::LParen, "`(`");
                    self.expect(&TokenKind::RParen, "`)`");
                    let span = start.merge(self.prev_span());
                    let kind = if name == "size_of" {
                        LayoutKind::SizeOf
                    } else {
                        LayoutKind::AlignOf
                    };
                    Expr::Layout {
                        kind,
                        ty,
                        field: None,
                        span,
                    }
                } else if name == "offset_of" && self.at(&TokenKind::LParen) {
                    // `offset_of(T, field(.field)*)`：第一个参数是**类型**（不是值）；
                    // 第二个是字段路径（2027-01-01 起支持嵌套结构体字段 `outer.inner.x`，以 `.` 连接；
                    // 元组/元组结构体数字字段 `0`/`1` 也可作路径段，如 `offset_of(Pair, 0)`/`offset_of(W, pair.1)`）。
                    self.bump(); // `(`
                    let ty = self.parse_type();
                    self.expect(&TokenKind::Comma, "`,`");
                    let mut field = match self.offset_path_segment() {
                        Some(seg) => seg,
                        None => self.ident("字段名").unwrap_or_default(),
                    };
                    while self.eat(&TokenKind::Dot) {
                        let seg = match self.offset_path_segment() {
                            Some(seg) => seg,
                            None => match self.ident("字段名") {
                                Some(seg) => seg,
                                None => break,
                            },
                        };
                        field.push('.');
                        field.push_str(&seg);
                    }
                    self.expect(&TokenKind::RParen, "`)`");
                    let span = start.merge(self.prev_span());
                    Expr::Layout {
                        kind: LayoutKind::OffsetOf,
                        ty,
                        field: Some(field),
                        span,
                    }
                } else if self.at(&TokenKind::ColonColon)
                    && matches!(self.peek_at(1), TokenKind::Lt)
                {
                    // GL-04b：显式泛型实参（turbofish）——`f::<T>` / `Enum::<T>::Variant`
                    self.bump(); // `::`
                    self.bump(); // `<`
                    let mut type_args = Vec::new();
                    loop {
                        self.skip_newlines();
                        if self.at(&TokenKind::Gt) || self.at_end() {
                            break;
                        }
                        type_args.push(self.parse_generic_arg());
                        if self.pending_gt > 0 {
                            break;
                        }
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    if !self.eat_gt() {
                        self.diags.push(Diagnostic::error(
                            codes::EXPECTED_TOKEN,
                            self.span(),
                            "这里需要 `>`",
                        ));
                    }
                    let mut rest = Vec::new();
                    let mut method_type_args = Vec::new();
                    while self.eat(&TokenKind::ColonColon) {
                        if self.at(&TokenKind::Lt) {
                            method_type_args = self.parse_turbofish_args();
                            break;
                        }
                        match self.ident("变体名") {
                            Some(seg) => rest.push(seg),
                            None => break,
                        }
                    }
                    let span = start.merge(self.prev_span());
                    Expr::GenericPath {
                        name,
                        type_args,
                        rest,
                        method_type_args,
                        span,
                    }
                } else if self.at(&TokenKind::ColonColon) {
                    let mut path = vec![name];
                    let mut method_type_args = Vec::new();
                    let mut has_method_turbofish = false;
                    while self.eat(&TokenKind::ColonColon) {
                        if self.at(&TokenKind::Lt) {
                            method_type_args = self.parse_turbofish_args();
                            has_method_turbofish = true;
                            break;
                        }
                        match self.ident("变体名") {
                            Some(seg) => path.push(seg),
                            None => break,
                        }
                    }
                    let span = start.merge(self.prev_span());
                    if has_method_turbofish {
                        let name = path.remove(0);
                        Expr::GenericPath {
                            name,
                            type_args: Vec::new(),
                            rest: path,
                            method_type_args,
                            span,
                        }
                    } else {
                        Expr::Variant { path, span }
                    }
                } else {
                    Expr::Path(name, start)
                }
            }
            TokenKind::LBracket => {
                let mut elems = Vec::new();
                let mut first: Option<Expr> = None;
                loop {
                    self.skip_newlines();
                    if self.at(&TokenKind::RBracket) || self.at_end() {
                        break;
                    }
                    let e = self.parse_expr();
                    // `[v; N]`：重复，交给 MIR 的 Repeat，不在这里展开
                    if first.is_none() && self.at(&TokenKind::Semi) {
                        self.bump();
                        // GL-11a R4：重复次数 = 常量表达式（`[0; LEN]`、`[0; LEN * 2]`、`[0; 2 + 2]`）。
                        let count = Box::new(self.parse_expr());
                        first = Some(Expr::Repeat {
                            value: Box::new(e),
                            count,
                            span: start.merge(self.prev_span()),
                        });
                        break;
                    }
                    first.get_or_insert_with(|| e.clone());
                    elems.push(e);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                if let Some(Expr::Repeat { .. }) = first {
                    if elems.is_empty() {
                        let rep = first.unwrap();
                        self.expect(&TokenKind::RBracket, "`]`");
                        return rep;
                    }
                }
                self.expect(&TokenKind::RBracket, "`]`");
                let span = start.merge(self.prev_span());
                Expr::ArrayLit { elems, span }
            }

            TokenKind::LParen => {
                let first = self.parse_expr();
                // B2-R5/R15：`(a, b, ...)` 元组字面量（允许尾逗号）；`(a,)` 单元素元组；`(e)` 仍是括号。
                if self.eat(&TokenKind::Comma) {
                    let mut elems = vec![first];
                    loop {
                        self.skip_newlines();
                        if self.at(&TokenKind::RParen) || self.at_end() {
                            break;
                        }
                        elems.push(self.parse_expr());
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RParen, "`)`");
                    let span = start.merge(self.prev_span());
                    Expr::Tuple { elems, span }
                } else {
                    self.expect(&TokenKind::RParen, "`)`");
                    Expr::Paren(Box::new(first))
                }
            }
            TokenKind::Asm => self.parse_asm(),
            TokenKind::Match => self.parse_match(),
            _ => {
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_EXPR,
                    start,
                    "这里需要表达式",
                ));
                Expr::Error(start)
            }
        }
    }

    // ------------------------------------------------------------------
    // match
    // ------------------------------------------------------------------

    fn parse_match(&mut self) -> Expr {
        let start = self.span();
        self.bump(); // match

        let scrutinee = self.parse_expr();

        let mut arms = Vec::new();
        if self.expect(&TokenKind::LBrace, "`{`") {
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RBrace) || self.at_end() {
                    break;
                }

                let astart = self.span();
                let before = self.pos;
                let pat = self.parse_match_pat();
                self.skip_newlines();
                let guard = if self.eat(&TokenKind::If) {
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect(&TokenKind::FatArrow, "`=>`");
                let body = self.parse_expr();
                let span = astart.merge(self.prev_span());
                arms.push(MatchArm {
                    pat,
                    guard,
                    body,
                    span,
                });

                let _ = self.eat(&TokenKind::Comma);

                // 防死循环（曾导致 OOM）：分支完全没消费 token 时必须报错并强制前进，
                // 否则畸形输入会让外层 loop 无限 push 诊断。
                if self.pos == before && !self.at(&TokenKind::RBrace) && !self.at_end() {
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_EXPR,
                        self.span(),
                        "match 分支没有解析出模式/表达式",
                    ));
                    self.bump();
                }
            }
            self.expect(&TokenKind::RBrace, "`}`");
        }

        let span = start.merge(self.prev_span());
        Expr::Match {
            scrutinee: Box::new(scrutinee),
            arms,
            span,
        }
    }

    fn parse_match_pat(&mut self) -> MatchPat {
        let start = self.span();

        if let TokenKind::Ident(n) = self.peek().clone() {
            if n == "_" {
                self.bump();
                return MatchPat::Wild;
            }
        }

        // 第 256 轮：字面量模式——整数（可带前导 `-` 与后缀）、`bool`、`char`。
        // 负号只跟整数组合；`-` 后不是整数字面量时报错并返回 Error（避免死循环）。
        match self.peek().clone() {
            TokenKind::Int { value, suffix } => {
                self.bump();
                return MatchPat::Int {
                    value,
                    suffix,
                    negative: false,
                    span: start.merge(self.prev_span()),
                };
            }
            TokenKind::Minus => {
                self.bump();
                if let TokenKind::Int { value, suffix } = self.peek().clone() {
                    self.bump();
                    return MatchPat::Int {
                        value,
                        suffix,
                        negative: true,
                        span: start.merge(self.prev_span()),
                    };
                }
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    self.span(),
                    "`-` 后面需要整数字面量模式（如 `-1i64`）",
                ));
                return MatchPat::Error;
            }
            TokenKind::True => {
                self.bump();
                return MatchPat::Bool {
                    value: true,
                    span: start.merge(self.prev_span()),
                };
            }
            TokenKind::False => {
                self.bump();
                return MatchPat::Bool {
                    value: false,
                    span: start.merge(self.prev_span()),
                };
            }
            TokenKind::Char(c) => {
                self.bump();
                return MatchPat::Char {
                    value: c,
                    span: start.merge(self.prev_span()),
                };
            }
            _ => {}
        }

        // 2027-01-02 GL-04f：match 的不可反驳解构模式——元组 `(a, b)`（可嵌套/`mut`/`_`）、
        // 元组结构体 `P(a, b)`、具名结构体 `S { x, y }`、`Box(pat)`；复用 `let` 解构的 `Pat` 解析器。
        if self.at(&TokenKind::LParen) {
            let pat = self.parse_tuple_pat(false);
            let span = start.merge(self.prev_span());
            return MatchPat::Destructure { pat, span };
        }
        if let TokenKind::Ident(n) = self.peek().clone() {
            if n == "Box" && matches!(self.peek_at(1), TokenKind::LParen) {
                let pat = self.parse_box_pat(false);
                let span = start.merge(self.prev_span());
                return MatchPat::Destructure { pat, span };
            }
            if n != "_" && matches!(self.peek_at(1), TokenKind::LParen) {
                let pat = self.parse_tuple_struct_pat(false);
                let span = start.merge(self.prev_span());
                return MatchPat::Destructure { pat, span };
            }
            if n != "_" && matches!(self.peek_at(1), TokenKind::LBrace) {
                let pat = self.parse_struct_pat(false);
                let span = start.merge(self.prev_span());
                return MatchPat::Destructure { pat, span };
            }
        }
        let mut path = Vec::new();
        match self.ident("模式") {
            Some(first) => path.push(first),
            None => return MatchPat::Error,
        }
        // GL-04b S4：泛型枚举模式 `Maybe::<i64>::Some(v)`（显式实参；mono 实例化后改写为 Variant）
        let mut generic_pat: Option<(Vec<Type>, String)> = None;
        if self.at(&TokenKind::ColonColon) && matches!(self.peek_at(1), TokenKind::Lt) {
            self.bump(); // `::`
            self.bump(); // `<`
            let mut type_args = Vec::new();
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::Gt) || self.at_end() {
                    break;
                }
                type_args.push(self.parse_generic_arg());
                if self.pending_gt > 0 {
                    break;
                }
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            if !self.eat_gt() {
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    self.span(),
                    "这里需要 `>`",
                ));
            }
            let variant = if self.eat(&TokenKind::ColonColon) {
                self.ident("变体名").unwrap_or_default()
            } else {
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    self.span(),
                    "`Name::<...>` 后需要 `::变体名`",
                ));
                String::new()
            };
            generic_pat = Some((type_args, variant));
        }
        while self.eat(&TokenKind::ColonColon) {
            match self.ident("变体名") {
                Some(seg) => path.push(seg),
                None => break,
            }
        }

        let mut bindings = Vec::new();
        if self.at(&TokenKind::LParen) {
            self.bump();
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RParen) || self.at_end() {
                    break;
                }
                match self.peek().clone() {
                    TokenKind::Ident(n) if n == "_" => {
                        self.bump();
                        bindings.push(None);
                    }
                    TokenKind::Ident(n) => {
                        self.bump();
                        bindings.push(Some(n));
                    }
                    _ => break,
                }
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "`)`");
        }

        let span = start.merge(self.prev_span());
        if let Some((type_args, variant)) = generic_pat {
            if let Some(first) = path.first() {
                return MatchPat::GenericVariant {
                    name: first.clone(),
                    type_args,
                    variant,
                    bindings,
                    span,
                };
            }
            return MatchPat::Error;
        }
        MatchPat::Variant {
            path,
            bindings,
            span,
        }
    }

    // ------------------------------------------------------------------
    // asm!
    // ------------------------------------------------------------------

    fn parse_asm(&mut self) -> Expr {
        let start = self.span();
        self.bump(); // asm
        self.expect(&TokenKind::Bang, "`!`");

        if !self.expect(&TokenKind::LParen, "`(`") {
            return Expr::Error(start);
        }

        let template = match self.peek().clone() {
            TokenKind::Str(s) => {
                self.bump();
                s
            }
            other => {
                self.diags.push(Diagnostic::error(
                    codes::EXPECTED_TOKEN,
                    self.span(),
                    format!(
                        "`asm!` 的第一个参数必须是字符串，却看到{}",
                        other.describe()
                    ),
                ));
                return Expr::Error(start);
            }
        };

        let mut operands = Vec::new();
        let mut options: Vec<String> = Vec::new();
        while self.eat(&TokenKind::Comma) {
            self.skip_newlines();
            if self.at(&TokenKind::RParen) || self.at_end() {
                break;
            }

            // `in` 是关键字（`for x in`），不是标识符；asm 约束里要特殊接受
            let kind = match self.peek().clone() {
                TokenKind::In => {
                    self.bump();
                    "in".to_string()
                }
                TokenKind::Ident(name) => {
                    self.bump();
                    name
                }
                other => {
                    let span = self.span();
                    self.diags.push(Diagnostic::error(
                        codes::EXPECTED_TOKEN,
                        span,
                        format!(
                            "这里需要 asm 约束（in/out/inout/lateout/clobber），却看到{}",
                            other.describe()
                        ),
                    ));
                    break;
                }
            };

            match kind.as_str() {
                "clobber" => {
                    self.expect(&TokenKind::LParen, "`(`");
                    let value = match self.peek().clone() {
                        TokenKind::Str(s) => {
                            self.bump();
                            s
                        }
                        _ => String::new(),
                    };
                    self.expect(&TokenKind::RParen, "`)`");
                    operands.push(AsmOperand::Clobber(value));
                }
                "options" => {
                    // `options(nostack, preserves_flags)`：v1 只是提示
                    self.expect(&TokenKind::LParen, "`(`");
                    while let TokenKind::Ident(name) = self.peek().clone() {
                        self.bump();
                        const KNOWN: [&str; 5] =
                            ["nostack", "preserves_flags", "nomem", "pure", "readonly"];
                        if !KNOWN.contains(&name.as_str()) {
                            let span = self.prev_span();
                            self.diags.push(
                                Diagnostic::error(
                                    codes::ASM_OPTION,
                                    span,
                                    format!("未知的 asm 选项 `{name}`"),
                                )
                                .with_help(
                                    "可用：nostack / preserves_flags / nomem / pure / readonly",
                                ),
                            );
                        }
                        options.push(name);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    self.expect(&TokenKind::RParen, "`)`");
                }

                "in" | "out" | "inout" | "lateout" => {
                    self.expect(&TokenKind::LParen, "`(`");
                    // 寄存器类：`reg`（自由分配）或 `"dx"`（指定寄存器）
                    let reg = match self.peek().clone() {
                        TokenKind::Str(s) => {
                            self.bump();
                            s
                        }
                        _ => self.ident("寄存器类（reg）").unwrap_or_default(),
                    };
                    self.expect(&TokenKind::RParen, "`)`");

                    let arg = self.parse_expr();

                    operands.push(match kind.as_str() {
                        "in" => AsmOperand::In { reg, expr: arg },
                        "out" => AsmOperand::Out { reg, place: arg },
                        "inout" => AsmOperand::InOut {
                            reg,
                            place: arg.clone(),
                            expr: arg,
                        },
                        _ => AsmOperand::LateOut { reg, place: arg },
                    });
                }
                other => {
                    self.diags.push(Diagnostic::error(
                        codes::ASM_CONSTRAINT,
                        self.prev_span(),
                        format!("未知的 asm 约束 `{other}`"),
                    ));
                    // 吞到 asm 的右括号：一个手误只报一条，不级联
                    let mut depth = 0usize;
                    while !self.at_end() {
                        if self.at(&TokenKind::LParen) {
                            depth += 1;
                        } else if self.at(&TokenKind::RParen) {
                            if depth == 0 {
                                break;
                            }
                            depth -= 1;
                        }
                        self.bump();
                    }
                    break;
                }
            }
        }

        self.expect(&TokenKind::RParen, "`)`");
        let span = start.merge(self.prev_span());

        // 模板占位符校验：`$N` 的 N 必须在操作数范围内。
        // `$$` 是 LLVM 的转义（字面量 `$`），要整对跳过。
        let count = operands.len();
        let chars: Vec<char> = template.chars().collect();
        let mut k = 0;
        while k < chars.len() {
            if chars[k] != '$' {
                k += 1;
                continue;
            }
            if chars.get(k + 1) == Some(&'$') {
                k += 2;
                continue;
            }
            let digits: String = chars[k + 1..]
                .iter()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let problem = match digits.parse::<usize>() {
                Ok(n) if n < count => None,
                Ok(n) => Some(format!("`${n}` 超出操作数范围（共 {count} 个）")),
                Err(_) => Some("`$` 后面需要数字占位符，如 `$0`".to_string()),
            };
            if let Some(message) = problem {
                self.diags
                    .push(Diagnostic::error(codes::ASM_PLACEHOLDER, span, message));
                break;
            }
            k += 1 + digits.len();
        }
        Expr::Asm(AsmExpr {
            template,
            operands,
            options,
            span,
        })
    }
}
