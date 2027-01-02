//! GL-04a：显式 `drop(v)` / `vec_free` / `string_free` 之后的 move 检查。
//!
//! 边界（v1，如实记录）：
//! - 只跟踪局部根，不跟踪字段/投影；`drop(p.s)` 标记 `p`。
//! - `let y = x` 和用户函数按值传参都是 move。
//! - 跨 CFG 用并集（任一前驱 drop 过就拒绝），保守。
//! - 错误码：`E-USE-AFTER-MOVE`、`E-DOUBLE-DROP`。

use std::collections::{HashMap, HashSet, VecDeque};

use l_frontend::{codes, Diagnostic, Span};
use l_mir::{
    Callee, FormatPart, Mir, MirFn, Operand, Place, Projection, Rvalue, Statement, Terminator,
};
use l_types::{TyId, TypeTable};

/// GL-11a 主线 R14（2026-12-19，GAP-03/GL-04a 字段级 move）：
/// 已 move/drop 的位置键 = (局部根, 路径)；空路径表示整根。
/// `Field` 与**常量数组下标**（R12：`#i` 段）可精确跟踪；动态下标/`Deref` 等退化为根（保守）。
type MoveKey = (u32, Vec<String>);
type Moved = HashSet<MoveKey>;

fn place_key(p: &Place, f: &MirFn, types: &TypeTable) -> MoveKey {
    let mut fields = Vec::new();
    // R18：跟踪当前类型——Box 自有堆解引用用 `*` 段精确跟踪（`b.s` → `["*", "s"]`）；
    // `&`/`&mut`/裸指针解引用仍退化根（R4 拒绝从引用移出 owned）。
    let mut cur = f.locals.get(p.local.0 as usize).map(|l| l.ty);
    for proj in &p.projections {
        match proj {
            Projection::Field { name, ty, .. } => {
                fields.push(name.clone());
                cur = Some(*ty);
            }
            Projection::Index {
                const_index: Some(i),
                elem,
                ..
            } => {
                fields.push(format!("#{i}"));
                cur = Some(*elem);
            }
            // B2-R16/R17：动态下标 `a[i]` / `p.a[i]` → 通配 `#*`（保守：该数组任一元素可能被移走；前缀字段保留）。
            Projection::Index {
                const_index: None,
                elem,
                ..
            } => {
                fields.push("#*".to_string());
                cur = Some(*elem);
            }
            Projection::Deref { ty } => {
                let box_owned = cur
                    .map(|t| matches!(types.data(t), l_types::TyData::Box(_)))
                    .unwrap_or(false);
                if box_owned {
                    fields.push("*".to_string());
                    cur = Some(*ty);
                } else {
                    return (p.local.0, Vec::new());
                }
            }
        }
    }
    (p.local.0, fields)
}

/// B2-R16：段匹配——`#*` 通配任何 `#i` 元素段（动态下标 move 的保守静态键）；其余精确相等。
fn seg_eq(a: &str, b: &str) -> bool {
    a == b || (a == "#*" && b.starts_with('#')) || (b == "#*" && a.starts_with('#'))
}

/// 两条路径是否相交：逐段匹配到较短者结束（互为前缀；整根 move 覆盖所有字段；部分 move 只覆盖该子树）；
/// `#*` 段与任意 `#i` 相交（B2-R16：动态下标元素 move 记 `["#*"]` → 该数组任何元素使用/整根 move 都相交）。
fn paths_overlap(a: &[String], b: &[String]) -> bool {
    for i in 0..a.len().min(b.len()) {
        if !seg_eq(&a[i], &b[i]) {
            return false;
        }
    }
    true
}

/// GAP-03 新批 R4：这个地点是否经过**借用**的 `Deref` 投影（`*r`、`h.s` 经 `&H`/`&mut H` 自动解引用、
/// `match *e`、`r.s` 字段、`*p` 裸指针）——即“值在别处（引用/裸指针）之后”，本地点不拥有它。
/// R18：**Box 自有堆解引用不算**（Box 拥有堆上 T；`b.s` 可移出/析构；整 `*b` 非 Copy 值移出仍由 lower 拒绝）。
fn derefs_borrowed_place(p: &Place, f: &MirFn, types: &TypeTable) -> bool {
    // R18：Box 自有堆解引用不算「借用」——`b.s` 可移出/析构；`&`/`&mut`/裸指针（或经它们再解引用）仍算。
    let mut cur = f.locals.get(p.local.0 as usize).map(|l| l.ty);
    for proj in &p.projections {
        match proj {
            Projection::Deref { ty } => {
                let box_owned = cur
                    .map(|t| matches!(types.data(t), l_types::TyData::Box(_)))
                    .unwrap_or(false);
                if !box_owned {
                    return true;
                }
                cur = Some(*ty);
            }
            Projection::Field { ty, .. } => cur = Some(*ty),
            Projection::Index { elem, .. } => cur = Some(*elem),
        }
    }
    false
}

fn is_moved(p: &Place, dropped: &Moved, f: &MirFn, types: &TypeTable) -> bool {
    let (root, path) = place_key(p, f, types);
    dropped
        .iter()
        .any(|(r, dp)| *r == root && paths_overlap(dp, &path))
}

/// 读/用/移走一个地点：与已 move 路径相交即报 `E-USE-AFTER-MOVE`。
fn check_moved(
    p: &Place,
    dropped: &Moved,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
    types: &TypeTable,
) {
    if is_moved(p, dropped, f, types) {
        if let Some(diags) = report.as_deref_mut() {
            diags.push(use_after_move(f, span, p.local.0));
        }
    }
}

/// 标记地点被 move（已相交则保持原状态；整根 move 时清掉子路径）。
fn mark_place_moved(p: &Place, dropped: &mut Moved, f: &MirFn, types: &TypeTable) {
    let (root, path) = place_key(p, f, types);
    if dropped
        .iter()
        .any(|(r, dp)| *r == root && paths_overlap(dp, &path))
    {
        return;
    }
    if path.is_empty() {
        dropped.retain(|(r, _)| *r != root);
    }
    dropped.insert((root, path));
}

/// 字段重新初始化（`p.s = new`）：清掉目标子树（含自身）的 moved 状态。
/// B2-R16：动态下标目标 `a[i]`（`#*`）不清通配/元素 moved——无法静态确定覆盖哪个元素，保留保守 may-moved
/// （运行时由元素 flag 守卫/置位保证不双 free；之后对该数组的元素读/整根 move 仍 `E-USE-AFTER-MOVE`）。
fn unmark_place(p: &Place, dropped: &mut Moved, f: &MirFn, types: &TypeTable) {
    let (root, path) = place_key(p, f, types);
    if path.iter().any(|s| s == "#*") {
        return;
    }
    dropped.retain(|(r, dp)| !(*r == root && dp.starts_with(&path)));
}

fn operand_place(op: &Operand) -> Option<&Place> {
    match op {
        Operand::Copy(p) | Operand::Move(p) => Some(p),
        Operand::Constant(_) => None,
    }
}

/// 操作数指向的**地点值**是否 owned（按字段类型判断，而非根类型）。
fn owned_operand_place<'a>(op: &'a Operand, f: &MirFn, types: &TypeTable) -> Option<&'a Place> {
    let p = operand_place(op)?;
    let owned = place_value_ty(p, f)
        .map(|t| types.data(t).needs_drop(types))
        .unwrap_or(false);
    if owned {
        Some(p)
    } else {
        None
    }
}

pub fn check_moves(mir: &Mir, types: &TypeTable) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for f in &mir.fns {
        check_fn(f, types, &mut diags);
    }
    diags
}

/// B3-R16（GAP-25）：CFG **无环**（DAG）→ 返回拓扑序（Kahn；全部块都在序里才算 DAG）；有环 → `None`。
/// 边表用扁平 CSR（`succ_count`/`succ_off`/`succ_flat`）避免每块 `Vec` 分配；重复边按次数计。
fn dag_order(f: &MirFn) -> Option<Vec<usize>> {
    let n = f.blocks.len();
    if n == 0 {
        return Some(Vec::new());
    }
    let mut succ_count = vec![0usize; n];
    let mut indeg = vec![0usize; n];
    for (bi, b) in f.blocks.iter().enumerate() {
        match &b.terminator {
            Terminator::Goto { target } => {
                let ti = target.0 as usize;
                if ti < n {
                    succ_count[bi] += 1;
                    indeg[ti] += 1;
                }
            }
            Terminator::SwitchInt {
                targets, otherwise, ..
            } => {
                for (_, t) in targets {
                    let ti = t.0 as usize;
                    if ti < n {
                        succ_count[bi] += 1;
                        indeg[ti] += 1;
                    }
                }
                let ti = otherwise.0 as usize;
                if ti < n {
                    succ_count[bi] += 1;
                    indeg[ti] += 1;
                }
            }
            Terminator::Return { .. } | Terminator::Unreachable => {}
        }
    }
    let mut succ_off = vec![0usize; n + 1];
    for i in 0..n {
        succ_off[i + 1] = succ_off[i] + succ_count[i];
    }
    let mut succ_flat = vec![0usize; succ_off[n]];
    let mut cursor = succ_off.clone();
    for (bi, b) in f.blocks.iter().enumerate() {
        match &b.terminator {
            Terminator::Goto { target } => {
                let ti = target.0 as usize;
                if ti < n {
                    succ_flat[cursor[bi]] = ti;
                    cursor[bi] += 1;
                }
            }
            Terminator::SwitchInt {
                targets, otherwise, ..
            } => {
                for (_, t) in targets {
                    let ti = t.0 as usize;
                    if ti < n {
                        succ_flat[cursor[bi]] = ti;
                        cursor[bi] += 1;
                    }
                }
                let ti = otherwise.0 as usize;
                if ti < n {
                    succ_flat[cursor[bi]] = ti;
                    cursor[bi] += 1;
                }
            }
            Terminator::Return { .. } | Terminator::Unreachable => {}
        }
    }
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut ready: Vec<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut head = 0usize;
    while head < ready.len() {
        let u = ready[head];
        head += 1;
        order.push(u);
        for &v in &succ_flat[succ_off[u]..succ_off[u + 1]] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                ready.push(v);
            }
        }
    }
    if order.len() == n {
        Some(order)
    } else {
        None
    }
}

/// B5-R8（GAP-25）：**move 检查平凡快路径**——类型只含平凡标量/纯数据聚合（`needs_drop` 为假且不含
/// `Ref`/`Ptr`/`Box`/`Slice`/`Str`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio`/`UserPtr`/`UserSlice`/
/// `TraitObject`/`Closure`/`DynFnObject`/`Format`）时，`MOVE_OUT_OF_REF`/`USE_AFTER_MOVE`/`DOUBLE_DROP`
/// 三类诊断都不可能发生（均需 owned 值或引用/解引用/析构）；结构体/枚举载荷/数组/元组递归判定；
/// 深度上限 32（保守 false）。`Fn` 指针本身不产生解引用（其参数/返回类型不进局部表时由调用处局部约束）。
pub(crate) fn is_trivial_ty(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 32 || types.data(ty).needs_drop(types) {
        return false;
    }
    match types.data(ty) {
        l_types::TyData::Int { .. }
        | l_types::TyData::Float { .. }
        | l_types::TyData::Bool
        | l_types::TyData::Char
        | l_types::TyData::Unit
        | l_types::TyData::Never
        | l_types::TyData::Fn { .. } => true,
        l_types::TyData::Array { elem, .. } => is_trivial_ty(types, *elem, depth + 1),
        l_types::TyData::Tuple(items) => items.iter().all(|t| is_trivial_ty(types, *t, depth + 1)),
        l_types::TyData::Struct(id) => types
            .struct_def(*id)
            .map(|d| {
                d.fields
                    .iter()
                    .all(|f| is_trivial_ty(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        l_types::TyData::Enum(id) => types
            .enum_def(*id)
            .map(|d| {
                d.variants
                    .iter()
                    .all(|v| v.fields.iter().all(|t| is_trivial_ty(types, *t, depth + 1)))
            })
            .unwrap_or(false),
        _ => false,
    }
}

fn check_fn(f: &MirFn, types: &TypeTable, diags: &mut Vec<Diagnostic>) {
    if f.blocks.is_empty() {
        return;
    }
    // B5-R8（GAP-25）：平凡函数快路径——全部局部/参数/返回类型都平凡 ⇒ 跳过数据流（readall 40k 全 i64）；
    // 有 owned/引用/指针/容器/闭包/能力等任一项即走下方完整检查（语义/MIR 均不变）。
    if f.locals.iter().all(|l| is_trivial_ty(types, l.ty, 0))
        && f.params.iter().all(|p| {
            f.locals
                .get(p.0 as usize)
                .is_some_and(|l| is_trivial_ty(types, l.ty, 0))
        })
        && is_trivial_ty(types, f.ret, 0)
    {
        return;
    }
    let mut entry: Vec<Option<Moved>> = vec![None; f.blocks.len()];
    entry[0] = Some(HashSet::new());
    let mut queue = VecDeque::from([0usize]);

    // B2-R4（混合路径）：drop 标志守卫块的入口状态修正。
    // 标志局部名 `<init-flag:#根:名>` / `<drop-flag:#根:名>` → (flag 局部, 根局部)。
    // `SwitchInt` 以 flag 为判别：非 0 / otherwise 目标 = **flag=true 分支**——运行期此时根值必存在
    // （整根 move/drop 都会清 flag），故该块入口把根从 moved 集合里清掉（静态并集是 may-moved，会误报 E-DOUBLE-DROP）。
    // 仅清**根**项；字段级 static moved 保留（R19 字段级守卫的 forced 析构本来就跳过静态已 move 字段）。
    let mut flag_roots: HashMap<u32, u32> = HashMap::new();
    for (fi, l) in f.locals.iter().enumerate() {
        for pre in ["<init-flag:#", "<drop-flag:#"] {
            if let Some(rest) = l.name.strip_prefix(pre) {
                if let Some(colon) = rest.find(':') {
                    if let Ok(root) = rest[..colon].parse::<u32>() {
                        flag_roots.insert(fi as u32, root);
                    }
                }
            }
        }
    }
    // B2-R9（字段级混合路径）：`<fflag:#根:名.路径>` → (flag 局部, 根局部, 字段路径)。
    // flag=true 分支入口：该字段子树**存在**（条件 move 会清 flag，静态并集是 may-moved）→ 清掉
    // 「路径本身或其后代」的 moved 项，避免守卫 `drop(p.s)` 被误报 E-DOUBLE-DROP / 误报 use-after-move。
    let mut field_flags: HashMap<u32, (u32, Vec<String>)> = HashMap::new();
    for (fi, l) in f.locals.iter().enumerate() {
        if let Some(rest) = l.name.strip_prefix("<fflag:#") {
            let rest = rest.strip_suffix('>').unwrap_or(rest);
            if let Some(colon) = rest.find(':') {
                if let Ok(root) = rest[..colon].parse::<u32>() {
                    let tail = &rest[colon + 1..];
                    if let Some(dot) = tail.find('.') {
                        let path: Vec<String> =
                            tail[dot + 1..].split('.').map(|s| s.to_string()).collect();
                        if !path.is_empty() {
                            field_flags.insert(fi as u32, (root, path));
                        }
                    }
                }
            }
        }
    }
    let mut flag_true: Vec<Vec<FlagGuard>> = vec![Vec::new(); f.blocks.len()];
    for blk in &f.blocks {
        let Terminator::SwitchInt {
            discriminant,
            targets,
            otherwise,
        } = &blk.terminator
        else {
            continue;
        };
        let (Operand::Copy(p) | Operand::Move(p)) = discriminant else {
            continue;
        };
        if !p.projections.is_empty() {
            continue;
        }
        let guard = if let Some(&root) = flag_roots.get(&p.local.0) {
            Some(FlagGuard::Root(root))
        } else {
            field_flags
                .get(&p.local.0)
                .map(|(root, path)| FlagGuard::Field(*root, path.clone()))
        };
        let Some(guard) = guard else {
            continue;
        };
        for &(v, tgt) in targets {
            if v != 0 {
                if let Some(slot) = flag_true.get_mut(tgt.0 as usize) {
                    slot.push(guard.clone());
                }
            }
        }
        if let Some(slot) = flag_true.get_mut(otherwise.0 as usize) {
            slot.push(guard);
        }
    }

    // B3-R16（GAP-25）：**无环 CFG 单遍（拓扑序）**——不动点与报告重放合并，每块只 `transfer` 一次
    // （readall 40k 是纯链式 DAG：旧两遍 = 80k 次 transfer；单遍 40k 次，moves 段 ≈减半）。
    // 无环时 may-moved 最小不动点在拓扑序上一遍即得（入口 = 前驱 out 的并集；无回边无需重算）；
    // 诊断按块号收集后统一按 0..n 追加（与旧「报告重放 0..n」的诊断顺序相同）。有环 → 走下面旧两遍。
    if let Some(order) = dag_order(f) {
        let mut entry: Vec<Option<Moved>> = vec![None; f.blocks.len()];
        entry[0] = Some(HashSet::new());
        let mut per_block: Vec<(usize, Vec<Diagnostic>)> = Vec::new();
        for bi in order {
            let Some(state) = entry[bi].clone() else {
                continue;
            };
            let mut blk_diags: Vec<Diagnostic> = Vec::new();
            let out = transfer(f, bi, &state, types, Some(&mut blk_diags));
            if !blk_diags.is_empty() {
                per_block.push((bi, blk_diags));
            }
            for succ in successors(&f.blocks[bi].terminator) {
                let mut out_s = out.clone();
                if let Some(guards) = flag_true.get(succ) {
                    apply_flag_guards(&mut out_s, guards);
                }
                let slot = entry
                    .get_mut(succ)
                    .unwrap_or_else(|| panic!("MIR successor block {succ} 越界"));
                match slot {
                    None => *slot = Some(out_s),
                    Some(old) => {
                        old.extend(out_s.iter().cloned());
                        if let Some(guards) = flag_true.get(succ) {
                            apply_flag_guards(old, guards);
                        }
                    }
                }
            }
        }
        per_block.sort_by_key(|(bi, _)| *bi);
        for (_, ds) in per_block {
            diags.extend(ds);
        }
        return;
    }

    while let Some(bi) = queue.pop_front() {
        let Some(state) = entry[bi].clone() else {
            continue;
        };
        let out = transfer(f, bi, &state, types, None);
        for succ in successors(&f.blocks[bi].terminator) {
            let mut out_s = out.clone();
            if let Some(guards) = flag_true.get(succ) {
                apply_flag_guards(&mut out_s, guards);
            }
            let slot = entry
                .get_mut(succ)
                .unwrap_or_else(|| panic!("MIR successor block {succ} 越界"));
            let changed = match slot {
                None => {
                    *slot = Some(out_s);
                    true
                }
                Some(old) => {
                    let before = old.len();
                    old.extend(out_s.iter().cloned());
                    if let Some(guards) = flag_true.get(succ) {
                        apply_flag_guards(old, guards);
                    }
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

/// B2-R9：drop 标志守卫分支入口的状态修正（整根 `<init-flag>`/`<drop-flag>` 或字段 `<fflag>`）。
#[derive(Clone)]
enum FlagGuard {
    Root(u32),
    Field(u32, Vec<String>),
}

fn apply_flag_guards(state: &mut Moved, guards: &[FlagGuard]) {
    for g in guards {
        match g {
            FlagGuard::Root(r) => state.retain(|(rr, _)| rr != r),
            // flag=true：该字段子树存在 → 清掉路径本身及后代的 may-moved 项（祖先/兄弟不动）。
            FlagGuard::Field(r, path) => state.retain(|(rr, p)| {
                !(rr == r && (p.as_slice() == path.as_slice() || p.starts_with(path.as_slice())))
            }),
        }
    }
}

/// 返回块出口的 dropped 集合。`report=None` 时不产诊断（不动点阶段）。
fn transfer(
    f: &MirFn,
    bi: usize,
    entry: &Moved,
    types: &TypeTable,
    mut report: Option<&mut Vec<Diagnostic>>,
) -> Moved {
    let mut dropped = entry.clone();
    for (si, stmt) in f.blocks[bi].stmts.iter().enumerate() {
        let span = f.span_at(bi, si).unwrap_or(f.span);
        match stmt {
            Statement::StorageLive(id) | Statement::StorageDead(id) => {
                dropped.retain(|(r, _)| *r != id.0);
            }
            Statement::Panic => {}
            Statement::Asm { args, outputs, .. } => {
                for (_, op) in args {
                    check_operand(op, &dropped, f, span, &mut report, types);
                }
                for (_, place) in outputs {
                    check_place(place, &dropped, f, span, &mut report, types);
                }
            }
            Statement::Drop { place } => {
                let root = place.local.0;
                let (r, path) = place_key(place, f, types);
                // 祖先（含整根本身）已 move/drop → 重复 drop。
                // B2-R16：动态下标 Drop（`a[i]`，#*）与通配 moved `#*` 等长不算祖先——guard `if i==k { flag[k]
                // → drop a[i] }` 只在实际元素未被 move（flag=true）时执行；通配只表示「某元素可能已移走」。
                let is_dyn_drop = path.iter().any(|s| s == "#*");
                let ancestor = dropped.iter().any(|(rr, dp)| {
                    *rr == r
                        && path.starts_with(dp)
                        && !(is_dyn_drop && dp.len() == path.len() && dp.iter().any(|s| s == "#*"))
                });
                // 只有子孙被 move（`let a = p.s; drop(p)`）→ 部分 move 后整体 drop 不合法。
                let descendant = dropped
                    .iter()
                    .any(|(rr, dp)| *rr == r && dp.starts_with(&path) && dp.len() > path.len());
                if ancestor {
                    if let Some(diags) = report.as_deref_mut() {
                        diags.push(double_drop(f, span, root));
                    }
                } else if descendant {
                    if let Some(diags) = report.as_deref_mut() {
                        diags.push(use_after_move(f, span, root));
                    }
                } else if !path.iter().any(|s| s == "#*") {
                    // B2-R16：动态下标 Drop（`a[i]`，编译器生成的覆盖旧值析构；用户 `drop(a[i])` 被 checker 拒）
                    // 只做存在性检查、不标 moved——紧接的赋值重新初始化实际元素（flag 置 true）；标 moved 会让
                    // 赋值后的正常读被误报 E-USE-AFTER-MOVE。通配 may-moved（动态 move 留下的 `#*`）仍保留。
                    mark_place_moved(place, &mut dropped, f, types);
                }
            }
            Statement::Assign { place, value } => {
                // GL-11a R14（GAP-03 字段级 move）：目标可为字段路径。
                let (troot, tpath) = place_key(place, f, types);
                let ancestor_moved = dropped
                    .iter()
                    .any(|(r, dp)| *r == troot && tpath.starts_with(dp) && dp.len() < tpath.len());
                let overlap = dropped
                    .iter()
                    .any(|(r, dp)| *r == troot && paths_overlap(dp, &tpath));
                // 重新初始化：目标字段/子孙曾 move（R14 `let a = p.s; p.s = new`）或**整个根**曾 move/drop
                // （R7：`s = new` 前 lowering 会先 `drop(s)` 析构旧值 → 随后整根赋值 = 重新初始化；Rust 语义
                // `drop(s); s = new` / `let g = s; s = new` 合法）。更上层祖先被 move（`let g = h; h.s = new`）
                // 仍非法（写已移走结构体的字段）。
                let reinit = !ancestor_moved && overlap;
                if !reinit {
                    check_place(place, &dropped, f, span, &mut report, types);
                }
                // 先检查值（读/移出），再清目标状态、标记源 move。
                if let Rvalue::Use(p) = value {
                    let src_key = place_key(p, f, types);
                    let src_root = p.local.0;
                    let owned = place_value_ty(p, f)
                        .map(|t| types.data(t).needs_drop(types))
                        .unwrap_or(false);
                    let value_is_copy = place_value_ty(p, f)
                        .map(|t| types.data(t).is_copy(types))
                        .unwrap_or(false);
                    if owned && !value_is_copy && src_key != (troot, tpath.clone()) {
                        if reject_move_out_of_user_drop(p, f, span, &mut report, types) {
                            continue;
                        }
                        // GAP-03 新批 R4：从引用/解引用后移出 owned（`*r`、`let t = h.s` 经 `&H`/`&mut H`、`return h.s` 等）。
                        // 引用不拥有该值；旧代码实测 `--run` exit 116（双 free/UAF）。拒绝且不标移走（后续不再误报）。
                        if derefs_borrowed_place(p, f, types) {
                            if let Some(diags) = report.as_deref_mut() {
                                diags.push(move_out_of_ref(f, span, src_root));
                            }
                            continue;
                        }
                        if is_moved(p, &dropped, f, types) {
                            if let Some(diags) = report.as_deref_mut() {
                                diags.push(use_after_move(f, span, src_root));
                            }
                        } else {
                            if reinit {
                                unmark_place(place, &mut dropped, f, types);
                            }
                            mark_place_moved(p, &mut dropped, f, types);
                        }
                        continue;
                    }
                    // Copy 值 / 自赋值：按普通读检查（含源字段是否已 move），再处理目标重新初始化。
                    check_rvalue(value, &mut dropped, f, span, types, &mut report);
                    if reinit {
                        unmark_place(place, &mut dropped, f, types);
                    }
                    continue;
                }
                match value {
                    Rvalue::VecFree { value, .. } | Rvalue::StringFree { value, .. } => {
                        if let Some(p) = operand_place(value) {
                            if reject_move_out_of_user_drop(p, f, span, &mut report, types) {
                                if reinit {
                                    unmark_place(place, &mut dropped, f, types);
                                }
                                continue;
                            }
                            // GAP-03 新批 R4：`string_free(r.s)`/`vec_free(r.v)` 经引用释放 = 从引用后搬出/释放 owned。
                            if derefs_borrowed_place(p, f, types) {
                                if let Some(diags) = report.as_deref_mut() {
                                    diags.push(move_out_of_ref(f, span, p.local.0));
                                }
                                if reinit {
                                    unmark_place(place, &mut dropped, f, types);
                                }
                                continue;
                            }
                            if is_moved(p, &dropped, f, types) {
                                if let Some(diags) = report.as_deref_mut() {
                                    diags.push(double_drop(f, span, p.local.0));
                                }
                            } else {
                                mark_place_moved(p, &mut dropped, f, types);
                            }
                        }
                        if reinit {
                            unmark_place(place, &mut dropped, f, types);
                        }
                    }
                    _ => {
                        check_rvalue(value, &mut dropped, f, span, types, &mut report);
                        if reinit {
                            unmark_place(place, &mut dropped, f, types);
                        }
                    }
                }
            }
        }
    }
    match &f.blocks[bi].terminator {
        Terminator::SwitchInt { discriminant, .. } => {
            check_operand(discriminant, &dropped, f, f.span, &mut report, types)
        }
        Terminator::Return { value: Some(op) } => {
            check_operand(op, &dropped, f, f.span, &mut report, types)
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

fn check_operand(
    op: &Operand,
    dropped: &Moved,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
    types: &TypeTable,
) {
    if let Some(p) = operand_place(op) {
        check_moved(p, dropped, f, span, report, types);
    }
}

fn check_place(
    p: &Place,
    dropped: &Moved,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
    types: &TypeTable,
) {
    check_moved(p, dropped, f, span, report, types);
}

fn check_rvalue(
    v: &Rvalue,
    dropped: &mut Moved,
    f: &MirFn,
    span: Span,
    types: &TypeTable,
    report: &mut Option<&mut Vec<Diagnostic>>,
) {
    match v {
        Rvalue::Use(p) => check_place(p, dropped, f, span, report, types),
        // GL-04c M1：隐藏布局构造（payload 为 Copy 白名单；只查操作数，不标记 move）
        Rvalue::MakeHidden { payload, .. } => {
            if let Some(v) = payload {
                check_operand(v, dropped, f, span, report, types);
            }
        }
        // GL-04c M1：spin_lock 读 ptr 操作数
        Rvalue::SpinAcquire { ptr, .. } => check_operand(ptr, dropped, f, span, report, types),
        Rvalue::CallOnce { once, .. } => check_operand(once, dropped, f, span, report, types),
        Rvalue::OnceGet { once, .. } => check_operand(once, dropped, f, span, report, types),
        // GL-11c R25/R26：`box_new(x)` 读 `x`；R26 起非 Copy 有析构元素是 **move 进堆**（标记源移走，
        // 否则作用域末析构源 → 双 free）；纯数据元素按复制（不标记）。
        Rvalue::BoxNew { value, elem, .. } | Rvalue::BoxTryNew { value, elem, .. } => {
            check_operand(value, dropped, f, span, report, types);
            if types.data(*elem).needs_drop(types) {
                if let Some(p) = operand_place(value) {
                    if !reject_move_out_of_user_drop(p, f, span, report, types) {
                        // GAP-03 新批 R4：`box_new(r.s)` 从引用后搬出 owned → 拒绝
                        if derefs_borrowed_place(p, f, types) {
                            if let Some(diags) = report.as_deref_mut() {
                                diags.push(move_out_of_ref(f, span, p.local.0));
                            }
                        } else if !is_moved(p, dropped, f, types) {
                            mark_place_moved(p, dropped, f, types);
                        }
                    }
                }
            }
        }
        // 2027-01-02 GL-11c/GL-08：`string_from_utf8(Vec<u8>)` 消费 Vec（helper 释放其缓冲）。
        Rvalue::StringFromUtf8 { bytes, .. } => {
            check_operand(bytes, dropped, f, span, report, types);
            if let Some(p) = operand_place(bytes) {
                if !reject_move_out_of_user_drop(p, f, span, report, types) {
                    if derefs_borrowed_place(p, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(move_out_of_ref(f, span, p.local.0));
                        }
                    } else if !is_moved(p, dropped, f, types) {
                        mark_place_moved(p, dropped, f, types);
                    }
                }
            }
        }
        // GAP-07 R27：用户地址句柄构造/取地址（只读整数/地址操作数；UserPtr 是 Copy，无 move）
        Rvalue::UserPtrFrom { addr, .. } => check_operand(addr, dropped, f, span, report, types),
        Rvalue::UserPtrAddr { ptr, .. } => check_operand(ptr, dropped, f, span, report, types),
        Rvalue::UserSliceAddr { slice, .. } => {
            check_operand(slice, dropped, f, span, report, types)
        }
        Rvalue::UserSliceFrom { addr, len, .. } => {
            check_operand(addr, dropped, f, span, report, types);
            check_operand(len, dropped, f, span, report, types);
        }
        // GAP-07 R28：显式用户内存拷贝（切片操作数按读；元素为可复制纯数据，不 move）
        Rvalue::UserCopyIn { dst, src, .. } | Rvalue::UserCopyOut { dst, src, .. } => {
            check_operand(dst, dropped, f, span, report, types);
            check_operand(src, dropped, f, span, report, types);
        }
        // GAP-07 新一批 R2：checked 单元素用户内存读/写（三操作数按读；元素为可复制纯数据，不 move）
        Rvalue::UserReadChecked {
            slice,
            index,
            out: out_op,
            ..
        } => {
            check_operand(slice, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
            check_operand(out_op, dropped, f, span, report, types);
        }
        Rvalue::UserWriteChecked {
            slice,
            index,
            value,
            ..
        } => {
            check_operand(slice, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        // GAP-07 新一批 R14：字节级批量 checked 读/写（四操作数按读；字节为 Copy，不 move）
        Rvalue::UserReadBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        }
        | Rvalue::UserWriteBytesChecked {
            slice,
            offset,
            len,
            buf,
            ..
        } => {
            check_operand(slice, dropped, f, span, report, types);
            check_operand(offset, dropped, f, span, report, types);
            check_operand(len, dropped, f, span, report, types);
            check_operand(buf, dropped, f, span, report, types);
        }
        // GAP-07 R29：范围算术校验（按读；不 move）
        Rvalue::UserPtrInRange { ptr, .. } => check_operand(ptr, dropped, f, span, report, types),
        Rvalue::UserSliceInRange { slice, .. } => {
            check_operand(slice, dropped, f, span, report, types)
        }
        // 第 297 轮（A2）：数组/切片/Vec 断言——只读 a/b/msg；元素为标量（Copy），不 move。
        Rvalue::AssertSeq { a, b, msg, .. } => {
            check_operand(a, dropped, f, span, report, types);
            check_operand(b, dropped, f, span, report, types);
            if let Some(m) = msg {
                check_operand(m, dropped, f, span, report, types);
            }
        }
        // GL-11c R26：`box_take(b)` 消费 `b`（移走并释放外壳）：已移走再用 → E-USE-AFTER-MOVE。
        Rvalue::BoxTake { value, .. } => {
            if let Some(p) = operand_place(value) {
                if !reject_move_out_of_user_drop(p, f, span, report, types) {
                    // GAP-03 新批 R4：`box_take(r.b)` 从引用后搬出 Box → 拒绝
                    if derefs_borrowed_place(p, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(move_out_of_ref(f, span, p.local.0));
                        }
                    } else if is_moved(p, dropped, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(use_after_move(f, span, p.local.0));
                        }
                    } else {
                        mark_place_moved(p, dropped, f, types);
                    }
                }
            }
        }
        Rvalue::Const(_)
        | Rvalue::GlobalAddr { .. }
        | Rvalue::NullPtr
        | Rvalue::Repeat { .. }
        | Rvalue::FnAddr { .. }
        | Rvalue::Fence { .. }
        | Rvalue::VecNew { .. }
        | Rvalue::HashMapNew { .. }
        | Rvalue::StringNew { .. }
        | Rvalue::StrLit { .. } => {}
        Rvalue::Binary { lhs, rhs, .. }
        | Rvalue::BinaryUnchecked { lhs, rhs, .. }
        | Rvalue::OverflowFlag { lhs, rhs, .. } => {
            check_operand(lhs, dropped, f, span, report, types);
            check_operand(rhs, dropped, f, span, report, types);
        }
        Rvalue::EnumEq { a, b, .. } => {
            check_operand(a, dropped, f, span, report, types);
            check_operand(b, dropped, f, span, report, types);
        }
        Rvalue::Unary { operand, .. }
        | Rvalue::Cast { operand, .. }
        | Rvalue::Transparent { value: operand, .. }
        | Rvalue::CapFromRaw { addr: operand, .. }
        | Rvalue::StrToOwned { s: operand, .. }
        | Rvalue::StrTryToOwned { s: operand, .. }
        | Rvalue::Alloc { size: operand, .. }
        | Rvalue::AllocZeroed { size: operand, .. } => {
            check_operand(operand, dropped, f, span, report, types)
        }
        // GAP-03 新批 R18：`free` 操作数按读检查；但**编译器为 Box 部分移出后释放外壳**生成的
        // `Free{ptr: copy <box place>}` 读的是 Box 指针（字段已移走是正常状态）——仅当该 Box 地点
        // 整根/整 `*` 已移走才报 E-USE-AFTER-MOVE（见 lower `emit_field_drops` 的 Box 分支）。
        Rvalue::Free { ptr: operand, .. } => {
            let box_place = operand_place(operand).filter(|p| {
                place_value_ty(p, f)
                    .map(|t| matches!(types.data(t), l_types::TyData::Box(_)))
                    .unwrap_or(false)
            });
            if let Some(p) = box_place {
                let k = place_key(p, f, types);
                let whole = dropped
                    .iter()
                    .any(|(r, dp)| *r == k.0 && (dp == &k.1 || k.1.starts_with(dp)));
                if whole {
                    if let Some(diags) = report.as_deref_mut() {
                        diags.push(use_after_move(f, span, p.local.0));
                    }
                }
            } else if let Some(p) = operand_place(operand) {
                check_moved(p, dropped, f, span, report, types);
            }
        }
        Rvalue::StrTrim { s: operand, .. } => {
            check_operand(operand, dropped, f, span, report, types)
        }
        Rvalue::StrTrimStart { s: operand, .. } | Rvalue::StrTrimEnd { s: operand, .. } => {
            check_operand(operand, dropped, f, span, report, types)
        }
        Rvalue::StrIsCharBoundary { s, index, .. } => {
            check_operand(s, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        Rvalue::StrGet { s, start, end, .. } => {
            check_operand(s, dropped, f, span, report, types);
            check_operand(start, dropped, f, span, report, types);
            check_operand(end, dropped, f, span, report, types);
        }
        Rvalue::StrFromUtf8 { bytes, .. } => check_operand(bytes, dropped, f, span, report, types),
        Rvalue::StrReplace { s, from, to, .. } => {
            check_operand(s, dropped, f, span, report, types);
            check_operand(from, dropped, f, span, report, types);
            check_operand(to, dropped, f, span, report, types);
        }
        Rvalue::StrReverse { s, .. } => check_operand(s, dropped, f, span, report, types),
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
            check_operand(base, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        Rvalue::AtomicLoad { ptr, .. } => check_operand(ptr, dropped, f, span, report, types),
        Rvalue::AtomicRmw { ptr, value, .. } => {
            check_operand(ptr, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        Rvalue::AtomicCmpxchg {
            ptr, expected, new, ..
        } => {
            check_operand(ptr, dropped, f, span, report, types);
            check_operand(expected, dropped, f, span, report, types);
            check_operand(new, dropped, f, span, report, types);
        }
        Rvalue::AtomicStore { ptr, value, .. } => {
            check_operand(ptr, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        // GAP-03 新批 R10：`mem_replace`/`mem_swap`——`&mut T` 引用操作数按 move 消费；新值 move 进目标。
        Rvalue::MemReplace { place, value, .. } => {
            let rp = Place::local(place.local);
            if is_moved(&rp, dropped, f, types) {
                if let Some(diags) = report.as_deref_mut() {
                    diags.push(use_after_move(f, span, place.local.0));
                }
            } else if !place_value_ty(&rp, f)
                .map(|t| types.data(t).is_copy(types))
                .unwrap_or(false)
            {
                mark_place_moved(&rp, dropped, f, types);
            }
            if let Some(p) = owned_operand_place(value, f, types) {
                if !reject_move_out_of_user_drop(p, f, span, report, types) {
                    if derefs_borrowed_place(p, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(move_out_of_ref(f, span, p.local.0));
                        }
                    } else if is_moved(p, dropped, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(use_after_move(f, span, p.local.0));
                        }
                    } else {
                        mark_place_moved(p, dropped, f, types);
                    }
                }
            }
        }
        Rvalue::MemSwap { a, b, .. } => {
            for pl in [a, b] {
                let rp = Place::local(pl.local);
                if is_moved(&rp, dropped, f, types) {
                    if let Some(diags) = report.as_deref_mut() {
                        diags.push(use_after_move(f, span, pl.local.0));
                    }
                } else if !place_value_ty(&rp, f)
                    .map(|t| types.data(t).is_copy(types))
                    .unwrap_or(false)
                {
                    mark_place_moved(&rp, dropped, f, types);
                }
            }
        }
        // B5-R16：`vec_extend(v, xs)`——读 v 与 xs 视图（无 move；元素复制在 codegen helper 内）。
        Rvalue::VecExtend { vec, src, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(src, dropped, f, span, report, types);
        }
        Rvalue::VecTryPush { vec, value, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        Rvalue::VecPush { vec, value, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
            // 第 153 轮：push 的 owned 值被搬进 Vec = move（同一局部不能再 push/使用）
            if let Some(p) = owned_operand_place(value, f, types) {
                if !reject_move_out_of_user_drop(p, f, span, report, types) {
                    // GAP-03 新批 R4：`vec_push(v, r.s)` 从引用后搬出 owned（旧代码 --run 116）→ 拒绝
                    if derefs_borrowed_place(p, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(move_out_of_ref(f, span, p.local.0));
                        }
                    } else {
                        mark_place_moved(p, dropped, f, types);
                    }
                }
            }
        }
        // GL-11c R36：HashMap 第一刀（i64 键/值，Copy）：接收者与键/值都只读位置，无 move。
        Rvalue::HashMapInsert {
            map, key, value, ..
        } => {
            check_place(map, dropped, f, span, report, types);
            check_operand(key, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        Rvalue::HashMapTryInsert {
            map, key, value, ..
        } => {
            check_place(map, dropped, f, span, report, types);
            check_operand(key, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        Rvalue::HashMapGet { map, key, .. }
        | Rvalue::HashMapContains { map, key, .. }
        | Rvalue::HashMapRemove { map, key, .. } => {
            check_place(map, dropped, f, span, report, types);
            check_operand(key, dropped, f, span, report, types);
        }
        Rvalue::HashMapLen { map, .. } | Rvalue::HashMapClear { map, .. } => {
            check_place(map, dropped, f, span, report, types)
        }
        // GL-11c R38：容量 API + keys/values 快照（i64 标量，无 move）
        Rvalue::HashMapWithCapacity { n, .. } => check_operand(n, dropped, f, span, report, types),
        Rvalue::HashMapTryWithCapacity { n, .. } => {
            check_operand(n, dropped, f, span, report, types)
        }
        Rvalue::HashMapCapacity { map, .. }
        | Rvalue::HashMapKeys { map, .. }
        | Rvalue::HashMapValues { map, .. }
        | Rvalue::HashMapEntries { map, .. } => check_place(map, dropped, f, span, report, types),
        Rvalue::HashMapReserve {
            map, additional, ..
        } => {
            check_place(map, dropped, f, span, report, types);
            check_operand(additional, dropped, f, span, report, types);
        }
        // B2-R2：Entry-lite / shrink / try_reserve（i64 标量，无 move）
        Rvalue::HashMapGetOrInsert {
            map, key, default, ..
        } => {
            check_place(map, dropped, f, span, report, types);
            check_operand(key, dropped, f, span, report, types);
            check_operand(default, dropped, f, span, report, types);
        }
        Rvalue::HashMapShrinkToFit { map, .. } => check_place(map, dropped, f, span, report, types),
        Rvalue::HashMapTryReserve {
            map, additional, ..
        } => {
            check_place(map, dropped, f, span, report, types);
            check_operand(additional, dropped, f, span, report, types);
        }
        Rvalue::VecGet { vec, index, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        Rvalue::VecPop { vec, .. }
        | Rvalue::VecClear { vec, .. }
        | Rvalue::VecReverse { vec, .. } => check_place(vec, dropped, f, span, report, types),
        // 第 258 轮：`vec_truncate` 读新长度；`vec_drain` 读起止下标（owned 元素在 helper 内析构）。
        Rvalue::VecTruncate { vec, new_len, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(new_len, dropped, f, span, report, types);
        }
        Rvalue::VecDrain {
            vec, start, end, ..
        } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(start, dropped, f, span, report, types);
            check_operand(end, dropped, f, span, report, types);
        }
        Rvalue::VecSet {
            vec, index, value, ..
        } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
            // 第 153 轮：写入的新 owned 值是 move
            if let Some(p) = owned_operand_place(value, f, types) {
                if !reject_move_out_of_user_drop(p, f, span, report, types) {
                    // GAP-03 新批 R4：`vec_set(v, i, r.s)` 从引用后搬出 owned → 拒绝
                    if derefs_borrowed_place(p, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(move_out_of_ref(f, span, p.local.0));
                        }
                    } else {
                        mark_place_moved(p, dropped, f, types);
                    }
                }
            }
        }
        // 第 227 轮：`vec_insert` 的 value 是 move 进 Vec；`vec_remove` 返回被移除元素（move 给调用方）。
        Rvalue::VecInsert {
            vec, index, value, ..
        } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
            if let Some(p) = owned_operand_place(value, f, types) {
                if !reject_move_out_of_user_drop(p, f, span, report, types) {
                    // GAP-03 新批 R4：`vec_insert(v, i, r.s)` 从引用后搬出 owned → 拒绝
                    if derefs_borrowed_place(p, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(move_out_of_ref(f, span, p.local.0));
                        }
                    } else {
                        mark_place_moved(p, dropped, f, types);
                    }
                }
            }
        }
        Rvalue::VecRemove { vec, index, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        // 2027-01-02 OQ-U-09：`v[i]` owned move-out（墓碑）/ 存活查询 / 墓碑压缩——
        // 只检查 Vec 与下标；不移走静态状态（墓碑是运行期位图，死槽再访问运行期 panic）。
        Rvalue::VecTake { vec, index, .. } | Rvalue::VecAlive { vec, index, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        Rvalue::VecCompact { vec, .. } => check_place(vec, dropped, f, span, report, types),
        // 第 260 轮：`vec_swap_remove` 读下标；`vec_retain` 读谓词 fn 指针（仅 Copy 元素，无 move）。
        Rvalue::VecSwapRemove { vec, index, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        Rvalue::VecRetain { vec, pred, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(pred, dropped, f, span, report, types);
        }
        // 第 261 轮：`vec_sort` 只搬移元素（仅整数/`char`/`&str`，无 move 语义）。
        Rvalue::VecSort { vec, .. } => {
            check_place(vec, dropped, f, span, report, types);
        }
        // 第 263 轮：`vec_contains`/`vec_position` 只读（Vec 与查找值都只读；元素类型仅
        // 整数/`bool`/`char`/`&str`，无 move 语义）。
        Rvalue::VecContains { vec, value, .. }
        | Rvalue::VecPosition { vec, value, .. }
        | Rvalue::VecBinarySearch { vec, value, .. } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        // 第 234 轮：`vec_capacity` 读 Vec；`vec_reserve`/`vec_shrink_to_fit` 原地改 Vec。
        Rvalue::VecCapacity { value, .. } => check_operand(value, dropped, f, span, report, types),
        Rvalue::VecReserve {
            vec, additional, ..
        }
        | Rvalue::VecTryReserve {
            vec, additional, ..
        } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(additional, dropped, f, span, report, types);
        }
        Rvalue::VecShrinkToFit { vec, .. } => {
            check_place(vec, dropped, f, span, report, types);
        }
        Rvalue::VecWithCapacity { n, .. } => check_operand(n, dropped, f, span, report, types),
        Rvalue::VecTryWithCapacity { n, .. } => check_operand(n, dropped, f, span, report, types),
        // 第 237 轮：`v[a..b]` 读 Vec + start/end；不移动 Vec。
        Rvalue::VecSlice {
            vec, start, end, ..
        } => {
            check_place(vec, dropped, f, span, report, types);
            check_operand(start, dropped, f, span, report, types);
            check_operand(end, dropped, f, span, report, types);
        }
        Rvalue::StringPushStr { string, s, .. } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(s, dropped, f, span, report, types);
        }
        Rvalue::StringTryPushStr { string, s, .. } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(s, dropped, f, span, report, types);
        }
        Rvalue::StringTryWithCapacity { n, .. } => {
            check_operand(n, dropped, f, span, report, types)
        }
        Rvalue::StringWithCapacity { n, .. } => check_operand(n, dropped, f, span, report, types),
        Rvalue::StringReserve {
            string, additional, ..
        }
        | Rvalue::StringTryReserve {
            string, additional, ..
        } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(additional, dropped, f, span, report, types);
        }
        Rvalue::StringClear { string, .. } | Rvalue::StringShrinkToFit { string, .. } => {
            check_place(string, dropped, f, span, report, types)
        }
        Rvalue::StringPushChar { string, ch, .. } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(ch, dropped, f, span, report, types);
        }
        Rvalue::StringTryPushChar { string, ch, .. } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(ch, dropped, f, span, report, types);
        }
        Rvalue::StringTruncate {
            string, new_len, ..
        } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(new_len, dropped, f, span, report, types);
        }
        Rvalue::StringTryTruncate {
            string, new_len, ..
        } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(new_len, dropped, f, span, report, types);
        }
        Rvalue::StringPop { string, .. } => check_place(string, dropped, f, span, report, types),
        Rvalue::StringRemove { string, index, .. } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        Rvalue::StringInsert {
            string, index, ch, ..
        } => {
            check_place(string, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
            check_operand(ch, dropped, f, span, report, types);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            check_operand(string, dropped, f, span, report, types);
            check_operand(s, dropped, f, span, report, types);
        }
        Rvalue::VecLen { value, .. }
        | Rvalue::StringLen { value, .. }
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::VecFree { value, .. }
        | Rvalue::StringFree { value, .. } => check_operand(value, dropped, f, span, report, types),
        Rvalue::StrFromString { string, .. } => {
            check_operand(string, dropped, f, span, report, types)
        }
        Rvalue::CapMmioRead { cap, index, .. } => {
            check_operand(cap, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
        }
        Rvalue::CapMmioWrite {
            cap, index, value, ..
        } => {
            check_operand(cap, dropped, f, span, report, types);
            check_operand(index, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        // OQ-U-10（R34）：`cap_derive` 读父句柄（借用）+ read/write/off/len；`cap_valid` 读。
        Rvalue::CapDerive {
            parent,
            read,
            write,
            off,
            len,
            ..
        } => {
            check_operand(parent, dropped, f, span, report, types);
            check_operand(read, dropped, f, span, report, types);
            check_operand(write, dropped, f, span, report, types);
            check_operand(off, dropped, f, span, report, types);
            check_operand(len, dropped, f, span, report, types);
        }
        Rvalue::CapValid { cap, .. } => check_operand(cap, dropped, f, span, report, types),
        // OQ-U-10（R34）：`cap_revoke(cap)` 消费句柄（移走）：已移走再用 → E-USE-AFTER-MOVE。
        Rvalue::CapRevoke { cap, .. } => {
            if let Some(p) = operand_place(cap) {
                // GAP-03 新批 R4：`cap_revoke(r.c)` 从引用后搬出 Cap → 拒绝
                if derefs_borrowed_place(p, f, types) {
                    if let Some(diags) = report.as_deref_mut() {
                        diags.push(move_out_of_ref(f, span, p.local.0));
                    }
                } else if is_moved(p, dropped, f, types) {
                    if let Some(diags) = report.as_deref_mut() {
                        diags.push(use_after_move(f, span, p.local.0));
                    }
                } else {
                    mark_place_moved(p, dropped, f, types);
                }
            }
        }
        Rvalue::VolatileRead { place, .. } => check_place(place, dropped, f, span, report, types),
        Rvalue::VolatileWrite { place, value, .. } => {
            check_place(place, dropped, f, span, report, types);
            check_operand(value, dropped, f, span, report, types);
        }
        Rvalue::Aggregate { fields, .. } => {
            for field in fields {
                check_operand(field, dropped, f, span, report, types);
                // 第 153 轮（GL-04a 补齐）：owned 值搬进聚合（数组/元组/结构体构造/枚举载荷）
                // = move；同一局部填两次（`[s, s]` / `H(cs, cs)`）→ 第二次报 `E-USE-AFTER-MOVE`。
                if let Some(p) = owned_operand_place(field, f, types) {
                    if !reject_move_out_of_user_drop(p, f, span, report, types) {
                        // GAP-03 新批 R4：`W(r.s)` / `[r.s]` 聚合从引用后搬出 owned → 拒绝
                        if derefs_borrowed_place(p, f, types) {
                            if let Some(diags) = report.as_deref_mut() {
                                diags.push(move_out_of_ref(f, span, p.local.0));
                            }
                        } else {
                            mark_place_moved(p, dropped, f, types);
                        }
                    }
                }
            }
        }
        Rvalue::Ref { place, .. } => check_place(place, dropped, f, span, report, types),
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
                        check_operand(arg, dropped, f, span, report, types);
                        continue;
                    }
                    let Some(p) = operand_place(arg) else {
                        continue;
                    };
                    // GL-11a R14：按**地点值类型**判 owned（`take(p.x)` 的 i64 字段是 Copy，
                    // 不能因为根结构体含 String 就把整根 `p` 标 moved）。
                    let owned = place_value_ty(p, f)
                        .map(|t| types.data(t).needs_drop(types))
                        .unwrap_or(false);
                    if !owned {
                        check_operand(arg, dropped, f, span, report, types);
                        continue;
                    }
                    if reject_move_out_of_user_drop(p, f, span, report, types) {
                        continue;
                    }
                    // GAP-03 新批 R4：`consume(h.s)`/`f(r.s)` 从引用后按值搬出 owned → 拒绝
                    if derefs_borrowed_place(p, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(move_out_of_ref(f, span, p.local.0));
                        }
                        continue;
                    }
                    if is_moved(p, dropped, f, types) {
                        if let Some(diags) = report.as_deref_mut() {
                            diags.push(use_after_move(f, span, p.local.0));
                        }
                    } else {
                        mark_place_moved(p, dropped, f, types);
                    }
                }
            } else {
                for arg in args {
                    check_operand(arg, dropped, f, span, report, types);
                }
            }
        }
        Rvalue::Asm { args, outputs, .. } => {
            for (_, op) in args {
                check_operand(op, dropped, f, span, report, types);
            }
            for (_, p) in outputs {
                check_place(p, dropped, f, span, report, types);
            }
        }
        Rvalue::EnumTag { place, .. } => check_place(place, dropped, f, span, report, types),
        // 2027-01-03 GL-11c R12：取 payload 字段共享引用——只读 place，不搬载荷（不标记移动）。
        Rvalue::EnumPayloadRef { place, .. } => check_place(place, dropped, f, span, report, types),
        // GAP-03 2026-12-20（新一批 R1）：读取 owned 载荷 = 把该字段从 scrutinee 移出。与 lowering
        // 「绑定 owned 载荷 → 整根 scrutinee 移走」一致，保守把整个 scrutinee（或其字段路径）标为
        // 已移走：之后 `drop(m)` → `E-DOUBLE-DROP`、再用 `m`/再匹配 → `E-USE-AFTER-MOVE`。
        // 读 Copy 载荷（如 `Msg::Num(k)` 的 i64）不算移动，保持原语义。
        Rvalue::EnumPayload {
            place, enum_ty, ty, ..
        } => {
            let owned = types.data(*ty).needs_drop(types);
            // GAP-03 新批 R4：`match *e`/`match r.e`（e: &E）绑定 owned 载荷 = 从引用后搬出 → 拒绝
            // （Copy 载荷经引用读取仍允许）。
            if owned && types.has_user_drop(*enum_ty) {
                if let Some(diags) = report.as_deref_mut() {
                    diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            span,
                            format!(
                                "不能从实现 `Drop` 的枚举中移出 owned 载荷（`{}`）：Drop 枚举必须整体匹配/析构",
                                local_name(f, place.local.0)
                            ),
                        )
                        .with_help(
                            "不要用模式绑定把用户 Drop 枚举的 owned 载荷移出；改为整体 match 枚举或先整体消费",
                        ),
                    );
                }
            } else if owned && derefs_borrowed_place(place, f, types) {
                if let Some(diags) = report.as_deref_mut() {
                    diags.push(move_out_of_ref(f, span, place.local.0));
                }
            } else {
                // 同一个 scrutinee 上多次载荷拆取（一个 arm 里「绑定字段 + 未绑定隐藏字段」、或先拆 owned
                // 字段再拆 Copy 字段）合法：第一次 owned 拆取已把该地点标为移走，后续拆取同一地点直接放行
                // （不再报 E-USE-AFTER-MOVE）。其它读（EnumTag/普通使用/drop/再次 match/传参）仍按已移走检查。
                if !dropped.contains(&place_key(place, f, types)) {
                    check_place(place, dropped, f, span, report, types);
                    if owned {
                        mark_place_moved(place, dropped, f, types);
                    }
                }
            }
        }
        Rvalue::Format { parts, .. }
        | Rvalue::Print { parts, .. }
        | Rvalue::Kprint { parts, .. } => {
            for part in parts {
                check_part(part, dropped, f, span, report, types);
            }
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            check_operand(buf, dropped, f, span, report, types);
            for part in parts {
                check_part(part, dropped, f, span, report, types);
            }
        }
    }
}

fn check_part(
    part: &FormatPart,
    dropped: &Moved,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
    types: &TypeTable,
) {
    match part {
        FormatPart::Lit { .. } => {}
        FormatPart::Int { value, .. }
        | FormatPart::Float { value, .. }
        | FormatPart::Bool { value, .. }
        | FormatPart::Str { value, .. }
        | FormatPart::String { value, .. }
        | FormatPart::Char { value, .. } => check_operand(value, dropped, f, span, report, types),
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

/// GAP-03 新批 R4：从引用/解引用后移出 owned 值（Rust E0507 语义）。
fn move_out_of_ref(f: &MirFn, span: Span, root: u32) -> Diagnostic {
    Diagnostic::error(
        codes::MOVE_OUT_OF_REF,
        span,
        format!(
            "不能通过引用/解引用移出 owned 值（`{}`）：引用/裸指针/`Box` 解引用不拥有该值；搬走或释放会让所有者与接收方重复析构",
            local_name(f, root)
        ),
    )
    .with_help(
        "只读请用 Copy 读取或 `&T`（如 `let n = r.k`、`string_len(r.s)`）；要转移所有权请让所有者按值传参、`box_take`/`vec_remove`、或把值放进 `Box`/`Vec` 再取；`*r`/`h.s` 经 `&`/`&mut` 后不能直接搬出 owned",
    )
}

/// 2027-01-02 GL-11i：用户 `Drop` 类型禁止部分移出字段/元素（Rust E0509 语义）——
/// 只允许整体移动/整体析构。否则用户 `Drop::drop` 可能看到已移走/未初始化的字段，
/// 或被静默跳过（用户析构语义失真）。返回是否命中；命中时已把诊断推入 `report`。
fn reject_move_out_of_user_drop(
    p: &Place,
    f: &MirFn,
    span: Span,
    report: &mut Option<&mut Vec<Diagnostic>>,
    types: &TypeTable,
) -> bool {
    let Some(local) = f.locals.get(p.local.0 as usize) else {
        return false;
    };
    let mut cur = local.ty;
    for proj in &p.projections {
        if types.has_user_drop(cur) {
            if let Some(diags) = report.as_deref_mut() {
                diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        span,
                        format!(
                            "不能从实现 `Drop` 的类型中移出字段/元素（`{}`）：Drop 类型的值必须整体移动或整体析构",
                            local_name(f, p.local.0)
                        ),
                    )
                    .with_help(
                        "先整体取出/析构这个 Drop 值再访问字段；不要用 `let s = d.f`、`f(d.f)`、聚合字面量等把字段部分移出",
                    ),
                );
            }
            return true;
        }
        cur = match proj {
            Projection::Field { ty, .. } => *ty,
            Projection::Index { elem, .. } => *elem,
            Projection::Deref { ty } => *ty,
        };
    }
    false
}

fn double_drop(f: &MirFn, span: Span, root: u32) -> Diagnostic {
    Diagnostic::error(
        codes::DOUBLE_DROP,
        span,
        format!("`{}` 被重复 drop/free", local_name(f, root)),
    )
    .with_help("同一路径上只能 drop 一次")
}
