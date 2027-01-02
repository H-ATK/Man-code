// `lanc --hover` 的实现（LSP `textDocument/hover` 的后端）。
//
// 为什么放在驱动里而不是 LSP 里：**类型信息只有编译器内部有**。
// LSP 进程只拿到文本，能做的只有"调编译器问一下"。
//
// 输出是一行给人看的文本（`局部 `a`: i32`）。LSP 层把它包成
// `{contents:{kind:"plaintext", value:...}}`。

use l_hir::{Hir, HirBlock, HirStmt};
use l_types::{TyId, TypeTable};

fn type_params_text(ps: &[l_frontend::ast::TypeParam]) -> String {
    if ps.is_empty() {
        return String::new();
    }
    let parts: Vec<String> = ps
        .iter()
        .map(|p| {
            if p.is_const {
                let mut s = format!(
                    "const {}: {}",
                    p.name,
                    p.const_ty
                        .as_ref()
                        .map(l_frontend::dump::ty)
                        .unwrap_or_else(|| "?".to_string())
                );
                if let Some(d) = &p.default {
                    s.push_str(&format!(" = {}", l_frontend::dump::expr(d)));
                }
                s
            } else {
                let mut s = p.name.clone();
                if !p.bounds.is_empty() {
                    let bs: Vec<String> = p
                        .bounds
                        .iter()
                        .map(|b| {
                            if b.args.is_empty() {
                                b.name.clone()
                            } else {
                                format!(
                                    "{}<{}>",
                                    b.name,
                                    b.args
                                        .iter()
                                        .map(l_frontend::dump::ty)
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                )
                            }
                        })
                        .collect();
                    s.push_str(&format!(": {}", bs.join(" + ")));
                }
                if let Some(d) = &p.default_ty {
                    s.push_str(&format!(" = {}", l_frontend::dump::ty(d)));
                }
                s
            }
        })
        .collect();
    format!("<{}>", parts.join(", "))
}

fn ast_fn_signature(f: &l_frontend::ast::FnDecl) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(r) = f.receiver {
        parts.push(match r {
            l_frontend::ast::Receiver::Value => "self".to_string(),
            l_frontend::ast::Receiver::Ref => "&self".to_string(),
            l_frontend::ast::Receiver::RefMut => "&mut self".to_string(),
        });
    }
    for p in &f.params {
        parts.push(l_frontend::dump::ty(&p.ty));
    }
    let mut s = format!(
        "fn {}{}({})",
        f.name,
        type_params_text(&f.type_params),
        parts.join(", ")
    );
    if let Some(r) = &f.ret {
        s.push_str(&format!(" -> {}", l_frontend::dump::ty(r)));
    }
    s
}

fn impl_header(imp: &l_frontend::ast::ImplDecl) -> String {
    let tp = type_params_text(&imp.type_params);
    let self_ty = l_frontend::dump::ty(&imp.self_ty);
    match &imp.trait_name {
        Some(tn) => {
            if imp.trait_args.is_empty() {
                format!("impl{} {} for {}", tp, tn, self_ty)
            } else {
                format!(
                    "impl{} {}<{}> for {}",
                    tp,
                    tn,
                    imp.trait_args
                        .iter()
                        .map(l_frontend::dump::ty)
                        .collect::<Vec<_>>()
                        .join(", "),
                    self_ty
                )
            }
        }
        None => format!("impl{} {}", tp, self_ty),
    }
}

/// 光标落在泛型声明（函数/struct/enum/trait/泛型 impl 及方法）内 → 该声明签名。
fn generic_signature_at(program: &l_frontend::ast::Program, at: usize) -> Option<String> {
    for item in &program.items {
        match item {
            l_frontend::ast::Item::Fn(f)
                if !f.type_params.is_empty() && f.span.start <= at && at < f.span.end =>
            {
                return Some(ast_fn_signature(f));
            }
            l_frontend::ast::Item::Struct(s)
                if !s.type_params.is_empty() && s.span.start <= at && at < s.span.end =>
            {
                return Some(format!(
                    "struct {}{}",
                    s.name,
                    type_params_text(&s.type_params)
                ));
            }
            l_frontend::ast::Item::Enum(e)
                if !e.type_params.is_empty() && e.span.start <= at && at < e.span.end =>
            {
                return Some(format!(
                    "enum {}{}",
                    e.name,
                    type_params_text(&e.type_params)
                ));
            }
            l_frontend::ast::Item::Trait(t)
                if !t.type_params.is_empty() && t.span.start <= at && at < t.span.end =>
            {
                return Some(format!(
                    "trait {}{}",
                    t.name,
                    type_params_text(&t.type_params)
                ));
            }
            l_frontend::ast::Item::Impl(imp)
                if !imp.type_params.is_empty() && imp.span.start <= at && at < imp.span.end =>
            {
                for m in &imp.methods {
                    if m.span.start <= at && at < m.span.end {
                        return Some(format!(
                            "{} {{ {} }}",
                            impl_header(imp),
                            ast_fn_signature(m)
                        ));
                    }
                }
                return Some(impl_header(imp));
            }
            _ => {}
        }
    }
    None
}

/// 全局名回退：泛型声明不在 HIR（单态化后只剩实例名），按名字给源码里的泛型签名。
fn generic_signature_by_name(program: &l_frontend::ast::Program, name: &str) -> Option<String> {
    for item in &program.items {
        if let l_frontend::ast::Item::Fn(f) = item {
            if !f.type_params.is_empty() && f.name == name {
                return Some(ast_fn_signature(f));
            }
        }
    }
    for item in &program.items {
        match item {
            l_frontend::ast::Item::Struct(s) if !s.type_params.is_empty() && s.name == name => {
                return Some(format!(
                    "struct {}{}",
                    s.name,
                    type_params_text(&s.type_params)
                ));
            }
            l_frontend::ast::Item::Enum(e) if !e.type_params.is_empty() && e.name == name => {
                return Some(format!(
                    "enum {}{}",
                    e.name,
                    type_params_text(&e.type_params)
                ));
            }
            l_frontend::ast::Item::Trait(t) if !t.type_params.is_empty() && t.name == name => {
                return Some(format!(
                    "trait {}{}",
                    t.name,
                    type_params_text(&t.type_params)
                ));
            }
            _ => {}
        }
    }
    for item in &program.items {
        if let l_frontend::ast::Item::Impl(imp) = item {
            for m in &imp.methods {
                if (!imp.type_params.is_empty() || !m.type_params.is_empty()) && m.name == name {
                    return Some(format!(
                        "{} {{ {} }}",
                        impl_header(imp),
                        ast_fn_signature(m)
                    ));
                }
            }
        }
    }
    None
}

/// 光标（字节偏移）处符号的类型描述。找不到返回 `None`。
pub(crate) fn hover_at_offset(
    hir: &Hir,
    types: &TypeTable,
    src: &str,
    at: usize,
    source_program: &l_frontend::ast::Program,
) -> Option<String> {
    hover_at_offset_impl(hir, types, src, at, Some(source_program))
}

fn hover_at_offset_impl(
    hir: &Hir,
    types: &TypeTable,
    src: &str,
    at: usize,
    source_program: Option<&l_frontend::ast::Program>,
) -> Option<String> {
    // 1) 光标落在哪个标识符上（用词法器，保证和解析器看到的是同一份 token）
    let lexed = l_frontend::lex(src);
    let name = lexed.tokens.iter().find_map(|t| {
        if t.span.start <= at && at < t.span.end {
            match &t.kind {
                l_frontend::TokenKind::Ident(n) => Some(n.clone()),
                _ => None,
            }
        } else {
            None
        }
    })?;

    // 2) 在**所在函数**里找参数 / 局部（同名的先看近处）
    if let Some(f) = hir
        .fns
        .iter()
        .find(|f| f.span.start <= at && at < f.span.end)
    {
        if let Some(p) = f.params.iter().find(|p| p.name == name) {
            return Some(format!(
                "参数 `{}`: {}",
                name,
                l_hir::display_type(types, p.ty)
            ));
        }
        if let Some(ty) = local_ty_in_block(&f.body, &name) {
            return Some(format!(
                "局部 `{}`: {}",
                name,
                l_hir::display_type(types, ty)
            ));
        }
    }

    // 3) 全局：static / const / 函数
    if let Some(s) = hir.statics.iter().find(|s| s.name == name) {
        // 表达式里的 `static` 名字是**它的地址**（`*mut T`），hover 要照实说
        // 表达式里的 `static` 名字是**它的地址**（`*mut T`），hover 要照实说
        let addr = format!(
            "*{}{}",
            if s.mutable { "mut " } else { "const " },
            l_hir::display_type(types, s.ty)
        );
        return Some(format!(
            "static `{}`: {} —— 表达式里是它的地址（要读写请解引用）",
            name, addr
        ));
    }
    if let Some(c) = hir.consts.iter().find(|c| c.name == name) {
        return Some(format!(
            "const `{}`: {}",
            name,
            l_hir::display_type(types, c.ty)
        ));
    }
    if let Some(f) = hir.fns.iter().find(|f| f.name == name) {
        let params: Vec<String> = f
            .params
            .iter()
            .map(|p| l_hir::display_type(types, p.ty))
            .collect();
        return Some(format!(
            "fn {}({}) -> {}",
            name,
            params.join(", "),
            l_hir::display_type(types, f.ret)
        ));
    }
    if let Some(program) = source_program {
        if let Some(sig) = generic_signature_at(program, at) {
            return Some(sig);
        }
        if let Some(sig) = generic_signature_by_name(program, &name) {
            return Some(sig);
        }
    }
    None
}

/// 在块里按名字找 `let` 绑定的类型（含嵌套块）。
///
/// v1 的 HIR 语句没有 span，所以只能按"同函数内同名"匹配；
/// 遮蔽（内层同名）时取最后声明的那个——与人在光标处看到的直觉一致。
fn local_ty_in_block(block: &HirBlock, name: &str) -> Option<TyId> {
    let mut found = None;
    for stmt in &block.stmts {
        match stmt {
            HirStmt::Let {
                name: n, ty, init, ..
            } => {
                if n == name {
                    // 注解优先；没有注解就看**初值表达式的推断类型**
                    // ——「hover 暴露推断结果」正是 L2.5 留下的那条尾巴。
                    found = ty.or_else(|| init.as_ref().and_then(|e| e.ty));
                }
            }
            HirStmt::While { body, .. }
            | HirStmt::Loop { body }
            | HirStmt::Unsafe { body }
            | HirStmt::For { body, .. }
            | HirStmt::ForEach { body, .. } => {
                if let Some(t) = local_ty_in_block(body, name) {
                    found = Some(t);
                }
            }
            HirStmt::If {
                then, otherwise, ..
            } => {
                if let Some(t) = local_ty_in_block(then, name) {
                    found = Some(t);
                }
                // `else` 分支可能是块也可能是嵌套 `if`；v1 不递归 else-if 链
                // （够用：hover 的常见目标是 `let` 绑定本身）。
                let _ = otherwise;
            }
            _ => {}
        }
    }
    found
}

// ---------------------------------------------------------------- inlay hint

/// 推断点：`let` 后面**没有类型注解**的绑定。
///
/// 返回 `(字节偏移, 显示文本)`，偏移指向变量名之后（LSP 的插入点）。
/// 只看语法（`let [mut] NAME =`），类型仍由 hover 的那套查表得出——
/// 这样 inlay hint 和 hover **永远不会说法不一致**。
pub(crate) fn inlay_hints(hir: &Hir, types: &TypeTable, src: &str) -> Vec<(usize, String)> {
    let lexed = l_frontend::lex(src);
    let mut out = Vec::new();
    for (i, tok) in lexed.tokens.iter().enumerate() {
        if !matches!(tok.kind, l_frontend::TokenKind::Let) {
            continue;
        }
        // `let` 之后：可选 `mut`，然后必须是标识符
        let mut j = i + 1;
        let mut name_index = None;
        for _ in 0..2 {
            match lexed.tokens.get(j).map(|t| &t.kind) {
                Some(l_frontend::TokenKind::Mut) => j += 1,
                Some(l_frontend::TokenKind::Ident(_)) => {
                    name_index = Some(j);
                    break;
                }
                _ => break,
            }
        }
        let Some(ni) = name_index else { continue };
        let name_tok = &lexed.tokens[ni];
        // 有注解（`:`）就不是推断点
        let next = lexed.tokens.get(ni + 1).map(|t| &t.kind);
        if matches!(next, Some(l_frontend::TokenKind::Colon)) {
            continue;
        }
        let Some(ty) = hover_at_offset_impl(hir, types, src, name_tok.span.start, None)
            .and_then(|text| text.rsplit(':').next().map(|s| s.trim().to_string()))
        else {
            continue;
        };
        out.push((name_tok.span.end, format!(": {ty}")));
    }
    out
}
