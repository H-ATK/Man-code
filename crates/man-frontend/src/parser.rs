//! 递归下降解析器（任务 2.2）。
//!
//! 目前覆盖：表达式、语句、`fn` 声明。`budget` 声明在下一步补上。
//! 三条实现要点：
//! 1. **优先级爬升**：`parse_binary(min_prec)`，左结合用 `prec + 1` 递归。
//! 2. **两种调用形态**靠**空格**区分：`f(1)` 是括号调用，`f (1)` 是裸调用。
//!    判定用 token 的 span 是否紧贴，不靠猜。
//! 3. **裸调用吃满**：实参用逗号分段、每段是完整表达式，最后一个实参一直吃到
//!    行尾 / `)` / `}`。这条规则在 `docs/spec/syntax-v0.1.md` §5.2 里写了全部易错点。

use std::collections::HashMap;

use crate::ast::{
    AssignOp, BinaryOp, Block, BudgetDecl, CallStyle, Expr, ExprKind, Field, FnDecl, Item, Param,
    Place, Program, Stmt, StmtKind, StructDecl, Type, TypeName, UnaryOp,
};
use crate::diag::{codes, Diagnostic};
use crate::lexer::lex;
use crate::span::Span;
use crate::token::{Token, TokenKind};

/// 便捷入口：源码 → 表达式 + 诊断。测试和后续的 `--emit=ast` 都用它。
pub fn parse_expression(src: &str) -> (Expr, Vec<Diagnostic>) {
    let lexed = lex(src);
    let mut diags = lexed.diags;
    let mut parser = Parser::new(&lexed.tokens);
    let expr = parser.parse_expr();
    diags.extend(parser.into_diagnostics());
    (expr, diags)
}

/// 便捷入口：源码 → 顶层语句序列 + 诊断。
///
/// `fn` / `budget` 这两个「项」还没进来（下一步），目前只解析语句。
pub fn parse_statements(src: &str) -> (Vec<Stmt>, Vec<Diagnostic>) {
    let lexed = lex(src);
    let mut diags = lexed.diags;
    let mut parser = Parser::new(&lexed.tokens);
    let stmts = parser.parse_program_body();
    diags.extend(parser.into_diagnostics());
    (stmts, diags)
}

/// 便捷入口：源码 → 整个文件（`fn` 声明 + 顶层语句）+ 诊断。
pub fn parse_program(src: &str) -> (Program, Vec<Diagnostic>) {
    let lexed = lex(src);
    let mut diags = lexed.diags;
    let mut parser = Parser::new(&lexed.tokens);
    let program = parser.parse_items();
    diags.extend(parser.into_diagnostics());
    (program, diags)
}

/// 预扫一遍 token 流，把 `struct NAME` 里的名字收集起来并编号。
///
/// 为什么要预扫：字段类型可以直接写 `Point`，而 `Point` 可能后面才声明。
/// 先拿到全部名字，解析类型时就能直接得到编号。
fn scan_struct_names(tokens: &[Token]) -> HashMap<String, u32> {
    let mut ids = HashMap::new();
    let mut next = 0u32;

    for (index, token) in tokens.iter().enumerate() {
        if token.kind != TokenKind::Struct {
            continue;
        }
        if let Some(Token {
            kind: TokenKind::Ident(name),
            ..
        }) = tokens.get(index + 1)
        {
            let entry = ids.entry(name.clone()).or_insert_with(|| {
                let id = next;
                next += 1;
                id
            });
            let _ = entry;
        }
    }

    ids
}

pub struct Parser<'t> {
    tokens: &'t [Token],
    pos: usize,
    diags: Vec<Diagnostic>,
    /// 结构体名 → 编号。解析前先扫一遍，这样字段类型能引用后声明的结构体。
    struct_ids: HashMap<String, u32>,
}

impl<'t> Parser<'t> {
    pub fn new(tokens: &'t [Token]) -> Self {
        debug_assert!(!tokens.is_empty(), "token 流至少要有 Eof");
        Self {
            tokens,
            pos: 0,
            diags: Vec::new(),
            struct_ids: scan_struct_names(tokens),
        }
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diags
    }

    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.diags
    }

    /// 是否已经吃到末尾。
    pub fn at_end(&self) -> bool {
        matches!(self.peek(), TokenKind::Eof)
    }

    /// 当前 token（越界时夹到最后一个，永远是 Eof）。
    pub fn current(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    // ------------------------------------------------------------------
    // 游标
    // ------------------------------------------------------------------

    fn peek(&self) -> &TokenKind {
        &self.current().kind
    }

    fn current_span(&self) -> Span {
        self.current().span
    }

    /// 前进一个 token，但**绝不越过 Eof**。
    fn bump(&mut self) {
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn check(&self, expected: &TokenKind) -> bool {
        std::mem::discriminant(self.peek()) == std::mem::discriminant(expected)
    }

    fn eat(&mut self, expected: &TokenKind) -> bool {
        if self.check(expected) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn error(&mut self, code: &'static str, span: Span, message: impl Into<String>) {
        self.diags.push(Diagnostic::error(code, span, message));
    }

    // ------------------------------------------------------------------
    // 表达式
    // ------------------------------------------------------------------

    /// 表达式入口：优先级最低的一层。
    pub fn parse_expr(&mut self) -> Expr {
        self.parse_binary(0)
    }

    fn parse_binary(&mut self, min_prec: u8) -> Expr {
        let mut lhs = self.parse_unary();

        while let Some((op, prec)) = binary_op(self.peek()) {
            if prec < min_prec {
                break;
            }
            self.bump();
            // 左结合：右侧要求更高的优先级
            let rhs = self.parse_binary(prec + 1);
            let span = lhs.span.merge(rhs.span);
            lhs = Expr::new(
                ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            );
        }

        lhs
    }

    fn parse_unary(&mut self) -> Expr {
        let start = self.current_span();
        match self.peek() {
            TokenKind::Minus => {
                self.bump();
                let operand = self.parse_unary();
                let span = Span {
                    start: start.start,
                    end: operand.span.end,
                };
                Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Neg,
                        operand: Box::new(operand),
                    },
                    span,
                )
            }
            TokenKind::Not => {
                self.bump();
                let operand = self.parse_unary();
                let span = Span {
                    start: start.start,
                    end: operand.span.end,
                };
                Expr::new(
                    ExprKind::Unary {
                        op: UnaryOp::Not,
                        operand: Box::new(operand),
                    },
                    span,
                )
            }
            // `*p`：解引用。和 `-` / `!` / `&` 同为前缀一元运算符
            TokenKind::Star => {
                self.bump();
                let operand = self.parse_unary();
                let span = Span {
                    start: start.start,
                    end: operand.span.end,
                };
                Expr::new(ExprKind::Deref(Box::new(operand)), span)
            }
            // `&x`：取地址。只允许变量——`&(1 + 2)` 没有稳定地址
            TokenKind::Amp => {
                self.bump();
                match self.peek().clone() {
                    TokenKind::Ident(name) => {
                        self.bump();
                        let expr = Expr::new(ExprKind::AddrOf(name), start);
                        // 允许 `&x as i64`
                        self.apply_casts(expr)
                    }
                    other => {
                        let msg = format!("`&` 后面必须是一个变量名，却看到 {}", other.describe());
                        self.diags.push(
                            Diagnostic::error(codes::NOT_ADDRESSABLE, start, msg)
                                .with_help("临时值没有稳定地址；先 `let` 一个变量再取地址"),
                        );
                        // 跳到行尾：否则 `&(1+2)` 里的 `(1+2)` 会被当成下一条语句，
                        // 一个手误报两个错
                        self.recover_to_statement_end();
                        Expr::new(ExprKind::Error, start)
                    }
                }
            }
            _ => self.parse_postfix(),
        }
    }

    /// `as` 是后缀运算符，比所有二元运算符都紧。
    fn parse_postfix(&mut self) -> Expr {
        let mut expr = self.parse_primary();

        // 后缀：`p.x` 与 `p[i]`，比 `as` 绑得更紧
        loop {
            if self.check(&TokenKind::LBracket) {
                let open = self.current_span();
                self.bump();
                let index = self.parse_expr();
                if self.check(&TokenKind::RBracket) {
                    self.bump();
                } else {
                    self.error(codes::UNEXPECTED_TOKEN, self.current_span(), "缺少 `]`");
                    return Expr::new(ExprKind::Error, expr.span);
                }
                let span = Span {
                    start: expr.span.start,
                    end: open.end,
                };
                expr = Expr::new(
                    ExprKind::Index {
                        base: Box::new(expr),
                        index: Box::new(index),
                    },
                    span,
                );
                continue;
            }
            if !self.check(&TokenKind::Dot) {
                break;
            }
            self.bump();
            let field_span = self.current_span();
            let name = match self.peek().clone() {
                TokenKind::Ident(name) => {
                    self.bump();
                    name
                }
                other => {
                    let msg = format!("`.` 后面需要一个字段名，却看到 {}", other.describe());
                    self.error(codes::UNEXPECTED_TOKEN, field_span, msg);
                    return Expr::new(ExprKind::Error, expr.span);
                }
            };
            let span = Span {
                start: expr.span.start,
                end: field_span.end,
            };
            expr = Expr::new(
                ExprKind::Field {
                    base: Box::new(expr),
                    name,
                },
                span,
            );
        }

        self.apply_casts(expr)
    }

    /// 处理后缀 `as`：`x as i64`、`&x as i64`、`p as *u8`。
    ///
    /// 单独抽出来是因为 `&x` 也走这条路——`&x as i64` 的意思是 `(&x) as i64`。
    fn apply_casts(&mut self, mut expr: Expr) -> Expr {
        while self.check(&TokenKind::As) {
            self.bump();
            let ty_span = self.current_span();
            let Some(ty) = self.parse_type() else {
                // 已经报过错，收手，别再往下滚雪球
                return Expr::new(ExprKind::Error, expr.span);
            };
            let span = Span {
                start: expr.span.start,
                end: ty_span.end,
            };
            expr = Expr::new(
                ExprKind::Cast {
                    operand: Box::new(expr),
                    ty,
                },
                span,
            );
        }

        expr
    }

    /// 解析一个类型：`i64`、`*u8` 等。
    ///
    /// v0.2 只允许**单层**指针：`**u8` 会报 E0407，而不是默默接受。
    fn parse_type(&mut self) -> Option<Type> {
        // 指针形态：`*` 必须紧跟类型名
        if self.check(&TokenKind::Star) {
            let star = self.current_span();
            self.bump();

            let inner = self.parse_type()?;
            if let Type::Struct(id) = inner {
                return Some(Type::PtrStruct(id));
            }
            let Some(pointee) = inner.scalar() else {
                self.diags.push(
                    Diagnostic::error(codes::MULTI_LEVEL_PTR, star, "v0.2 只支持单层指针")
                        .with_help("`**T` 需要多级指针，留到后续版本"),
                );
                return None;
            };
            return Some(Type::Ptr(pointee));
        }

        let span = self.current_span();
        let name = match self.peek() {
            TokenKind::Ident(name) => name.clone(),
            other => {
                let msg = format!("这里需要一个类型名，却看到 {}", other.describe());
                self.error(codes::UNEXPECTED_TOKEN, span, msg);
                self.recover();
                return None;
            }
        };
        self.bump();

        match TypeName::from_keyword(&name) {
            Some(ty) => Some(Type::Scalar(ty)),
            None => {
                // 不是内置类型：可能是结构体名
                if let Some(id) = self.struct_ids.get(&name) {
                    return Some(Type::Struct(*id));
                }
                self.diags.push(
                    Diagnostic::error(codes::UNKNOWN_TYPE, span, format!("未知的类型名 `{name}`"))
                        .with_help(
                            "支持：i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 bool str void、`*T`，以及已声明的结构体",
                        ),
                );
                None
            }
        }
    }

    fn parse_primary(&mut self) -> Expr {
        let span = self.current_span();
        let token = self.peek().clone();

        match token {
            TokenKind::Int(v) => {
                self.bump();
                Expr::new(ExprKind::Int(v), span)
            }
            TokenKind::Float(v) => {
                self.bump();
                Expr::new(ExprKind::Float(v), span)
            }
            TokenKind::True => {
                self.bump();
                Expr::new(ExprKind::Bool(true), span)
            }
            TokenKind::False => {
                self.bump();
                Expr::new(ExprKind::Bool(false), span)
            }
            TokenKind::Null => {
                self.bump();
                Expr::new(ExprKind::Null, span)
            }
            TokenKind::Str(parts) => {
                self.bump();
                Expr::new(ExprKind::Str(parts), span)
            }
            TokenKind::Ident(name) => {
                self.bump();
                self.parse_call_or_ident(name, span)
            }
            TokenKind::LParen => {
                self.bump();
                let inner = self.parse_expr();
                let close = self.current_span();
                if !self.eat(&TokenKind::RParen) {
                    self.error(codes::MISSING_DELIMITER, close, "缺少 `)`");
                }
                Expr::new(
                    ExprKind::Group(Box::new(inner)),
                    Span {
                        start: span.start,
                        end: close.end,
                    },
                )
            }
            other => {
                let msg = format!("这里需要一个表达式，却看到 {}", other.describe());
                self.error(codes::UNEXPECTED_TOKEN, span, msg);
                self.recover();
                Expr::new(ExprKind::Error, span)
            }
        }
    }

    /// 已经吃掉标识符：判断它是变量、括号调用还是裸调用。
    fn parse_call_or_ident(&mut self, name: String, name_span: Span) -> Expr {
        // 形态 A：`f(1)` —— 只有**紧贴**才算，`f (1)` 是裸调用。
        let tight_paren =
            self.check(&TokenKind::LParen) && self.current_span().start == name_span.end;

        if tight_paren {
            self.bump(); // (
            let mut args = Vec::new();
            if !self.check(&TokenKind::RParen) {
                loop {
                    args.push(self.parse_expr());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
            }
            let close = self.current_span();
            if !self.eat(&TokenKind::RParen) {
                self.error(codes::MISSING_DELIMITER, close, "缺少 `)`");
            }
            let span = Span {
                start: name_span.start,
                end: close.end,
            };
            return Expr::new(
                ExprKind::Call {
                    callee: name,
                    args,
                    style: CallStyle::Bracket,
                },
                span,
            );
        }

        // 形态 B：`f a, b` —— 实参是逗号分隔的完整表达式，所以会「吃满」
        if starts_expr(self.peek()) {
            let mut args = Vec::new();
            loop {
                args.push(self.parse_expr());
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            let end = args.last().map_or(name_span.end, |a| a.span.end);
            let span = Span {
                start: name_span.start,
                end,
            };
            return Expr::new(
                ExprKind::Call {
                    callee: name,
                    args,
                    style: CallStyle::Bare,
                },
                span,
            );
        }

        Expr::new(ExprKind::Ident(name), name_span)
    }

    /// 错误恢复：吃掉当前 token，除非它是「结构边界」——那些交给上层处理。
    fn recover(&mut self) {
        match self.peek() {
            TokenKind::Eof
            | TokenKind::Newline
            | TokenKind::RParen
            | TokenKind::RBrace
            | TokenKind::Comma => {}
            _ => self.bump(),
        }
    }

    // ------------------------------------------------------------------
    // 语句（任务 2.2 第二步）
    // ------------------------------------------------------------------

    /// 解析到文件末尾，返回顶层语句序列。
    pub fn parse_program_body(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        loop {
            self.skip_newlines();
            if self.at_end() {
                break;
            }
            let before = self.pos;
            stmts.push(self.parse_stmt());
            if self.pos == before {
                // 防御：任何一条语句都必须至少吃掉一个 token
                self.bump();
            }
        }
        stmts
    }

    /// 空行折叠：连续换行当成一个语句边界。
    fn skip_newlines(&mut self) {
        while self.check(&TokenKind::Newline) {
            self.bump();
        }
    }

    fn parse_stmt(&mut self) -> Stmt {
        let span = self.current_span();
        match self.peek() {
            TokenKind::Let => self.parse_let(span),
            TokenKind::Print => self.parse_print(span),
            TokenKind::If => self.parse_if(span),
            TokenKind::While => self.parse_while(span),
            TokenKind::For => self.parse_for(span),
            TokenKind::Return => self.parse_return(span),
            TokenKind::Break => {
                self.bump();
                self.end_of_statement();
                Stmt::new(StmtKind::Break, span)
            }
            TokenKind::Continue => {
                self.bump();
                self.end_of_statement();
                Stmt::new(StmtKind::Continue, span)
            }
            TokenKind::LBrace => {
                let block = self.parse_block();
                let span = block.span;
                Stmt::new(StmtKind::Block(block), span)
            }
            TokenKind::Unsafe => {
                self.bump();
                let block = self.parse_block();
                let span = block.span;
                Stmt::new(StmtKind::Unsafe(block), span)
            }
            TokenKind::Volatile => {
                self.bump();
                let block = self.parse_block();
                let span = block.span;
                Stmt::new(StmtKind::Volatile(block), span)
            }
            _ => self.parse_expr_or_assign(span),
        }
    }

    fn parse_let(&mut self, start: Span) -> Stmt {
        self.bump(); // let
        let mutable = self.eat(&TokenKind::Mut);

        let name = match self.peek().clone() {
            TokenKind::Ident(name) => {
                self.bump();
                name
            }
            other => {
                let msg = format!("`let` 后面需要一个变量名，却看到 {}", other.describe());
                self.error(codes::UNEXPECTED_TOKEN, self.current_span(), msg);
                self.recover_to_statement_end();
                return Stmt::new(StmtKind::Error, start);
            }
        };

        let ty = if self.eat(&TokenKind::Colon) {
            self.parse_type()
        } else {
            None
        };

        if !self.eat(&TokenKind::Eq) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNEXPECTED_TOKEN,
                    self.current_span(),
                    "`let` 需要一个初始值",
                )
                .with_help("写成 `let 名字 = 值`；v0.1 不支持先声明后赋值"),
            );
            self.recover_to_statement_end();
            return Stmt::new(StmtKind::Error, start);
        }

        let init = self.parse_expr();
        let end = init.span.end;
        self.end_of_statement();
        Stmt::new(
            StmtKind::Let {
                mutable,
                name,
                ty,
                init,
            },
            Span {
                start: start.start,
                end,
            },
        )
    }

    fn parse_print(&mut self, start: Span) -> Stmt {
        self.bump(); // print
        let expr = self.parse_expr();
        let end = expr.span.end;
        self.end_of_statement();
        Stmt::new(
            StmtKind::Print(expr),
            Span {
                start: start.start,
                end,
            },
        )
    }

    fn parse_if(&mut self, start: Span) -> Stmt {
        self.bump(); // if
        let cond = self.parse_expr();
        let then = self.parse_block();

        // `} else {` 允许跨行，但**不能**顺手把语句结束的换行吞掉：
        // 只有确实看到 else，才推进那些换行。
        let else_branch = if self.looks_like_else() {
            self.skip_newlines();
            self.bump(); // else
            if self.check(&TokenKind::If) {
                let inner = self.current_span();
                Some(Box::new(self.parse_if(inner)))
            } else {
                let block = self.parse_block();
                let bspan = block.span;
                Some(Box::new(Stmt::new(StmtKind::Block(block), bspan)))
            }
        } else {
            None
        };

        let end = else_branch.as_ref().map_or(then.span.end, |s| s.span.end);
        Stmt::new(
            StmtKind::If {
                cond,
                then,
                else_branch,
            },
            Span {
                start: start.start,
                end,
            },
        )
    }

    fn parse_while(&mut self, start: Span) -> Stmt {
        self.bump(); // while
        let cond = self.parse_expr();
        let body = self.parse_block();
        let span = Span {
            start: start.start,
            end: body.span.end,
        };
        Stmt::new(StmtKind::While { cond, body }, span)
    }

    fn parse_for(&mut self, start: Span) -> Stmt {
        self.bump(); // for

        let var = match self.peek().clone() {
            TokenKind::Ident(name) => {
                self.bump();
                name
            }
            other => {
                let msg = format!("`for` 后面需要一个循环变量，却看到 {}", other.describe());
                self.error(codes::UNEXPECTED_TOKEN, self.current_span(), msg);
                self.recover_to_statement_end();
                return Stmt::new(StmtKind::Error, start);
            }
        };

        if !self.eat(&TokenKind::In) {
            self.diags.push(
                Diagnostic::error(codes::UNEXPECTED_TOKEN, self.current_span(), "缺少 `in`")
                    .with_help("写法是 `for i in 0..10 { ... }`"),
            );
            self.recover_to_statement_end();
            return Stmt::new(StmtKind::Error, start);
        }

        let from = self.parse_expr();

        if !self.eat(&TokenKind::DotDot) {
            self.diags.push(
                Diagnostic::error(codes::UNEXPECTED_TOKEN, self.current_span(), "缺少 `..`")
                    .with_help("区间是左闭右开的：`0..10` 表示 0 到 9"),
            );
            self.recover_to_statement_end();
            return Stmt::new(StmtKind::Error, start);
        }

        let to = self.parse_expr();
        let body = self.parse_block();
        let span = Span {
            start: start.start,
            end: body.span.end,
        };
        Stmt::new(
            StmtKind::For {
                var,
                from,
                to,
                body,
            },
            span,
        )
    }

    fn parse_return(&mut self, start: Span) -> Stmt {
        self.bump(); // return
        let has_value = !matches!(
            self.peek(),
            TokenKind::Newline | TokenKind::Eof | TokenKind::RBrace
        );
        let value = if has_value {
            Some(self.parse_expr())
        } else {
            None
        };
        let end = value.as_ref().map_or(start.end, |e| e.span.end);
        self.end_of_statement();
        Stmt::new(
            StmtKind::Return(value),
            Span {
                start: start.start,
                end,
            },
        )
    }

    /// 赋值语句，或「裸表达式」的错误提示。
    ///
    /// v0.1 不允许把表达式当语句（没有副作用语法），所以 `f(x)` 单独一行会报错。
    fn parse_expr_or_assign(&mut self, start: Span) -> Stmt {
        let expr = self.parse_expr();

        let op = match self.peek() {
            TokenKind::Eq => Some(AssignOp::Set),
            TokenKind::PlusEq => Some(AssignOp::Add),
            TokenKind::MinusEq => Some(AssignOp::Sub),
            TokenKind::StarEq => Some(AssignOp::Mul),
            TokenKind::SlashEq => Some(AssignOp::Div),
            TokenKind::PercentEq => Some(AssignOp::Rem),
            _ => None,
        };

        if let Some(op) = op {
            self.bump();
            let value = self.parse_expr();
            let end = value.span.end;

            let target = match &expr.kind {
                ExprKind::Ident(name) => Place::Var(name.clone()),
                // `*p = v`：通过指针写入（第 5 步）
                ExprKind::Deref(inner) => Place::Deref((**inner).clone()),
                // `p.x = v`：结构体字段写入
                ExprKind::Field { base, name } => Place::Field {
                    base: (**base).clone(),
                    name: name.clone(),
                },
                // `p[i] = v`
                ExprKind::Index { base, index } => Place::Index {
                    base: (**base).clone(),
                    index: (**index).clone(),
                },
                _ => {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNEXPECTED_TOKEN,
                            expr.span,
                            "赋值左边必须是一个变量名或指针解引用",
                        )
                        .with_help("支持 `x = 1` 和 `*p = 1` 两种形式"),
                    );
                    self.recover_to_statement_end();
                    return Stmt::new(
                        StmtKind::Error,
                        Span {
                            start: start.start,
                            end,
                        },
                    );
                }
            };

            self.end_of_statement();
            return Stmt::new(
                StmtKind::Assign { target, op, value },
                Span {
                    start: start.start,
                    end,
                },
            );
        }

        // 函数调用可以单独成句：`poke(p, 1)` 这种只有副作用的调用
        if matches!(expr.kind, ExprKind::Call { .. }) {
            let span = expr.span;
            self.end_of_statement();
            return Stmt::new(StmtKind::ExprStmt(expr), span);
        }

        if !matches!(expr.kind, ExprKind::Error) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNEXPECTED_TOKEN,
                    expr.span,
                    "表达式不能单独作为一条语句",
                )
                .with_help("要输出就写 `print ...`；调用函数请用 `f(...)` 形式"),
            );
            self.recover_to_statement_end();
        }
        Stmt::new(StmtKind::Error, expr.span)
    }

    fn parse_block(&mut self) -> Block {
        let open = self.current_span();
        if !self.eat(&TokenKind::LBrace) {
            self.error(codes::MISSING_DELIMITER, open, "缺少 `{`");
        }

        let mut stmts = Vec::new();
        loop {
            self.skip_newlines();
            if self.check(&TokenKind::RBrace) || self.at_end() {
                break;
            }
            let before = self.pos;
            stmts.push(self.parse_stmt());
            if self.pos == before {
                self.bump();
            }
        }

        let close = self.current_span();
        if !self.eat(&TokenKind::RBrace) {
            self.error(codes::MISSING_DELIMITER, close, "缺少 `}`");
        }

        Block::new(
            stmts,
            Span {
                start: open.start,
                end: close.end,
            },
        )
    }

    /// 跳过若干换行后，下一个是不是 `else`（用于 `} else {` 跨行）。
    fn looks_like_else(&self) -> bool {
        let mut i = self.pos;
        while i < self.tokens.len() && matches!(self.tokens[i].kind, TokenKind::Newline) {
            i += 1;
        }
        i < self.tokens.len() && matches!(self.tokens[i].kind, TokenKind::Else)
    }

    /// 语句结束：消费一个换行；碰到 `}` / EOF 也接受；
    /// 其他情况报「这里应该换行」，并跳到行尾恢复。
    fn end_of_statement(&mut self) {
        let kind = self.peek().clone();
        match kind {
            TokenKind::Newline => {
                self.bump();
            }
            TokenKind::Eof | TokenKind::RBrace => {}
            other => {
                let span = self.current_span();
                let msg = format!(
                    "这里应该换行：Man 用换行分隔语句，却看到 {}",
                    other.describe()
                );
                self.error(codes::MISSING_NEWLINE, span, msg);
                self.recover_to_statement_end();
            }
        }
    }

    fn recover_to_statement_end(&mut self) {
        loop {
            match self.peek() {
                TokenKind::Newline => {
                    self.bump();
                    return;
                }
                TokenKind::Eof | TokenKind::RBrace => return,
                // 撞上一个块就整块跳过，否则 `for` 头部写错会连带报出
                // 一串「这里需要一个表达式」的连锁错误
                TokenKind::LBrace => self.skip_balanced_block(),
                _ => self.bump(),
            }
        }
    }

    /// 已经站在 `{` 上，跳到配对的 `}` 之后（括号不配对时停在 Eof）。
    fn skip_balanced_block(&mut self) {
        let mut depth = 0usize;
        loop {
            match self.peek() {
                TokenKind::LBrace => {
                    depth += 1;
                    self.bump();
                }
                TokenKind::RBrace => {
                    depth = depth.saturating_sub(1);
                    self.bump();
                    if depth == 0 {
                        return;
                    }
                }
                TokenKind::Eof => return,
                _ => self.bump(),
            }
        }
    }

    // ------------------------------------------------------------------
    // 顶层项（任务 2.2 第三步：fn）
    // ------------------------------------------------------------------

    /// `struct Point { x: i64, y: i64 }`
    ///
    /// 名字到编号的映射在解析前就扫好了（见 `parse_program`），
    /// 所以字段类型可以直接引用后面才声明的结构体。
    fn parse_struct(&mut self) -> Item {
        let start = self.current_span();
        self.bump(); // struct

        let name = match self.peek().clone() {
            TokenKind::Ident(name) => {
                self.bump();
                name
            }
            other => {
                let msg = format!("`struct` 后面需要一个名字，却看到 {}", other.describe());
                self.error(codes::UNEXPECTED_TOKEN, self.current_span(), msg);
                self.recover_to_statement_end();
                return Item::Error;
            }
        };

        let id = self.struct_ids.get(&name).copied().unwrap_or(0);
        let mut fields = Vec::new();

        if !self.check(&TokenKind::LBrace) {
            let msg = format!("结构体 `{name}` 后面需要 `{{`");
            self.error(codes::UNEXPECTED_TOKEN, self.current_span(), msg);
            self.recover_to_statement_end();
            return Item::Error;
        }
        self.bump(); // {

        while !self.check(&TokenKind::RBrace) && !self.at_end() {
            self.skip_newlines();
            if self.check(&TokenKind::RBrace) {
                break;
            }

            let field_span = self.current_span();
            let Some(field_name) = (match self.peek().clone() {
                TokenKind::Ident(n) => Some(n),
                other => {
                    let msg = format!("字段名必须是标识符，却看到 {}", other.describe());
                    self.error(codes::UNEXPECTED_TOKEN, field_span, msg);
                    None
                }
            }) else {
                self.recover_to_statement_end();
                continue;
            };
            self.bump();

            if !self.check(&TokenKind::Colon) {
                let msg = format!("字段 `{field_name}` 后面需要 `:`");
                self.error(codes::UNEXPECTED_TOKEN, self.current_span(), msg);
                self.recover_to_statement_end();
                continue;
            }
            self.bump();

            let ty = match self.parse_type() {
                Some(ty) => ty,
                None => {
                    self.recover_to_statement_end();
                    continue;
                }
            };

            fields.push(Field {
                name: field_name,
                ty,
                span: field_span,
            });

            // 字段之间用逗号或换行分隔
            if self.check(&TokenKind::Comma) {
                self.bump();
            }
            self.skip_newlines();
        }

        if self.check(&TokenKind::RBrace) {
            let brace = self.current_span();
            self.bump();
            Item::Struct(StructDecl {
                name,
                id,
                fields,
                span: Span {
                    start: start.start,
                    end: brace.end,
                },
            })
        } else {
            self.error(
                codes::UNEXPECTED_TOKEN,
                self.current_span(),
                "结构体没有闭合",
            );
            Item::Error
        }
    }

    /// 解析整个文件：`budget` / `fn` 声明 + 顶层语句。
    pub fn parse_items(&mut self) -> Program {
        let mut items = Vec::new();
        let mut seen_budget = false;

        loop {
            self.skip_newlines();
            if self.at_end() {
                break;
            }
            let before = self.pos;

            if self.check(&TokenKind::Budget) {
                let start = self.current_span();
                self.bump();
                if seen_budget {
                    self.diags.push(Diagnostic::error(
                        codes::DUPLICATE_BUDGET,
                        start,
                        "`budget` 只能声明一次",
                    ));
                } else if !items.is_empty() {
                    self.diags.push(
                        Diagnostic::error(
                            codes::BUDGET_POSITION,
                            start,
                            "`budget` 必须是文件里的第一个项",
                        )
                        .with_help("把它挪到文件最前面"),
                    );
                }
                seen_budget = true;
                items.push(self.parse_budget(start));
            } else if self.check(&TokenKind::Fn) {
                items.push(self.parse_fn());
            } else if self.check(&TokenKind::Struct) {
                items.push(self.parse_struct());
            } else {
                items.push(Item::Stmt(self.parse_stmt()));
            }

            if self.pos == before {
                self.bump();
            }
        }
        Program { items }
    }

    fn parse_fn(&mut self) -> Item {
        let start = self.current_span();
        self.bump(); // fn

        let name = match self.peek().clone() {
            TokenKind::Ident(name) => {
                self.bump();
                name
            }
            other => {
                let msg = format!("`fn` 后面需要一个函数名，却看到 {}", other.describe());
                self.error(codes::UNEXPECTED_TOKEN, self.current_span(), msg);
                self.recover_to_statement_end();
                return Item::Error;
            }
        };

        // 参数表两种写法：`fn f(a: i64)` 与 `fn f a: i64`
        let params = if self.check(&TokenKind::LParen) {
            self.parse_params_paren()
        } else {
            self.parse_params_bare()
        };

        let ret = if self.eat(&TokenKind::Arrow) {
            self.parse_type()
        } else {
            None
        };

        let body = self.parse_block();
        let span = Span {
            start: start.start,
            end: body.span.end,
        };

        Item::Fn(FnDecl {
            name,
            params,
            ret,
            body,
            span,
        })
    }

    fn parse_params_bare(&mut self) -> Vec<Param> {
        let mut params = Vec::new();
        while matches!(self.peek(), TokenKind::Ident(_)) {
            match self.parse_one_param() {
                Some(param) => params.push(param),
                None => break,
            }
            // 多参数必须用逗号；没逗号就认为参数表结束（后面该是 `->` 或 `{`）
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        params
    }

    fn parse_params_paren(&mut self) -> Vec<Param> {
        self.bump(); // (
        let mut params = Vec::new();
        if !self.check(&TokenKind::RParen) {
            while let Some(param) = self.parse_one_param() {
                params.push(param);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        if !self.eat(&TokenKind::RParen) {
            let span = self.current_span();
            self.error(codes::MISSING_DELIMITER, span, "缺少 `)`");
        }
        params
    }

    fn parse_one_param(&mut self) -> Option<Param> {
        let start = self.current_span();

        let name = match self.peek().clone() {
            TokenKind::Ident(name) => {
                self.bump();
                name
            }
            other => {
                let msg = format!("这里需要一个参数名，却看到 {}", other.describe());
                self.error(codes::UNEXPECTED_TOKEN, self.current_span(), msg);
                self.recover_in_header();
                return None;
            }
        };

        if !self.eat(&TokenKind::Colon) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNEXPECTED_TOKEN,
                    self.current_span(),
                    "参数要写成 `名字: 类型`",
                )
                .with_help("例如 `fn add a: i64, b: i64 -> i64 { ... }`"),
            );
            self.recover_in_header();
            return None;
        }

        let ty_span = self.current_span();
        let ty = self.parse_type()?;
        Some(Param {
            name,
            ty,
            span: start.merge(ty_span),
        })
    }

    /// 函数头写坏时的恢复：跳到 `{` / `->` / 行尾，
    /// **不要**把整个函数体当垃圾吃掉——后面还要接着解析它。
    fn recover_in_header(&mut self) {
        while !matches!(
            self.peek(),
            TokenKind::LBrace | TokenKind::Arrow | TokenKind::Newline | TokenKind::Eof
        ) {
            self.bump();
        }
    }

    // ------------------------------------------------------------------
    // 内存预算（任务 2.2 第四步）
    // ------------------------------------------------------------------

    /// 已经吃掉 `budget`：解析「数字 + 单位」，换算成字节。
    fn parse_budget(&mut self, start: Span) -> Item {
        let Some((bytes, value_span)) = self.parse_size() else {
            return Item::Error;
        };
        self.end_of_statement();
        Item::Budget(BudgetDecl {
            bytes,
            span: Span {
                start: start.start,
                end: value_span.end,
            },
        })
    }

    fn parse_size(&mut self) -> Option<(u64, Span)> {
        let number_span = self.current_span();
        let number = match self.peek().clone() {
            TokenKind::Int(v) if v >= 0 => v as u64,
            other => {
                self.diags.push(
                    Diagnostic::error(
                        codes::BAD_BUDGET,
                        number_span,
                        format!("`budget` 后面需要一个数字，却看到 {}", other.describe()),
                    )
                    .with_help("例如 `budget 8KB`"),
                );
                self.recover_to_statement_end();
                return None;
            }
        };
        self.bump();

        let unit_span = self.current_span();
        let unit = match self.peek().clone() {
            TokenKind::Ident(unit) => {
                self.bump();
                unit
            }
            other => {
                self.diags.push(
                    Diagnostic::error(
                        codes::BAD_BUDGET,
                        unit_span,
                        format!("内存预算缺少单位，却看到 {}", other.describe()),
                    )
                    .with_help("单位：B / KB / KiB / MB / MiB / GB / GiB"),
                );
                self.recover_to_statement_end();
                return None;
            }
        };

        let Some(multiplier) = unit_multiplier(&unit) else {
            self.diags.push(
                Diagnostic::error(
                    codes::BAD_BUDGET,
                    unit_span,
                    format!("未知的内存单位 `{unit}`"),
                )
                .with_help("单位大小写不敏感：B / KB(1000) / KiB(1024) / MB / MiB / GB / GiB"),
            );
            self.recover_to_statement_end();
            return None;
        };

        match number.checked_mul(multiplier) {
            Some(bytes) => Some((
                bytes,
                Span {
                    start: number_span.start,
                    end: unit_span.end,
                },
            )),
            None => {
                self.diags.push(Diagnostic::error(
                    codes::BAD_BUDGET,
                    number_span.merge(unit_span),
                    "内存预算超出 u64 范围",
                ));
                None
            }
        }
    }
}

/// 内存单位（大小写不敏感）→ 字节倍数。
fn unit_multiplier(unit: &str) -> Option<u64> {
    Some(match unit.to_ascii_lowercase().as_str() {
        "b" => 1,
        "kb" => 1_000,
        "kib" => 1_024,
        "mb" => 1_000_000,
        "mib" => 1_024 * 1_024,
        "gb" => 1_000_000_000,
        "gib" => 1_024 * 1_024 * 1_024,
        _ => return None,
    })
}

/// 裸调用的触发条件：**严格**限定为这些 token。
///
/// 注意 `-` 和 `!` 不在里面：它们同时是一元/二元运算符，
/// 若算进来 `x - 1` 会被误判成 `x(-1)`。
fn starts_expr(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Int(_)
            | TokenKind::Float(_)
            | TokenKind::Str(_)
            | TokenKind::Ident(_)
            | TokenKind::LParen
            | TokenKind::True
            | TokenKind::False
    )
}

/// 二元运算符 + 优先级（数字越大越紧）。
fn binary_op(kind: &TokenKind) -> Option<(BinaryOp, u8)> {
    use TokenKind::*;
    Some(match kind {
        OrOr => (BinaryOp::Or, 1),
        AndAnd => (BinaryOp::And, 2),
        Pipe => (BinaryOp::BitOr, 3),
        Caret => (BinaryOp::BitXor, 4),
        Amp => (BinaryOp::BitAnd, 5),
        EqEq => (BinaryOp::Eq, 6),
        NotEq => (BinaryOp::Ne, 6),
        Lt => (BinaryOp::Lt, 7),
        LtEq => (BinaryOp::Le, 7),
        Gt => (BinaryOp::Gt, 7),
        GtEq => (BinaryOp::Ge, 7),
        Shl => (BinaryOp::Shl, 8),
        Shr => (BinaryOp::Shr, 8),
        Plus => (BinaryOp::Add, 9),
        Minus => (BinaryOp::Sub, 9),
        Star => (BinaryOp::Mul, 10),
        Slash => (BinaryOp::Div, 10),
        Percent => (BinaryOp::Rem, 10),
        _ => return None,
    })
}
