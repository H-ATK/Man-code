// `lanc --hover` 的实现（LSP `textDocument/hover` 的后端）。
//
// 为什么放在驱动里而不是 LSP 里：**类型信息只有编译器内部有**。
// LSP 进程只拿到文本，能做的只有"调编译器问一下"。
//
// 输出是一行给人看的文本（`局部 `a`: i32`）。LSP 层把它包成
// `{contents:{kind:"plaintext", value:...}}`。

use l_hir::{Hir, HirBlock, HirStmt};
use l_types::{TyId, TypeTable};

/// 光标（字节偏移）处符号的类型描述。找不到返回 `None`。
pub(crate) fn hover_at_offset(
    hir: &Hir,
    types: &TypeTable,
    src: &str,
    at: usize,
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
        let Some(ty) = hover_at_offset(hir, types, src, name_tok.span.start)
            .and_then(|text| text.rsplit(':').next().map(|s| s.trim().to_string()))
        else {
            continue;
        };
        out.push((name_tok.span.end, format!(": {ty}")));
    }
    out
}
