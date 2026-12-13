//! 内核 `unsafe` 策略的执行端（规划 §0.6 第 7 项）。
//!
//! 政策见 `docs/l3/kernel-unsafe-policy.md`。核心规则只有一条：
//!
//! > **含 `unsafe` 块的函数，必须带 `#[unsafe(reason = "...")]`。
//! > 没有理由的 `unsafe` 视为审计失败。**
//!
//! 为什么挂在函数而不是块上：AST 的 `Stmt` 还没有块级属性
//! （`#[unsafe(reason)] unsafe { }` 目前解析不了），函数级属性立即可用，
//! 且"这个函数为什么需要 unsafe"本来就是函数级问题。
//!
//! 检查走**纯 HIR**，不碰 MIR/代码生成——审计只关心源码语义。

use l_hir::hir::{HirBlock, HirFn, HirStmt};

/// 一个函数的审计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionAudit {
    pub name: String,
    /// `unsafe` 块个数（含嵌套）
    pub unsafe_blocks: usize,
    /// 是否带 `#[unsafe(...)]` 理由
    pub justified: bool,
}

impl FunctionAudit {
    /// 审计是否通过：没有 unsafe，或者有理由。
    pub fn ok(&self) -> bool {
        self.unsafe_blocks == 0 || self.justified
    }
}

/// 审计一个函数。
pub fn audit_fn(f: &HirFn) -> FunctionAudit {
    let mut count = 0usize;
    walk_block(&f.body, &mut count);
    FunctionAudit {
        name: f.name.clone(),
        unsafe_blocks: count,
        justified: f.attrs.iter().any(|a| a == "unsafe"),
    }
}

/// 审计整个程序。
pub fn audit_program(fns: &[HirFn]) -> Vec<FunctionAudit> {
    fns.iter()
        .map(audit_fn)
        .filter(|a| a.unsafe_blocks > 0)
        .collect()
}

fn walk_block(b: &HirBlock, count: &mut usize) {
    for s in &b.stmts {
        walk_stmt(s, count);
    }
}

fn walk_stmt(s: &HirStmt, count: &mut usize) {
    match s {
        HirStmt::Unsafe { body } => {
            *count += 1;
            walk_block(body, count);
        }
        HirStmt::Unchecked { body } => walk_block(body, count),
        HirStmt::While { body, .. }
        | HirStmt::Loop { body }
        | HirStmt::For { body, .. }
        | HirStmt::ForEach { body, .. } => {
            walk_block(body, count);
        }
        HirStmt::If {
            then, otherwise, ..
        } => {
            walk_block(then, count);
            if let Some(o) = otherwise {
                walk_stmt(o, count);
            }
        }
        // `unsafe` 只可能出现在语句块里：HIR 的 `match` arm 体是**表达式**，
        // `HirExprKind` 也没有 Block 变体——所以表达式里藏不下 `unsafe` 块，
        // 遍历到语句层就够（不需要再走表达式）。
        HirStmt::Let { .. }
        | HirStmt::Semi(_)
        | HirStmt::Assign { .. }
        | HirStmt::AssignOp { .. }
        | HirStmt::Return(_)
        | HirStmt::Break
        | HirStmt::Continue
        | HirStmt::Error => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_nested_unsafe_blocks() {
        // 直接构造 HIR 太重，这里用最小块验证遍历骨架
        let mut count = 0usize;
        let inner = HirBlock::empty();
        let outer_body = HirBlock {
            stmts: vec![HirStmt::Unsafe {
                body: HirBlock {
                    stmts: vec![HirStmt::Unsafe { body: inner }],
                    tail: None,
                },
            }],
            tail: None,
        };
        walk_block(&outer_body, &mut count);
        assert_eq!(count, 2, "嵌套的 unsafe 要都数到");
    }
}
