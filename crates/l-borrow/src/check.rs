//! 在 MIR 上做借用检查（GAP-02：按块数据流）。
//!
//! 规则（`docs/l3/borrow-design.md` §3–§4）：
//!
//! - `Rvalue::Ref` 在创建点登记一个**借用事实**（根 + 路径 + 是否可变 + 持有者）
//! - 每个 CFG 块维护「进入时活跃的借用事实集合」；在 join 处取**并集**，迭代到不动点
//! - `StorageDead` 杀掉根/持有者相关的借用事实
//! - 写 place 要求独占；读/移走 place 与活跃 `&mut` 冲突
//! - 经字段/解引用/下标的读仍跳过（v1 无 provenance，GAP-02 未关闭部分）
//!
//! 这是 GAP-02 的**核心**修复：不再按 `blocks` 向量顺序做单遍线性扫描。

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use l_frontend::{codes, Diagnostic};
use l_mir::{Mir, MirFn, Operand, Place, Projection, Rvalue, Statement, Terminator};
use l_types::TypeTable;

use crate::{conflicts, Borrow, BorrowKind, Segment};

pub fn check(mir: &Mir, types: &TypeTable) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for f in &mir.fns {
        check_fn(f, types, &mut diags);
    }
    diags
}

fn check_fn(f: &MirFn, types: &TypeTable, diags: &mut Vec<Diagnostic>) {
    let n = f.blocks.len();
    if n == 0 {
        return;
    }

    // 1. 给每个 `&x` / `&mut x` 创建点分配稳定 id（事实表 + 每语句的新建 id）。
    let mut facts: Vec<Borrow> = Vec::new();
    let mut stmt_new: Vec<Vec<Vec<usize>>> = f
        .blocks
        .iter()
        .map(|b| b.stmts.iter().map(|_| Vec::new()).collect())
        .collect();
    let mut killed_by: HashMap<u32, Vec<usize>> = HashMap::new();
    // 第 250 轮：`(&s) as &str` / `(&mut s) as &mut str` / `&String`→`&str` 隐式强转在 MIR 里是
    // `tmp = ref s; tmp2 = string_as_str(copy tmp); t = cast(copy tmp2)` 这种链，`tmp` 引用的
    // 借用事实按语句结束即释放（见下方 `tmp` 处理）；若不传播，`t` 存活期间仍能改/释放 `s`
    // （得到悬垂 `&str`/`&mut str`）。沿 `StrFromString`/`Cast` 的引用传递边把事实复制给下游
    // 持有者（holder），使其随真正持有视图的局部存活；`Use(copy r)`（普通引用复制）不走这里，
    // 避免改变 `let q = r` 的既有语义。
    let mut pass_edges: HashMap<u32, Vec<u32>> = HashMap::new();
    for block in &f.blocks {
        for stmt in &block.stmts {
            if let Statement::Assign { place, value } = stmt {
                let src = match value {
                    Rvalue::StrFromString {
                        string: Operand::Copy(p) | Operand::Move(p),
                        ..
                    } => Some(p.local.0),
                    // 只沿「转成引用」的 Cast（`&String as &str`）；转裸指针（`&node as *const Node`）
                    // 不传播——否则 `node.next = &node as *const Node` 会把 `&node` 事实挂到 node 上误报。
                    Rvalue::Cast {
                        operand: Operand::Copy(p) | Operand::Move(p),
                        ty,
                        ..
                    } if matches!(types.data(*ty), l_types::TyData::Ref { .. }) => Some(p.local.0),
                    _ => None,
                };
                if let Some(s) = src {
                    pass_edges.entry(s).or_default().push(place.local.0);
                }
            }
        }
    }
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            if let Statement::Assign { place, value } = stmt {
                let mut bs = Vec::new();
                collect_refs(value, &mut bs, f);
                for b in bs {
                    // 从本次创建点（holder = 赋值目标）出发，沿传递边收集所有下游持有者。
                    let mut seen = BTreeSet::new();
                    let mut queue = vec![place.local.0];
                    let mut holders = Vec::new();
                    while let Some(x) = queue.pop() {
                        if !seen.insert(x) {
                            continue;
                        }
                        holders.push(x);
                        if let Some(next) = pass_edges.get(&x) {
                            queue.extend(next.iter().copied());
                        }
                    }
                    // 可变借用同一处只能有一个事实（多个 Mut 事实会自冲突）：只挂到**最靠后的
                    // 具名持有者**——tmp 链（`(&mut s) as &mut str`）必须选具名目标，否则事实会
                    // 随 tmp 语句结束被释放；若源本身具名（`let r = &mut s; r as &mut str`）则
                    // 保留源，借用活到 r 的 StorageDead。
                    if b.kind == BorrowKind::Mut {
                        let chosen = holders
                            .iter()
                            .copied()
                            .find(|h| f.locals[*h as usize].name != "tmp")
                            .unwrap_or(place.local.0);
                        holders = vec![chosen];
                    }
                    for h in holders {
                        let mut bb = b.clone();
                        bb.holder = Some(h);
                        let id = facts.len();
                        if bb.root != u32::MAX {
                            killed_by.entry(bb.root).or_default().push(id);
                        }
                        killed_by.entry(h).or_default().push(id);
                        facts.push(bb);
                        stmt_new[bi][si].push(id);
                    }
                }
            }
        }
    }

    // 2. 块级数据流：in[b] = ∪ out[pred]；worklist 迭代到不动点。
    let mut in_state: Vec<Option<BTreeSet<usize>>> = vec![None; n];
    in_state[0] = Some(BTreeSet::new());
    let mut work: VecDeque<usize> = VecDeque::new();
    work.push_back(0);
    let mut queued = vec![false; n];
    queued[0] = true;
    // 诊断去重：同一 (code, message) 只报一次（循环会多次经过同一冲突点）。
    let mut found: BTreeMap<String, Diagnostic> = BTreeMap::new();

    while let Some(bi) = work.pop_front() {
        queued[bi] = false;
        let mut state = in_state[bi].clone().unwrap_or_default();
        let block = &f.blocks[bi];
        for (si, stmt) in block.stmts.iter().enumerate() {
            match stmt {
                Statement::StorageDead(id) => {
                    if let Some(ids) = killed_by.get(&id.0) {
                        for i in ids {
                            state.remove(i);
                        }
                    }
                }
                Statement::Assign { place, value } => {
                    record(&mut found, check_write_place(f, place, &facts, &state));
                    for d in check_reads_in_rvalue(f, types, value, &facts, &state) {
                        record(&mut found, Some(d));
                    }
                    for &id in &stmt_new[bi][si] {
                        let new = &facts[id];
                        for &aid in &state {
                            if let Some(reason) = crate::explain(&facts[aid], new) {
                                record(
                                    &mut found,
                                    Some(
                                        Diagnostic::error(codes::BORROW_CONFLICT, f.span, reason)
                                            .with_help(
                                                "v1 是词法借用（不做 NLL）：借用会持续到被借用的变量被释放",
                                            ),
                                    ),
                                );
                            }
                        }
                        state.insert(id);
                    }
                    // 编译器临时引用（`tmp`）按语句作用域处理：语句结束即释放。
                    // lowering 对临时引用也是这么承诺的；否则 `f(&mut a); a[0]` 会误报。
                    for &id in &stmt_new[bi][si] {
                        if let Some(h) = facts[id].holder {
                            if f.locals[h as usize].name == "tmp" {
                                state.remove(&id);
                            }
                        }
                    }
                }
                Statement::Asm { args, outputs, .. } => {
                    for (_, op) in args {
                        record(&mut found, check_read_operand(f, op, &facts, &state));
                    }
                    for (_, place) in outputs {
                        record(&mut found, check_write_place(f, place, &facts, &state));
                    }
                }
                Statement::Drop { place } => {
                    record(&mut found, check_drop(f, place, &facts, &state));
                }
                _ => {}
            }
        }
        match &block.terminator {
            Terminator::Return { value: Some(op) } => {
                record(&mut found, check_read_operand(f, op, &facts, &state));
            }
            Terminator::SwitchInt { discriminant, .. } => {
                record(
                    &mut found,
                    check_read_operand(f, discriminant, &facts, &state),
                );
            }
            _ => {}
        }
        for succ in successors(&block.terminator) {
            let s = succ.0 as usize;
            if s >= n {
                continue;
            }
            let changed = match &mut in_state[s] {
                None => {
                    in_state[s] = Some(state.clone());
                    true
                }
                Some(old) => {
                    let before = old.len();
                    old.extend(state.iter().copied());
                    old.len() != before
                }
            };
            if changed && !queued[s] {
                queued[s] = true;
                work.push_back(s);
            }
        }
    }

    diags.extend(found.into_values());
}

fn record(found: &mut BTreeMap<String, Diagnostic>, d: Option<Diagnostic>) {
    if let Some(d) = d {
        found
            .entry(format!("{}|{}", d.code, d.message))
            .or_insert(d);
    }
}

fn successors(term: &Terminator) -> Vec<l_mir::BlockId> {
    match term {
        Terminator::Goto { target } => vec![*target],
        Terminator::SwitchInt {
            targets, otherwise, ..
        } => {
            let mut v: Vec<l_mir::BlockId> = targets.iter().map(|(_, b)| *b).collect();
            v.push(*otherwise);
            v
        }
        Terminator::Return { .. } | Terminator::Unreachable => Vec::new(),
    }
}

/// 找「持有者 == holder 的引用事实」；有多个（重绑定）就保守放弃。
fn holder_fact(facts: &[Borrow], state: &BTreeSet<usize>, holder: u32) -> Option<usize> {
    let mut found = None;
    for &id in state {
        if facts[id].holder == Some(holder) {
            if found.is_some() {
                return None;
            }
            found = Some(id);
        }
    }
    found
}

/// 投影路径转 `Segment`。
fn seg_of(p: &Projection) -> Segment {
    match p {
        Projection::Field { name, .. } => Segment::Field(name.clone()),
        Projection::Index { .. } => Segment::Index,
        Projection::Deref { .. } => Segment::Deref,
    }
}

/// 把「经引用的读/写」映射到被借用根的路径（GAP-02 provenance-lite）。
///
/// `m.x` 在 MIR 里可能是 `m.*.x`；它应相对 `m` 持有的借用事实（root/path）来判冲突，
/// 且**不与该事实自身冲突**（访问是通过它做的）。只有单层、可唯一确定事实时才映射。
fn map_read_place(
    f: &MirFn,
    place: &Place,
    kind: BorrowKind,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<(Borrow, Option<usize>)> {
    if let Some((first, rest)) = place.projections.split_first() {
        if matches!(first, Projection::Deref { .. }) {
            let fid = holder_fact(facts, state, place.local.0)?;
            let mut path = facts[fid].path.clone();
            path.extend(rest.iter().map(seg_of));
            return Some((
                Borrow::new(
                    facts[fid].root,
                    path,
                    kind,
                    0,
                    local_name(f, facts[fid].root),
                ),
                Some(fid),
            ));
        }
    }
    Some((make_probe(place, kind, f), None))
}

fn make_probe(place: &Place, kind: BorrowKind, f: &MirFn) -> Borrow {
    Borrow::new(
        place.local.0,
        path_of(place),
        kind,
        0,
        local_name(f, place.local.0),
    )
}

fn conflict_with_excluding<'a>(
    facts: &'a [Borrow],
    state: &BTreeSet<usize>,
    probe: &Borrow,
    exclude: Option<usize>,
) -> Option<&'a Borrow> {
    state.iter().find_map(|&id| {
        if Some(id) == exclude {
            return None;
        }
        conflicts(&facts[id], probe).then_some(&facts[id])
    })
}

fn check_write_place(
    f: &MirFn,
    place: &Place,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    let kind = write_kind(place)?;
    let (probe, exclude) = map_read_place(f, place, kind, facts, state)?;
    // 经引用写：既要对照 referent 上的事实，也要对照「该引用本身」上的 reborrow 事实。
    let existing = conflict_with_excluding(facts, state, &probe, exclude).or_else(|| {
        let orig = make_probe(place, kind, f);
        conflict_with_excluding(facts, state, &orig, exclude)
    })?;
    Some(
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
    )
}

fn check_drop(
    f: &MirFn,
    place: &Place,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    let probe = make_probe(place, BorrowKind::Mut, f);
    let existing = conflict_with_excluding(facts, state, &probe, None)?;
    Some(
        Diagnostic::error(
            codes::BORROW_CONFLICT,
            f.span,
            format!(
                "无法析构 `{}`：它正被 `{}` 借用",
                render_place(place, f),
                existing.render()
            ),
        )
        .with_help("借用结束（被借用变量 StorageDead／离开 `{ }` 作用域）后才能析构"),
    )
}

fn read_kind(op: &Operand) -> Option<BorrowKind> {
    match op {
        Operand::Copy(_) => Some(BorrowKind::Shared),
        Operand::Move(_) => Some(BorrowKind::Mut),
        Operand::Constant(_) => None,
    }
}

fn check_read_operand(
    f: &MirFn,
    op: &Operand,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    let kind = read_kind(op)?;
    let place = match op {
        Operand::Copy(p) | Operand::Move(p) => p,
        Operand::Constant(_) => return None,
    };
    check_place_read(f, place, kind, facts, state)
}

fn check_place_read(
    f: &MirFn,
    place: &Place,
    kind: BorrowKind,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    if place.local.0 == u32::MAX {
        return None;
    }
    // 经引用的读（`m.x`）：映射到被借用根，且不与「做这次读的借用事实」冲突。
    // 直接 place / 字段 / 下标读正常按路径判冲突。
    let (probe, exclude) = map_read_place(f, place, kind, facts, state)?;
    let existing = conflict_with_excluding(facts, state, &probe, exclude).or_else(|| {
        let orig = make_probe(place, kind, f);
        conflict_with_excluding(facts, state, &orig, exclude)
    })?;
    let verb = if kind == BorrowKind::Shared {
        "读取"
    } else {
        "移动"
    };
    Some(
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
    )
}

fn check_reads_in_rvalue(
    f: &MirFn,
    types: &TypeTable,
    rv: &Rvalue,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if let Rvalue::Asm { args, outputs, .. } = rv {
        for (_, op) in args {
            if let Some(d) = check_read_operand(f, op, facts, state) {
                out.push(d);
            }
        }
        for (_, place) in outputs {
            if let Some(d) = check_write_place(f, place, facts, state) {
                out.push(d);
            }
        }
        return out;
    }
    // 读枚举 tag/payload 也是读 place（`match e` 等）；否则 `&mut e` 期间 match 会漏报。
    if let Rvalue::EnumTag { place, .. } | Rvalue::EnumPayload { place, .. } = rv {
        if let Some(d) = check_place_read(f, place, BorrowKind::Shared, facts, state) {
            out.push(d);
        }
        return out;
    }
    // 第 237 轮：`v[a..b]` 读 Vec（共享借用：与活跃可变借用冲突）；start/end 也是读。
    // 第 251 轮：`&mut base[a..b]`（`mutable=true`）是**独占借用**：按写 base 检查（与活跃共享/可变
    // 借用都冲突）；`&mut a[1..3]` 后 `a[0]`/`vec_push(a)`/读 `a` 都报 `E-BORROW-CONFLICT`。
    if let Rvalue::VecSlice {
        vec,
        start,
        end,
        mutable,
        ..
    } = rv
    {
        let d = if *mutable {
            check_write_place(f, vec, facts, state)
        } else {
            check_place_read(f, vec, BorrowKind::Shared, facts, state)
        };
        if let Some(d) = d {
            out.push(d);
        }
        for op in [start, end] {
            if let Some(d) = check_read_operand(f, op, facts, state) {
                out.push(d);
            }
        }
        return out;
    }
    // 第 237 轮：place 语义的 Vec 内建也要查对 Vec 地点的读写——否则 `let s = &v; vec_push(v, 2)`、
    // `let s = v[0..1]; vec_push(v, 2)` 漏报（切片视图可能悬垂/迭代越界）。
    match rv {
        Rvalue::VecPush { vec, value, .. } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecPop { vec, .. }
        | Rvalue::VecClear { vec, .. }
        | Rvalue::VecShrinkToFit { vec, .. }
        | Rvalue::VecReverse { vec, .. } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 258 轮：`vec_truncate` 写 Vec + 读新长度；`vec_drain` 写 Vec + 读起止下标
        // （owned 元素析构在 helper 里；借用侧按写 Vec 处理）。
        Rvalue::VecTruncate { vec, new_len, .. } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, new_len, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecDrain {
            vec, start, end, ..
        } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            for op in [start, end] {
                if let Some(d) = check_read_operand(f, op, facts, state) {
                    out.push(d);
                }
            }
            return out;
        }
        Rvalue::VecSet {
            vec, index, value, ..
        }
        | Rvalue::VecInsert {
            vec, index, value, ..
        } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            for op in [index, value] {
                if let Some(d) = check_read_operand(f, op, facts, state) {
                    out.push(d);
                }
            }
            return out;
        }
        Rvalue::VecRemove { vec, index, .. } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 260 轮：`vec_swap_remove` 写 Vec + 读下标；`vec_retain` 写 Vec + 读谓词 fn 指针
        // （回调只拿元素值，不捕获 Vec；写冲突照常按写 Vec 处理）。
        Rvalue::VecSwapRemove { vec, index, .. } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecRetain { vec, pred, .. } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, pred, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 261 轮：`vec_sort` 原地写 Vec（无其它操作数；`&str` 元素比较只读内容）。
        Rvalue::VecSort { vec, .. } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 263 轮：`vec_contains`/`vec_position` 只读 Vec 地点 + 读查找值（无写冲突）。
        Rvalue::VecContains { vec, value, .. } | Rvalue::VecPosition { vec, value, .. } => {
            if let Some(d) = check_place_read(f, vec, BorrowKind::Shared, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 250 轮：`string_push_str(s, ..)` 写 String 地点——补上写冲突检查（此前 `string: Place`
        // 完全没进借用检查：`let t = s[1..4]; string_push_str(s, "!")` 会漏报，而 String 切片
        // 正借用着它的缓冲区；`let r = &s; string_push_str(s, "x")` 同样应冲突）。
        Rvalue::StringPushStr { string, s, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, s, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 252 轮：`string_reserve` / `string_try_reserve` 写 String 地点 + 读附加容量；
        // `string_clear` 只写 String 地点（置 len=0）。
        Rvalue::StringReserve {
            string, additional, ..
        }
        | Rvalue::StringTryReserve {
            string, additional, ..
        } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, additional, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringClear { string, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 253 轮：`string_push_char` 写 String 地点 + 读字符；`string_truncate` 写 + 读新长度；
        // `string_shrink_to_fit` 只写 String 地点。
        Rvalue::StringPushChar { string, ch, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, ch, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringTruncate {
            string, new_len, ..
        } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, new_len, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringShrinkToFit { string, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 257 轮：`string_pop` / `string_remove` / `string_insert` 写 String 地点；
        // remove 读字节下标；insert 读下标与字符。
        Rvalue::StringPop { string, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringRemove { string, index, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringInsert {
            string, index, ch, ..
        } => {
            if let Some(d) = check_write_place(f, string, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, ch, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecReserve {
            vec, additional, ..
        }
        | Rvalue::VecTryReserve {
            vec, additional, ..
        } => {
            if let Some(d) = check_write_place(f, vec, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, additional, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecGet { vec, index, .. } => {
            if let Some(d) = check_place_read(f, vec, BorrowKind::Shared, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        // `vec_free(v)` 释放整个缓冲：等于移走 Vec（对活跃共享借用也要拒绝）。
        Rvalue::VecFree { value, .. } => {
            if let Operand::Copy(p) | Operand::Move(p) = value {
                if let Some(d) = check_write_place(f, p, facts, state) {
                    out.push(d);
                }
            }
            return out;
        }
        _ => {}
    }
    // `Rvalue::Use(place)`：读 place；拥有堆内存的类型在这里是 move（要求独占）。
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
        if let Some(d) = check_place_read(f, place, kind, facts, state) {
            out.push(d);
        }
        return out;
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
        if let Some(d) = check_read_operand(f, op, facts, state) {
            out.push(d);
        }
    }
    out
}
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
        | Rvalue::VecReverse { .. }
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
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::StringFree { value, .. }
        | Rvalue::VecLen { value, .. }
        | Rvalue::VecFree { value, .. } => out.push(value),
        Rvalue::StrFromString { string, .. } => out.push(string),
        Rvalue::StringPushStr { s, .. } => out.push(s),
        Rvalue::StringReserve { additional, .. } | Rvalue::StringTryReserve { additional, .. } => {
            out.push(additional)
        }
        Rvalue::StringPushChar { ch, .. } => out.push(ch),
        Rvalue::StringTruncate { new_len, .. } => out.push(new_len),
        Rvalue::StringRemove { index, .. } => out.push(index),
        Rvalue::StringInsert { index, ch, .. } => {
            out.push(index);
            out.push(ch);
        }
        Rvalue::StringClear { .. }
        | Rvalue::StringShrinkToFit { .. }
        | Rvalue::StringPop { .. } => {}
        Rvalue::StrEq { a, b, .. }
        | Rvalue::StrCmp { a, b, .. }
        | Rvalue::StrPred { a, b, .. }
        | Rvalue::StrFind { a, b, .. }
        | Rvalue::StrRfind { a, b, .. }
        | Rvalue::StringEq { a, b, .. } => {
            out.push(a);
            out.push(b);
        }
        Rvalue::StrTrim { s, .. } => out.push(s),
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
        Rvalue::VecInsert { index, value, .. } => {
            out.push(index);
            out.push(value);
        }
        Rvalue::VecRemove { index, .. } => out.push(index),
        Rvalue::VecTruncate { new_len, .. } => out.push(new_len),
        Rvalue::VecDrain { start, end, .. } => {
            out.push(start);
            out.push(end);
        }
        Rvalue::VecSwapRemove { index, .. } => out.push(index),
        Rvalue::VecRetain { pred, .. } => out.push(pred),
        Rvalue::VecContains { value, .. } | Rvalue::VecPosition { value, .. } => out.push(value),
        Rvalue::VecCapacity { value, .. } => out.push(value),
        Rvalue::VecReserve { additional, .. } | Rvalue::VecTryReserve { additional, .. } => {
            out.push(additional)
        }
        Rvalue::VecShrinkToFit { .. } => {}
        // 第 261 轮：`vec_sort` 原地写 Vec，没有额外只读操作数。
        Rvalue::VecSort { .. } => {}
        Rvalue::VecWithCapacity { n, .. } => out.push(n),
        Rvalue::VecSlice { start, end, .. } => {
            out.push(start);
            out.push(end);
        }
        Rvalue::Alloc { size, .. } => out.push(size),
        Rvalue::Free { ptr, .. } => out.push(ptr),
    }
}

/// 写一个 place：有活跃借用就报 `E-BORROW-CONFLICT`。
fn write_kind(place: &Place) -> Option<BorrowKind> {
    // 所有 Assign 的左边都是"写"，需要独占
    if place.local.0 == u32::MAX {
        return None;
    }
    Some(BorrowKind::Mut)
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
        Rvalue::StringLen { value, .. }
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::StringFree { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::StrFromString { string, .. } => collect_operand_refs(string, out, f),
        Rvalue::StringPushStr { s, .. } => collect_operand_refs(s, out, f),
        Rvalue::StringReserve { additional, .. } | Rvalue::StringTryReserve { additional, .. } => {
            collect_operand_refs(additional, out, f)
        }
        Rvalue::StringPushChar { ch, .. } => collect_operand_refs(ch, out, f),
        Rvalue::StringTruncate { new_len, .. } => collect_operand_refs(new_len, out, f),
        Rvalue::StringRemove { index, .. } => collect_operand_refs(index, out, f),
        Rvalue::StringInsert { index, ch, .. } => {
            collect_operand_refs(index, out, f);
            collect_operand_refs(ch, out, f);
        }
        Rvalue::StringClear { .. }
        | Rvalue::StringShrinkToFit { .. }
        | Rvalue::StringPop { .. } => {}
        Rvalue::StrEq { a, b, .. }
        | Rvalue::StrCmp { a, b, .. }
        | Rvalue::StrPred { a, b, .. }
        | Rvalue::StrFind { a, b, .. }
        | Rvalue::StrRfind { a, b, .. }
        | Rvalue::StringEq { a, b, .. } => {
            collect_operand_refs(a, out, f);
            collect_operand_refs(b, out, f);
        }
        Rvalue::StrTrim { s, .. } => collect_operand_refs(s, out, f),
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
        Rvalue::VecInsert { index, value, .. } => {
            collect_operand_refs(index, out, f);
            collect_operand_refs(value, out, f);
        }
        Rvalue::VecRemove { index, .. } => collect_operand_refs(index, out, f),
        Rvalue::VecTruncate { new_len, .. } => collect_operand_refs(new_len, out, f),
        Rvalue::VecDrain { start, end, .. } => {
            collect_operand_refs(start, out, f);
            collect_operand_refs(end, out, f);
        }
        Rvalue::VecSwapRemove { index, .. } => collect_operand_refs(index, out, f),
        Rvalue::VecRetain { pred, .. } => collect_operand_refs(pred, out, f),
        Rvalue::VecContains { value, .. } | Rvalue::VecPosition { value, .. } => {
            collect_operand_refs(value, out, f)
        }
        Rvalue::VecCapacity { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::VecReserve { additional, .. } | Rvalue::VecTryReserve { additional, .. } => {
            collect_operand_refs(additional, out, f)
        }
        Rvalue::VecShrinkToFit { .. } => {}
        Rvalue::VecWithCapacity { n, .. } => collect_operand_refs(n, out, f),
        // 第 237 轮：`v[a..b]` 登记一个**共享借用事实**（holder = 目标局部；活到被借用者/持有者
        // StorageDead）；这样 `let s = v[1..3]; vec_push(v, 9)` / `s[0] = 1` 会按借用冲突拒绝。
        Rvalue::VecSlice {
            vec,
            start,
            end,
            mutable,
            ..
        } => {
            out.push(Borrow::new(
                vec.local.0,
                path_of(vec),
                if *mutable {
                    BorrowKind::Mut
                } else {
                    BorrowKind::Shared
                },
                scope,
                local_name(f, vec.local.0),
            ));
            collect_operand_refs(start, out, f);
            collect_operand_refs(end, out, f);
        }
        Rvalue::VecClear { .. } | Rvalue::VecReverse { .. } | Rvalue::VecSort { .. } => {}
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
