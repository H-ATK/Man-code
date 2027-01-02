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
//! 第 R32 轮（2026-12-19，P0 GAP-07 第四刀）：审计账本补齐**用户地址边界**——
//! - **用户地址构造** `user_ptr_from(addr)` / `user_slice_from(addr, len)`（R27）：计入 `user_sites`；
//!   它们是**安全**构造点（不需 `unsafe`；范围校验在 `user_ptr_in_range`/`user_slice_in_range` 与
//!   `user_copy_*` fail-closed 里），但属于"外部地址进入类型系统"的边界，必须在账本里可见；
//! - **显式安全拷贝边界** `user_copy_in` / `user_copy_out`（R28/R29，必须 `unsafe`）与
//!   `user_copy_in_checked` / `user_copy_out_checked`（R37，i64 状态：-1=算术 EFAULT、0=空拷贝）
//!   计入 `user_copy_sites`；与 `unsafe` 块/`unsafe fn`/Cap 构造一样**必须有理由**（缺 → 审计失败）。
//!   函数只写 `user_copy_in` 而没写 `#[unsafe(reason)]` → 审计失败（`E-UNSAFE-REASON`）；
//! - 审计仍走**纯 HIR**，不碰 MIR/代码生成——审计只关心源码语义。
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
    /// 能力生命周期点个数：`cap_from_mmio`（铸造）/`cap_derive`（派生）/`cap_revoke`（显式撤销）
    pub cap_sites: usize,
    /// `user_ptr_from(..)` / `user_slice_from(..)` 用户地址构造点个数（安全构造，记入账本）
    pub user_sites: usize,
    /// `user_copy_in(..)` / `user_copy_out(..)` / `*_checked` 显式安全拷贝边界个数（必须 unsafe + 理由）
    pub user_copy_sites: usize,
    /// 是否带 `#[unsafe(...)]` 理由
    pub justified: bool,
}

impl FunctionAudit {
    /// 审计是否通过：没有任何 unsafe 块 / `unsafe fn` / 能力构造 / 用户拷贝边界，或者有理由。
    /// 纯 `user_ptr_from`/`user_slice_from`（安全构造）只记入账本，不强制理由。
    pub fn ok(&self) -> bool {
        self.justified
            || (self.unsafe_blocks == 0
                && !self.unsafe_fn
                && self.cap_sites == 0
                && self.user_copy_sites == 0)
    }
}

/// 遍历计数（R32 起把四类边界统一收在一个结构里，避免 walk 函数参数继续膨胀）。
#[derive(Debug, Default, Clone, Copy)]
struct Counts {
    unsafe_blocks: usize,
    cap_sites: usize,
    user_sites: usize,
    user_copy_sites: usize,
}

/// 审计一个函数。
pub fn audit_fn(f: &HirFn) -> FunctionAudit {
    let mut c = Counts::default();
    walk_block(&f.body, &mut c);
    FunctionAudit {
        name: f.name.clone(),
        unsafe_blocks: c.unsafe_blocks,
        unsafe_fn: f.is_unsafe,
        cap_sites: c.cap_sites,
        user_sites: c.user_sites,
        user_copy_sites: c.user_copy_sites,
        justified: f.attrs.iter().any(|a| a == "unsafe"),
    }
}

/// 审计整个程序（只返回含 unsafe / 能力构造 / 用户地址边界的函数）。
pub fn audit_program(fns: &[HirFn]) -> Vec<FunctionAudit> {
    fns.iter()
        .map(audit_fn)
        .filter(|a| {
            a.unsafe_blocks > 0
                || a.unsafe_fn
                || a.cap_sites > 0
                || a.user_sites > 0
                || a.user_copy_sites > 0
        })
        .collect()
}

fn walk_block(b: &HirBlock, c: &mut Counts) {
    for s in &b.stmts {
        walk_stmt(s, c);
    }
    if let Some(t) = &b.tail {
        walk_expr(t, c);
    }
}

fn walk_stmt(s: &HirStmt, c: &mut Counts) {
    match s {
        HirStmt::Let { init, .. } => {
            if let Some(e) = init {
                walk_expr(e, c);
            }
        }
        HirStmt::Assign { place, value } | HirStmt::AssignOp { place, value, .. } => {
            walk_expr(place, c);
            walk_expr(value, c);
        }
        HirStmt::Semi(e) => walk_expr(e, c),
        HirStmt::While { cond, body } => {
            walk_expr(cond, c);
            walk_block(body, c);
        }
        HirStmt::For {
            start, end, body, ..
        } => {
            walk_expr(start, c);
            walk_expr(end, c);
            walk_block(body, c);
        }
        HirStmt::ForEach { iter, body, .. } => {
            walk_expr(iter, c);
            walk_block(body, c);
        }
        HirStmt::Unsafe { body } => {
            c.unsafe_blocks += 1;
            walk_block(body, c);
        }
        HirStmt::Unchecked { body } | HirStmt::Loop { body } => {
            walk_block(body, c);
        }
        HirStmt::If {
            cond,
            then,
            otherwise,
        } => {
            walk_expr(cond, c);
            walk_block(then, c);
            if let Some(o) = otherwise {
                walk_stmt(o, c);
            }
        }
        HirStmt::LetElse {
            scrutinee,
            guard,
            else_block,
            ..
        } => {
            walk_expr(scrutinee, c);
            if let Some(guard) = guard {
                walk_expr(guard, c);
            }
            walk_block(else_block, c);
        }
        HirStmt::Return(e) => {
            if let Some(e) = e {
                walk_expr(e, c);
            }
        }
        HirStmt::Break | HirStmt::Continue | HirStmt::Error => {}
    }
}

/// 遍历表达式：统计 能力构造 / 用户地址构造 / 用户拷贝边界。
fn walk_expr(e: &HirExpr, c: &mut Counts) {
    match &e.kind {
        HirExprKind::Call { callee, args } => {
            match callee {
                // R34/OQ-U-10：能力铸造/派生/显式撤销都计入 Cap 账本并要求理由；
                // `cap_valid` 是安全查询（不改状态），不强制理由。
                Callee::CapMmio {
                    op: CapMmioOp::FromRaw | CapMmioOp::Derive | CapMmioOp::Revoke,
                } => c.cap_sites += 1,
                // R32：用户地址边界（安全构造：user_ptr_from / user_slice_from）
                Callee::UserPtrFrom | Callee::UserSliceFrom => c.user_sites += 1,
                // R32：显式安全拷贝边界（必须 unsafe；账本里与 unsafe/Cap 构造同级要求理由）
                Callee::UserCopyIn | Callee::UserCopyOut => c.user_copy_sites += 1,
                // GAP-07 R37：`*_checked` 同样是显式用户拷贝边界（必须 unsafe + 理由），计入同一账本。
                Callee::UserCopyInChecked | Callee::UserCopyOutChecked => c.user_copy_sites += 1,
                // GAP-07 新一批 R2：checked 单元素用户内存读/写也是显式用户内存边界（必须 unsafe + 理由）。
                Callee::UserReadChecked | Callee::UserWriteChecked => c.user_copy_sites += 1,
                // GAP-07 新一批 R14：字节级严格批量 checked 读写同样是显式用户拷贝边界（必须 unsafe + 理由）。
                Callee::UserReadBytesChecked | Callee::UserWriteBytesChecked => {
                    c.user_copy_sites += 1
                }
                _ => {}
            }
            for a in args {
                walk_expr(a, c);
            }
        }
        HirExprKind::Unary { expr, .. }
        | HirExprKind::Cast { expr, .. }
        | HirExprKind::Field { base: expr, .. }
        | HirExprKind::Try { expr } => walk_expr(expr, c),
        HirExprKind::Binary { lhs, rhs, .. } => {
            walk_expr(lhs, c);
            walk_expr(rhs, c);
        }
        HirExprKind::Index { base, index } => {
            walk_expr(base, c);
            walk_expr(index, c);
        }
        HirExprKind::Slice { base, start, end } => {
            walk_expr(base, c);
            walk_expr(start, c);
            if let Some(end) = end {
                walk_expr(end, c);
            }
        }
        HirExprKind::MethodCall { recv, args, .. } => {
            walk_expr(recv, c);
            for a in args {
                walk_expr(a, c);
            }
        }
        HirExprKind::Asm {
            inputs, outputs, ..
        } => {
            for (_, e) in inputs {
                walk_expr(e, c);
            }
            for (_, e) in outputs {
                walk_expr(e, c);
            }
        }
        HirExprKind::Closure { env, .. } => {
            for e in env {
                walk_expr(e, c);
            }
        }
        HirExprKind::Format { parts } => {
            for p in parts {
                if let HirFormatPart::Interp { expr: e, .. } = p {
                    walk_expr(e, c);
                }
            }
        }
        HirExprKind::Repeat { value, .. }
        | HirExprKind::SliceFromArray { array: value, .. }
        | HirExprKind::SliceFromVec { vec: value, .. }
        | HirExprKind::StrFromString { string: value, .. } => {
            walk_expr(value, c);
        }
        HirExprKind::Tuple { elems } => {
            for e in elems {
                walk_expr(e, c);
            }
        }
        HirExprKind::ArrayLit { elems, .. } => {
            for e in elems {
                walk_expr(e, c);
            }
        }
        HirExprKind::Match { scrutinee, arms } => {
            walk_expr(scrutinee, c);
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    walk_expr(guard, c);
                }
                walk_expr(&arm.body, c);
            }
        }
        HirExprKind::Block(block) => walk_block(block, c),
        // GL-04f：内部值块（`match` 解构模式去糖）——语句与尾表达式都遍历。
        HirExprKind::LetBlock { stmts, tail, .. } => {
            for stmt in stmts {
                walk_stmt(stmt, c);
            }
            walk_expr(tail, c);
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
        let mut c = Counts::default();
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
        walk_block(&outer_body, &mut c);
        assert_eq!(c.unsafe_blocks, 2, "嵌套的 unsafe 要都数到");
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
        let mut c = Counts::default();
        walk_block(&blk, &mut c);
        assert_eq!(c.unsafe_blocks, 0);
        assert_eq!(c.cap_sites, 3, "数组 2 处 + 尾表达式 1 处");
        assert_eq!(c.user_sites, 0);
        assert_eq!(c.user_copy_sites, 0);
    }

    /// R32：用户地址构造（安全）与用户拷贝边界（必须 unsafe+理由）分别计数。
    #[test]
    fn counts_user_address_and_copy_boundaries() {
        let call = |callee: Callee| {
            HirExpr::new(
                HirExprKind::Call {
                    callee,
                    args: Vec::new(),
                },
                Span::empty(0),
            )
        };
        let blk = HirBlock {
            stmts: vec![
                HirStmt::Semi(call(Callee::UserPtrFrom)),
                HirStmt::Semi(call(Callee::UserSliceFrom)),
                HirStmt::Semi(call(Callee::UserCopyIn)),
                HirStmt::Unsafe {
                    body: HirBlock {
                        stmts: vec![HirStmt::Semi(call(Callee::UserCopyOut))],
                        tail: None,
                    },
                },
            ],
            tail: None,
        };
        let mut c = Counts::default();
        walk_block(&blk, &mut c);
        assert_eq!(c.user_sites, 2, "user_ptr_from + user_slice_from");
        assert_eq!(c.user_copy_sites, 2, "user_copy_in + 嵌套 user_copy_out");
        assert_eq!(c.unsafe_blocks, 1);
        assert_eq!(c.cap_sites, 0);
    }
}
