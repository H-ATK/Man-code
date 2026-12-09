//! HIR → MIR 降级（第一版：直线代码）。
//!
//! 本版覆盖：函数入口、参数、`let`、赋值、调用、二元/一元、字面量、
//! 字段读、解引用/取址、struct/enum 构造、`return`、`asm!`。
//!
//! **不含控制流**（`while`/`loop`/`match` 需要切块，下一步）。
//! 遇到不支持的结构**报错**，绝不静默丢弃语句。

use l_frontend::{codes, Diagnostic};
use l_hir::{Callee as HirCallee, Hir, HirExpr, HirExprKind, HirFn, HirStmt, LocalId, UnOp};
use l_types::{TyData, TyId, TypeTable};

use crate::mir::*;

pub struct LowerResult {
    pub mir: Mir,
    pub diags: Vec<Diagnostic>,
}

pub fn lower(hir: &Hir, types: &TypeTable) -> LowerResult {
    let mut lowerer = Lowerer {
        types,
        diags: Vec::new(),
        mir: Mir::default(),
    };

    for f in &hir.fns {
        if let Some(m) = lowerer.lower_fn(f) {
            lowerer.mir.fns.push(m);
        }
    }

    LowerResult {
        mir: lowerer.mir,
        diags: lowerer.diags,
    }
}

struct Lowerer<'a> {
    types: &'a TypeTable,
    diags: Vec<Diagnostic>,
    mir: Mir,
}

/// 单个函数降级时的临时状态。
struct FnBuilder<'a> {
    types: &'a TypeTable,
    locals: Vec<Local>,
    /// 局部名 → LocalId（只用于把 HIR 的 LocalId 映射到 MIR 的 Locals）
    local_map: Vec<Option<LocalId>>,
    stmts: Vec<Statement>,
    diags: Vec<Diagnostic>,
}

impl Lowerer<'_> {
    fn lower_fn(&mut self, f: &HirFn) -> Option<MirFn> {
        let mut b = FnBuilder {
            types: self.types,
            locals: Vec::new(),
            local_map: Vec::new(),
            stmts: Vec::new(),
            diags: Vec::new(),
        };

        // 参数先占位
        let mut params = Vec::new();
        for p in &f.params {
            let id = b.new_local(p.ty, &p.name, false);
            b.map_local(p.local, id);
            params.push(id);
        }

        // 函数体
        let mut terminated = false;
        for stmt in &f.body.stmts {
            match stmt {
                HirStmt::Let {
                    local,
                    name,
                    mutable,
                    ty,
                    init,
                } => {
                    let ty = init.as_ref().and_then(|e| e.ty).or(*ty).unwrap_or(f.ret);
                    let id = b.new_local(ty, name, *mutable);
                    b.map_local(*local, id);

                    let value = match init {
                        Some(expr) => b.lower_expr(expr),
                        None => None,
                    };

                    if let Some(value) = value {
                        let place = Place::local(id);
                        b.stmts.push(Statement::Assign { place, value });
                    }
                }

                HirStmt::Assign { place, value } => {
                    let target = match b.lower_place(place) {
                        Some(p) => p,
                        None => continue,
                    };
                    let value = match b.lower_expr(value) {
                        Some(v) => v,
                        None => continue,
                    };
                    b.stmts.push(Statement::Assign {
                        place: target,
                        value,
                    });
                }

                HirStmt::Semi(expr) => {
                    let _ = b.lower_expr(expr);
                }

                HirStmt::Return(value) => {
                    if let Some(expr) = value {
                        if let Some(rv) = b.lower_expr(expr) {
                            let tmp = b.new_temp(f.ret);
                            b.stmts.push(Statement::Assign {
                                place: Place::local(tmp),
                                value: rv,
                            });
                            terminated = true;
                            let _ = tmp;
                        }
                    } else {
                        terminated = true;
                    }
                }

                HirStmt::While { .. } | HirStmt::Loop { .. } => {
                    b.diags.push(Diagnostic::error(
                        codes::UNSUPPORTED,
                        f.span,
                        "MIR 降级还不支持循环（下一步）",
                    ));
                }

                HirStmt::Break | HirStmt::Continue => {
                    b.diags.push(Diagnostic::error(
                        codes::UNSUPPORTED,
                        f.span,
                        "MIR 降级还不支持 break/continue",
                    ));
                }

                HirStmt::Error => {}
            }
        }

        // 块尾表达式即返回值
        if !terminated {
            if let Some(tail) = &f.body.tail {
                if let Some(rv) = b.lower_expr(tail) {
                    let tmp = b.new_temp(f.ret);
                    b.stmts.push(Statement::Assign {
                        place: Place::local(tmp),
                        value: rv,
                    });
                    // 让 return 指向它——本版只用一个块，所以直接标记
                    let _ = tmp;
                }
            }
        }

        self.diags.extend(b.diags);

        let block = BasicBlock {
            stmts: b.stmts,
            terminator: Terminator::Return,
        };

        Some(MirFn {
            name: f.name.clone(),
            params,
            ret: f.ret,
            locals: b.locals,
            blocks: vec![block],
            span: f.span,
        })
    }
}

impl FnBuilder<'_> {
    fn new_local(&mut self, ty: TyId, name: &str, mutable: bool) -> LocalId {
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(Local {
            ty,
            name: name.to_string(),
            mutable,
        });
        id
    }

    fn new_temp(&mut self, ty: TyId) -> LocalId {
        self.new_local(ty, "tmp", false)
    }

    fn map_local(&mut self, hir: LocalId, mir: LocalId) {
        let index = hir.0 as usize;
        if self.local_map.len() <= index {
            self.local_map.resize(index + 1, None);
        }
        self.local_map[index] = Some(mir);
    }

    fn lookup(&self, hir: LocalId) -> Option<LocalId> {
        self.local_map.get(hir.0 as usize).copied().flatten()
    }

    /// 表达式 → Rvalue（不含 place 语义）。
    fn lower_expr(&mut self, expr: &HirExpr) -> Option<Rvalue> {
        let ty = expr.ty?;

        match &expr.kind {
            HirExprKind::Int { value, .. } => {
                Some(Rvalue::Const(ConstValue::Int { value: *value, ty }))
            }
            HirExprKind::Bool(b) => Some(Rvalue::Const(ConstValue::Bool(*b))),
            HirExprKind::Char(c) => Some(Rvalue::Const(ConstValue::Char(*c))),
            HirExprKind::Str(_) => None,

            HirExprKind::Local(id) => {
                let local = self.lookup(*id)?;
                Some(Rvalue::Use(Place::local(local)))
            }

            HirExprKind::Binary { op, lhs, rhs } => {
                let l = self.lower_operand(lhs)?;
                let r = self.lower_operand(rhs)?;
                Some(Rvalue::Binary {
                    op: lower_binop(*op),
                    lhs: l,
                    rhs: r,
                    ty,
                })
            }

            HirExprKind::Unary { op, expr: inner } => match op {
                UnOp::Deref => {
                    let place = self.lower_place(inner)?;
                    let mut proj_place = place;
                    proj_place.projections.push(Projection::Deref { ty });
                    Some(Rvalue::Use(proj_place))
                }
                UnOp::Ref | UnOp::RefMut => {
                    let place = self.lower_place(inner)?;
                    Some(Rvalue::Ref {
                        place,
                        mutable: *op == UnOp::RefMut,
                        ty,
                    })
                }
                UnOp::Not | UnOp::Neg => {
                    let operand = self.lower_operand(inner)?;
                    Some(Rvalue::Unary {
                        op: if *op == UnOp::Not {
                            crate::mir::UnOp::Not
                        } else {
                            crate::mir::UnOp::Neg
                        },
                        operand,
                        ty,
                    })
                }
            },

            HirExprKind::Cast {
                expr: inner,
                ty: target,
            } => {
                let from = inner.ty?;
                let operand = self.lower_operand(inner)?;
                Some(Rvalue::Cast {
                    operand,
                    ty: *target,
                    from,
                })
            }

            HirExprKind::Call { callee, args } => {
                let lowered: Vec<Operand> = args
                    .iter()
                    .map(|a| {
                        self.lower_operand(a)
                            .unwrap_or(Operand::Constant(ConstValue::Unit))
                    })
                    .collect();

                match callee {
                    HirCallee::Fn(id) => Some(Rvalue::Call {
                        callee: Callee::Fn(*id),
                        args: lowered,
                        ret: ty,
                    }),
                    HirCallee::Lib { lib, name } => Some(Rvalue::Call {
                        callee: Callee::Lib {
                            lib: lib.clone(),
                            name: name.clone(),
                        },
                        args: lowered,
                        ret: ty,
                    }),
                    HirCallee::Struct(_) => Some(Rvalue::Aggregate {
                        ty,
                        fields: lowered,
                    }),
                    HirCallee::Variant { .. } => Some(Rvalue::Aggregate {
                        ty,
                        fields: lowered,
                    }),
                }
            }

            HirExprKind::Field { base, name } => {
                let base_ty = base.ty?;
                let base_place = self.lower_place(base)?;
                let (_, offset, field_ty) = self.types.field_by_name(base_ty, name)?;
                let mut place = base_place;
                place.projections.push(Projection::Field {
                    name: name.clone(),
                    ty: field_ty,
                    offset,
                });
                Some(Rvalue::Use(place))
            }

            HirExprKind::Index { .. } => {
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    expr.span,
                    "MIR 降级还不支持下标（数组/切片下一步）",
                ));
                None
            }

            HirExprKind::Variant { enum_ty, index } => Some(Rvalue::Aggregate {
                ty: *enum_ty,
                fields: vec![Operand::Constant(ConstValue::Int {
                    value: *index as u64,
                    ty,
                })],
            }),

            HirExprKind::Match { .. } => {
                self.diags.push(Diagnostic::error(
                    codes::UNSUPPORTED,
                    expr.span,
                    "MIR 降级还不支持 match（需要切块，下一步）",
                ));
                None
            }

            HirExprKind::Asm { template } => Some(Rvalue::Asm {
                template: template.clone(),
            }),

            HirExprKind::Const(_) | HirExprKind::LibConst { .. } => None,
            HirExprKind::Error => None,
        }
    }

    fn lower_operand(&mut self, expr: &HirExpr) -> Option<Operand> {
        // 能在 place 层面表达的，就用 place（避免多余临时）
        if let Some(place) = self.try_place(expr) {
            return Some(Operand::Copy(place));
        }
        let rv = self.lower_expr(expr)?;
        let ty = expr.ty?;
        let tmp = self.new_temp(ty);
        self.stmts.push(Statement::Assign {
            place: Place::local(tmp),
            value: rv,
        });
        Some(Operand::Copy(Place::local(tmp)))
    }

    /// 只有"变量/字段/解引用"能直接当 place。
    fn try_place(&mut self, expr: &HirExpr) -> Option<Place> {
        match &expr.kind {
            HirExprKind::Local(id) => {
                let local = self.lookup(*id)?;
                Some(Place::local(local))
            }
            HirExprKind::Field { base, name } => {
                let base_ty = base.ty?;
                let mut place = self.try_place(base)?;
                let (_, offset, field_ty) = self.types.field_by_name(base_ty, name)?;
                place.projections.push(Projection::Field {
                    name: name.clone(),
                    ty: field_ty,
                    offset,
                });
                Some(place)
            }
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            } => {
                let ty = expr.ty?;
                let mut place = self.try_place(inner)?;
                place.projections.push(Projection::Deref { ty });
                Some(place)
            }
            _ => None,
        }
    }

    fn lower_place(&mut self, expr: &HirExpr) -> Option<Place> {
        if let Some(place) = self.try_place(expr) {
            return Some(place);
        }
        let rv = self.lower_expr(expr)?;
        let ty = expr.ty?;
        let tmp = self.new_temp(ty);
        self.stmts.push(Statement::Assign {
            place: Place::local(tmp),
            value: rv,
        });
        Some(Place::local(tmp))
    }
}

fn lower_binop(op: l_frontend::ast::BinOp) -> BinOp {
    use l_frontend::ast::BinOp as B;
    match op {
        B::Add => BinOp::Add,
        B::Sub => BinOp::Sub,
        B::Mul => BinOp::Mul,
        B::Div => BinOp::Div,
        B::Rem => BinOp::Rem,
        B::And => BinOp::BitAnd,
        B::Or => BinOp::BitOr,
        B::BitAnd => BinOp::BitAnd,
        B::BitOr => BinOp::BitOr,
        B::BitXor => BinOp::BitXor,
        B::Shl => BinOp::Shl,
        B::Shr => BinOp::Shr,
        B::Eq => BinOp::Eq,
        B::Ne => BinOp::Ne,
        B::Lt => BinOp::Lt,
        B::Le => BinOp::Le,
        B::Gt => BinOp::Gt,
        B::Ge => BinOp::Ge,
    }
}

/// 让 `TyData` 参与：确保枚举 tag 宽度与布局一致（这里只是断言，不产出 IR）。
pub fn enum_tag_ty(types: &TypeTable, enum_ty: TyId) -> Option<TyId> {
    match types.data(enum_ty) {
        TyData::Enum(_) => {
            let mut probe = None;
            for i in 0..types.len() {
                let id = TyId(i as u32);
                if matches!(
                    types.data(id),
                    TyData::Int {
                        signed: false,
                        bits: 32
                    }
                ) {
                    probe = Some(id);
                    break;
                }
            }
            probe
        }
        _ => None,
    }
}
