//! GL-04a：显式 `drop(v)` / `vec_free` / `string_free` 之后的 move 检查。
//!
//! 边界（v1，如实记录）：
//! - 只跟踪局部根，不跟踪字段/投影；`drop(p.s)` 标记 `p`。
//! - `let y = x` 和用户函数按值传参都是 move。
//! - 跨 CFG 用并集（任一前驱 drop 过就拒绝），保守。
//! - 错误码：`E-USE-AFTER-MOVE`、`E-DOUBLE-DROP`。

use std::collections::{HashSet, VecDeque};

use l_frontend::{codes, Diagnostic, Span};
use l_mir::{
    Callee, FormatPart, Mir, MirFn, Operand, Place, Projection, Rvalue, Statement, Terminator,
};
use l_types::TypeTable;

pub fn check_moves(mir: &Mir, types: &TypeTable) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for f in &mir.fns {
        check_fn(f, types, &mut diags);
    }
    diags
}

fn check_fn(f: &MirFn, types: &TypeTable, diags: &mut Vec<Diagnostic>) {
    if f.blocks.is_empty() {
        return;
    }
    let mut entry: Vec<Option<HashSet<u32>>> = vec![None; f.blocks.len()];
    entry[0] = Some(HashSet::new());
    let mut queue = VecDeque::from([0usize]);

    while let Some(bi) = queue.pop_front() {
        let Some(state) = entry[bi].clone() else {
            continue;
        };
        let out = transfer(f, bi, &state, types, None);
        for succ in successors(&f.blocks[bi].terminator) {
            let slot = entry
                .get_mut(succ)
                .unwrap_or_else(|| panic!("MIR successor block {succ} 越界"));
            let changed = match slot {
                None => {
                    *slot = Some(out.clone());
                    true
                }
                Some(old) => {
                    let before = old.len();
                    old.extend(out.iter().copied());
                    old.len() != before
                }
            };
            if changed {
                queue.push_back(succ);
            }
        }
    }

    for (bi, state) in entry.iter().enumerate().take(f.blocks.len()) {
        let Some(state) = state.clone() else {
            continue;
        };
        let _ = transfer(f, bi, &state, types, Some(diags));
    }
}

/// 返回块出口的 dropped 集合。`report=None` 时不产诊断（不动点阶段）。
fn transfer(
    f: &MirFn,
    bi: usize,
    entry: &HashSet<u32>,
    types: &TypeTable,
    mut report: Option<&mut Vec<Diagnostic>>,
) -> HashSet<u32> {
    let mut dropped = entry.clone();
    for (si, stmt) in f.blocks[bi].stmts.iter().enumerate() {
        let span = f.span_at(bi, si).unwrap_or(f.span);
        match stmt {
            Statement::StorageLive(id) | Statement::StorageDead(id) => {
                dropped.remove(&id.0);
            }
            Statement::Panic => {}
            Statement::Asm { args, outputs, .. } => {
                for (_, op) in args {
                    check_operand(op, &dropped, f, span, &mut report);
                }
                for (_, place) in outputs {
                    check_place(place, &dropped, f, span, &mut report);
                }
            }
            Statement::Drop { place } => {
                let root = place.local.0;
                if dropped.contains(&root) {
                    if let Some(diags) = report.as_deref_mut() {
                        diags.push(double_drop(f, span, root));
                    }
                } else {
                    dropped.insert(root);
                }
            }
            Statement::Assign { place, value } => {
                check_place(place, &dropped, f, span, &mut report);
                // GL-04a：`let y = x` / `x = y` 对 owned 值是 move。
                // 第 223 轮：`let x = v[i]` / `let x = a[i]`（Copy 元素）只**复制元素**，
                // 不搬走根容器（`Vec<T>` 本身 needs_drop=true；旧规则会把整个 v 标成 moved）。
                if let Rvalue::Use(p) = value {
                    let src = p.local.0;
                    let owned = f
                        .locals
                        .get(src as usize)
                        .map(|l| types.data(l.ty).needs_drop(types))
                        .unwrap_or(false);
                    let value_is_copy = place_value_ty(p, f)
                        .map(|t| types.data(t).is_copy(types))
                        .unwrap_or(false);
                    if owned && !value_is_copy && src != place.local.0 {
                        if dropped.contains(&src) {
                            if let Some(diags) = report.as_deref_mut() {
                                diags.push(use_after_move(f, span, src));
                            }
                        } else {
                            dropped.insert(src);
                        }
                        continue;
                    }
                }
                match value {
                    Rvalue::VecFree { value, .. } | Rvalue::StringFree { value, .. } => {
                        if let Some(root) = operand_root(value) {
                            if dropped.contains(&root) {
                                if let Some(diags) = report.as_deref_mut() {
                                    diags.push(double_drop(f, span, root));
                                }
                            } else {
                                dropped.insert(root);
                            }
                        }
                    }
                    _ => check_rvalue(value, &mut dropped, f, span, types, &mut report),
                }
            }
        }
    }
    match &f.blocks[bi].terminator {
        Terminator::SwitchInt { discriminant, .. } => {
            check_operand(discriminant, &dropped, f, f.span, &mut report)
        }
        Terminator::Return { value: Some(op) } => {
            check_operand(op, &dropped, f, f.span, &mut report)
        }
        _ => {}
    }
    dropped
}

fn successors(t: &Terminator) -> Vec<usize> {
    match t {
        Terminator::Goto { target } => vec![target.0 as usize],
        Terminator::SwitchInt {
            targets, otherwise, ..
        } => {
            let mut v: Vec<usize> = targets.iter().map(|(_, b)| b.0 as usize).collect();
            v.push(otherwise.0 as usize);
            v
        }
        Terminator::Return { .. } | Terminator::Unreachable => Vec::new(),
    }
}

fn operand_root(op: &Operand) -> Option<u32> {
    match op {
        Operand::Copy(p) | Operand::Move(p) => Some(p.local.0),
        Operand::Constant(_) => None,
    }
}

/// 第 223 轮：地点最后投影的值类型（与 MIR 降级 `place_ty` 同规则）。
/// `let x = v[i]` 用：Index 投影的值类型是 `elem`；`v[i]` 元素 Copy 时不搬走 Vec 根。
fn place_value_ty(p: &Place, f: &MirFn) -> Option<l_types::TyId> {
    match p.projections.last() {
        Some(Projection::Field { ty, .. }) => Some(*ty),
        Some(Projection::Index { elem, .. }) => Some(*elem),
        Some(Projection::Deref { ty }) => Some(*ty),
        None => f.locals.get(p.local.0 as usize).map(|l| l.ty),
    }
}

/// 操作数若指向 owned（`needs_drop`）局部根，返回根 id。
///
/// 第 153 轮（GL-04a 补齐）：owned 值被搬进聚合/容器（数组/元组/结构体构造/枚举载荷/
/// `vec_push`/`vec_set`）算 move；同一局部填两次（`[s, s]`、`H(cs, cs)`）要报 `E-USE-AFTER-MOVE`。
fn owned_operand_root(op: &Operand, f: &MirFn, types: &TypeTable) -> Option<u32> {
    let root = operand_root(op)?;
    let owned = f
        .locals
        .get(root as usize)
        .map(|l| types.data(l.ty).needs_drop(types))
        .unwrap_or(false);
    if owned {
        Some(root)
    } else {
        None
    }
}

fn check_operand(
    op: &Operand,
    dropped: &HashSet<u32>,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
) {
    if let Some(root) = operand_root(op) {
        if dropped.contains(&root) {
            if let Some(diags) = report.as_deref_mut() {
                diags.push(use_after_move(f, span, root));
            }
        }
    }
}

fn check_place(
    p: &Place,
    dropped: &HashSet<u32>,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
) {
    if dropped.contains(&p.local.0) {
        if let Some(diags) = report.as_deref_mut() {
            diags.push(use_after_move(f, span, p.local.0));
        }
    }
}

fn check_rvalue(
    v: &Rvalue,
    dropped: &mut HashSet<u32>,
    f: &MirFn,
    span: Span,
    types: &TypeTable,
    report: &mut Option<&mut Vec<Diagnostic>>,
) {
    match v {
        Rvalue::Use(p) => check_place(p, dropped, f, span, report),
        Rvalue::Const(_)
        | Rvalue::GlobalAddr { .. }
        | Rvalue::Repeat { .. }
        | Rvalue::FnAddr { .. }
        | Rvalue::Fence { .. }
        | Rvalue::VecNew { .. }
        | Rvalue::StringNew { .. }
        | Rvalue::StrLit { .. } => {}
        Rvalue::Binary { lhs, rhs, .. }
        | Rvalue::BinaryUnchecked { lhs, rhs, .. }
        | Rvalue::OverflowFlag { lhs, rhs, .. } => {
            check_operand(lhs, dropped, f, span, report);
            check_operand(rhs, dropped, f, span, report);
        }
        Rvalue::Unary { operand, .. }
        | Rvalue::Cast { operand, .. }
        | Rvalue::Transparent { value: operand, .. }
        | Rvalue::CapFromRaw { addr: operand, .. }
        | Rvalue::StrToOwned { s: operand, .. }
        | Rvalue::Alloc { size: operand, .. }
        | Rvalue::Free { ptr: operand, .. } => check_operand(operand, dropped, f, span, report),
        Rvalue::StrTrim { s: operand, .. } => check_operand(operand, dropped, f, span, report),
        Rvalue::PtrOffset { base, index, .. }
        | Rvalue::StrEq {
            a: base, b: index, ..
        }
        | Rvalue::StrCmp {
            a: base, b: index, ..
        }
        | Rvalue::StrPred {
            a: base, b: index, ..
        }
        | Rvalue::StrFind {
            a: base, b: index, ..
        }
        | Rvalue::StrRfind {
            a: base, b: index, ..
        }
        | Rvalue::StringEq {
            a: base, b: index, ..
        } => {
            check_operand(base, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
        }
        Rvalue::AtomicLoad { ptr, .. } => check_operand(ptr, dropped, f, span, report),
        Rvalue::AtomicRmw { ptr, value, .. } => {
            check_operand(ptr, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
        }
        Rvalue::AtomicCmpxchg {
            ptr, expected, new, ..
        } => {
            check_operand(ptr, dropped, f, span, report);
            check_operand(expected, dropped, f, span, report);
            check_operand(new, dropped, f, span, report);
        }
        Rvalue::AtomicStore { ptr, value, .. } => {
            check_operand(ptr, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
        }
        Rvalue::VecPush { vec, value, .. } => {
            check_place(vec, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
            // 第 153 轮：push 的 owned 值被搬进 Vec = move（同一局部不能再 push/使用）
            if let Some(root) = owned_operand_root(value, f, types) {
                dropped.insert(root);
            }
        }
        Rvalue::VecGet { vec, index, .. } => {
            check_place(vec, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
        }
        Rvalue::VecPop { vec, .. }
        | Rvalue::VecClear { vec, .. }
        | Rvalue::VecReverse { vec, .. } => check_place(vec, dropped, f, span, report),
        // 第 258 轮：`vec_truncate` 读新长度；`vec_drain` 读起止下标（owned 元素在 helper 内析构）。
        Rvalue::VecTruncate { vec, new_len, .. } => {
            check_place(vec, dropped, f, span, report);
            check_operand(new_len, dropped, f, span, report);
        }
        Rvalue::VecDrain {
            vec, start, end, ..
        } => {
            check_place(vec, dropped, f, span, report);
            check_operand(start, dropped, f, span, report);
            check_operand(end, dropped, f, span, report);
        }
        Rvalue::VecSet {
            vec, index, value, ..
        } => {
            check_place(vec, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
            // 第 153 轮：写入的新 owned 值是 move
            if let Some(root) = owned_operand_root(value, f, types) {
                dropped.insert(root);
            }
        }
        // 第 227 轮：`vec_insert` 的 value 是 move 进 Vec；`vec_remove` 返回被移除元素（move 给调用方）。
        Rvalue::VecInsert {
            vec, index, value, ..
        } => {
            check_place(vec, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
            if let Some(root) = owned_operand_root(value, f, types) {
                dropped.insert(root);
            }
        }
        Rvalue::VecRemove { vec, index, .. } => {
            check_place(vec, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
        }
        // 第 260 轮：`vec_swap_remove` 读下标；`vec_retain` 读谓词 fn 指针（仅 Copy 元素，无 move）。
        Rvalue::VecSwapRemove { vec, index, .. } => {
            check_place(vec, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
        }
        Rvalue::VecRetain { vec, pred, .. } => {
            check_place(vec, dropped, f, span, report);
            check_operand(pred, dropped, f, span, report);
        }
        // 第 261 轮：`vec_sort` 只搬移元素（仅整数/`char`/`&str`，无 move 语义）。
        Rvalue::VecSort { vec, .. } => {
            check_place(vec, dropped, f, span, report);
        }
        // 第 263 轮：`vec_contains`/`vec_position` 只读（Vec 与查找值都只读；元素类型仅
        // 整数/`bool`/`char`/`&str`，无 move 语义）。
        Rvalue::VecContains { vec, value, .. } | Rvalue::VecPosition { vec, value, .. } => {
            check_place(vec, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
        }
        // 第 234 轮：`vec_capacity` 读 Vec；`vec_reserve`/`vec_shrink_to_fit` 原地改 Vec。
        Rvalue::VecCapacity { value, .. } => check_operand(value, dropped, f, span, report),
        Rvalue::VecReserve {
            vec, additional, ..
        }
        | Rvalue::VecTryReserve {
            vec, additional, ..
        } => {
            check_place(vec, dropped, f, span, report);
            check_operand(additional, dropped, f, span, report);
        }
        Rvalue::VecShrinkToFit { vec, .. } => {
            check_place(vec, dropped, f, span, report);
        }
        Rvalue::VecWithCapacity { n, .. } => check_operand(n, dropped, f, span, report),
        // 第 237 轮：`v[a..b]` 读 Vec + start/end；不移动 Vec。
        Rvalue::VecSlice {
            vec, start, end, ..
        } => {
            check_place(vec, dropped, f, span, report);
            check_operand(start, dropped, f, span, report);
            check_operand(end, dropped, f, span, report);
        }
        Rvalue::StringPushStr { string, s, .. } => {
            check_place(string, dropped, f, span, report);
            check_operand(s, dropped, f, span, report);
        }
        Rvalue::StringReserve {
            string, additional, ..
        }
        | Rvalue::StringTryReserve {
            string, additional, ..
        } => {
            check_place(string, dropped, f, span, report);
            check_operand(additional, dropped, f, span, report);
        }
        Rvalue::StringClear { string, .. } | Rvalue::StringShrinkToFit { string, .. } => {
            check_place(string, dropped, f, span, report)
        }
        Rvalue::StringPushChar { string, ch, .. } => {
            check_place(string, dropped, f, span, report);
            check_operand(ch, dropped, f, span, report);
        }
        Rvalue::StringTruncate {
            string, new_len, ..
        } => {
            check_place(string, dropped, f, span, report);
            check_operand(new_len, dropped, f, span, report);
        }
        Rvalue::StringPop { string, .. } => check_place(string, dropped, f, span, report),
        Rvalue::StringRemove { string, index, .. } => {
            check_place(string, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
        }
        Rvalue::StringInsert {
            string, index, ch, ..
        } => {
            check_place(string, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
            check_operand(ch, dropped, f, span, report);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            check_operand(string, dropped, f, span, report);
            check_operand(s, dropped, f, span, report);
        }
        Rvalue::VecLen { value, .. }
        | Rvalue::StringLen { value, .. }
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::VecFree { value, .. }
        | Rvalue::StringFree { value, .. } => check_operand(value, dropped, f, span, report),
        Rvalue::StrFromString { string, .. } => check_operand(string, dropped, f, span, report),
        Rvalue::CapMmioRead { cap, index, .. } => {
            check_operand(cap, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
        }
        Rvalue::CapMmioWrite {
            cap, index, value, ..
        } => {
            check_operand(cap, dropped, f, span, report);
            check_operand(index, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
        }
        Rvalue::VolatileRead { place, .. } => check_place(place, dropped, f, span, report),
        Rvalue::VolatileWrite { place, value, .. } => {
            check_place(place, dropped, f, span, report);
            check_operand(value, dropped, f, span, report);
        }
        Rvalue::Aggregate { fields, .. } => {
            for field in fields {
                check_operand(field, dropped, f, span, report);
                // 第 153 轮（GL-04a 补齐）：owned 值搬进聚合（数组/元组/结构体构造/枚举载荷）
                // = move；同一局部填两次（`[s, s]` / `H(cs, cs)`）→ 第二次报 `E-USE-AFTER-MOVE`。
                if let Some(root) = owned_operand_root(field, f, types) {
                    dropped.insert(root);
                }
            }
        }
        Rvalue::Ref { place, .. } => check_place(place, dropped, f, span, report),
        Rvalue::Call { callee, args, .. } => {
            let is_dyn = matches!(callee, Callee::Dyn { .. });
            let user_call = matches!(
                callee,
                Callee::Fn(_) | Callee::Indirect { .. } | Callee::Closure { .. }
            );
            if user_call || is_dyn {
                // 用户函数按值传参：owned 实参是 move；调用方不能再用。
                for (arg_index, arg) in args.iter().enumerate() {
                    // GL-11a 主线 R13（2026-12-19，修复 277 交主线缺口②）：`Callee::Dyn` 的
                    // 第一个实参是 lowering 从接收者胖指针里取出的 data 指针
                    // （`copy _v.ptr.*[..].data`）——它是**借用**语义，不是按值 move；
                    // 此前把它当 owned 实参会把根 `_v`（如 `Vec<&dyn Trait>`）标成 moved，
                    // 函数末 `drop(_v)` 误报 E-DOUBLE-DROP（`v[0].run(1)` 假阳性）。
                    // 其余实参（方法自己的按值参数）仍按 owned move 处理。
                    if is_dyn && arg_index == 0 {
                        check_operand(arg, dropped, f, span, report);
                        continue;
                    }
                    let Some(root) = operand_root(arg) else {
                        continue;
                    };
                    let owned = f
                        .locals
                        .get(root as usize)
                        .map(|l| types.data(l.ty).needs_drop(types))
                        .unwrap_or(false);
                    if !owned {
                        check_operand(arg, dropped, f, span, report);
                        continue;
                    }
                    if dropped.contains(&root) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(use_after_move(f, span, root));
                        }
                    } else {
                        dropped.insert(root);
                    }
                }
            } else {
                for arg in args {
                    check_operand(arg, dropped, f, span, report);
                }
            }
        }
        Rvalue::Asm { args, outputs, .. } => {
            for (_, op) in args {
                check_operand(op, dropped, f, span, report);
            }
            for (_, p) in outputs {
                check_place(p, dropped, f, span, report);
            }
        }
        Rvalue::EnumTag { place, .. } | Rvalue::EnumPayload { place, .. } => {
            check_place(place, dropped, f, span, report)
        }
        Rvalue::Format { parts, .. }
        | Rvalue::Print { parts, .. }
        | Rvalue::Kprint { parts, .. } => {
            for part in parts {
                check_part(part, dropped, f, span, report);
            }
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            check_operand(buf, dropped, f, span, report);
            for part in parts {
                check_part(part, dropped, f, span, report);
            }
        }
    }
}

fn check_part(
    part: &FormatPart,
    dropped: &HashSet<u32>,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
) {
    match part {
        FormatPart::Lit { .. } => {}
        FormatPart::Int { value, .. }
        | FormatPart::Float { value, .. }
        | FormatPart::Bool(value)
        | FormatPart::Str(value) => check_operand(value, dropped, f, span, report),
    }
}

fn local_name(f: &MirFn, id: u32) -> String {
    f.locals
        .get(id as usize)
        .map(|l| l.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| format!("#{id}"))
}

fn use_after_move(f: &MirFn, span: Span, root: u32) -> Diagnostic {
    Diagnostic::error(
        codes::USE_AFTER_MOVE,
        span,
        format!("`{}` 已 move/drop，不能再用", local_name(f, root)),
    )
    .with_help("v1：`drop(v)`/`vec_free(v)`/`string_free(v)`/按值传参后 v 不再可用")
}

fn double_drop(f: &MirFn, span: Span, root: u32) -> Diagnostic {
    Diagnostic::error(
        codes::DOUBLE_DROP,
        span,
        format!("`{}` 被重复 drop/free", local_name(f, root)),
    )
    .with_help("同一路径上只能 drop 一次")
}
