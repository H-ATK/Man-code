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

pub fn check(mir: &Mir, types: &TypeTable) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for f in &mir.fns {
        check_fn(f, types, &mut diags);
    }
    diags
}

fn check_fn(f: &MirFn, types: &TypeTable, diags: &mut Vec<Diagnostic>) {
    let mut set = BorrowSet::new();

    // 注意：仍按 `blocks` 向量顺序做**单遍**扫描（不是 CFG 数据流）。
    // 试过"按 CFG 逆后序"，但全局借用集合会在 exit 块提前 `StorageDead` 释放借用、
    // 导致循环体里的写漏报；正确的做法需要按块保存活跃集合 + join 合并（GAP-02 未做）。
    for block in &f.blocks {
        for stmt in &block.stmts {
            match stmt {
                Statement::StorageDead(id) => {
                    // 被借用的局部死了 → 借用结束；引用值（holder）死了 → 借用也结束
                    set.release_local(id.0);
                }

                Statement::Assign { place, value } => {
                    // 1. 写之前：检查冲突
                    check_write_place(f, place, &set, diags);

                    // 1.5 GAP-02：读（`Copy`）与移走（`Move`）也要查冲突。
                    // 之前只查写，`let m = &mut x; let y = x;` 会静默通过；
                    // 一旦 LLVM 拿到 `noalias`，这类代码就是 UB。读之间共享不冲突。
                    check_reads_in_rvalue(f, types, value, &set, diags);

                    // 2. 值里的 `&x` / `&mut x` 登记
                    register_borrows(f, value, &mut set, diags, Some(place.local.0));
                }

                Statement::Panic => {}
                Statement::StorageLive(_) => {}
                // GAP-02：`asm!` 的输入是读、输出是写，必须参与借用检查。
                Statement::Asm { args, outputs, .. } => {
                    for (_, op) in args {
                        check_read_operand(f, op, &set, diags);
                    }
                    for (_, place) in outputs {
                        check_write_place(f, place, &set, diags);
                    }
                }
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

        // 终结符里的操作数也可能有读/移走（GAP-02：`return x` 时 x 正被 `&mut` 借用）。
        match &block.terminator {
            Terminator::Return { value: Some(op) } => {
                check_read_operand(f, op, &set, diags);
            }
            Terminator::SwitchInt { discriminant, .. } => {
                check_read_operand(f, discriminant, &set, diags);
            }
            _ => {}
        }
    }
}

/// 一个操作数是「读」还是「移走」。
fn read_kind(op: &Operand) -> Option<BorrowKind> {
    match op {
        Operand::Copy(_) => Some(BorrowKind::Shared),
        Operand::Move(_) => Some(BorrowKind::Mut),
        Operand::Constant(_) => None,
    }
}

/// 检查单个操作数：读/移走的 place 若与活跃借用冲突 → `E-BORROW-CONFLICT`。
fn check_read_operand(f: &MirFn, op: &Operand, set: &BorrowSet, diags: &mut Vec<Diagnostic>) {
    let Some(kind) = read_kind(op) else {
        return;
    };
    let place = match op {
        Operand::Copy(p) | Operand::Move(p) => p,
        Operand::Constant(_) => return,
    };
    check_place_read(f, place, kind, set, diags);
}

/// 单个 place 的读/移走检查（`Operand` 与 `Rvalue::Use` 共用）。
fn check_place_read(
    f: &MirFn,
    place: &Place,
    kind: BorrowKind,
    set: &BorrowSet,
    diags: &mut Vec<Diagnostic>,
) {
    if place.local.0 == u32::MAX {
        return;
    }
    // 经解引用读（`m.x`、`buf[i]` 透过 `&mut`）：v1 没有 provenance，无法把
    // 「读的根」和「借用的根」正确关联；这类读**不在这里报**（否则合法代码全被误拒）。
    // 直接 place（无 Deref）的读/写冲突仍检查。这是 GAP-02 未关闭的一部分。
    // 经字段/解引用读（`m.x`、`buf[i]` 透过 `&mut`）：v1 没有 provenance/NLL，
    // 无法把「读的根」和「借用的根」正确关联；这类读不在这里报（否则合法代码全被误拒）。
    // 直接 place（无投影）的读/写冲突仍检查。这是 GAP-02 未关闭的一部分。
    if place.projections.iter().any(|p| {
        matches!(
            p,
            Projection::Deref { .. } | Projection::Field { .. } | Projection::Index { .. }
        )
    }) {
        return;
    }
    let probe = PathOf {
        root: place.local.0,
        path: path_of(place),
        label: local_name(f, place.local.0),
    };
    if let Some(existing) = set.conflict_with(&probe, kind) {
        let verb = if kind == BorrowKind::Shared {
            "读取"
        } else {
            "移动"
        };
        diags.push(
            Diagnostic::error(
                codes::BORROW_CONFLICT,
                f.span,
                format!(
                    "无法{verb} `{}`：它正被 `{}` 借用",
                    render_place(place, f),
                    existing.render()
                ),
            )
            .with_help(
                "v1 是词法借用：可变借用期间不能读取/移走被借用值；\
                 等借用结束（开新的 `{ }` 作用域）再读",
            ),
        );
    }
}

/// 检查一个右值里所有操作数的读/移走（去重：同一 place 只报一次）。
fn check_reads_in_rvalue(
    f: &MirFn,
    types: &TypeTable,
    rv: &Rvalue,
    set: &BorrowSet,
    diags: &mut Vec<Diagnostic>,
) {
    // `Rvalue::Asm`：输入是读、输出是写。
    if let Rvalue::Asm { args, outputs, .. } = rv {
        for (_, op) in args {
            check_read_operand(f, op, set, diags);
        }
        for (_, place) in outputs {
            check_write_place(f, place, set, diags);
        }
        return;
    }
    // `Rvalue::Use(place)`：读一个 place；**拥有堆内存的类型在这里是 move**。
    // MIR 用 `Use(Place)` 同时表达 copy/move，所以按类型判：needs_drop → Move（要求独占）。
    if let Rvalue::Use(place) = rv {
        let kind = if place.local.0 == u32::MAX {
            BorrowKind::Shared
        } else {
            let ty = f.locals[place.local.0 as usize].ty;
            if types.data(ty).needs_drop(types) {
                BorrowKind::Mut
            } else {
                BorrowKind::Shared
            }
        };
        check_place_read(f, place, kind, set, diags);
        return;
    }
    let mut ops: Vec<&Operand> = Vec::new();
    collect_operands(rv, &mut ops);
    let mut reported: Vec<u32> = Vec::new();
    for op in ops {
        if let Operand::Copy(p) | Operand::Move(p) = op {
            if reported.contains(&p.local.0) {
                continue;
            }
            reported.push(p.local.0);
        }
        check_read_operand(f, op, set, diags);
    }
}

/// 收集右值里的操作数（只用于读冲突检查；`&x` 由 `collect_refs` 管）。
fn collect_operands<'a>(rv: &'a Rvalue, out: &mut Vec<&'a Operand>) {
    match rv {
        Rvalue::Repeat { .. }
        | Rvalue::GlobalAddr { .. }
        | Rvalue::PtrOffset { .. }
        | Rvalue::OverflowFlag { .. }
        | Rvalue::Ref { .. } => {}
        Rvalue::Binary { lhs, rhs, .. } | Rvalue::BinaryUnchecked { lhs, rhs, .. } => {
            out.push(lhs);
            out.push(rhs);
        }
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => out.push(operand),
        Rvalue::Aggregate { fields, .. } => {
            for field in fields {
                out.push(field);
            }
        }
        Rvalue::Call { callee, args, .. } => {
            if let l_mir::Callee::Indirect { ptr } = callee {
                out.push(ptr);
            }
            for arg in args {
                out.push(arg);
            }
        }
        Rvalue::AtomicLoad { ptr, .. } => out.push(ptr),
        Rvalue::AtomicStore { ptr, value, .. } | Rvalue::AtomicRmw { ptr, value, .. } => {
            out.push(ptr);
            out.push(value);
        }
        Rvalue::AtomicCmpxchg {
            ptr, expected, new, ..
        } => {
            out.push(ptr);
            out.push(expected);
            out.push(new);
        }
        Rvalue::StrLit { .. }
        | Rvalue::StringNew { .. }
        | Rvalue::VecNew { .. }
        | Rvalue::FnAddr { .. }
        | Rvalue::Fence { .. }
        | Rvalue::VolatileRead { .. }
        | Rvalue::VecPop { .. }
        | Rvalue::VecClear { .. }
        | Rvalue::Const(_)
        | Rvalue::Asm { .. }
        | Rvalue::EnumTag { .. }
        | Rvalue::EnumPayload { .. }
        | Rvalue::Use(_) => {}
        Rvalue::Format { parts, .. }
        | Rvalue::Print { parts, .. }
        | Rvalue::Kprint { parts, .. } => {
            for p in parts {
                match p {
                    l_mir::FormatPart::Lit { .. } => {}
                    l_mir::FormatPart::Int { value, .. }
                    | l_mir::FormatPart::Float { value, .. }
                    | l_mir::FormatPart::Bool(value)
                    | l_mir::FormatPart::Str(value) => out.push(value),
                }
            }
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            out.push(buf);
            for p in parts {
                match p {
                    l_mir::FormatPart::Lit { .. } => {}
                    l_mir::FormatPart::Int { value, .. }
                    | l_mir::FormatPart::Float { value, .. }
                    | l_mir::FormatPart::Bool(value)
                    | l_mir::FormatPart::Str(value) => out.push(value),
                }
            }
        }
        Rvalue::Transparent { value, .. } => out.push(value),
        Rvalue::CapFromRaw { addr, .. } => out.push(addr),
        Rvalue::CapMmioRead { cap, index, .. } => {
            out.push(cap);
            out.push(index);
        }
        Rvalue::CapMmioWrite {
            cap, index, value, ..
        } => {
            out.push(cap);
            out.push(index);
            out.push(value);
        }
        Rvalue::VolatileWrite { value, .. } => out.push(value),
        Rvalue::StrToOwned { s, .. } => out.push(s),
        Rvalue::StringLen { value, .. }
        | Rvalue::StringFree { value, .. }
        | Rvalue::VecLen { value, .. }
        | Rvalue::VecFree { value, .. } => out.push(value),
        Rvalue::StringPushStr { s, .. } => out.push(s),
        Rvalue::StrEq { a, b, .. } | Rvalue::StringEq { a, b, .. } => {
            out.push(a);
            out.push(b);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            out.push(string);
            out.push(s);
        }
        Rvalue::VecPush { value, .. } => out.push(value),
        Rvalue::VecGet { index, .. } => out.push(index),
        Rvalue::VecSet { index, value, .. } => {
            out.push(index);
            out.push(value);
        }
        Rvalue::Alloc { size, .. } => out.push(size),
        Rvalue::Free { ptr, .. } => out.push(ptr),
    }
}

/// 写一个 place：有活跃借用就报 `E-BORROW-CONFLICT`。
fn check_write_place(f: &MirFn, place: &Place, set: &BorrowSet, diags: &mut Vec<Diagnostic>) {
    let Some(kind) = write_kind(place) else {
        return;
    };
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
