//! AST → 文本（`--emit=ast` 的实现基础）。
//!
//! 目的不是"漂亮"，而是**可核对**：L1 的验收是"切片能解析且形状正确"，
//! 所以输出要能一眼看出属性、类型、语句种类。

use crate::ast::*;
use std::fmt::Write as _;

/// 把整个程序渲染成缩进树。
pub fn dump(program: &Program) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "program ({} items)", program.items.len());
    for item in &program.items {
        dump_item(&mut out, item, 1);
    }
    out
}

fn indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push_str("  ");
    }
}

fn dump_item(out: &mut String, item: &Item, level: usize) {
    match item {
        Item::Static {
            name,
            ty: t,
            init,
            mutable,
            ..
        } => {
            let _ = writeln!(
                out,
                "static {}{}: {} = {}",
                if *mutable { "mut " } else { "" },
                name,
                ty(t),
                expr(init)
            );
        }
        Item::Use(u) => {
            indent(out, level);
            let _ = writeln!(out, "use {}", u.path.join("::"));
        }
        Item::Const(c) => {
            indent(out, level);
            let _ = writeln!(out, "const {}: {} = {}", c.name, ty(&c.ty), expr(&c.value));
        }
        Item::Fn(f) => {
            indent(out, level);

            let mut head = String::new();
            for attr in &f.attrs {
                head.push_str(&format!("#[{}] ", attr.name));
            }
            if f.is_const {
                head.push_str("const ");
            }
            if f.is_unsafe {
                head.push_str("unsafe ");
            }
            if let Some(abi) = &f.abi {
                head.push_str(&format!("extern \"{abi}\" "));
            }

            let params: Vec<String> = f
                .params
                .iter()
                .map(|p| format!("{}: {}", p.name, ty(&p.ty)))
                .collect();

            let ret = match &f.ret {
                None => String::new(),
                Some(t) => format!(" {}", ty(t)),
            };

            let _ = writeln!(out, "{}fn {}({}){}", head, f.name, params.join(", "), ret);
            dump_block(out, &f.body, level + 1);
        }
        Item::Struct(s) => {
            indent(out, level);
            // B2-R8：元组结构体（字段名恰为 "0".."n-1"）按位置写回 `struct S(T1, T2)`。
            let is_tuple = !s.fields.is_empty()
                && s.fields
                    .iter()
                    .enumerate()
                    .all(|(i, f)| f.name == i.to_string());
            if is_tuple {
                let parts: Vec<String> = s.fields.iter().map(|f| ty(&f.ty)).collect();
                let _ = writeln!(out, "struct {}({})", s.name, parts.join(", "));
            } else {
                let _ = writeln!(out, "struct {}", s.name);
                for field in &s.fields {
                    indent(out, level + 1);
                    let bw = match &field.bit_width {
                        Some(w) => format!(" : {}", expr(w)),
                        None => String::new(),
                    };
                    let _ = writeln!(out, "{}: {}{}", field.name, ty(&field.ty), bw);
                }
            }
        }
        Item::Enum(e) => {
            indent(out, level);
            let _ = writeln!(out, "enum {}", e.name);
            for variant in &e.variants {
                indent(out, level + 1);
                if variant.fields.is_empty() {
                    let _ = writeln!(out, "{}", variant.name);
                } else {
                    let parts: Vec<String> = variant.fields.iter().map(ty).collect();
                    let _ = writeln!(out, "{}({})", variant.name, parts.join(", "));
                }
            }
        }
        Item::Trait(t) => {
            indent(out, level);
            let _ = writeln!(out, "trait {}", t.name);
            for m in &t.methods {
                indent(out, level + 1);
                let mut params: Vec<String> = Vec::new();
                if let Some(r) = m.receiver {
                    params.push(
                        match r {
                            Receiver::Value => "self",
                            Receiver::Ref => "&self",
                            Receiver::RefMut => "&mut self",
                        }
                        .to_string(),
                    );
                }
                params.extend(
                    m.params
                        .iter()
                        .map(|p| format!("{}: {}", p.name, ty(&p.ty))),
                );
                let ret = match &m.ret {
                    None => String::new(),
                    Some(t) => format!(" {}", ty(t)),
                };
                let tp = if m.type_params.is_empty() {
                    String::new()
                } else {
                    format!(
                        "<{}>",
                        m.type_params
                            .iter()
                            .map(|p| {
                                if p.is_const {
                                    format!(
                                        "const {}: {}",
                                        p.name,
                                        p.const_ty.as_ref().map(ty).unwrap_or_default()
                                    )
                                } else {
                                    p.name.clone()
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                };
                let _ = writeln!(out, "fn {}{}({}){}", m.name, tp, params.join(", "), ret);
            }
        }
        Item::Impl(i) => {
            indent(out, level);
            match &i.trait_name {
                Some(name) => {
                    let _ = writeln!(out, "impl {} for {}", name, ty(&i.self_ty));
                }
                None => {
                    let _ = writeln!(out, "impl {}", ty(&i.self_ty));
                }
            }
            for f in &i.methods {
                dump_item(out, &Item::Fn(f.clone()), level + 1);
            }
        }
        Item::Error => {
            indent(out, level);
            let _ = writeln!(out, "<error item>");
        }
    }
}

fn dump_block(out: &mut String, block: &Block, level: usize) {
    indent(out, level);
    let _ = writeln!(out, "block");
    for stmt in &block.stmts {
        dump_stmt(out, stmt, level + 1);
    }
    if let Some(tail) = &block.tail {
        indent(out, level + 1);
        let _ = writeln!(out, "tail {}", expr(tail));
    }
}

fn dump_stmt(out: &mut String, stmt: &Stmt, level: usize) {
    indent(out, level);
    match stmt {
        Stmt::Let {
            pat, ty: t, init, ..
        } => {
            let _ = write!(out, "let {}", pat_name(pat));
            if let Some(t) = t {
                let _ = write!(out, ": {}", ty(t));
            }
            if let Some(e) = init {
                let _ = write!(out, " = {}", expr(e));
            }
            out.push('\n');
        }
        Stmt::Expr(e) => {
            let _ = writeln!(out, "expr {}", expr(e));
        }
        Stmt::Semi(e) => {
            let _ = writeln!(out, "semi {}", expr(e));
        }
        Stmt::Assign { place, value, .. } => {
            let _ = writeln!(out, "assign {} = {}", expr(place), expr(value));
        }
        Stmt::AssignOp {
            place, op, value, ..
        } => {
            let _ = writeln!(
                out,
                "assignop {} {}= {}",
                expr(place),
                bin_sym(*op),
                expr(value)
            );
        }
        Stmt::Unsafe { body, .. } => {
            let _ = writeln!(out, "unsafe");
            dump_block(out, body, level + 1);
        }
        Stmt::Unchecked { body, .. } => {
            let _ = writeln!(out, "unchecked");
            dump_block(out, body, level + 1);
        }
        Stmt::If {
            cond,
            then,
            otherwise,
            ..
        } => {
            let _ = writeln!(out, "if {}", expr(cond));
            dump_block(out, then, level + 1);
            if let Some(other) = otherwise {
                indent(out, level);
                let _ = writeln!(out, "else");
                dump_stmt(out, other, level + 1);
            }
        }
        Stmt::While { cond, body, .. } => {
            let _ = writeln!(out, "while {}", expr(cond));
            dump_block(out, body, level + 1);
        }
        Stmt::IfLet {
            pat,
            scrutinee,
            guard,
            then,
            otherwise,
            ..
        } => {
            match guard {
                Some(g) => {
                    let _ = writeln!(
                        out,
                        "if let {} = {} if {}",
                        pat_text(pat),
                        expr(scrutinee),
                        expr(g)
                    );
                }
                None => {
                    let _ = writeln!(out, "if let {} = {}", pat_text(pat), expr(scrutinee));
                }
            }
            dump_block(out, then, level + 1);
            if let Some(other) = otherwise {
                indent(out, level);
                let _ = writeln!(out, "else");
                dump_stmt(out, other, level + 1);
            }
        }
        Stmt::LetElse {
            pat,
            init,
            guard,
            else_block,
            ..
        } => {
            let _ = write!(out, "let {} = {}", pat_text(pat), expr(init));
            if let Some(guard) = guard {
                let _ = write!(out, " if {}", expr(guard));
            }
            let _ = writeln!(out, " else");
            dump_block(out, else_block, level + 1);
        }
        Stmt::For {
            var,
            start,
            end,
            body,
            ..
        } => {
            let _ = writeln!(out, "for {} in {}..{}", var, expr(start), expr(end));
            dump_block(out, body, level + 1);
        }
        Stmt::ForEach {
            var, iter, body, ..
        } => {
            let _ = writeln!(out, "for {} in {}", var, expr(iter));
            dump_block(out, body, level + 1);
        }
        Stmt::Loop { body, .. } => {
            let _ = writeln!(out, "loop");
            dump_block(out, body, level + 1);
        }
        Stmt::Break(_) => {
            let _ = writeln!(out, "break");
        }
        Stmt::Continue(_) => {
            let _ = writeln!(out, "continue");
        }
        Stmt::Return { value, .. } => match value {
            Some(e) => {
                let _ = writeln!(out, "return {}", expr(e));
            }
            None => {
                let _ = writeln!(out, "return");
            }
        },
        Stmt::Error => {
            let _ = writeln!(out, "<error stmt>");
        }
    }
}

fn pat_name(pat: &Pat) -> String {
    match pat {
        Pat::Ident { name, .. } => name.clone(),
        Pat::Wild => "_".to_string(),
        Pat::Tuple { elems, .. } => {
            let parts: Vec<String> = elems.iter().map(pat_name).collect();
            // B2-R15：单元素元组模式必须打印尾逗号 `(a,)`。
            if parts.len() == 1 {
                format!("({},)", parts[0])
            } else {
                format!("({})", parts.join(", "))
            }
        }
        Pat::Box { inner, .. } => format!("Box({})", pat_name(inner)),
        Pat::Struct {
            name, tuple, elems, ..
        } => {
            let parts: Vec<String> = elems.iter().map(pat_name).collect();
            if *tuple {
                format!("{name}({})", parts.join(", "))
            } else {
                format!("{name} {{ {} }}", parts.join(", "))
            }
        }
        Pat::Field { name, pat, .. } => format!("{name}: {}", pat_name(pat)),
        Pat::Error => "<error>".to_string(),
    }
}

/// 类型渲染（`*mut u32`、`&T`、`!`、`()`）。
pub fn ty(t: &Type) -> String {
    match t {
        Type::Never => "!".to_string(),
        Type::Scalar(s) => s.as_str().to_string(),
        Type::Ref { mutable, inner } => {
            format!("&{}{}", if *mutable { "mut " } else { "" }, ty(inner))
        }
        Type::Ptr { mutable, inner } => {
            format!("*{}{}", if *mutable { "mut " } else { "const " }, ty(inner))
        }
        Type::Named(name) => name.clone(),
        Type::Cap(inner) => format!("Cap<{}>", ty(inner)),
        Type::Array { elem, len } => format!("[{}; {}]", ty(elem), expr(len)),
        Type::Slice { elem } => format!("[{}]", ty(elem)),
        Type::Atomic { bits } => format!("AtomicU{bits}"),
        Type::Str => "str".to_string(),
        Type::String => "String".to_string(),
        Type::Fn {
            params,
            ret,
            is_unsafe,
        } => format!(
            "{}fn({}) -> {}",
            if *is_unsafe { "unsafe " } else { "" },
            params.iter().map(ty).collect::<Vec<_>>().join(", "),
            ty(ret)
        ),
        Type::Generic { name, args } => format!(
            "{}<{}>",
            name,
            args.iter().map(ty).collect::<Vec<_>>().join(", ")
        ),
        Type::Dyn {
            trait_name,
            trait_args,
        } => {
            if trait_args.is_empty() {
                format!("dyn {trait_name}")
            } else {
                format!(
                    "dyn {}<{}>",
                    trait_name,
                    trait_args.iter().map(ty).collect::<Vec<_>>().join(", ")
                )
            }
        }
        Type::DynFn { params, ret } => format!(
            "dyn Fn({}) -> {}",
            params.iter().map(ty).collect::<Vec<_>>().join(", "),
            ty(ret)
        ),
        Type::Tuple(items) => {
            if items.is_empty() {
                "()".to_string()
            } else {
                let parts: Vec<String> = items.iter().map(ty).collect();
                // B2-R15：单元素元组类型 `(T,)`（与括号类型区分）。
                if parts.len() == 1 {
                    format!("({},)", parts[0])
                } else {
                    format!("({})", parts.join(", "))
                }
            }
        }
        Type::Const(e) => format!("const({})", expr(e)),
        Type::Error => "<error>".to_string(),
    }
}

/// 表达式渲染（单行）。
pub fn expr(e: &Expr) -> String {
    match e {
        Expr::Int { value, suffix, .. } => match suffix {
            Some(s) => format!("{value}{s}"),
            None => value.to_string(),
        },
        Expr::Float { value, suffix, .. } => match suffix {
            Some(s) => format!("{value}{s}"),
            None => format!("{value}"),
        },
        Expr::Char(c, _) => format!("'{c}'"),
        Expr::Str(s, _) => format!("\"{s}\""),
        Expr::Bool(b, _) => b.to_string(),
        Expr::Path(name, _) => name.clone(),
        Expr::GenericPath {
            name,
            type_args,
            rest,
            method_type_args,
            ..
        } => {
            let args: Vec<String> = type_args.iter().map(ty).collect();
            let mut out = format!("{name}::<{}>", args.join(", "));
            for seg in rest {
                out.push_str("::");
                out.push_str(seg);
            }
            if !method_type_args.is_empty() {
                let margs: Vec<String> = method_type_args.iter().map(ty).collect();
                out.push_str(&format!("::<{}>", margs.join(", ")));
            }
            out
        }
        Expr::Layout {
            kind,
            ty: target,
            field,
            ..
        } => match kind {
            crate::ast::LayoutKind::SizeOf => format!("size_of::<{}>()", ty(target)),
            crate::ast::LayoutKind::AlignOf => format!("align_of::<{}>()", ty(target)),
            crate::ast::LayoutKind::OffsetOf => format!(
                "offset_of({}, {})",
                ty(target),
                field.as_deref().unwrap_or("_")
            ),
        },
        Expr::Unary {
            op, expr: inner, ..
        } => {
            let sym = match op {
                UnOp::Not => "!",
                UnOp::Neg => "-",
                UnOp::Deref => "*",
                UnOp::Ref => "&",
                UnOp::RefMut => "&mut ",
            };
            format!("{sym}{}", self::expr(inner))
        }
        Expr::Binary { op, lhs, rhs, .. } => {
            format!("({} {} {})", self::expr(lhs), bin_sym(*op), self::expr(rhs))
        }
        Expr::Cast {
            expr: inner, ty: t, ..
        } => {
            format!("({} as {})", self::expr(inner), ty(t))
        }
        Expr::Call { callee, args, .. } => {
            let parts: Vec<String> = args.iter().map(expr).collect();
            format!("{}({})", self::expr(callee), parts.join(", "))
        }
        Expr::Field { base, name, .. } => format!("{}.{name}", self::expr(base)),
        Expr::MethodCall {
            recv, method, args, ..
        } => {
            let parts: Vec<String> = args.iter().map(expr).collect();
            format!("{}.{method}({})", self::expr(recv), parts.join(", "))
        }
        Expr::Index { base, index, .. } => {
            format!("{}[{}]", self::expr(base), self::expr(index))
        }
        Expr::Slice {
            base, start, end, ..
        } => {
            let s = start.as_ref().map(|e| self::expr(e)).unwrap_or_default();
            let e = end.as_ref().map(|e| self::expr(e)).unwrap_or_default();
            format!("{}[{}..{}]", self::expr(base), s, e)
        }
        Expr::Repeat { value, count, .. } => {
            format!("[{}; {}]", self::expr(value), self::expr(count))
        }
        Expr::FormatStr { parts, .. } => {
            let mut out = String::from("\"");
            for p in parts {
                match p {
                    FormatPart::Lit(s) => out.push_str(s),
                    FormatPart::Named(n) => {
                        out.push('@');
                        out.push_str(n);
                    }
                    FormatPart::Interp { expr, spec } => {
                        out.push_str("@{");
                        out.push_str(&self::expr(expr));
                        let mut s = String::new();
                        if let Some(w) = spec.width {
                            if spec.fill != b' ' {
                                s.push(spec.fill as char);
                                match spec.align {
                                    crate::ast::FormatAlign::Left => s.push('<'),
                                    crate::ast::FormatAlign::Center => s.push('^'),
                                    crate::ast::FormatAlign::Right => s.push('>'),
                                }
                            } else {
                                match spec.align {
                                    crate::ast::FormatAlign::Left => s.push('<'),
                                    crate::ast::FormatAlign::Center => s.push('^'),
                                    crate::ast::FormatAlign::Right => {
                                        if spec.zero {
                                            s.push('0');
                                        }
                                    }
                                }
                            }
                            s.push_str(&w.to_string());
                        }
                        if let Some(p) = spec.precision {
                            s.push('.');
                            s.push_str(&p.to_string());
                        }
                        match spec.radix {
                            crate::ast::FormatRadix::Dec => {}
                            crate::ast::FormatRadix::HexLower => s.push('x'),
                            crate::ast::FormatRadix::HexUpper => s.push('X'),
                            crate::ast::FormatRadix::Bin => s.push('b'),
                        }
                        if !s.is_empty() {
                            out.push(':');
                            out.push_str(&s);
                        }
                        out.push('}');
                    }
                }
            }
            out.push('"');
            out
        }
        Expr::Paren(inner) => format!("({})", self::expr(inner)),
        Expr::Block { block, .. } => format!(
            "{{ block stmts={} tail={} }}",
            block.stmts.len(),
            block.tail.is_some()
        ),
        Expr::Tuple { elems, .. } => {
            let parts: Vec<String> = elems.iter().map(self::expr).collect();
            // B2-R15：单元素元组字面量 `(e,)`。
            if parts.len() == 1 {
                format!("({},)", parts[0])
            } else {
                format!("({})", parts.join(", "))
            }
        }
        Expr::ArrayLit { elems, .. } => {
            let parts: Vec<String> = elems.iter().map(expr).collect();
            format!("[{}]", parts.join(", "))
        }
        Expr::Variant { path, .. } => path.join("::"),
        Expr::Try { expr: inner, .. } => format!("{}?", expr(inner)),
        Expr::Closure { params, ret, .. } => format!(
            "|{}| -> {}",
            params
                .iter()
                .map(|(name, pty)| format!("{name}: {}", ty(pty)))
                .collect::<Vec<_>>()
                .join(", "),
            ty(ret)
        ),
        Expr::Match {
            scrutinee, arms, ..
        } => {
            let list: Vec<String> = arms
                .iter()
                .map(|a| format!("{} => {}", pat_text(&a.pat), expr(&a.body)))
                .collect();
            format!("match {} {{ {} }}", expr(scrutinee), list.join(", "))
        }
        Expr::Asm(asm) => {
            let ops: Vec<String> = asm
                .operands
                .iter()
                .map(|o| match o {
                    AsmOperand::In { reg, expr } => format!("in({reg}) {}", self::expr(expr)),
                    AsmOperand::Out { reg, place } => format!("out({reg}) {}", self::expr(place)),
                    AsmOperand::InOut { reg, place, .. } => {
                        format!("inout({reg}) {}", self::expr(place))
                    }
                    AsmOperand::LateOut { reg, place } => {
                        format!("lateout({reg}) {}", self::expr(place))
                    }
                    AsmOperand::Clobber(s) => format!("clobber({s})"),
                })
                .collect();
            let tail = if ops.is_empty() {
                String::new()
            } else {
                format!(", {}", ops.join(", "))
            };
            format!("asm!(\"{}\"{}）", asm.template, tail)
        }
        Expr::Error(_) => "<error>".to_string(),
    }
}

fn pat_text(pat: &MatchPat) -> String {
    match pat {
        MatchPat::Wild => "_".to_string(),
        MatchPat::Error => "<error>".to_string(),
        MatchPat::Int {
            value,
            suffix,
            negative,
            ..
        } => format!(
            "{}{value}{}",
            if *negative { "-" } else { "" },
            suffix.as_deref().unwrap_or("")
        ),
        MatchPat::Bool { value, .. } => value.to_string(),
        MatchPat::Char { value, .. } => format!("'{value}'"),
        // GL-04f：解构模式复用 `let` 模式的文本渲染。
        MatchPat::Destructure { pat, .. } => pat_name(pat),
        MatchPat::GenericVariant {
            name,
            type_args,
            variant,
            bindings,
            ..
        } => {
            let targs: Vec<String> = type_args.iter().map(ty).collect();
            let head = format!("{name}::<{}>::{variant}", targs.join(", "));
            if bindings.is_empty() {
                head
            } else {
                let parts: Vec<String> = bindings
                    .iter()
                    .map(|b| b.clone().unwrap_or_else(|| "_".to_string()))
                    .collect();
                format!("{head}({})", parts.join(", "))
            }
        }
        MatchPat::Variant { path, bindings, .. } => {
            let head = path.join("::");
            if bindings.is_empty() {
                head
            } else {
                let parts: Vec<String> = bindings
                    .iter()
                    .map(|b| b.clone().unwrap_or_else(|| "_".to_string()))
                    .collect();
                format!("{head}({})", parts.join(", "))
            }
        }
    }
}

fn bin_sym(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Rem => "%",
        BinOp::And => "&&",
        BinOp::Or => "||",
        BinOp::BitAnd => "&",
        BinOp::BitOr => "|",
        BinOp::BitXor => "^",
        BinOp::Shl => "<<",
        BinOp::Shr => ">>",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        BinOp::Ge => ">=",
    }
}
