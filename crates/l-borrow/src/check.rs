//! 在 MIR 上做借用检查。
//!
//! 规则（`docs/l3/borrow-design.md` §3–§4）：
//!
//! - `Rvalue::Ref` **登记**一个借用（根 + 路径 + 是否可变）
//! - 对某个 place **写**（`Assign`）时，检查是否有冲突的活跃借用
//! - 借用的生命期：**到被借用的局部 `StorageDead` 为止**（词法，不做 NLL）
//! - 冲突判定复用 [`crate::conflicts`]（纯函数，已单独测过）

use l_frontend::{codes, Diagnostic};
use l_mir::{Mir, MirFn, Operand, Place, Projection, Rvalue, Statement, Terminator};
use l_types::TypeTable;

use crate::{Borrow, BorrowKind, BorrowSet, PathOf, RegisterResult, Segment};

pub fn check(mir: &Mir, _types: &TypeTable) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for f in &mir.fns {
        check_fn(f, &mut diags);
    }
    diags
}

fn check_fn(f: &MirFn, diags: &mut Vec<Diagnostic>) {
    let mut set = BorrowSet::new();

    for block in &f.blocks {
        for stmt in &block.stmts {
            match stmt {
                Statement::StorageDead(id) => {
                    // 被借用的局部死了 → 借用结束；引用值（holder）死了 → 借用也结束
                    set.release_local(id.0);
                }

                Statement::Assign { place, value } => {
                    // 1. 写之前：检查冲突
                    if let Some(kind) = write_kind(place) {
                        let probe = PathOf {
                            root: place.local.0,
                            path: path_of(place),
                            label: local_name(f, place.local.0),
                        };
                        if let Some(existing) = set.conflict_with(&probe, kind) {
                            diags.push(
                                Diagnostic::error(
                                    codes::BORROW_CONFLICT,
                                    f.span,
                                    format!(
                                        "无法写入 `{}`：它正被 `{}` 借用",
                                        render_place(place, f),
                                        existing.render()
                                    ),
                                )
                                .with_help(
                                    "v1 是词法借用（不做 NLL）：借用会持续到被借用的变量被释放。\
                                     开一个新的 `{ }` 作用域可以让借用提前结束",
                                ),
                            );
                        }
                    }

                    // 2. 值里的 `&x` / `&mut x` 登记
                    register_borrows(f, value, &mut set, diags, Some(place.local.0));
                }

                Statement::Panic => {}
                Statement::StorageLive(_) => {}
                Statement::Asm { .. } => {}
                // GL-04a / D68-R3：析构要求独占——仍有活跃借用时禁止 drop
                Statement::Drop { place } => {
                    let probe = PathOf {
                        root: place.local.0,
                        path: path_of(place),
                        label: local_name(f, place.local.0),
                    };
                    if let Some(existing) = set.conflict_with(&probe, BorrowKind::Mut) {
                        diags.push(
                            Diagnostic::error(
                                codes::BORROW_CONFLICT,
                                f.span,
                                format!(
                                    "无法析构 `{}`：它正被 `{}` 借用",
                                    render_place(place, f),
                                    existing.render()
                                ),
                            )
                            .with_help(
                                "借用结束（被借用变量 StorageDead／离开 `{ }` 作用域）后才能析构",
                            ),
                        );
                    }
                }
            }
        }

        // 终结符里的操作数也可能包含借用（目前只有 Move/Copy，不产生新借用）
        if let Terminator::Return {
            value: Some(Operand::Move(place)),
        } = &block.terminator
        {
            let _ = place;
        }
    }
}

/// 写这个 place 算什么种类的借用冲突（v1 一律按可变写处理）。
fn write_kind(place: &Place) -> Option<BorrowKind> {
    // 所有 Assign 的左边都是"写"，需要独占
    if place.local.0 == u32::MAX {
        return None;
    }
    Some(BorrowKind::Mut)
}

fn register_borrows(
    f: &MirFn,
    rv: &Rvalue,
    set: &mut BorrowSet,
    diags: &mut Vec<Diagnostic>,
    holder: Option<u32>,
) {
    let mut to_register: Vec<Borrow> = Vec::new();
    collect_refs(rv, &mut to_register, f);
    for b in &mut to_register {
        b.holder = holder;
    }

    for borrow in to_register {
        match set.register(borrow) {
            RegisterResult::Ok => {}
            RegisterResult::Conflict { reason, .. } => {
                diags.push(
                    Diagnostic::error(codes::BORROW_CONFLICT, f.span, reason)
                        .with_help("v1 是词法借用（不做 NLL）：借用会持续到被借用的变量被释放"),
                );
            }
        }
    }
}

fn collect_refs(rv: &Rvalue, out: &mut Vec<Borrow>, f: &MirFn) {
    // v1 的作用域深度固定 0：借用活到被借用者 StorageDead
    let scope = 0;

    match rv {
        // 溢出标志只是读两个操作数，不产生借用
        Rvalue::Repeat { .. } => {}
        Rvalue::GlobalAddr { .. } => {}
        Rvalue::PtrOffset { .. } => {}
        Rvalue::OverflowFlag { .. } => {}
        Rvalue::Ref { place, mutable, .. } => out.push(Borrow::new(
            place.local.0,
            path_of(place),
            if *mutable {
                BorrowKind::Mut
            } else {
                BorrowKind::Shared
            },
            scope,
            local_name(f, place.local.0),
        )),
        Rvalue::Binary { lhs, rhs, .. } | Rvalue::BinaryUnchecked { lhs, rhs, .. } => {
            collect_operand_refs(lhs, out, f);
            collect_operand_refs(rhs, out, f);
        }
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
            collect_operand_refs(operand, out, f);
        }
        Rvalue::Aggregate { fields, .. } => {
            for field in fields {
                collect_operand_refs(field, out, f);
            }
        }
        Rvalue::Call { callee, args, .. } => {
            if let l_mir::Callee::Indirect { ptr } = callee {
                collect_operand_refs(ptr, out, f);
            }
            for arg in args {
                collect_operand_refs(arg, out, f);
            }
        }
        Rvalue::AtomicLoad { ptr, .. } => collect_operand_refs(ptr, out, f),
        Rvalue::AtomicStore { ptr, value, .. } => {
            collect_operand_refs(ptr, out, f);
            collect_operand_refs(value, out, f);
        }
        Rvalue::AtomicRmw { ptr, value, .. } => {
            collect_operand_refs(ptr, out, f);
            collect_operand_refs(value, out, f);
        }
        Rvalue::AtomicCmpxchg {
            ptr, expected, new, ..
        } => {
            collect_operand_refs(ptr, out, f);
            collect_operand_refs(expected, out, f);
            collect_operand_refs(new, out, f);
        }
        Rvalue::StrLit { .. } | Rvalue::StringNew { .. } | Rvalue::VecNew { .. } => {}
        Rvalue::Format { parts, .. }
        | Rvalue::Print { parts, .. }
        | Rvalue::Kprint { parts, .. } => {
            for p in parts {
                match p {
                    l_mir::FormatPart::Lit { .. } => {}
                    l_mir::FormatPart::Int { value, .. }
                    | l_mir::FormatPart::Float { value, .. }
                    | l_mir::FormatPart::Bool(value)
                    | l_mir::FormatPart::Str(value) => collect_operand_refs(value, out, f),
                }
            }
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            collect_operand_refs(buf, out, f);
            for p in parts {
                match p {
                    l_mir::FormatPart::Lit { .. } => {}
                    l_mir::FormatPart::Int { value, .. }
                    | l_mir::FormatPart::Float { value, .. }
                    | l_mir::FormatPart::Bool(value)
                    | l_mir::FormatPart::Str(value) => collect_operand_refs(value, out, f),
                }
            }
        }
        Rvalue::FnAddr { .. } => {}
        Rvalue::Fence { .. } => {}
        Rvalue::Transparent { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::CapFromRaw { addr, .. } => collect_operand_refs(addr, out, f),
        Rvalue::CapMmioRead { cap, index, .. } => {
            collect_operand_refs(cap, out, f);
            collect_operand_refs(index, out, f);
        }
        Rvalue::CapMmioWrite {
            cap, index, value, ..
        } => {
            collect_operand_refs(cap, out, f);
            collect_operand_refs(index, out, f);
            collect_operand_refs(value, out, f);
        }
        Rvalue::VolatileRead { .. } => {}
        Rvalue::VolatileWrite { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::StrToOwned { s, .. } => collect_operand_refs(s, out, f),
        Rvalue::StringLen { value, .. } | Rvalue::StringFree { value, .. } => {
            collect_operand_refs(value, out, f)
        }
        Rvalue::StringPushStr { s, .. } => collect_operand_refs(s, out, f),
        Rvalue::StrEq { a, b, .. } | Rvalue::StringEq { a, b, .. } => {
            collect_operand_refs(a, out, f);
            collect_operand_refs(b, out, f);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            collect_operand_refs(string, out, f);
            collect_operand_refs(s, out, f);
        }
        Rvalue::VecLen { value, .. } | Rvalue::VecFree { value, .. } => {
            collect_operand_refs(value, out, f)
        }
        // place 语义的 Vec 内建不登记借用（v1 借用是词法的；登记会把连续 push 判成冲突）
        Rvalue::VecPush { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::VecGet { index, .. } => collect_operand_refs(index, out, f),
        Rvalue::VecPop { .. } => {}
        Rvalue::VecSet { index, value, .. } => {
            collect_operand_refs(index, out, f);
            collect_operand_refs(value, out, f);
        }
        Rvalue::VecClear { .. } => {}
        Rvalue::Alloc { size, .. } => collect_operand_refs(size, out, f),
        Rvalue::Free { ptr, .. } => collect_operand_refs(ptr, out, f),
        Rvalue::Use(_)
        | Rvalue::Const(_)
        | Rvalue::Asm { .. }
        | Rvalue::EnumTag { .. }
        | Rvalue::EnumPayload { .. } => {}
    }
}

fn collect_operand_refs(op: &Operand, out: &mut Vec<Borrow>, f: &MirFn) {
    let _ = (op, out, f);
    // v1：操作数本身不产生新借用（`&x` 已在 Rvalue::Ref 里处理）
}

fn path_of(place: &Place) -> Vec<Segment> {
    place
        .projections
        .iter()
        .map(|p| match p {
            Projection::Field { name, .. } => Segment::Field(name.clone()),
            Projection::Index { .. } => Segment::Index,
            Projection::Deref { .. } => Segment::Deref,
        })
        .collect()
}

fn local_name(f: &MirFn, index: u32) -> String {
    f.locals
        .get(index as usize)
        .map(|l| l.name.clone())
        .unwrap_or_else(|| format!("_{index}"))
}

fn render_place(place: &Place, f: &MirFn) -> String {
    let mut out = local_name(f, place.local.0);
    for proj in &place.projections {
        match proj {
            Projection::Field { name, .. } => {
                out.push('.');
                out.push_str(name);
            }
            Projection::Index { .. } => out.push_str("[…]"),
            Projection::Deref { .. } => out.push_str(".*"),
        }
    }
    out
}
