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
            HirStmt::While { body, .. } | HirStmt::Loop { body } | HirStmt::Unsafe { body } => {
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
