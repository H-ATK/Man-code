//! 内核 `unsafe` 策略的执行端（规划 §0.6 第 7 项）。
//!
//! 政策见 `docs/l3/kernel-unsafe-policy.md`。核心规则只有一条：
//!
//! > **含 `unsafe` 块的函数，必须带 `#[unsafe(reason = "...")]`。**
//! > 没有理由的 `unsafe` 视为审计失败。
//!
//! 第 157 轮（22 章 GAP-07）：审计同时覆盖**能力构造点**与 `unsafe fn`：
//! - `cap_from_mmio(addr)` 是 v1 唯一能力构造点（`Cap<Mmio<T>>`），每处都计入 `cap_sites`；
//! - `unsafe fn` 的函数体本身就是 unsafe 上下文（不需要 `unsafe {}` 块），也必须有理由；
//! - 任何 `unsafe` 块 / `unsafe fn` / `cap_from_mmio` 所在函数缺 `#[unsafe(reason = "...")]`
//!   → 审计失败。
//!
//! 为什么挂函数级而不是块级：AST 的 `Stmt` 还没有块级属性（`#[unsafe(reason)] unsafe { }`
//! 目前解析不了），函数级属性立即可用，而且"这个函数为什么需要 unsafe"本来就是函数级问题。
//!
//! 检查走**纯 HIR**，不碰 MIR/代码生成——审计只关心源码语义。
use l_hir::hir::{
    Callee, CapMmioOp, HirBlock, HirExpr, HirExprKind, HirFn, HirFormatPart, HirStmt,
};

/// 一个函数的审计结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionAudit {
    pub name: String,
    /// `unsafe` 块个数（含嵌套）
    pub unsafe_blocks: usize,
    /// 函数本身是 `unsafe fn`（函数体即 unsafe 上下文）
    pub unsafe_fn: bool,
    /// `cap_from_mmio(..)` 构造点个数（能力铸造）
    pub cap_sites: usize,
    /// 是否带 `#[unsafe(...)]` 理由
    pub justified: bool,
}

impl FunctionAudit {
    /// 审计是否通过：没有任何 unsafe 块 / `unsafe fn` / 能力构造点，或者有理由。
    pub fn ok(&self) -> bool {
        self.justified || (self.unsafe_blocks == 0 && !self.unsafe_fn && self.cap_sites == 0)
    }
}

/// 审计一个函数。
pub fn audit_fn(f: &HirFn) -> FunctionAudit {
    let mut count = 0usize;
    let mut cap_sites = 0usize;
    walk_block(&f.body, &mut count, &mut cap_sites);
    FunctionAudit {
        name: f.name.clone(),
        unsafe_blocks: count,
        unsafe_fn: f.is_unsafe,
        cap_sites,
        justified: f.attrs.iter().any(|a| a == "unsafe"),
    }
}

/// 审计整个程序（只返回含 unsafe / 能力构造的函数）。
pub fn audit_program(fns: &[HirFn]) -> Vec<FunctionAudit> {
    fns.iter()
        .map(audit_fn)
        .filter(|a| a.unsafe_blocks > 0 || a.unsafe_fn || a.cap_sites > 0)
        .collect()
}

fn walk_block(b: &HirBlock, unsafe_blocks: &mut usize, cap_sites: &mut usize) {
    for s in &b.stmts {
        walk_stmt(s, unsafe_blocks, cap_sites);
    }
    if let Some(t) = &b.tail {
        walk_expr(t, cap_sites);
    }
}

fn walk_stmt(s: &HirStmt, unsafe_blocks: &mut usize, cap_sites: &mut usize) {
    match s {
        HirStmt::Let { init, .. } => {
            if let Some(e) = init {
                walk_expr(e, cap_sites);
            }
        }
        HirStmt::Assign { place, value } | HirStmt::AssignOp { place, value, .. } => {
            walk_expr(place, cap_sites);
            walk_expr(value, cap_sites);
        }
        HirStmt::Semi(e) => walk_expr(e, cap_sites),
        HirStmt::While { cond, body } => {
            walk_expr(cond, cap_sites);
            walk_block(body, unsafe_blocks, cap_sites);
        }
        HirStmt::For {
            start, end, body, ..
        } => {
            walk_expr(start, cap_sites);
            walk_expr(end, cap_sites);
            walk_block(body, unsafe_blocks, cap_sites);
        }
        HirStmt::ForEach { iter, body, .. } => {
            walk_expr(iter, cap_sites);
            walk_block(body, unsafe_blocks, cap_sites);
        }
        HirStmt::Unsafe { body } => {
            *unsafe_blocks += 1;
            walk_block(body, unsafe_blocks, cap_sites);
        }
        HirStmt::Unchecked { body } | HirStmt::Loop { body } => {
            walk_block(body, unsafe_blocks, cap_sites);
        }
        HirStmt::If {
            cond,
            then,
            otherwise,
        } => {
            walk_expr(cond, cap_sites);
            walk_block(then, unsafe_blocks, cap_sites);
            if let Some(o) = otherwise {
                walk_stmt(o, unsafe_blocks, cap_sites);
            }
        }
        HirStmt::Return(e) => {
            if let Some(e) = e {
                walk_expr(e, cap_sites);
            }
        }
        HirStmt::Break | HirStmt::Continue | HirStmt::Error => {}
    }
}

/// 遍历表达式：统计 `cap_from_mmio` 构造点（`Callee::CapMmio { op: FromRaw }`）。
fn walk_expr(e: &HirExpr, cap_sites: &mut usize) {
    match &e.kind {
        HirExprKind::Call { callee, args } => {
            if matches!(
                callee,
                Callee::CapMmio {
                    op: CapMmioOp::FromRaw
                }
            ) {
                *cap_sites += 1;
            }
            for a in args {
                walk_expr(a, cap_sites);
            }
        }
        HirExprKind::Unary { expr, .. }
        | HirExprKind::Cast { expr, .. }
        | HirExprKind::Field { base: expr, .. }
        | HirExprKind::Try { expr } => walk_expr(expr, cap_sites),
        HirExprKind::Binary { lhs, rhs, .. } => {
            walk_expr(lhs, cap_sites);
            walk_expr(rhs, cap_sites);
        }
        HirExprKind::Index { base, index } => {
            walk_expr(base, cap_sites);
            walk_expr(index, cap_sites);
        }
        HirExprKind::Slice { base, start, end } => {
            walk_expr(base, cap_sites);
            walk_expr(start, cap_sites);
            walk_expr(end, cap_sites);
        }
        HirExprKind::MethodCall { recv, args, .. } => {
            walk_expr(recv, cap_sites);
            for a in args {
                walk_expr(a, cap_sites);
            }
        }
        HirExprKind::Asm {
            inputs, outputs, ..
        } => {
            for (_, e) in inputs {
                walk_expr(e, cap_sites);
            }
            for (_, e) in outputs {
                walk_expr(e, cap_sites);
            }
        }
        HirExprKind::Closure { env, .. } => {
            for e in env {
                walk_expr(e, cap_sites);
            }
        }
        HirExprKind::Format { parts } => {
            for p in parts {
                if let HirFormatPart::Interp(e) = p {
                    walk_expr(e, cap_sites);
                }
            }
        }
        HirExprKind::Repeat { value, .. }
        | HirExprKind::SliceFromArray { array: value, .. }
        | HirExprKind::StrFromString { string: value, .. } => {
            walk_expr(value, cap_sites);
        }
        HirExprKind::ArrayLit { elems, .. } => {
            for e in elems {
                walk_expr(e, cap_sites);
            }
        }
        HirExprKind::Match { scrutinee, arms } => {
            walk_expr(scrutinee, cap_sites);
            for arm in arms {
                walk_expr(&arm.body, cap_sites);
            }
        }
        // 叶子 / 无子表达式
        HirExprKind::Int { .. }
        | HirExprKind::Float { .. }
        | HirExprKind::Char(_)
        | HirExprKind::Str(_)
        | HirExprKind::Bool(_)
        | HirExprKind::Local(_)
        | HirExprKind::Const(_)
        | HirExprKind::LibConst { .. }
        | HirExprKind::Layout { .. }
        | HirExprKind::Variant { .. }
        | HirExprKind::FnRef(_)
        | HirExprKind::PreludeVariant { .. }
        | HirExprKind::StrLit { .. }
        | HirExprKind::GlobalAddr { .. }
        | HirExprKind::Error => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use l_frontend::Span;

    #[test]
    fn counts_nested_unsafe_blocks() {
        // 直接构造 HIR 太重，这里用最小块验证遍历骨架
        let mut count = 0;
        let mut caps = 0;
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
        walk_block(&outer_body, &mut count, &mut caps);
        assert_eq!(count, 2, "嵌套的 unsafe 要都数到");
    }

    #[test]
    fn counts_cap_construction_sites_in_expressions() {
        let mk = || {
            HirExpr::new(
                HirExprKind::Call {
                    callee: Callee::CapMmio {
                        op: CapMmioOp::FromRaw,
                    },
                    args: Vec::new(),
                },
                Span::empty(0),
            )
        };
        // 嵌套在 `[cap_from_mmio(0), cap_from_mmio(1)]` 与 `Some(...)` 风格聚合里也要数到
        let arr = HirExpr::new(
            HirExprKind::ArrayLit {
                elems: vec![mk(), mk()],
                ty: l_types::TyId(0),
            },
            Span::empty(0),
        );
        let blk = HirBlock {
            stmts: vec![HirStmt::Semi(arr)],
            tail: Some(mk()),
        };
        let mut count = 0;
        let mut caps = 0;
        walk_block(&blk, &mut count, &mut caps);
        assert_eq!(count, 0);
        assert_eq!(caps, 3, "数组 2 处 + 尾表达式 1 处");
    }
}
