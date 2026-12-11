//! MIR 验证器。
//!
//! **不信任 builder**：降级器会错，所以要有独立的检查。
//! 检查项见 `docs/l2/mir-design.md` §7。
//!
//! 每条检查都有对应的负例测试（`tests/verify.rs`）。

use l_frontend::{codes, Diagnostic, Span};
use l_types::{TyData, TyId, TypeTable};

use crate::mir::*;

pub fn verify(mir: &Mir, types: &TypeTable) -> Vec<Diagnostic> {
    let mut diags = Vec::new();

    for f in &mir.fns {
        verify_fn(f, types, &mut diags);
    }

    diags
}

fn verify_fn(f: &MirFn, types: &TypeTable, diags: &mut Vec<Diagnostic>) {
    let block_count = f.blocks.len() as u32;

    // 1. 局部变量的类型必须可查
    for (i, local) in f.locals.iter().enumerate() {
        if (local.ty.0 as usize) >= types.len() {
            diags.push(Diagnostic::error(
                codes::MIR_BAD_TYPE,
                f.span,
                format!("局部 `_{i}` 的类型 id 不在类型表里"),
            ));
        }
    }

    // 2. 参数必须是合法下标
    for p in &f.params {
        if (p.0 as usize) >= f.locals.len() {
            diags.push(Diagnostic::error(
                codes::MIR_BAD_LOCAL,
                f.span,
                format!("参数 `_{}` 超出局部变量表", p.0),
            ));
        }
    }

    // 活跃性**跨块**跟踪（按块顺序线性扫描）。
    //
    // 为什么不按块重置：`StorageLive` 常在一个块（声明处），
    // `StorageDead` 在另一个块（函数末尾），按块重置会把它们割裂。
    // 代价是不做路径敏感分析——v1 的 MIR 形状不需要。
    let mut live: Vec<bool> = vec![false; f.locals.len()];

    // 逐块
    for (bi, block) in f.blocks.iter().enumerate() {
        let _ = bi;

        for stmt in &block.stmts {
            match stmt {
                // 内联汇编不涉及局部变量，验证器无需检查
                Statement::Asm { .. } => {}

                Statement::StorageLive(id) => {
                    if live.get(id.0 as usize).copied() == Some(true) {
                        diags.push(Diagnostic::error(
                            codes::MIR_DOUBLE_LIVE,
                            f.span,
                            format!("局部 `_{}` 被 StorageLive 了两次", id.0),
                        ));
                    }
                    if let Some(slot) = live.get_mut(id.0 as usize) {
                        *slot = true;
                    }
                }
                Statement::StorageDead(id) => {
                    if live.get(id.0 as usize).copied() != Some(true) {
                        diags.push(Diagnostic::error(
                            codes::MIR_DEAD_NOT_LIVE,
                            f.span,
                            format!("局部 `_{}` 还没 StorageLive 就 StorageDead", id.0),
                        ));
                    }
                    if let Some(slot) = live.get_mut(id.0 as usize) {
                        *slot = false;
                    }
                }
                Statement::Assign { place, value } => {
                    // 3. place 的类型必须可查
                    let Some(place_ty) = place_ty(f, place, types) else {
                        diags.push(Diagnostic::error(
                            codes::MIR_BAD_TYPE,
                            f.span,
                            "赋值的左边类型未知".to_string(),
                        ));
                        continue;
                    };

                    // 4. 类型一致
                    if let Some(value_ty) = rvalue_ty(f, value, types) {
                        if value_ty != place_ty {
                            diags.push(Diagnostic::error(
                                codes::MIR_TYPE_MISMATCH,
                                f.span,
                                format!(
                                    "赋值两边类型不一致：左边 {:?}，右边 {:?}",
                                    place_ty, value_ty
                                ),
                            ));
                        }
                    }

                    // 5. 读之前必须 StorageLive
                    for local in used_locals(value) {
                        if live.get(local.0 as usize).copied() != Some(true) {
                            diags.push(Diagnostic::error(
                                codes::MIR_NOT_LIVE,
                                f.span,
                                format!("局部 `_{}` 在 StorageLive 之前被使用", local.0),
                            ));
                        }
                    }
                }
                Statement::Panic => {}
            }
        }

        // 6. 跳转目标必须在范围内
        fn check_target(
            target: BlockId,
            block_count: u32,
            span: Span,
            diags: &mut Vec<Diagnostic>,
        ) {
            if target.0 >= block_count {
                diags.push(Diagnostic::error(
                    codes::MIR_BAD_BLOCK,
                    span,
                    format!("跳转到不存在的 bb{}", target.0),
                ));
            }
        }

        match &block.terminator {
            Terminator::Goto { target } => check_target(*target, block_count, f.span, diags),
            Terminator::SwitchInt {
                discriminant,
                targets,
                otherwise,
            } => {
                // 7. 判别式必须是整数
                if let Some(Operand::Copy(place)) = Some(discriminant) {
                    if let Some(ty) = place_ty(f, place, types) {
                        // `bool` 在 IR 里是 i8，可以直接当 switch 判别式
                        if !matches!(types.data(ty), TyData::Int { .. } | TyData::Bool) {
                            diags.push(Diagnostic::error(
                                codes::MIR_SWITCH_NOT_INT,
                                f.span,
                                "`switch` 的判别式不是整数".to_string(),
                            ));
                        }
                    }
                }

                // 8. targets 不能重复
                let mut seen = Vec::new();
                for (value, target) in targets {
                    if seen.contains(value) {
                        diags.push(Diagnostic::error(
                            codes::MIR_DUP_TARGET,
                            f.span,
                            format!("`switch` 的 {value} 出现了两次"),
                        ));
                    }
                    seen.push(*value);
                    check_target(*target, block_count, f.span, diags);
                }
                check_target(*otherwise, block_count, f.span, diags);
            }
            Terminator::Return { value } => {
                if let Some(op) = value {
                    for local in used_locals_operand(op) {
                        if live.get(local.0 as usize).copied() != Some(true) {
                            diags.push(Diagnostic::error(
                                codes::MIR_NOT_LIVE,
                                f.span,
                                format!("局部 `_{}` 在 StorageLive 之前被使用", local.0),
                            ));
                        }
                    }
                }
            }
            Terminator::Unreachable => {}
        }
    }

    // 9. 至少一个块（空函数体也要有入口）
    if f.blocks.is_empty() {
        diags.push(Diagnostic::error(
            codes::MIR_BAD_BLOCK,
            f.span,
            format!("函数 `{}` 没有任何基本块", f.name),
        ));
    }
}

/// place 的最内层类型。
fn place_ty(f: &MirFn, place: &Place, _types: &TypeTable) -> Option<TyId> {
    let mut ty = f.locals.get(place.local.0 as usize)?.ty;
    for proj in &place.projections {
        ty = match proj {
            Projection::Field { ty, .. } => *ty,
            Projection::Index { elem, .. } => *elem,
            Projection::Deref { ty } => *ty,
        };
    }
    Some(ty)
}

fn rvalue_ty(f: &MirFn, rv: &Rvalue, types: &TypeTable) -> Option<TyId> {
    match rv {
        // 溢出标志是 bool
        Rvalue::OverflowFlag { .. } => bool_ty(types),
        Rvalue::Repeat { ty, .. } => Some(*ty),
        Rvalue::GlobalAddr { .. } => None,
        Rvalue::PtrOffset { .. } => None,
        Rvalue::Use(place) => place_ty(f, place, types),
        Rvalue::Const(ConstValue::Int { ty, .. }) => Some(*ty),
        Rvalue::Const(ConstValue::Float { ty, .. }) => Some(*ty),
        Rvalue::Const(ConstValue::Bool(_)) => bool_ty(types),
        Rvalue::Const(ConstValue::Char(_)) => char_ty(types),
        Rvalue::Const(ConstValue::Unit) => unit_ty(types),
        Rvalue::Binary { ty, .. }
        | Rvalue::Unary { ty, .. }
        | Rvalue::Cast { ty, .. }
        | Rvalue::Aggregate { ty, .. }
        | Rvalue::Ref { ty, .. }
        | Rvalue::EnumPayload { ty, .. } => Some(*ty),
        Rvalue::Call { ret, .. } => Some(*ret),
        Rvalue::EnumTag { .. } => None,
        Rvalue::Asm { .. } => unit_ty(types),
    }
}

fn bool_ty(types: &TypeTable) -> Option<TyId> {
    find_ty(types, |d| matches!(d, TyData::Bool))
}
fn char_ty(types: &TypeTable) -> Option<TyId> {
    find_ty(types, |d| matches!(d, TyData::Char))
}
fn unit_ty(types: &TypeTable) -> Option<TyId> {
    find_ty(types, |d| matches!(d, TyData::Unit))
}

fn find_ty(types: &TypeTable, pred: impl Fn(&TyData) -> bool) -> Option<TyId> {
    (0..types.len())
        .map(|i| TyId(i as u32))
        .find(|id| pred(types.data(*id)))
}

fn used_locals(rv: &Rvalue) -> Vec<l_hir::LocalId> {
    let mut out = Vec::new();
    let mut take_place = |p: &Place| out.push(p.local);
    match rv {
        Rvalue::Repeat { .. } => {}
        Rvalue::GlobalAddr { .. } => {}
        Rvalue::PtrOffset { base, index, .. } => {
            collect_operand(base, &mut out);
            collect_operand(index, &mut out);
        }
        Rvalue::OverflowFlag { lhs, rhs, .. } => {
            collect_operand(lhs, &mut out);
            collect_operand(rhs, &mut out);
        }
        Rvalue::Use(p) => take_place(p),
        Rvalue::Binary { lhs, rhs, .. } => {
            collect_operand(lhs, &mut out);
            collect_operand(rhs, &mut out);
        }
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
            collect_operand(operand, &mut out);
        }
        Rvalue::Aggregate { fields, .. } => {
            for f in fields {
                collect_operand(f, &mut out);
            }
        }
        Rvalue::Ref { place, .. } => take_place(place),
        Rvalue::EnumTag { place, .. } | Rvalue::EnumPayload { place, .. } => take_place(place),
        Rvalue::Call { args, .. } => {
            for a in args {
                collect_operand(a, &mut out);
            }
        }
        Rvalue::Const(_) | Rvalue::Asm { .. } => {}
    }
    out
}

fn used_locals_operand(op: &Operand) -> Vec<l_hir::LocalId> {
    let mut out = Vec::new();
    collect_operand(op, &mut out);
    out
}

fn collect_operand(op: &Operand, out: &mut Vec<l_hir::LocalId>) {
    match op {
        Operand::Copy(p) | Operand::Move(p) => out.push(p.local),
        Operand::Constant(_) => {}
    }
}

/// 便捷入口：验证并断言没有诊断（测试用）。
pub fn verify_ok(mir: &Mir, types: &TypeTable, span: Span) -> bool {
    let _ = span;
    verify(mir, types).is_empty()
}
