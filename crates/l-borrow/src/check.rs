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
use l_mir::{FormatPart, Mir, MirFn, Operand, Place, Projection, Rvalue, Statement, Terminator};
use l_types::TypeTable;

use crate::{conflicts, Borrow, BorrowKind, Segment};

/// B6-R8：枚举 payload 基条目（内层前缀, 基）与映射表（避免复杂类型字面量；clippy::type_complexity）。
type EnumBaseEntry = (Vec<Segment>, RefBase);
type EnumBaseMap = HashMap<(u32, u32, u32), Vec<EnumBaseEntry>>;
/// B8-R13：方法接收者两阶段保留期条目（接收者临时语句位置, 临时局部, 调用语句位置）。
type ReservedReceiver = ((usize, usize), u32, (usize, usize));
/// B9-R32：闭包聚合语句位置 → env 字段捕获路径 [(捕获源根, 字段前缀)]（D318 FP）。
type ClosureCapturePaths = HashMap<(usize, usize), Vec<(u32, Vec<String>)>>;

/// B8-R15：方法调用判定（两阶段 `&mut self` 接收者）——固有方法 `inherent_*` 与 trait impl 方法 `impl_*`
///（`impl Tr for Pair { fn bumpT(..) }` 名字形如 `impl_Tr_Pair_bumpT`）。
fn is_method_name(name: &str) -> bool {
    name.starts_with("inherent_") || name.starts_with("impl_")
}

pub fn check(mir: &Mir, types: &TypeTable) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    // B10-R2：闭包体「捕获的闭包是否可消费」全局上下文（避免 R39 把只读捕获闭包一律当可消费 → A47 FP）。
    let inherited_caps = closure_consumption_inherited(mir, types);
    for (fi, f) in mir.fns.iter().enumerate() {
        let caps = inherited_caps.get(fi).cloned().unwrap_or_default();
        check_fn(f, &mir.fns, types, &mut diags, &caps);
    }
    diags
}

/// B10-R2（R41+ FP 收窄；A47）：**闭包体继承的可消费 cap 集合**（全局不动点）。
///
/// 对每个闭包聚合 g（fn F 中，body=fid）：若 g 体使用 cap k 且 env 字段 k 的源局部是 F 中的**可消费闭包**
///（体按值移出捕获字段的闭包，或经别名/嵌套传递的可消费闭包），则 g 的 body 中 cap k 是“可消费内层闭包”
/// → `inherited[fid]` 含 k。只读捕获闭包（如 `f=|| sa.w.inner.r.a`）不被传播 → 在 g 体内使用两次不再误报
///（A47 修复）；可消费内层闭包在 g 体内使用 >1/循环仍由 `check_closure_consumption` 按路径计数拒。
fn closure_consumption_inherited(mir: &Mir, types: &TypeTable) -> Vec<BTreeSet<usize>> {
    struct CInfo {
        target: u32,
        fid: u32,
        env_src: Vec<u32>,
        caps: Vec<usize>,
    }
    let n = mir.fns.len();
    let mut consuming: Vec<HashMap<u32, u32>> = vec![HashMap::new(); n];
    let mut inherited: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut infos: Vec<Vec<CInfo>> = (0..n).map(|_| Vec::new()).collect();
    for (fi, f) in mir.fns.iter().enumerate() {
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign {
                    place,
                    value: Rvalue::Aggregate { ty, fields },
                } = stmt
                else {
                    continue;
                };
                if !place.projections.is_empty()
                    || !matches!(types.data(*ty), l_types::TyData::Closure { .. })
                {
                    continue;
                }
                let Some(fid) = fields.iter().find_map(|op| match op {
                    Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                    _ => None,
                }) else {
                    continue;
                };
                let Some(env_place) = fields.iter().rev().find_map(operand_place) else {
                    continue;
                };
                let Some(body) = mir.fns.get(fid.0 as usize) else {
                    continue;
                };
                let mut env_src: Vec<u32> = Vec::new();
                for b2 in &f.blocks {
                    for s2 in &b2.stmts {
                        if let Statement::Assign {
                            place: p2,
                            value: Rvalue::Aggregate { fields: ef, .. },
                        } = s2
                        {
                            if p2.local.0 == env_place.local.0 && p2.projections.is_empty() {
                                for op in ef {
                                    env_src.push(
                                        operand_place(op).map(|p| p.local.0).unwrap_or(u32::MAX),
                                    );
                                }
                            }
                        }
                    }
                }
                if !closure_capture_moves(body, types).is_empty() {
                    consuming[fi].insert(place.local.0, fid.0);
                }
                let caps = closure_body_uses_caps(body);
                infos[fi].push(CInfo {
                    target: place.local.0,
                    fid: fid.0,
                    env_src,
                    caps,
                });
            }
        }
    }
    let mut changed = true;
    let mut guard = 0usize;
    while changed && guard < 64 {
        changed = false;
        guard += 1;
        for fi in 0..n {
            let f = &mir.fns[fi];
            let env_param = f.params.first().map(|l| l.0);
            // 1) 闭包体：cap 载入的 Closure 局部，仅当该 cap 在 inherited[fi] 中 → 可消费候选。
            for block in &f.blocks {
                for stmt in &block.stmts {
                    let Statement::Assign {
                        place,
                        value: Rvalue::Use(src),
                    } = stmt
                    else {
                        continue;
                    };
                    if !place.projections.is_empty() {
                        continue;
                    }
                    let is_closure_local = f.locals.get(place.local.0 as usize).is_some_and(|l| {
                        matches!(types.data(l.ty), l_types::TyData::Closure { .. })
                    });
                    if !is_closure_local {
                        continue;
                    }
                    let is_cap = Some(src.local.0) == env_param
                        && src.projections.len() >= 2
                        && matches!(
                            src.projections.last(),
                            Some(Projection::Field { name, .. }) if name.starts_with("cap")
                        )
                        && src.projections[..src.projections.len() - 1]
                            .iter()
                            .all(|pr| matches!(pr, Projection::Deref { .. }));
                    if !is_cap {
                        continue;
                    }
                    let Some(k) = src.projections.last().and_then(|pr| match pr {
                        Projection::Field { name, .. } => name
                            .strip_prefix("cap")
                            .and_then(|s| s.parse::<usize>().ok()),
                        _ => None,
                    }) else {
                        continue;
                    };
                    if inherited[fi].contains(&k) && !consuming[fi].contains_key(&place.local.0) {
                        consuming[fi].insert(place.local.0, 0);
                        changed = true;
                    }
                }
            }
            // 2) 别名传播 `let x = f`。
            for block in &f.blocks {
                for stmt in &block.stmts {
                    let Statement::Assign {
                        place,
                        value: Rvalue::Use(src),
                    } = stmt
                    else {
                        continue;
                    };
                    if !place.projections.is_empty() || !src.projections.is_empty() {
                        continue;
                    }
                    if consuming[fi].contains_key(&src.local.0)
                        && !consuming[fi].contains_key(&place.local.0)
                    {
                        let fid = consuming[fi][&src.local.0];
                        consuming[fi].insert(place.local.0, fid);
                        changed = true;
                    }
                }
            }
            // 3) 嵌套：闭包 g 体使用 cap k 且 env 源为可消费闭包 ⇒ g 可消费。
            for ci in &infos[fi] {
                if consuming[fi].contains_key(&ci.target) {
                    continue;
                }
                let hits = ci.caps.iter().any(|&k| {
                    ci.env_src
                        .get(k)
                        .and_then(|src| consuming[fi].get(src))
                        .is_some()
                });
                if hits {
                    consuming[fi].insert(ci.target, ci.fid);
                    changed = true;
                }
            }
            // 4) 回写：g 体使用的 cap k 且 env 源可消费 ⇒ inherited[g_body] 含 k。
            for ci in &infos[fi] {
                for &k in &ci.caps {
                    if let Some(src) = ci.env_src.get(k) {
                        if consuming[fi].contains_key(src) && inherited[ci.fid as usize].insert(k) {
                            changed = true;
                        }
                    }
                }
            }
        }
    }
    inherited
}

/// GL-11b 主线 R23（2026-12-19）：**NLL（non-lexical lifetimes）活跃性结果**。
///
/// 借用不再一律活到被借用者/持有者的 `StorageDead`（词法作用域），而是活到**持有者最后一次使用**：
/// - `live_in[b]`：进入块 `b` 时**可能**还活跃的局部（may-liveness；后继并集）；
/// - `live_after[b][s]`：块 `b` 第 s 条语句之后可能活跃的局部；
/// - `live_out[b]`：终结符之后（= 后继 `live_in` 的并集）。
///
/// 计算是标准后向数据流：`live_in[b] = use[b] ∪ (live_out[b] − def[b])`，`live_out[b] = ∪ live_in[succ]`；
/// 语句级 `live_after[s]` 由块尾向前逐条反推。**保守方向**：`use` 宁可多算（把任何被读/被取地址的
/// 局部算作使用），`def` 只认「简单局部赋值 / StorageLive / StorageDead」；因此 NLL 只会**少释放**
/// 借用（保持旧语义），不会在仍被使用的位置提前释放而漏报冲突。
struct NllLive {
    live_in: Vec<BTreeSet<u32>>,
    live_out: Vec<BTreeSet<u32>>,
    live_after: Vec<Vec<BTreeSet<u32>>>,
}

/// 单条语句的 `(uses, defs)`（局部编号）。`use` 多算无害（保守），`def` 必须保守（只认简单局部赋值）。
fn stmt_use_def(f: &MirFn, types: &TypeTable, stmt: &Statement) -> (Vec<u32>, Vec<u32>) {
    let mut uses: Vec<u32> = Vec::new();
    let mut defs: Vec<u32> = Vec::new();
    match stmt {
        Statement::Assign { place, value } => {
            uses.extend(l_mir::verify::used_locals(value).into_iter().map(|l| l.0));
            if place.projections.is_empty() {
                defs.push(place.local.0);
                // B6-R15：聚合赋值（含引用字段/嵌套聚合）在赋值点把目标局部视为“使用”——
                // 新贷款在 ref 临时语句就已登记（holder=聚合目标），NLL 若在聚合赋值前判定目标不活跃
                // 会把它们提前释放（`s = P(&mut x, &mut y); x=5; *s.a=6` 旧漏报）。
                if matches!(value, Rvalue::Aggregate { .. }) {
                    uses.push(place.local.0);
                } else if let Rvalue::Use(p) = value {
                    // B6-R16：Vec/聚合移动赋值（`v = w`、`s = s2`）的目标在赋值点视为“使用”——
                    // 源事实已静态改挂 holder=目标（见移动重挂）；目标在重赋值前可能“未活跃”，
                    // 不把目标计 use 会在赋值前把新事实按 NLL 释放（`s = s2; x=5; *s.a=6` 旧漏报）。
                    if p.projections.is_empty()
                        && (local_is_vec(f, types, place.local.0)
                            || local_is_aggregate(f, types, place.local.0))
                    {
                        uses.push(place.local.0);
                    }
                }
            } else {
                uses.push(place.local.0);
                for p in &place.projections {
                    if let Projection::Index { index, .. } = p {
                        uses.push(index.0);
                    }
                }
            }
        }
        // StorageLive/StorageDead 都是「局部边界」：不读值；作为 def 让活跃性在边界处截断。
        Statement::StorageLive(id) | Statement::StorageDead(id) => {
            defs.push(id.0);
        }
        Statement::Asm { args, outputs, .. } => {
            for (_, op) in args {
                uses.extend(
                    l_mir::verify::used_locals_operand(op)
                        .into_iter()
                        .map(|l| l.0),
                );
            }
            for (_, place) in outputs {
                uses.push(place.local.0);
                for p in &place.projections {
                    if let Projection::Index { index, .. } = p {
                        uses.push(index.0);
                    }
                }
            }
        }
        // GAP-03 新批 R6：`drop(x)` 不是对 x **所借用的值** 的使用——Man 的 drop glue 只释放自有堆/字段，
        // 不读引用；NLL 语义是「借用活到持有者的最后一次真实使用」。此前 Drop 计为 use，使
        // `let mut w: Vec<&str> = vec_new(); let s = string_from(..); vec_push(w, &s); return 0` 中
        // 持有者 w 一直活到 drop(w)（在 s 之后析构：s 声明在 w 后）→ 误报「无法析构 s」。
        // 显式 `drop(s)` 对 s 的冲突仍由 check_drop 探针直接判（不依赖活跃性）；holder 的析构本身不访问借用。
        Statement::Drop { .. } => {}
        Statement::Panic => {}
    }
    (uses, defs)
}

fn term_use(term: &Terminator) -> Vec<u32> {
    match term {
        Terminator::SwitchInt { discriminant, .. } => {
            l_mir::verify::used_locals_operand(discriminant)
                .into_iter()
                .map(|l| l.0)
                .collect()
        }
        Terminator::Return { value: Some(op) } => l_mir::verify::used_locals_operand(op)
            .into_iter()
            .map(|l| l.0)
            .collect(),
        Terminator::Goto { .. } | Terminator::Return { value: None } | Terminator::Unreachable => {
            Vec::new()
        }
    }
}

fn compute_nll(f: &MirFn, types: &TypeTable) -> NllLive {
    let n = f.blocks.len();
    let mut use_b: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    let mut def_b: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    let mut per_stmt: Vec<Vec<(Vec<u32>, Vec<u32>)>> = Vec::with_capacity(n);
    for (bi, block) in f.blocks.iter().enumerate() {
        let mut uds = Vec::with_capacity(block.stmts.len());
        for stmt in &block.stmts {
            let (uses, defs) = stmt_use_def(f, types, stmt);
            for u in &uses {
                use_b[bi].insert(*u);
            }
            for d in &defs {
                def_b[bi].insert(*d);
            }
            uds.push((uses, defs));
        }
        for u in term_use(&block.terminator) {
            use_b[bi].insert(u);
        }
        per_stmt.push(uds);
    }
    // 后向不动点：live_in[b] = use[b] ∪ (∪ live_in[succ] − def[b])
    let mut live_in: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    loop {
        let mut changed = false;
        for bi in (0..n).rev() {
            let mut out: BTreeSet<u32> = BTreeSet::new();
            for succ in successors(&f.blocks[bi].terminator) {
                if let Some(s) = live_in.get(succ.0 as usize) {
                    out.extend(s.iter().copied());
                }
            }
            let mut lin = use_b[bi].clone();
            for l in out {
                if !def_b[bi].contains(&l) {
                    lin.insert(l);
                }
            }
            if lin != live_in[bi] {
                live_in[bi] = lin;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // 每块：live_out = 后继 live_in 并集；逐语句反推 live_after[s] = 该语句之后的活跃集。
    let mut live_out: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    let mut live_after: Vec<Vec<BTreeSet<u32>>> = Vec::with_capacity(n);
    for bi in 0..n {
        let mut out: BTreeSet<u32> = BTreeSet::new();
        for succ in successors(&f.blocks[bi].terminator) {
            if let Some(s) = live_in.get(succ.0 as usize) {
                out.extend(s.iter().copied());
            }
        }
        let mut live = out.clone();
        let mut la: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); f.blocks[bi].stmts.len()];
        for si in (0..f.blocks[bi].stmts.len()).rev() {
            la[si] = live.clone();
            let (uses, defs) = &per_stmt[bi][si];
            let mut before = live.clone();
            for d in defs {
                before.remove(d);
            }
            for u in uses {
                before.insert(*u);
            }
            live = before;
        }
        live_out[bi] = out;
        live_after.push(la);
    }
    NllLive {
        live_in,
        live_out,
        live_after,
    }
}

/// GL-11b NLL：持有者是否「仍活跃或尚未定义」。
///
/// - `tmp` 临时持有者按语句作用域释放（既有语义，见直接插入处）；
/// - 持有者在 `live` 里 → 仍活跃，保留；
/// - 持有者尚未被赋值（`defined` 不含）→ 传递链在途（如 `t = (&s) as &str` 的 `t` 在
///   `_3 = ref _0` 时就登记了事实，但 `_2 = cast` 还没执行），**不能**按活跃性提前释放；
/// - 否则（已定义且不再活跃）→ 释放。
fn holder_is_tmp(f: &MirFn, h: u32) -> bool {
    f.locals
        .get(h as usize)
        .map(|l| l.name == "tmp")
        .unwrap_or(false)
}

fn holder_live_or_pending(
    f: &MirFn,
    live: &BTreeSet<u32>,
    defined: &BTreeSet<u32>,
    h: u32,
) -> bool {
    if holder_is_tmp(f, h) {
        return true;
    }
    if live.contains(&h) {
        return true;
    }
    !defined.contains(&h)
}

/// GAP-03 新批 R5/R6：引用值（`&T`/`&mut T`/`&str`/`&dyn Trait`/`&dyn Fn`）装进聚合/容器/字段/enum 载荷后的
/// 借用跟踪辅助。此前这些引用在 MIR 里只是聚合字段里的裸指针/胖指针，借用事实的持有者只是临时引用
/// （语句末即释放）→ `let d = &x as &dyn Trait; drop(x); d.m()`、`let g = f; d()`（R5）以及
/// `let w = R(&s); drop(s); w.r`、`let h = H2(&s as &str); drop(s); str_eq(h.t,..)`、`let o = Option::Some(&s); drop(s); match o {..}`、
/// `let e = E::A(&s); drop(s); match e {..}`、`let w = Rm(&mut s); s = ..; w.r`（R6）放行（悬垂；UAF）。
/// 把借用事实沿“引用创建 → 聚合/容器/字段/enum 载荷/局部”传播给真正持有它的局部（NLL：活到其最后一次使用）。
fn operand_place(op: &Operand) -> Option<&Place> {
    match op {
        Operand::Copy(p) | Operand::Move(p) => Some(p),
        Operand::Constant(_) => None,
    }
}

fn place_ty_of(f: &MirFn, p: &Place) -> Option<l_types::TyId> {
    let mut ty = f.locals.get(p.local.0 as usize)?.ty;
    for proj in &p.projections {
        ty = match proj {
            Projection::Field { ty, .. } => *ty,
            Projection::Index { elem, .. } => *elem,
            Projection::Deref { ty } => *ty,
        };
    }
    Some(ty)
}

/// 类型里是否（递归）含引用（`&T`/`&mut T`/`&str`/`&dyn`/切片；以及 struct/enum/数组/元组/Vec/Box/闭包 env
/// 里的引用）。用于把引用值的借用事实搬进容器/字段/enum 载荷时传播给持有者（R5 胖指针 + R6 全部引用）。
/// B7-R4：类型（递归）是否含 `Vec`——用于判断写地点是否可能 drop 旧 Vec 缓冲区（嵌套字段/结构体整体替换）。
fn ty_contains_vec(types: &TypeTable, ty: l_types::TyId, depth: u32) -> bool {
    if depth > 32 {
        return false;
    }
    match types.data(ty) {
        l_types::TyData::Vec(_) => true,
        l_types::TyData::Box(inner) => ty_contains_vec(types, *inner, depth + 1),
        l_types::TyData::Array { elem, .. } => ty_contains_vec(types, *elem, depth + 1),
        l_types::TyData::Tuple(items) => {
            items.iter().any(|t| ty_contains_vec(types, *t, depth + 1))
        }
        l_types::TyData::Struct(id) => types
            .struct_def(*id)
            .map(|d| {
                d.fields
                    .iter()
                    .any(|f| ty_contains_vec(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        _ => false,
    }
}

fn ty_contains_ref(types: &TypeTable, ty: l_types::TyId, depth: u32) -> bool {
    if depth > 32 {
        return false;
    }
    match types.data(ty) {
        l_types::TyData::Ref { .. } | l_types::TyData::Slice(_) => true,
        l_types::TyData::Array { elem, .. }
        | l_types::TyData::Vec(elem)
        | l_types::TyData::Box(elem) => ty_contains_ref(types, *elem, depth + 1),
        l_types::TyData::Tuple(items) => {
            items.iter().any(|t| ty_contains_ref(types, *t, depth + 1))
        }
        l_types::TyData::Struct(id) => types
            .struct_def(*id)
            .map(|d| {
                d.fields
                    .iter()
                    .any(|f| ty_contains_ref(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        l_types::TyData::Enum(id) => types
            .enum_def(*id)
            .map(|d| {
                d.variants.iter().any(|v| {
                    v.fields
                        .iter()
                        .any(|t| ty_contains_ref(types, *t, depth + 1))
                })
            })
            .unwrap_or(false),
        l_types::TyData::Closure { env, .. } => ty_contains_ref(types, *env, depth + 1),
        l_types::TyData::HashMap { key, value } => {
            ty_contains_ref(types, *key, depth + 1) || ty_contains_ref(types, *value, depth + 1)
        }
        _ => false,
    }
}

/// B5-R26：ref 局部的“最终被借用根”信息（重借用链改写用）。
#[derive(Clone)]
struct RefBase {
    root: u32,
    path: Vec<Segment>,
    ancestors: Vec<u32>,
    /// 最终根上的基础贷款是否含 `&mut`（`a = &mut v` true；`a = &v` false；重借用/复制继承并或上自身可变性）。
    base_mut: bool,
}

/// B6-R23（IR-43）：`vec_candidates` 的快照条目 `((vec 根, vec 前缀), 候选基列表)`。
type VecCandEntry = ((u32, Vec<Segment>), Vec<RefBase>);
/// B6-R23（IR-43）：`vec_candidates` 快照（复制/传播时用）。
type VecCandSnapshot = Vec<VecCandEntry>;

/// B7-R15（新发现 P0 候选，IR-59 候选）：**闭包 env 对具名 `&mut` 局部的捕获是复制**（未 move、未建借用事实）——
/// 捕获后原 `&mut` 局部仍可使用，且同一局部可被多个闭包捕获 → 与 env 中的 `&mut` 同时活（别名 FN；rustc 移动/
/// 逐闭包借入后拒）。规则（保守）：① 同一具名 `&mut` 局部被第二个闭包捕获 → 拒；② 捕获后任何对该局部的使用
/// （`*q` 写/读、`g(q)` 传参等；同块捕获前使用允许）→ 拒。字段/元素捕获（`w.r`/`sv.v[0]`）不在此规则。
fn check_closure_mut_capture(
    f: &MirFn,
    fns: &[MirFn],
    types: &TypeTable,
    diags: &mut Vec<Diagnostic>,
) {
    let has_closure = f.blocks.iter().any(|b| {
        b.stmts.iter().any(|s| {
            matches!(
                s,
                Statement::Assign {
                    value: Rvalue::Aggregate { ty, .. },
                    ..
                } if matches!(types.data(*ty), l_types::TyData::Closure { .. })
            )
        })
    });
    if !has_closure {
        return;
    }
    // B9-R32（P36；D318 新 FP）：闭包 env 实际捕获是**按路径**的（Rust 2021 不相交捕获）。
    // 这里为每个闭包聚合语句 `(bi,si)` 计算「env 字段 → (捕获源根, 闭包体字段前缀)」，
    // 供捕获后使用检查按路径重叠判定（只拒与闭包实际读取字段重叠的使用；如闭包读 `sa.arr`，
    // 之后移动不相交 `sa.w` → 允；写 `sa.arr` / 移动 `sa.w`（闭包读它）→ 仍拒）。
    let mut closure_paths: ClosureCapturePaths = HashMap::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            let Statement::Assign {
                value: Rvalue::Aggregate { ty, fields },
                ..
            } = stmt
            else {
                continue;
            };
            if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                continue;
            }
            let Some(env_place) = fields.iter().rev().find_map(operand_place) else {
                continue;
            };
            let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) else {
                continue;
            };
            let Some(body) = fns.get(fid.0 as usize) else {
                continue;
            };
            let mut env_fields: Option<&Vec<Operand>> = None;
            for b2 in &f.blocks {
                for s2 in &b2.stmts {
                    if let Statement::Assign {
                        place,
                        value: Rvalue::Aggregate { fields: ef, .. },
                    } = s2
                    {
                        if place.local.0 == env_place.local.0 && place.projections.is_empty() {
                            env_fields = Some(ef);
                        }
                    }
                }
            }
            let Some(ef) = env_fields else {
                continue;
            };
            let body_paths = closure_capture_paths_deep(body, fns, types, 0);
            let mut out: Vec<(u32, Vec<String>)> = Vec::new();
            for (i, op) in ef.iter().enumerate() {
                let Some(src) = operand_place(op) else {
                    continue;
                };
                let mut added = false;
                for (ci, path) in &body_paths {
                    if *ci == i {
                        out.push((src.local.0, path.clone()));
                        added = true;
                    }
                }
                if !added {
                    out.push((src.local.0, Vec::new()));
                }
            }
            closure_paths.insert((bi, si), out);
        }
    }
    // B7-R28：`&mut` 引用局部 → 根局部（`r = &mut z1`；传递 `r2 = &mut *r` → r → z1）
    let mut ref_root: HashMap<u32, u32> = HashMap::new();
    for block in &f.blocks {
        for stmt in &block.stmts {
            if let Statement::Assign {
                place,
                value: Rvalue::Ref { place: rp, .. },
            } = stmt
            {
                if place.projections.is_empty() {
                    ref_root.insert(place.local.0, rp.local.0);
                }
            }
        }
    }
    // B8-R2：**含 &mut 的聚合**（`w = WR(&mut z1)` / `o = O(WR(&mut z1))` / `WR2(&mut z1,&mut z2)`）→ 全部根集合；
    // 闭包捕获 w/o 时，根写/读在闭包存活窗口内也要拒（R28 只追 `&mut` 引用局部，C1/C2/C4/C7 旧允 FN；C12 env 同根）。
    let mut agg_roots: HashMap<u32, Vec<u32>> = HashMap::new();
    let resolve_root = |mut x: u32| -> u32 {
        let mut seen: Vec<u32> = Vec::new();
        while let Some(&n) = ref_root.get(&x) {
            if seen.contains(&x) || n == x {
                break;
            }
            seen.push(x);
            x = n;
        }
        x
    };
    for block in &f.blocks {
        for stmt in &block.stmts {
            if let Statement::Assign {
                place,
                value: Rvalue::Aggregate { ty, fields },
            } = stmt
            {
                if !place.projections.is_empty()
                    || !ty_contains_mut_ref(types, *ty, 0)
                    || ty_contains_vec(types, *ty, 0)
                {
                    continue;
                }
                let mut rs: Vec<u32> = Vec::new();
                for fld in fields {
                    if let Some(p) = operand_place(fld) {
                        if let Some(&r) = ref_root.get(&p.local.0) {
                            let rr = resolve_root(r);
                            if !rs.contains(&rr) {
                                rs.push(rr);
                            }
                        } else if let Some(v) = agg_roots.get(&p.local.0) {
                            for r in v {
                                if !rs.contains(r) {
                                    rs.push(*r);
                                }
                            }
                        }
                    }
                }
                if !rs.is_empty() {
                    agg_roots.insert(place.local.0, rs);
                }
            }
        }
    }
    let roots_of = |l: u32| -> Vec<u32> {
        if let Some(v) = agg_roots.get(&l) {
            v.clone()
        } else if ref_root.contains_key(&l) {
            vec![resolve_root(l)]
        } else {
            Vec::new()
        }
    };
    // ① env 内层聚合 temp → 捕获的具名 &mut 局部 (local, name)
    let mut env_of: HashMap<u32, Vec<(u32, String)>> = HashMap::new();
    let mut env_stmt: HashMap<u32, (usize, usize)> = HashMap::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            let Statement::Assign { place, value } = stmt else {
                continue;
            };
            if !is_internal_name(f, place) {
                continue;
            }
            let Rvalue::Aggregate { ty, fields } = value else {
                continue;
            };
            if matches!(types.data(*ty), l_types::TyData::Closure { .. })
                || !ty_contains_mut_ref(types, *ty, 0)
            {
                continue;
            }
            // B7-R28：闭包 env（含 &mut 的聚合）里两个字段根相同 → 两个独占别名（N2：同时捕获 `z1` 与 `r:&mut z1`）。
            let mut roots: Vec<u32> = Vec::new();
            for fld in fields {
                if let Some(p) = operand_place(fld) {
                    for r in roots_of(p.local.0) {
                        roots.push(r);
                    }
                }
            }
            roots.sort_unstable();
            if roots.windows(2).any(|w| w[0] == w[1]) {
                diags.push(
                    Diagnostic::error(
                        codes::BORROW_CONFLICT,
                        f.span,
                        "闭包环境含多个指向同一处的 `&mut`（如同时捕获 `z1` 与 `r:&mut z1`/含 `&mut` 的聚合）——会得到两个独占别名",
                    )
                    .with_help(
                        "不要在同一闭包 env 里重复捕获同一处（同时捕获根与该根的 `&mut` 引用/含 `&mut` 聚合）；只捕获其一，或改用 `&mut *r` 显式重借用",
                    ),
                );
            }
            let mut caps = Vec::new();
            for fld in fields {
                if let Some(p) = operand_place(fld) {
                    if p.projections.is_empty()
                        && !is_internal_name(f, p)
                        && place_ty_of(f, p).is_some_and(|ty| {
                            matches!(types.data(ty), l_types::TyData::Ref { mutable: true, .. })
                                || (ty_contains_mut_ref(types, ty, 0)
                                    && !ty_contains_vec(types, ty, 0))
                        })
                    {
                        caps.push((p.local.0, render_place(p, f)));
                    } else if p.projections.is_empty() && is_internal_name(f, p) {
                        // B10-R14（A57 收紧）：FnMut 闭包写 env 字段时 lowering 把捕获源降低为临时 `&mut` 引用
                        // （`_t = ref mut sa`；env 字段是 `_t`）→ 旧 caps 检测因“内部名”跳过 → 捕获窗口/根规则
                        // 不登记该聚合 → 外部写根 `p5.a` 漏检（A57：Man 允/Rust E0506）。这里把临时 `&mut` 引用
                        // 解析回其**具名聚合目标**（`sa`），使根规则覆盖聚合内 `&mut` 字段根（p1..p6）。
                        let mut target: Option<u32> = None;
                        for b3 in &f.blocks {
                            for s3 in &b3.stmts {
                                if let Statement::Assign {
                                    place: tp,
                                    value:
                                        Rvalue::Ref {
                                            place: rp,
                                            mutable: true,
                                            ..
                                        },
                                } = s3
                                {
                                    if tp.local.0 == p.local.0
                                        && tp.projections.is_empty()
                                        && rp.projections.is_empty()
                                        && !is_internal_name(f, rp)
                                    {
                                        target = Some(rp.local.0);
                                    }
                                }
                            }
                        }
                        if let Some(tgt) = target {
                            caps.push((tgt, local_name(f, tgt)));
                        }
                    }
                }
            }
            if !caps.is_empty() {
                env_of.insert(place.local.0, caps);
                env_stmt.insert(place.local.0, (bi, si));
            }
        }
    }
    if env_of.is_empty() {
        return;
    }
    // ② 闭包聚合：字段 env temp → 捕获事件；重复捕获 → 拒
    type CapInfo = ((usize, usize), (usize, usize), String, u32);
    let mut captured: HashMap<u32, CapInfo> = HashMap::new();
    // B10-R4（A13）：闭包局部 → body fid / 是否纯只读体；供“捕获后共享读同路径”放行判定。
    let mut cl_body: HashMap<u32, u32> = HashMap::new();
    let mut cl_readonly: HashMap<u32, bool> = HashMap::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            let Statement::Assign { place, value } = stmt else {
                continue;
            };
            let cl = place.local.0;
            let Rvalue::Aggregate { ty, fields } = value else {
                continue;
            };
            if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                continue;
            }
            if let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) {
                if let Some(body) = fns.get(fid.0 as usize) {
                    cl_body.insert(cl, fid.0);
                    cl_readonly.insert(cl, closure_body_is_pure_read(body, fns, types, 0));
                }
            }
            for fld in fields {
                let Some(p) = operand_place(fld) else {
                    continue;
                };
                let Some(caps) = env_of.get(&p.local.0) else {
                    continue;
                };
                for (q, name) in caps {
                    if captured.contains_key(q) {
                        diags.push(
                            Diagnostic::error(
                                codes::BORROW_CONFLICT,
                                f.span,
                                format!(
                                    "`{name}`（`&mut` 局部或含 `&mut` 的值）已被闭包捕获；不能再次被另一个闭包捕获——两个 env 各持一份 `&mut`，会得到两个独占别名"
                                ),
                            )
                            .with_help(
                                "捕获后不要再使用该 `&mut` 局部，也不要让多个闭包捕获它；先在闭包内用 `&mut *q` 显式重借用",
                            ),
                        );
                        continue;
                    }
                    let eb = env_stmt.get(q).copied().unwrap_or((bi, si));
                    captured.insert(*q, ((bi, si), eb, name.clone(), cl));
                }
            }
        }
    }
    if captured.is_empty() {
        return;
    }
    // ③ 捕获后的使用——**仅闭包存活期间**（捕获后、闭包最后一次使用前）再用 q 拒；
    // B8-R7：闭包最后一次使用之后再用 q（`c(0); *r=8`）Rust NLL 允（T1/T4/T9；旧版一律拒 → FP）。
    for (q, ((cb, cs), (eb, es), name, cl)) in &captured {
        // 闭包别名链（Use 复制/移动）与最后一次使用（同 R28）。
        let mut aliases: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
        aliases.insert(*cl);
        loop {
            let mut changed = false;
            for block in &f.blocks {
                for stmt in &block.stmts {
                    if let Statement::Assign {
                        place,
                        value: Rvalue::Use(p),
                    } = stmt
                    {
                        if place.projections.is_empty()
                            && p.projections.is_empty()
                            && aliases.contains(&p.local.0)
                            && aliases.insert(place.local.0)
                        {
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let mut last = (*cb, *cs);
        for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                let (uses, _) = stmt_use_def(f, types, stmt);
                if uses.iter().any(|a| aliases.contains(a)) && (bi, si) > last {
                    last = (bi, si);
                }
            }
        }
        let mut bad: Option<(usize, usize, String)> = None;
        for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                let pos = (bi, si);
                if pos <= (*eb, *es) || pos > last {
                    continue; // 捕获前 / 闭包最后一次使用后（NLL）→ 允
                }
                let (uses, _defs) = stmt_use_def(f, types, stmt);
                if !uses.contains(q) {
                    continue;
                }
                // B9-R32：捕获源是含 `&mut` 的聚合（`sa`）时按闭包体实际捕获路径判定；
                // 裸 `&mut` 引用局部（`r`）保持整根拒绝（env 复制 `&mut` 别名风险最高）。
                if local_is_aggregate(f, types, *q) {
                    let cap_paths: Vec<Vec<String>> = closure_paths
                        .get(&(*cb, *cs))
                        .map(|v| {
                            v.iter()
                                // B10-R22（A55 收紧）：FnMut 写 env 字段时 env 捕获源是临时 `&mut` 引用（`_t = ref mut sa`），
                                // closure_paths 以 `_t` 为键；R14 已把捕获源映射回具名聚合 `sa`（q=sa）。这里同样接受
                                // 「`_t` 经 ref_root 指向 q」的条目，使捕获窗口按**闭包实际写的路径**判定（A55：
                                // 闭包写 `sa.arr…` 时移出/读/写不相交 `sa.w` → 允，与 Rust 2021 不相交捕获一致）；
                                // 同路径访问仍冲突（A15_5/A15_7 等保持拒）。
                                .filter(|(r, _)| {
                                    r == q || (ref_root.contains_key(r) && resolve_root(*r) == *q)
                                })
                                .map(|(_, p)| p.clone())
                                .collect()
                        })
                        .unwrap_or_default();
                    let cap_paths = if cap_paths.is_empty() {
                        vec![Vec::new()]
                    } else {
                        cap_paths
                    };
                    let mut use_paths = stmt_paths_for_root(f, stmt, *q);
                    if use_paths.is_empty() {
                        use_paths.push(Vec::new());
                    }
                    let conflict = use_paths
                        .iter()
                        .any(|p| cap_paths.iter().any(|c| paths_overlap(p, c)));
                    if !conflict {
                        continue;
                    }
                    // B10-R4（A13）：闭包体**纯只读**（无写/移出/调用/可变借用）且闭包外该语句是
                    // **只读场所读**（`let t = sa.w.inner.r.a`）→ 与只读闭包共享读兼容（Rust 允）→ 放行；
                    // 闭包外写/移出/可变借用仍拒；闭包体有写（FnMut）时仍拒。
                    let ro_cl = cl_readonly.get(cl).copied().unwrap_or(false);
                    if ro_cl && stmt_is_readonly_root_use(f, types, stmt, *q) {
                        continue;
                    }
                }
                let txt = match stmt {
                    Statement::Assign { place, .. } => render_place(place, f),
                    _ => String::new(),
                };
                bad = Some((bi, si, txt));
                break;
            }
            if bad.is_some() {
                break;
            }
        }
        if let Some((_b, _s, txt)) = bad {
            diags.push(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!(
                        "`{name}`（`&mut` 局部或含 `&mut` 的值）已被闭包捕获（env 复制了一份含 `&mut` 的值）：闭包仍存活期间（捕获后、最后一次使用前）再使用它（如写 `{txt}`）会与闭包 env 中的 `&mut` 别名冲突"
                    ),
                )
                .with_help(
                    "闭包最后一次使用之后可再用该局部（NLL）；存活期间如需在闭包外继续用，先在闭包内用 `&mut *q` 显式重借用，或不要让闭包捕获它",
                ),
            );
        }
    }
    // B7-R28：闭包捕获 `&mut` 引用局部 q（根 root）→ **闭包存活窗口内**（q 定义后、闭包最后一次使用前）写/读 root 拒：
    // N1 `r=&mut z1; c=||*r=7; z1=5; c(0)`、N2、N14 `r=&mut z1; z1=5; c=...`、N17 `r2=&mut *r` 两级、N18 循环内；
    // 允许：N5 闭包未使用后写根、N9/N9b 调用后写根（NLL，Rust 允）；N6/N7/N10/N13 既有拒保持；root 在 q 定义前写允。
    for (q, ((_cb, _cs), (eb, es), name, cl)) in &captured {
        // B10-R14（A57 收紧）：捕获源可能是「指向含 `&mut` 聚合的临时 `&mut` 引用」（FnMut 写 env 字段时 lowering 发
        // `_t = ref mut sa`；old：roots_of(_t)=[sa] → 外部写根 `p5.a` 不冲突 → Man 允/Rust E0506 的 A57 漏检）。
        // 收紧：若 q 是 ref→聚合，根集合取该聚合的 `&mut` 字段根（p1..p6），使闭包存活期外部写根被拒；
        // 只读闭包（捕获整根 sa）仍走 roots_of(sa)=p1..p6，行为不变。
        let roots = if let Some(v) = ref_root
            .get(q)
            .and_then(|_m| agg_roots.get(&resolve_root(*q)))
            .cloned()
        {
            v
        } else {
            roots_of(*q)
        };
        let _ = &roots;
        if roots.is_empty() {
            continue;
        }
        let mut aliases: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
        aliases.insert(*cl);
        loop {
            let mut changed = false;
            for block in &f.blocks {
                for stmt in &block.stmts {
                    if let Statement::Assign {
                        place,
                        value: Rvalue::Use(p),
                    } = stmt
                    {
                        if place.projections.is_empty()
                            && p.projections.is_empty()
                            && aliases.contains(&p.local.0)
                            && aliases.insert(place.local.0)
                        {
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let mut start: (usize, usize) = (*eb, *es);
        for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                if let Statement::Assign { place, value } = stmt {
                    let is_def = matches!(value, Rvalue::Ref { .. } | Rvalue::Aggregate { .. });
                    if is_def && place.projections.is_empty() && place.local.0 == *q {
                        start = (bi, si);
                    }
                }
            }
        }
        let mut last = start;
        for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                let (uses, _) = stmt_use_def(f, types, stmt);
                if uses.iter().any(|u| aliases.contains(u)) && (bi, si) > last {
                    last = (bi, si);
                }
            }
        }
        let mut bad = false;
        'outer: for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                let pos = (bi, si);
                if pos <= start || pos > last {
                    continue;
                }
                let (uses, defs) = stmt_use_def(f, types, stmt);
                if roots.iter().any(|r| uses.contains(r) || defs.contains(r)) {
                    bad = true;
                    break 'outer;
                }
            }
        }
        if bad {
            diags.push(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!(
                        "闭包捕获了 `{name}`（含 `&mut` 的值/引用，根 {}）；闭包存活期间（含调用前）又被写/读 {}——闭包 env 持有该 `&mut` 别名",
                        roots
                            .iter()
                            .map(|r| format!("`{}`", local_name(f, *r)))
                            .collect::<Vec<_>>()
                            .join("、"),
                        roots
                            .iter()
                            .map(|r| format!("`{}`", local_name(f, *r)))
                            .collect::<Vec<_>>()
                            .join("、")
                    ),
                )
                .with_help(
                    "闭包捕获 `&mut` 引用后、并在其最后一次使用前，不要再写/读被借根；先把闭包调用完（NLL）或缩小作用域",
                ),
            );
        }
    }
}

/// B8-R18：持有者 `h` 在 `call_pos` 之后是否仍活跃——后续语句有使用，或位于 `nll.live_after[call]`
///（循环回边/分支；接收者两阶段保留/共享重借用豁免用）。
fn holder_used_after_call(
    f: &MirFn,
    types: &TypeTable,
    nll: &NllLive,
    h: u32,
    call_pos: (usize, usize),
) -> bool {
    for (bj, block2) in f.blocks.iter().enumerate() {
        for (sj, stmt2) in block2.stmts.iter().enumerate() {
            if (bj, sj) <= call_pos {
                continue;
            }
            let (uses2, _) = stmt_use_def(f, types, stmt2);
            if uses2.contains(&h) {
                return true;
            }
        }
    }
    nll.live_after
        .get(call_pos.0)
        .and_then(|v| v.get(call_pos.1))
        .is_some_and(|l| l.contains(&h))
}

fn check_fn(
    f: &MirFn,
    fns: &[MirFn],
    types: &TypeTable,
    diags: &mut Vec<Diagnostic>,
    inherited_caps: &BTreeSet<usize>,
) {
    let n = f.blocks.len();
    if n == 0 {
        return;
    }
    // B5-R8（GAP-25）：**借用检查平凡快路径**——全部局部/参数/返回类型平凡（无 owned/引用/指针/容器/闭包/能力；
    // 判定见 `move_check::is_trivial_ty`）⇒ 无 `Rvalue::Ref` 可产生、无借用事实/冲突，直接返回。
    // readall 40k 全 i64：borrow 段跳过（~0.04s→0）；有引用/能力/Box/容器/闭包即走完整检查。
    if f.locals
        .iter()
        .all(|l| crate::move_check::is_trivial_ty(types, l.ty, 0))
        && f.params.iter().all(|p| {
            f.locals
                .get(p.0 as usize)
                .is_some_and(|l| crate::move_check::is_trivial_ty(types, l.ty, 0))
        })
        && crate::move_check::is_trivial_ty(types, f.ret, 0)
    {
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
                let mut add = |from: u32, to: u32| {
                    pass_edges.entry(from).or_default().push(to);
                };
                match value {
                    Rvalue::StrFromString {
                        string: Operand::Copy(p) | Operand::Move(p),
                        ..
                    } => add(p.local.0, place.local.0),
                    // 只沿「转成引用」的 Cast（`&String as &str`）；转裸指针（`&node as *const Node`）
                    // 不传播——否则 `node.next = &node as *const Node` 会把 `&node` 事实挂到 node 上误报。
                    Rvalue::Cast {
                        operand: Operand::Copy(p) | Operand::Move(p),
                        ty,
                        ..
                    } if matches!(types.data(*ty), l_types::TyData::Ref { .. }) => {
                        add(p.local.0, place.local.0)
                    }
                    // GAP-03 新批 R5/R6：引用值装进聚合（`&x as &dyn Trait`/`&closure as &dyn Fn`、`R(&s)`、
                    // `H2(&s as &str, ..)`、`E::A(&s)`、`Option::Some(&s)`、`[&s, ..]`、`( &s, ..)`、
                    // `Holder(&c as &dyn Op)`、含引用字段的 struct 拷贝…）——操作数（临时引用/含引用聚合）
                    // 的借用事实传给目标局部。
                    Rvalue::Aggregate { ty, fields } if ty_contains_ref(types, *ty, 0) => {
                        for fld in fields {
                            if let Some(p) = operand_place(fld) {
                                if place_ty_of(f, p).is_some_and(|t| ty_contains_ref(types, t, 0)) {
                                    add(p.local.0, place.local.0);
                                }
                            }
                        }
                    }
                    // 引用值存入 Vec（`vec_push(v, &s)`/`vec_push(v, d)`/`vec_set/vec_insert`）：容器是
                    // `vec` 操作数，赋值目标是返回值（usize/()）——事实挂到 `vec` 的根局部。
                    Rvalue::VecPush { vec, value, .. }
                    | Rvalue::VecSet { vec, value, .. }
                    | Rvalue::VecInsert { vec, value, .. } => {
                        if let Some(p) = operand_place(value) {
                            if place_ty_of(f, p).is_some_and(|t| ty_contains_ref(types, t, 0))
                                && place_ty_of(f, vec).is_some_and(|t| ty_contains_ref(types, t, 0))
                            {
                                add(p.local.0, vec.local.0);
                            }
                        }
                    }
                    // B5-R16：`vec_extend(v, xs)`——`xs` 是 `&[T]` 视图；引用元素 Vec 的视图事实挂到 `v` 根。
                    Rvalue::VecExtend { vec, src, .. } => {
                        if let Some(p) = operand_place(src) {
                            if place_ty_of(f, p).is_some_and(|t| ty_contains_ref(types, t, 0))
                                && place_ty_of(f, vec).is_some_and(|t| ty_contains_ref(types, t, 0))
                            {
                                add(p.local.0, vec.local.0);
                            }
                        }
                    }
                    // 引用值存进 Box（`box_new(d)`）：目标是 Box 局部。
                    Rvalue::BoxNew { value: v, .. } | Rvalue::BoxTryNew { value: v, .. } => {
                        if let Some(p) = operand_place(v) {
                            if place_ty_of(f, p).is_some_and(|t| ty_contains_ref(types, t, 0))
                                && place_ty_of(f, place)
                                    .is_some_and(|t| ty_contains_ref(types, t, 0))
                            {
                                add(p.local.0, place.local.0);
                            }
                        }
                    }
                    // 引用值复制/写进字段（`let w2 = w`、`h.r = &s`、`let x = w.r`、`let d2 = d` 等）。
                    // B5-R23（GAP-03 缺陷修复）：普通引用局部拷贝 `let q = r` / `q = r` **也传播**（旧实现把
                    // 「两侧都是直接瘦 Ref、无投影、非胖指针」排除在外 → `let b: &String = a; s = ...; string_len(b)`
                    // / `let t: &[i64] = s; vec_push(v,..); t[0]` 悬垂不报）。共享引用复制是合法别名：把借用事实
                    // 沿 `p → place` 传给下游持有者，借用到 b 的最后一次使用（NLL）；`&mut` 直接复制另在下方拒绝。
                    Rvalue::Use(p) => {
                        if let (Some(src_ty), Some(dst_ty)) =
                            (place_ty_of(f, p), place_ty_of(f, place))
                        {
                            if ty_contains_ref(types, src_ty, 0)
                                && ty_contains_ref(types, dst_ty, 0)
                            {
                                add(p.local.0, place.local.0);
                            }
                        }
                    }
                    // match/解构从枚举载荷取出引用（`E::A(r) => ...`、`Option::Some(r)`）：事实跟到绑定局部。
                    Rvalue::EnumPayload { place: src, .. }
                        if place_ty_of(f, place).is_some_and(|t| ty_contains_ref(types, t, 0))
                            && place_ty_of(f, src)
                                .is_some_and(|t| ty_contains_ref(types, t, 0)) =>
                    {
                        add(src.local.0, place.local.0);
                    }
                    _ => {}
                }
            }
        }
    }
    // B5-R26（GAP-03 缺陷修复）：**重借用链的根贷款**——`let a: &mut Vec = &mut v; let b: &Vec = &*a;
    // vec_push(v, 2); use b` 旧允许（b 的事实 root=a，a 的贷款在重借用后 NLL 释放 → v 写不冲突）。
    // 修：静态求每个 ref 局部的「最终被借用根」（ref_bases：根局部、根路径、祖先 ref 链）；
    // 重借用 `b = &*a`/`&mut *a` 的借用事实改挂到**最终根**（root=v，path=a 的根路径+余下投影），
    // 并记 `ancestors=[a,...]`。这样 b 存活期间写/移/析构 v 会与 b 的事实（root=v）冲突；
    // 创建时与“经派生引用访问”时排除祖先持有者事实（同一条贷款，不自冲突）。
    // B5-R28（GAP-03 续）：**`&mut T` 参数的基础贷款**——参数无本地最终根（`ref_bases[a]` 未知）→
    // `let b = &*a; let c = b; vec_push(a, 2); use c` / `let b = &mut *a; let c = &mut *b; *a = 5`
    // 等经参数重借用的链漏判（b 的事实 root=a，写 `*a` 时 b 的贷款已随 b 最后使用释放）。
    // 修：对“被经 Deref 重借用的 `&mut T` 参数”登记抽象根 = 参数自身（path=[]、base_mut=true），
    // 并在函数入口放一条**合成基贷款事实**（root=a、path=[]、Mut、holder=a；NLL：a 不再活跃即释放），
    // 于是 `&*a`/`&mut *a`/`&mut a.x` 的重借事实改挂 root=a + 祖先链，写/读 `*a` 与派生事实冲突。
    // 仅影响有此类重借用的 `&mut` 参数（其余函数/参数行为不变）。
    let mut param_base: Vec<u32> = Vec::new();
    for prm in &f.params {
        let local = prm.0;
        let is_mut_ref = f.locals.get(local as usize).is_some_and(|l| {
            matches!(types.data(l.ty), l_types::TyData::Ref { mutable: true, .. })
        });
        if !is_mut_ref {
            continue;
        }
        let mut reborrowed = false;
        'scan: for block in &f.blocks {
            for stmt in &block.stmts {
                if let Statement::Assign {
                    value: Rvalue::Ref { place: rp, .. },
                    ..
                } = stmt
                {
                    if rp.local.0 == local
                        && matches!(rp.projections.first(), Some(Projection::Deref { .. }))
                    {
                        reborrowed = true;
                        break 'scan;
                    }
                }
            }
        }
        if reborrowed {
            param_base.push(local);
        }
    }
    // B6-R27：引用局部重赋值候选基（直写/条件分支写）：条件重赋 → 多基（写任一候选/旧值拒）；
    // 必经直写 → 覆盖为最后基并重置候选（旧值可写，M0b）。
    let mut ref_candidates: HashMap<u32, Vec<RefBase>> = HashMap::new();
    let mut ref_bases: HashMap<u32, Option<RefBase>> = param_base
        .iter()
        .map(|&l| {
            (
                l,
                Some(RefBase {
                    root: l,
                    path: Vec::new(),
                    ancestors: Vec::new(),
                    base_mut: true,
                }),
            )
        })
        .collect();
    // B6-R2：**多基引用字段**——聚合（struct/tuple/array）里的每个引用字段各自持有不同基贷款时，
    // R1 的 holder_base 会因“多基歧义”回退旧行为（`struct P { a: &mut i64, b: &mut i64 }` 的
    // `&mut *w.a`/`&mut *w.b` 写根漏）。这里在扫语句时记录 `(目标局部, 字段前缀) → 字段基贷款`，
    // 供创建期按前缀解析（字段前缀用 `{:?}` 串作 key，避免 Segment 未实现 Hash 的改动）。
    let mut field_base: HashMap<(u32, Vec<Segment>), RefBase> = HashMap::new();
    // B6-R4：枚举变体 payload 基贷款——`let e = E::A(&mut x)` 聚合赋值按 (e, 变体, payload 下标) 记录基；
    // match 绑定 `E::A(r)`（`EnumPayload` 赋给 ref 局部 r）继承该基 → `&mut *r` 重借改挂 x。
    // B6-R8：值改为 Vec<(内层前缀, 基)>——嵌套 payload（`E::A(Inner)` 里 `Inner.r`）可带内层前缀。
    let mut enum_base: EnumBaseMap = HashMap::new();
    // B6-R3：聚合字段列表（目标、字段前缀、基）——创建事实后给对应事实标 `holder_path`，供 `*w.a`/`*w.b` 读写映射。
    let mut field_list: Vec<(u32, Vec<Segment>, RefBase)> = Vec::new();
    // B6-R5：**数组元素 / Vec 元素**按元素下标记基——数组按聚合下标 `[Field("#i")]`；Vec 在入口块按
    // `vec_push` 推入序号 `[Field("#i")]`（`vec_push(v,&mut a)` 第 0 个 → #0）。非入口块 push / 重赋 /
    // VecNew 重置；动态下标（常量下标缺失）→ `[Index]` key（混合基不映射，回退旧行为/保守）。
    // B6-R8：Vec 映射键改为 `(根局部, 字段前缀)`——支持结构体字段里的 Vec（`vec_push(s.v, &mut a)` → `[Field v, #0]`）。
    let mut vec_next: HashMap<(u32, Vec<Segment>), u32> = HashMap::new();
    let mut vec_ambig: BTreeSet<(u32, Vec<Segment>)> = BTreeSet::new();
    // B6-R23（IR-43）：条件/循环块（非直线）`vec_push` 的**候选元素基**——同一 Vec 可能有多个候选
    //（`if c { push a } else { push b }`）；经该 Vec 元素重借用时保守改挂**全部候选基 + 整 Vec 代理**
    //（复用 R14 dyn_whole/dyn_elem_bases），使写任一候选基都与活跃重借用冲突（修条件多候选 FN）。
    let mut vec_candidates: HashMap<(u32, Vec<Segment>), Vec<RefBase>> = HashMap::new();
    // B6-R15：记录「当前值来自 VecNew 的局部」——把 `v = vec_new()`（lowering 为 `_t = vec_new(); v = _t`）
    // 视同 Vec 重置（清旧元素映射、推入计数归 0），而不是走通用 Vec 赋值（歧义、残留旧映射）。
    let mut fresh_vec: BTreeSet<u32> = BTreeSet::new();
    // B6-R20/R-12：**直线块**判定——非入口块若在“所有通向正常 Return 的路径上都必经”（避开它就无法到达任何
    // Return；panic/unreachable 分支不算）且只有一个前驱，则把其中的 `vec_push` 也按推入序号记元素基
    //（如 `let q=&mut *v[0];` 的越界检查把后续代码放在 bb2：bb0 switch → bb1 panic / bb2 直线；此前
    // 非入口块一律标歧义，导致同函数后续 R18 字段到字段移动丢映射 → 旧 a3 误报）。
    // 条件分支/循环中可能不执行的块仍有正常 Return 路径可绕开 → 不纳入（保守歧义）。
    let mut straight_blocks: BTreeSet<usize> = BTreeSet::new();
    // B6-R25：**必经块**（避开它无法到达任何 Return → 每条路径都执行；如 if/else 汇聚后的 join，即使 preds>1）。
    // 条件分支块（then/else/循环体）可被绕开 → 不在必经集；R25 的条件移动候选只对“非必经块”启用，
    // 必经 join 上的 `sa.v=sb.v` 仍按无条件覆盖（清旧候选/精确映射）处理——避免把已覆盖的旧值误报（R24 回归）。
    let mut mandatory_blocks: BTreeSet<usize> = BTreeSet::new();
    {
        let nblk = f.blocks.len();
        let mut preds: Vec<usize> = vec![0; nblk];
        for blk in &f.blocks {
            for succ in successors(&blk.terminator) {
                if (succ.0 as usize) < nblk {
                    preds[succ.0 as usize] += 1;
                }
            }
        }
        for (b, pred_count) in preds.iter().enumerate().skip(1) {
            // 避开 b 时能否到达任何 Return？
            let mut seen = vec![false; nblk];
            let mut stack = vec![0usize];
            let mut reaches_return = false;
            while let Some(cur) = stack.pop() {
                if seen[cur] || cur == b {
                    continue;
                }
                seen[cur] = true;
                if matches!(f.blocks[cur].terminator, Terminator::Return { .. }) {
                    reaches_return = true;
                    break;
                }
                for succ in successors(&f.blocks[cur].terminator) {
                    let s = succ.0 as usize;
                    if s < nblk && s != b && !seen[s] {
                        stack.push(s);
                    }
                }
            }
            if !reaches_return {
                mandatory_blocks.insert(b);
            }
            if !reaches_return && *pred_count <= 1 {
                straight_blocks.insert(b);
            }
        }
    }
    // B7-R1：元素槽直写替换旧值时，运行期按扫描期记录的旧基 root 杀旧贷款事实
    //（`vec_push(sv.v,&mut z)` 事实 holder=sv、holder_path 为空——R28 的 holder_path==key 杀不到）。
    let mut slot_old_roots: HashMap<(usize, usize), Vec<u32>> = HashMap::new();
    // B7-R10：记录「从 Vec 元素 / `vec_get` 复制出的临时 `&mut`」→ 容器根局部；随后经该临时**写**元素
    //（`*sv.v[0]=6`、`*vec_get(sv.v,0)=6`）时若容器有活跃元素借用 q → 拒（R1 兄弟根写拒 / rustc IndexMut 语义；
    // 修 HE/FB 旧允 FN）。数组字段不记（数组元素 disjoint，rustc 允兄弟写）。
    let mut vec_elem_temps: HashMap<u32, u32> = HashMap::new();
    // B7-R11：`vec_get` 临时 → 容器根 / 元素基 root（扫描期提示）；读 `*tmp` 时同元素 q 互斥。
    let mut vecget_container: HashMap<u32, u32> = HashMap::new();
    let mut vecget_elem: HashMap<u32, u32> = HashMap::new();
    // B7-R6：记录每个 `Ref` 创建点在**扫描期（程序点）**的字段/元素基解析结果。
    // 修 R5 记录的 S4/K14 保守 FP：`q=&mut *sa.a[0]` 早于 `sa.a=[&mut y,&mut w]` 时，创建期若查
    // **最终** field_base 会把 q 错挂到新根 y（与替换后的新事实 root=y 假冲突 → 拒合法代码）；
    // 扫描期 field_base 是 q 所在程序点的正确映射（旧根 z1），创建期优先用该提示。
    let mut scan_ref_base: HashMap<(usize, usize), (u32, RefBase)> = HashMap::new();
    // B7-R11：`vec_get(v, idx)` 在扫描期（程序点）的容器根与元素基 root——用于 `*vec_get(...)` 同元素读与 q 互斥。
    let mut scan_vecget_root: HashMap<(usize, usize), (u32, u32)> = HashMap::new();
    // B7-R18：`vec_get` 临时局部 → (容器根, 元素基 RefBase)（扫描期程序点）；`&mut *vec_get(v,i)` 重借用
    // 挂元素基 + 祖先 [容器]（否则容器替换/变更 `sv.v=sb.v`/`vec_push` 漏报 → 悬垂/UAF；XA/XB 旧允 FN）。
    let mut vecget_temp_origin: HashMap<u32, (u32, RefBase)> = HashMap::new();
    // B7-R19：`vec_get` 动态下标（索引不可常量解析）或常量无精确映射时，临时 → (容器根, Vec 前缀,
    // **扫描期程序点**元素基快照)；`&mut *vec_get(v,i)` 重借用走 R14 动态多基（整聚合代理 + 逐元素基）——
    // 否则容器替换/变更/元素写漏报（YA/YB/YC/YD 旧允 FN）。快照必须取扫描期：后续 `sv.v = nv` 会清映射。
    let mut vecget_dyn_origin: HashMap<u32, (u32, Vec<Segment>, Vec<RefBase>)> = HashMap::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            let Statement::Assign { place, value } = stmt else {
                continue;
            };
            let target = place.local.0;
            if let Rvalue::Ref { place: rp, .. } = value {
                if let Some(dpos) = rp
                    .projections
                    .iter()
                    .rposition(|p| matches!(p, Projection::Deref { .. }))
                {
                    if dpos > 0 {
                        let key = key_from_projections(&rp.projections[..dpos], f);
                        if let Some(hb) = field_base.get(&(rp.local.0, key)) {
                            scan_ref_base.insert((bi, si), (rp.local.0, hb.clone()));
                        }
                    }
                }
            }
            if let Rvalue::VecGet { vec, index, .. } = value {
                let all_fields = vec
                    .projections
                    .iter()
                    .all(|p| matches!(p, Projection::Field { .. }));
                // B7-R20：容器是 `&mut Vec<...>`/`&mut SV` 参数（`vec_get(v, i)`、`vec_get(sv.v, i)`）：
                // vec 地点投影为 `[Deref]` 或 `[Deref, Field...]`（或 `[Deref, Field v]`）；元素基未知 →
                // 记动态 origin（空快照；容器为 ref 局部时事实构建建代理 root=容器、祖先 [容器]）。
                let deref_param_fields = vec
                    .projections
                    .first()
                    .is_some_and(|p| matches!(p, Projection::Deref { .. }))
                    && vec
                        .projections
                        .iter()
                        .skip(1)
                        .all(|p| matches!(p, Projection::Field { .. }))
                    && f.locals.get(vec.local.0 as usize).is_some_and(|l| {
                        matches!(types.data(l.ty), l_types::TyData::Ref { mutable: true, .. })
                    });
                if !all_fields && !deref_param_fields {
                    // 其它 vec 地点（复杂投影）不支持
                } else if all_fields {
                    let cidx = match index {
                        Operand::Constant(l_mir::mir::ConstValue::Int { value, .. }) => {
                            Some(*value)
                        }
                        Operand::Copy(p) | Operand::Move(p) => const_local_value(f, p.local.0),
                        Operand::Constant(_) => None,
                    };
                    if let Some(i) = cidx {
                        let mut key: Vec<Segment> = Vec::new();
                        for p in &vec.projections {
                            if let Projection::Field { name, .. } = p {
                                key.push(Segment::Field(name.clone()));
                            }
                        }
                        key.push(Segment::Field(format!("#{i}")));
                        if let Some(hb) = field_base.get(&(vec.local.0, key)) {
                            scan_vecget_root.insert((bi, si), (vec.local.0, hb.root));
                            vecget_temp_origin.insert(target, (vec.local.0, hb.clone()));
                        }
                    }
                    // B7-R19/R20：**所有** vec_get 重借用都记动态 origin + 扫描期元素基快照（field_base ∪
                    // vec_candidates）——含常量下标：YD 显示「常量命中单元素」仍须兄弟根写拒（R1 K4/Rust 一致）。
                    {
                        let container = vec.local.0;
                        let mut prefix: Vec<Segment> = Vec::new();
                        for p in &vec.projections {
                            if let Projection::Field { name, .. } = p {
                                prefix.push(Segment::Field(name.clone()));
                            }
                        }
                        // **扫描期程序点快照**（容器下当前元素基；含非直线 push 的 vec_candidates）——
                        // 不能等事实构建时再查：后续 `sv.v = nv` 等会清映射（YA2 旧漏）。
                        let mut snap: Vec<RefBase> = Vec::new();
                        for ((g, k), eb) in field_base.iter() {
                            let elem_key = matches!(
                                k.last(),
                                Some(Segment::Field(n)) if n.starts_with('#')
                            );
                            if *g == container
                                && elem_key
                                && k.len() > prefix.len()
                                && k[..prefix.len()] == prefix[..]
                                && !snap.iter().any(|b| b.root == eb.root && b.path == eb.path)
                            {
                                snap.push(eb.clone());
                            }
                        }
                        if let Some(list) = vec_candidates.get(&(container, prefix.clone())) {
                            for eb in list {
                                if !snap.iter().any(|b| b.root == eb.root && b.path == eb.path) {
                                    snap.push(eb.clone());
                                }
                            }
                        }
                        vecget_dyn_origin.insert(target, (container, prefix, snap));
                    }
                } else {
                    // B7-R20：`&mut` 容器参数上的 `vec_get`（`vec_get(v, i)` / `vec_get(sv.v, i)`）：
                    // 元素基未知 → 记动态 origin（空快照）；前缀取 Deref 之后的 Field 段。
                    let container = vec.local.0;
                    let mut prefix: Vec<Segment> = Vec::new();
                    for p in vec.projections.iter().skip(1) {
                        if let Projection::Field { name, .. } = p {
                            prefix.push(Segment::Field(name.clone()));
                        }
                    }
                    vecget_dyn_origin.insert(target, (container, prefix, Vec::new()));
                }
            }
            // B6-R25（条件分支多次移动/覆盖）：非直线块内的字段/Vec/聚合赋值不能按“最后一条覆盖”精确映射
            //（`if c { sa.v=sb.v } else { sa.v=sc.v }` 会被后一条覆盖 → q 只挂最后分支 → 写较早分支值漏报）。
            // 改为：旧目标基 ∪ RHS 源基 记入 `vec_candidates`，清除精确映射 → 重借用走 R14 多基保守。
            let non_straight = bi != 0 && !mandatory_blocks.contains(&bi);
            // B6-R28：元素/下标目标赋值（`sv.v[0] = &mut x`、`sc.a[0] = ...`、`sv.v[idx] = ...`）——
            // 引用槽替换：直写更新该元素精确映射（旧值借用结束）；条件/动态/多源 → 旧基∪RHS 基记候选
            // （`(root,key)`；动态 `(root,prefix)`）并清精确映射 → 重借用走多基。
            if place
                .projections
                .iter()
                .any(|p| matches!(p, Projection::Index { .. }))
            {
                let root = target;
                let key = key_from_projections(&place.projections, f);
                let prefix = prefix_from_projections(&place.projections);
                let dynamic = key == vec![Segment::Index];
                let under = |k: &[Segment]| {
                    if dynamic {
                        k.len() > prefix.len() && k[..prefix.len()] == prefix[..]
                    } else {
                        k == key.as_slice()
                    }
                };
                let mut rhs: Vec<RefBase> = Vec::new();
                match value {
                    Rvalue::Ref {
                        place: p, mutable, ..
                    } => {
                        let rroot = p.local.0;
                        let rpath = path_of(p);
                        let root_is_ref = f.locals.get(rroot as usize).is_some_and(|l| {
                            matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                        });
                        if root_is_ref && matches!(rpath.first(), Some(Segment::Deref)) {
                            if let Some(Some(rb)) = ref_bases.get(&rroot) {
                                rhs.push(rb.clone());
                            } else if let Some(cs) = ref_candidates.get(&rroot) {
                                rhs.extend(cs.iter().cloned());
                            }
                        } else {
                            rhs.push(RefBase {
                                root: rroot,
                                path: rpath,
                                ancestors: Vec::new(),
                                base_mut: *mutable,
                            });
                        }
                    }
                    Rvalue::Use(p) if p.projections.is_empty() => {
                        let src = p.local.0;
                        if let Some(Some(rb)) = ref_bases.get(&src) {
                            rhs.push(rb.clone());
                        } else if let Some(cs) = ref_candidates.get(&src) {
                            rhs.extend(cs.iter().cloned());
                        }
                    }
                    Rvalue::Use(p) => {
                        let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                        if sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                            let sr = p.local.0;
                            for ((v2, k), b) in field_base.iter() {
                                if *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                    rhs.push(b.clone());
                                }
                            }
                            for (v2, k, b) in field_list.iter() {
                                if *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                    rhs.push(b.clone());
                                }
                            }
                            if let Some(c) = vec_candidates.get(&(sr, sp)) {
                                rhs.extend(c.iter().cloned());
                            }
                        }
                    }
                    _ => {}
                }
                let mut old: Vec<RefBase> = Vec::new();
                for ((v2, k), b) in field_base.iter() {
                    if *v2 == root && under(k) {
                        old.push(b.clone());
                    }
                }
                for (v2, k, b) in field_list.iter() {
                    if *v2 == root && under(k) {
                        old.push(b.clone());
                    }
                }
                let ck = if dynamic { prefix.clone() } else { key.clone() };
                if let Some(c) = vec_candidates.get(&(root, ck.clone())) {
                    old.extend(c.iter().cloned());
                }
                // B7-R1：记录该槽旧基 root（运行期槽替换时杀旧贷款事实）。
                {
                    let mut ors: Vec<u32> = Vec::new();
                    for b in &old {
                        if !ors.contains(&b.root) {
                            ors.push(b.root);
                        }
                    }
                    slot_old_roots.insert((bi, si), ors);
                }
                if non_straight || dynamic || rhs.len() > 1 {
                    field_base.retain(|(v, k), _| !(*v == root && under(k)));
                    field_list.retain(|(v, k, _)| !(*v == root && under(k)));
                    let dst = vec_candidates.entry((root, ck.clone())).or_default();
                    for b in old.into_iter().chain(rhs) {
                        if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                            dst.push(b);
                        }
                    }
                    vec_ambig.insert((root, ck));
                    continue;
                }
                if let Some(rb) = rhs.into_iter().next() {
                    field_base.retain(|(v, k), _| !(*v == root && *k == key));
                    field_list.retain(|(v, k, _)| !(*v == root && *k == key));
                    vec_candidates.retain(|(v, k), _| !(*v == root && *k == key));
                    vec_ambig.remove(&(root, key.clone()));
                    field_base.insert((root, key.clone()), rb.clone());
                    field_list.push((root, key, rb));
                }
                continue;
            }
            if !place.projections.is_empty() {
                let vp: Vec<Segment> = place.projections.iter().map(seg_of).collect();
                let plain = vp.iter().all(|s| matches!(s, Segment::Field(_)));
                if plain {
                    let root = target;
                    let prefix = vp.clone();
                    if non_straight {
                        // 旧目标基（含此前分支/初始化留下的候选与精确基）
                        let mut cands: Vec<RefBase> = Vec::new();
                        let under_eq = |k: &[Segment]| {
                            k.len() >= prefix.len() && k[..prefix.len()] == prefix[..]
                        };
                        for ((v, k), b) in field_base.iter() {
                            if *v == root && under_eq(k) {
                                cands.push(b.clone());
                            }
                        }
                        for (v, k, b) in field_list.iter() {
                            if *v == root && under_eq(k) {
                                cands.push(b.clone());
                            }
                        }
                        if let Some(prev) = vec_candidates.get(&(root, prefix.clone())) {
                            cands.extend(prev.iter().cloned());
                        }
                        // RHS 源基（字段源/局部 Vec 或聚合/直接聚合/直接 Ref）
                        match value {
                            Rvalue::Ref {
                                place: p, mutable, ..
                            } => {
                                // B6-R28：字段目标直接 `&mut x`（`w.r = &mut x`；条件分支）——候选基 = RHS 基
                                //（引用局部链经 ref_bases/ref_candidates 解析）；旧值基已在 cands（上面收集）。
                                let rroot = p.local.0;
                                let rpath = path_of(p);
                                let root_is_ref = f.locals.get(rroot as usize).is_some_and(|l| {
                                    matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                                });
                                if root_is_ref && matches!(rpath.first(), Some(Segment::Deref)) {
                                    if let Some(Some(rb)) = ref_bases.get(&rroot) {
                                        cands.push(rb.clone());
                                    } else if let Some(cs) = ref_candidates.get(&rroot) {
                                        cands.extend(cs.iter().cloned());
                                    }
                                } else {
                                    cands.push(RefBase {
                                        root: rroot,
                                        path: rpath,
                                        ancestors: Vec::new(),
                                        base_mut: *mutable,
                                    });
                                }
                            }
                            Rvalue::Use(p) if !p.projections.is_empty() => {
                                let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                                if sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                                    let sr = p.local.0;
                                    for ((v2, k), b) in field_base.iter() {
                                        if *v2 == sr
                                            && k.len() > sp.len()
                                            && k[..sp.len()] == sp[..]
                                        {
                                            cands.push(b.clone());
                                        }
                                    }
                                    for (v2, k, b) in field_list.iter() {
                                        if *v2 == sr
                                            && k.len() > sp.len()
                                            && k[..sp.len()] == sp[..]
                                        {
                                            cands.push(b.clone());
                                        }
                                    }
                                    if let Some(c) = vec_candidates.get(&(sr, sp)) {
                                        cands.extend(c.iter().cloned());
                                    }
                                }
                            }
                            Rvalue::Use(p) => {
                                let src = p.local.0;
                                for ((v2, _), b) in field_base.iter() {
                                    if *v2 == src {
                                        cands.push(b.clone());
                                    }
                                }
                                for (v2, _, b) in field_list.iter() {
                                    if *v2 == src {
                                        cands.push(b.clone());
                                    }
                                }
                                if let Some(c) = vec_candidates.get(&(src, Vec::new())) {
                                    cands.extend(c.iter().cloned());
                                }
                                // B6-R26：源临时/局部的候选可能按字段/元素键保存（`_t = Inner(sb.v)` →
                                // `(_t,[v,#0])`）→ 扁平并入目标前缀（q 键以前缀匹配）。
                                for ((v2, _), l) in vec_candidates.iter() {
                                    if *v2 == src {
                                        cands.extend(l.iter().cloned());
                                    }
                                }
                                if let Some(Some(rb)) = ref_bases.get(&src) {
                                    cands.push(rb.clone());
                                }
                            }
                            Rvalue::Aggregate { fields, .. } => {
                                // B6-R26：RHS 聚合（`o.i = Inner(sb.v)` / `Outer(Inner(sb.v))`）——聚合字段操作数
                                // 可为带字段投影的地点（`sb.v`）或嵌套聚合临时；收集其全部基（扁平挂目标前缀，q 键
                                // 以前缀匹配 → 多基）。
                                for op in fields {
                                    let (Operand::Copy(p) | Operand::Move(p)) = op else {
                                        continue;
                                    };
                                    if p.projections.is_empty() {
                                        if let Some(Some(rb)) = ref_bases.get(&p.local.0) {
                                            cands.push(rb.clone());
                                        }
                                        for (v2, _, b) in field_list.iter() {
                                            if *v2 == p.local.0 {
                                                cands.push(b.clone());
                                            }
                                        }
                                        for ((v2, _), b) in field_base.iter() {
                                            if *v2 == p.local.0 {
                                                cands.push(b.clone());
                                            }
                                        }
                                        if let Some(c) =
                                            vec_candidates.get(&(p.local.0, Vec::new()))
                                        {
                                            cands.extend(c.iter().cloned());
                                        }
                                        for ((v2, _), l) in vec_candidates.iter() {
                                            if *v2 == p.local.0 {
                                                cands.extend(l.iter().cloned());
                                            }
                                        }
                                    } else {
                                        let sp: Vec<Segment> =
                                            p.projections.iter().map(seg_of).collect();
                                        if sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                                            for ((v2, k), b) in field_base.iter() {
                                                if *v2 == p.local.0
                                                    && k.len() > sp.len()
                                                    && k[..sp.len()] == sp[..]
                                                {
                                                    cands.push(b.clone());
                                                }
                                            }
                                            for (v2, k, b) in field_list.iter() {
                                                if *v2 == p.local.0
                                                    && k.len() > sp.len()
                                                    && k[..sp.len()] == sp[..]
                                                {
                                                    cands.push(b.clone());
                                                }
                                            }
                                            if let Some(c) = vec_candidates.get(&(p.local.0, sp)) {
                                                cands.extend(c.iter().cloned());
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                        // 清精确映射；候选累积（不按分支清）
                        field_base.retain(|(v, k), _| !(*v == root && under_eq(k)));
                        field_list.retain(|(v, k, _)| !(*v == root && under_eq(k)));
                        vec_next.retain(|(v, k), _| !(*v == root && under_eq(k)));
                        let dst = vec_candidates.entry((root, prefix.clone())).or_default();
                        for b in cands {
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                        }
                        vec_ambig.insert((root, prefix));
                        if let Rvalue::Use(p) = value {
                            fresh_vec.remove(&p.local.0);
                        }
                        continue;
                    }
                    // B6-R15：纯字段目标重赋值（`s.v = vec_new()` / `s.a = [..]` / `s.x = v`）——
                    // 先清该字段前缀下的旧映射（旧值被覆盖/丢弃）；目标是 Vec 时按 RHS 处理推入计数。
                    let root = target;
                    let prefix = vp;
                    let mut field_fresh = false;
                    let under =
                        |k: &[Segment]| k.len() > prefix.len() && k[..prefix.len()] == prefix[..];
                    let under_eq =
                        |k: &[Segment]| k.len() >= prefix.len() && k[..prefix.len()] == prefix[..];
                    field_base.retain(|(v, k), _| !(*v == root && under(k)));
                    field_list.retain(|(v, k, _)| !(*v == root && under(k)));
                    vec_next.retain(|(v, k), _| !(*v == root && under_eq(k)));
                    vec_ambig.retain(|(v, k)| !(*v == root && under_eq(k)));
                    vec_candidates.retain(|(v, k), _| !(*v == root && under_eq(k)));
                    // B6-R19：字段到字段聚合移动 `sa.a = sb.a`——数组/聚合字段移动是**单条** MIR
                    // `_5.a = _9.a`（RHS 为字段地点 `Use(p)` 非空投影）：把源字段前缀下的
                    // `field_base`/`field_list`/推入计数/歧义复制到 `(root, 前缀+尾部)`。
                    if let Rvalue::Use(p) = value {
                        let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                        if !sp.is_empty() && sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                            let sr = p.local.0;
                            let fb: Vec<(Vec<Segment>, RefBase)> = field_base
                                .iter()
                                .filter(|((v2, k), _)| {
                                    *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..]
                                })
                                .map(|((_, k), b)| (k.clone(), b.clone()))
                                .collect();
                            for (k, b) in fb {
                                let mut nk = prefix.clone();
                                nk.extend(k[sp.len()..].iter().cloned());
                                if let std::collections::hash_map::Entry::Vacant(e) =
                                    field_base.entry((root, nk.clone()))
                                {
                                    e.insert(b.clone());
                                    field_list.push((root, nk, b));
                                }
                            }
                            let fl: Vec<(Vec<Segment>, RefBase)> = field_list
                                .iter()
                                .filter(|(v2, k, _)| {
                                    *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..]
                                })
                                .map(|(_, k, b)| (k.clone(), b.clone()))
                                .collect();
                            for (k, b) in fl {
                                let mut nk = prefix.clone();
                                nk.extend(k[sp.len()..].iter().cloned());
                                field_base.entry((root, nk.clone())).or_insert(b.clone());
                                field_list.push((root, nk, b));
                            }
                            if let Some(c) = vec_next.get(&(sr, sp.clone())).copied() {
                                vec_next.insert((root, prefix.clone()), c);
                            }
                            if vec_ambig.contains(&(sr, sp.clone())) {
                                vec_ambig.insert((root, prefix.clone()));
                            }
                            if let Some(cands) = vec_candidates.get(&(sr, sp.clone())).cloned() {
                                let dst = vec_candidates.entry((root, prefix.clone())).or_default();
                                for b in cands {
                                    if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                        dst.push(b);
                                    }
                                }
                            }
                        }
                    }
                    // B6-R15：字段聚合重赋值（`s.a = [&mut z,&mut w]`）——从 RHS 聚合临时（`Use(p)`）的
                    // `field_list` 传播新元素基到 `(root, 前缀+内层前缀)`；旧映射已清、旧贷款在 run 阶段按
                    // `holder_path` 前缀结束（新 ref 事实 holder 为临时，但按新映射重借用 `s.a[0]` 挂到新基）。
                    if let Rvalue::Use(p) = value {
                        if p.projections.is_empty() {
                            let entries: Vec<(Vec<Segment>, RefBase)> = field_list
                                .iter()
                                .filter(|(v, _, _)| *v == p.local.0)
                                .map(|(_, ip, b)| (ip.clone(), b.clone()))
                                .collect();
                            for (ip, b) in entries {
                                let mut nk = prefix.clone();
                                nk.extend(ip.iter().cloned());
                                if let std::collections::hash_map::Entry::Vacant(e) =
                                    field_base.entry((root, nk.clone()))
                                {
                                    e.insert(b.clone());
                                    field_list.push((root, nk, b));
                                }
                            }
                            // B6-R16：字段目标是 Vec 且 RHS 是 Vec 局部移动（`s.v = w`）——
                            // 复制 w 的元素映射、推入计数与歧义标记到 `(root, prefix+...)`。
                            if local_is_vec(f, types, p.local.0) {
                                let src = p.local.0;
                                if fresh_vec.contains(&src) {
                                    // `s.v = vec_new()`（fresh 临时）：计数归 0；空临时无元素映射可复制。
                                    vec_next.insert((root, prefix.clone()), 0);
                                    fresh_vec.remove(&src);
                                    field_fresh = true;
                                } else {
                                    let mut copied = false;
                                    let ventries: Vec<(Vec<Segment>, RefBase)> = field_base
                                        .iter()
                                        .filter(|((v, _), _)| *v == src)
                                        .map(|((_, k), b)| (k.clone(), b.clone()))
                                        .collect();
                                    for (k, b) in ventries {
                                        let mut nk = prefix.clone();
                                        nk.extend(k.iter().cloned());
                                        if let std::collections::hash_map::Entry::Vacant(e) =
                                            field_base.entry((root, nk.clone()))
                                        {
                                            e.insert(b.clone());
                                            field_list.push((root, nk, b));
                                            copied = true;
                                        }
                                    }
                                    let cnt =
                                        vec_next.get(&(src, Vec::new())).copied().unwrap_or(0);
                                    if cnt > 0 || copied {
                                        vec_next.insert((root, prefix.clone()), cnt);
                                    }
                                    if vec_ambig.contains(&(src, Vec::new())) {
                                        vec_ambig.insert((root, prefix.clone()));
                                    }
                                    // B6-R23（IR-43）：Vec 局部移动/赋值时连候选基一起复制。
                                    if let Some(cands) =
                                        vec_candidates.get(&(src, Vec::new())).cloned()
                                    {
                                        let dst = vec_candidates
                                            .entry((root, prefix.clone()))
                                            .or_default();
                                        for b in cands {
                                            if !dst
                                                .iter()
                                                .any(|x| x.root == b.root && x.path == b.path)
                                            {
                                                dst.push(b);
                                            }
                                        }
                                    }
                                    fresh_vec.remove(&src);
                                }
                            }
                        }
                    }
                    // B6-R15：字段聚合重赋值（`s.a = [&mut z,&mut w]`）——RHS 为直接 Aggregate 时，
                    // 逐字段取 ref 基（或嵌套聚合局部 field_list）记录到 `(root, 前缀+外层段[+内层前缀])`。
                    if let Rvalue::Aggregate { ty, fields } = value {
                        let names: Vec<Segment> = match types.data(*ty) {
                            l_types::TyData::Struct(sid) => types
                                .struct_def(*sid)
                                .map(|sd| {
                                    sd.fields
                                        .iter()
                                        .map(|f| Segment::Field(f.name.clone()))
                                        .collect()
                                })
                                .unwrap_or_default(),
                            l_types::TyData::Tuple(ts) => (0..ts.len())
                                .map(|i| Segment::Field(i.to_string()))
                                .collect(),
                            l_types::TyData::Array { .. } => (0..fields.len())
                                .map(|i| Segment::Field(format!("#{i}")))
                                .collect(),
                            _ => Vec::new(),
                        };
                        for (i, op) in fields.iter().enumerate() {
                            let (Operand::Copy(p) | Operand::Move(p)) = op else {
                                continue;
                            };
                            if !p.projections.is_empty() {
                                continue;
                            }
                            let Some(seg) = names.get(i) else { continue };
                            let mut nk = prefix.clone();
                            nk.push(seg.clone());
                            if let Some(Some(b)) = ref_bases.get(&p.local.0) {
                                if let std::collections::hash_map::Entry::Vacant(e) =
                                    field_base.entry((root, nk.clone()))
                                {
                                    e.insert(b.clone());
                                    field_list.push((root, nk, b.clone()));
                                }
                            } else {
                                let entries: Vec<(Vec<Segment>, RefBase)> = field_list
                                    .iter()
                                    .filter(|(v, _, _)| *v == p.local.0)
                                    .map(|(_, ip, b)| (ip.clone(), b.clone()))
                                    .collect();
                                for (ip, b) in entries {
                                    let mut nk2 = nk.clone();
                                    nk2.extend(ip.iter().cloned());
                                    if let std::collections::hash_map::Entry::Vacant(e) =
                                        field_base.entry((root, nk2.clone()))
                                    {
                                        e.insert(b.clone());
                                        field_list.push((root, nk2, b));
                                    }
                                }
                            }
                        }
                    }
                    match value {
                        Rvalue::VecNew { .. } => {
                            vec_next.insert((root, prefix), 0);
                        }
                        Rvalue::Use(p)
                            if p.projections.is_empty() && fresh_vec.contains(&p.local.0) =>
                        {
                            vec_next.insert((root, prefix), 0);
                            fresh_vec.remove(&p.local.0);
                        }
                        Rvalue::Use(p)
                            if p.projections.is_empty()
                                && !field_fresh
                                && local_is_vec(f, types, p.local.0) =>
                        {
                            vec_ambig.insert((root, prefix.clone()));
                            // B6-R23（IR-43）：候选基随 Vec 赋值传播。
                            if let Some(cands) =
                                vec_candidates.get(&(p.local.0, Vec::new())).cloned()
                            {
                                let dst = vec_candidates.entry((root, prefix)).or_default();
                                for b in cands {
                                    if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                        dst.push(b);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                continue;
            }
            // B6-R15：聚合重赋值（空目标 + Aggregate）→ 先清该根的全部旧映射（R2/R6 随后记录新字段/嵌套基）。
            if let Rvalue::Aggregate { ty, fields } = value {
                if non_straight {
                    // B6-R25：条件分支聚合移动（`if c { s=SP2(&mut x,&mut y) } else {...}`）——旧字段基 ∪
                    // RHS 各字段基 记入按字段键的候选，清精确映射 → 重借用走多基（写任一分支值拒；单分支旧值也拒）。
                    let mut cands: Vec<((u32, Vec<Segment>), RefBase)> = Vec::new();
                    for ((v, k), b) in field_base.iter() {
                        if *v == target {
                            cands.push(((target, k.clone()), b.clone()));
                        }
                    }
                    for (v, k, b) in field_list.iter() {
                        if *v == target {
                            cands.push(((target, k.clone()), b.clone()));
                        }
                    }
                    for ((v, k), l) in vec_candidates.iter() {
                        if *v == target {
                            for b in l {
                                cands.push(((target, k.clone()), b.clone()));
                            }
                        }
                    }
                    let names: Vec<Segment> = match types.data(*ty) {
                        l_types::TyData::Struct(sid) => types
                            .struct_def(*sid)
                            .map(|sd| {
                                sd.fields
                                    .iter()
                                    .map(|f| Segment::Field(f.name.clone()))
                                    .collect()
                            })
                            .unwrap_or_default(),
                        l_types::TyData::Tuple(ts) => (0..ts.len())
                            .map(|i| Segment::Field(i.to_string()))
                            .collect(),
                        l_types::TyData::Array { .. } => (0..fields.len())
                            .map(|i| Segment::Field(format!("#{i}")))
                            .collect(),
                        _ => Vec::new(),
                    };
                    for (i, op) in fields.iter().enumerate() {
                        let (Operand::Copy(p) | Operand::Move(p)) = op else {
                            continue;
                        };
                        let Some(seg) = names.get(i) else { continue };
                        let src = p.local.0;
                        if p.projections.is_empty() {
                            if let Some(Some(rb)) = ref_bases.get(&src) {
                                cands.push(((target, vec![seg.clone()]), rb.clone()));
                            }
                            for ((v2, k), b) in field_base.iter() {
                                if *v2 == src {
                                    let mut nk = vec![seg.clone()];
                                    nk.extend(k.iter().cloned());
                                    cands.push(((target, nk), b.clone()));
                                }
                            }
                            for (v2, k, b) in field_list.iter() {
                                if *v2 == src {
                                    let mut nk = vec![seg.clone()];
                                    nk.extend(k.iter().cloned());
                                    cands.push(((target, nk), b.clone()));
                                }
                            }
                            for ((v2, k), l) in vec_candidates.iter() {
                                if *v2 == src {
                                    let mut nk = vec![seg.clone()];
                                    nk.extend(k.iter().cloned());
                                    for b in l {
                                        cands.push(((target, nk.clone()), b.clone()));
                                    }
                                }
                            }
                        } else {
                            // B6-R26：聚合字段操作数带字段投影（`SV2(sb.v)` / `Inner(sb.v)`）——从源字段
                            // 前缀收集基，映射到目标字段键 `[seg]+尾部`。
                            let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                            if sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                                for ((v2, k), b) in field_base.iter() {
                                    if *v2 == src && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                        let mut nk = vec![seg.clone()];
                                        nk.extend(k[sp.len()..].iter().cloned());
                                        cands.push(((target, nk), b.clone()));
                                    }
                                }
                                for (v2, k, b) in field_list.iter() {
                                    if *v2 == src && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                        let mut nk = vec![seg.clone()];
                                        nk.extend(k[sp.len()..].iter().cloned());
                                        cands.push(((target, nk), b.clone()));
                                    }
                                }
                                for ((v2, k), l) in vec_candidates.iter() {
                                    if *v2 == src && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                        let mut nk = vec![seg.clone()];
                                        nk.extend(k[sp.len()..].iter().cloned());
                                        for b in l {
                                            cands.push(((target, nk.clone()), b.clone()));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    field_base.retain(|(v, _), _| *v != target);
                    field_list.retain(|(v, _, _)| *v != target);
                    vec_next.retain(|(v, _), _| *v != target);
                    vec_candidates.retain(|(v, _), _| *v != target);
                    for (key, b) in cands {
                        let dst = vec_candidates.entry(key.clone()).or_default();
                        if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                            dst.push(b);
                        }
                        vec_ambig.insert(key);
                    }
                    fresh_vec.remove(&target);
                    continue;
                }
                field_base.retain(|(v, _), _| *v != target);
                field_list.retain(|(v, _, _)| *v != target);
                vec_next.retain(|(v, _), _| *v != target);
                vec_ambig.retain(|(v, _)| *v != target);
                vec_candidates.retain(|(v, _), _| *v != target);
                fresh_vec.remove(&target);
                // B6-R15：聚合里的 Vec 字段——从字段操作数传播元素映射/推入计数
                //（`S(v)`：v 已有 push → 复制到 `[Field v]`；`S(vec_new())`：fresh → 计数 0）。
                let names: Vec<Segment> = match types.data(*ty) {
                    l_types::TyData::Struct(sid) => types
                        .struct_def(*sid)
                        .map(|sd| {
                            sd.fields
                                .iter()
                                .map(|f| Segment::Field(f.name.clone()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    l_types::TyData::Tuple(ts) => (0..ts.len())
                        .map(|i| Segment::Field(i.to_string()))
                        .collect(),
                    l_types::TyData::Array { .. } => (0..fields.len())
                        .map(|i| Segment::Field(format!("#{i}")))
                        .collect(),
                    _ => Vec::new(),
                };
                for (i, op) in fields.iter().enumerate() {
                    let (Operand::Copy(p) | Operand::Move(p)) = op else {
                        continue;
                    };
                    if !p.projections.is_empty() || !local_is_vec(f, types, p.local.0) {
                        continue;
                    }
                    let Some(seg) = names.get(i) else { continue };
                    let prefix = vec![seg.clone()];
                    if fresh_vec.contains(&p.local.0) {
                        vec_next.insert((target, prefix), 0);
                        continue;
                    }
                    let src = p.local.0;
                    let entries: Vec<(Vec<Segment>, RefBase)> = field_base
                        .iter()
                        .filter(|((v, _), _)| *v == src)
                        .map(|((_, k), b)| (k.clone(), b.clone()))
                        .collect();
                    for (k, b) in entries {
                        let mut nk = prefix.clone();
                        nk.extend(k.iter().cloned());
                        if let std::collections::hash_map::Entry::Vacant(e) =
                            field_base.entry((target, nk.clone()))
                        {
                            e.insert(b.clone());
                            field_list.push((target, nk, b));
                        }
                    }
                    let cnt = vec_next.get(&(src, Vec::new())).copied().unwrap_or(0);
                    vec_next.insert((target, prefix.clone()), cnt);
                    if vec_ambig.contains(&(src, Vec::new())) {
                        vec_ambig.insert((target, prefix.clone()));
                    }
                    if let Some(cands) = vec_candidates.get(&(src, Vec::new())).cloned() {
                        let dst = vec_candidates.entry((target, prefix)).or_default();
                        for b in cands {
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                        }
                    }
                }
            } else if let Rvalue::Use(p) = value {
                // B6-R15：聚合局部/临时赋值（`s = _u`）——清旧映射，复制来源的字段映射、Vec 映射与推入计数。
                if p.projections.is_empty()
                    && local_is_aggregate(f, types, target)
                    && !local_is_vec(f, types, p.local.0)
                {
                    let src = p.local.0;
                    if non_straight {
                        // B6-R25：条件分支聚合局部移动（`if c { s = t }` / 两分支）——旧目标基 ∪ 源全部基
                        // 记候选（保 key），清精确映射 → 重借用走多基。
                        let mut cands: Vec<((u32, Vec<Segment>), RefBase)> = Vec::new();
                        for ((v, k), b) in field_base.iter() {
                            if *v == target {
                                cands.push(((target, k.clone()), b.clone()));
                            }
                        }
                        for (v, k, b) in field_list.iter() {
                            if *v == target {
                                cands.push(((target, k.clone()), b.clone()));
                            }
                        }
                        for ((v, k), l) in vec_candidates.iter() {
                            if *v == target {
                                for b in l {
                                    cands.push(((target, k.clone()), b.clone()));
                                }
                            }
                        }
                        for ((v, k), b) in field_base.iter() {
                            if *v == src {
                                cands.push(((target, k.clone()), b.clone()));
                            }
                        }
                        for (v, k, b) in field_list.iter() {
                            if *v == src {
                                cands.push(((target, k.clone()), b.clone()));
                            }
                        }
                        for ((v, k), l) in vec_candidates.iter() {
                            if *v == src {
                                for b in l {
                                    cands.push(((target, k.clone()), b.clone()));
                                }
                            }
                        }
                        if let Some(Some(rb)) = ref_bases.get(&src) {
                            cands.push(((target, Vec::new()), rb.clone()));
                        }
                        field_base.retain(|(v, _), _| *v != target);
                        field_list.retain(|(v, _, _)| *v != target);
                        vec_next.retain(|(v, _), _| *v != target);
                        vec_candidates.retain(|(v, _), _| *v != target);
                        for (key, b) in cands {
                            let dst = vec_candidates.entry(key.clone()).or_default();
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                            vec_ambig.insert(key);
                        }
                        fresh_vec.remove(&target);
                        continue;
                    }
                    field_base.retain(|(v, _), _| *v != target);
                    field_list.retain(|(v, _, _)| *v != target);
                    vec_next.retain(|(v, _), _| *v != target);
                    vec_ambig.retain(|(v, _)| *v != target);
                    vec_candidates.retain(|(v, _), _| *v != target);
                    let entries: Vec<((u32, Vec<Segment>), RefBase)> = field_base
                        .iter()
                        .filter(|((v, _), _)| *v == src)
                        .map(|(k, b)| (k.clone(), b.clone()))
                        .collect();
                    for ((_, k), b) in entries {
                        if let std::collections::hash_map::Entry::Vacant(e) =
                            field_base.entry((target, k.clone()))
                        {
                            e.insert(b.clone());
                            field_list.push((target, k, b));
                        }
                    }
                    let vn: Vec<((u32, Vec<Segment>), u32)> = vec_next
                        .iter()
                        .filter(|((v, _), _)| *v == src)
                        .map(|(k, c)| (k.clone(), *c))
                        .collect();
                    for ((_, k), c) in vn {
                        vec_next.insert((target, k), c);
                    }
                    let va: Vec<(u32, Vec<Segment>)> = vec_ambig
                        .iter()
                        .filter(|(v, _)| *v == src)
                        .cloned()
                        .collect();
                    for (_, k) in va {
                        vec_ambig.insert((target, k));
                    }
                    let vc: VecCandSnapshot = vec_candidates
                        .iter()
                        .filter(|((v, _), _)| *v == src)
                        .map(|(k, l)| (k.clone(), l.clone()))
                        .collect();
                    for ((_, k), l) in vc {
                        let dst = vec_candidates.entry((target, k)).or_default();
                        for b in l {
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                        }
                    }
                    fresh_vec.remove(&target);
                }
            }
            // B6-R2：聚合赋值 → 按字段记录基贷款（操作数是先前的 ref 临时：`ref mut _1` 的基由 ref_bases 给出）。
            if let Rvalue::Aggregate { ty, fields } = value {
                if ty_contains_ref(types, *ty, 0) {
                    let bases: Vec<Option<RefBase>> = fields
                        .iter()
                        .map(|op| match op {
                            Operand::Copy(p) | Operand::Move(p) if p.projections.is_empty() => {
                                ref_bases.get(&p.local.0).cloned().flatten()
                            }
                            _ => None,
                        })
                        .collect();
                    match types.data(*ty) {
                        l_types::TyData::Struct(sid) => {
                            if let Some(sd) = types.struct_def(*sid) {
                                for (fld, b) in sd.fields.iter().zip(bases.iter()) {
                                    if let Some(b) = b {
                                        let seg = vec![Segment::Field(fld.name.clone())];
                                        let key = (target, seg.clone());
                                        field_base.insert(key, b.clone());
                                        field_list.push((target, seg, b.clone()));
                                    }
                                }
                            }
                        }
                        l_types::TyData::Tuple(ts) => {
                            for (i, b) in bases.iter().enumerate().take(ts.len()) {
                                if let Some(b) = b {
                                    let seg = vec![Segment::Field(i.to_string())];
                                    let key = (target, seg.clone());
                                    field_base.insert(key, b.clone());
                                    field_list.push((target, seg, b.clone()));
                                }
                            }
                        }
                        l_types::TyData::Array { .. } => {
                            // B6-R5：数组按**元素下标**记基（`[Field("#0")]`、`[Field("#1")]`；`arr[0]` 字面量
                            // 常量下标可精确到元素）；另若全部元素同基，再记 `[Index]` 作动态下标回退。
                            let mut all_same: Option<&RefBase> = None;
                            let mut same = true;
                            for (i, b) in bases.iter().enumerate() {
                                match b {
                                    Some(b) => {
                                        let seg = vec![Segment::Field(format!("#{i}"))];
                                        field_base.insert((target, seg.clone()), b.clone());
                                        field_list.push((target, seg, b.clone()));
                                        match all_same {
                                            None => all_same = Some(b),
                                            Some(f) if f.root == b.root && f.path == b.path => {}
                                            Some(_) => same = false,
                                        }
                                    }
                                    None => same = false,
                                }
                            }
                            if same {
                                if let Some(fb) = all_same {
                                    field_base.insert((target, vec![Segment::Index]), fb.clone());
                                }
                            }
                        }
                        l_types::TyData::Enum(_) => {
                            // 枚举聚合：fields[0] = tag 常量（变体号），其后为各 payload 字段（按序）。
                            let variant = match fields.first() {
                                Some(Operand::Constant(l_mir::mir::ConstValue::Int {
                                    value,
                                    ..
                                })) => *value as u32,
                                _ => 0,
                            };
                            for (i, b) in bases.iter().enumerate().skip(1) {
                                let pi = (i - 1) as u32;
                                match b {
                                    Some(b) => {
                                        // 直接引用 payload（`E::A(&mut x)`）：内层前缀为空。
                                        enum_base
                                            .entry((target, variant, pi))
                                            .or_default()
                                            .push((Vec::new(), b.clone()));
                                    }
                                    None => {
                                        // B6-R8：嵌套 payload（`E::A(Inner(&mut x))`）——操作数是带字段基的聚合
                                        // 局部 l → 把 `l` 的 (内层前缀, 基) 记为 payload 的条目。
                                        if let Operand::Copy(p) | Operand::Move(p) = &fields[i] {
                                            if p.projections.is_empty() {
                                                let inner: Vec<(Vec<Segment>, RefBase)> =
                                                    field_list
                                                        .iter()
                                                        .filter(|(v, _, _)| *v == p.local.0)
                                                        .map(|(_, ip, b)| (ip.clone(), b.clone()))
                                                        .collect();
                                                if !inner.is_empty() {
                                                    enum_base
                                                        .entry((target, variant, pi))
                                                        .or_default()
                                                        .extend(inner);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                    // B6-R6：**嵌套聚合**——字段操作数是另一个聚合局部 `l`（其 `field_list` 已有内层前缀/基）
                    // → 前缀传播 `[字段段] + 内层前缀`（`Outer { h: Inner { r: &mut x }, k: &mut y }` 的
                    // `o.h.r`；结构体字段里的数组 `o.a[0]`、嵌套元组同理）。多基嵌套由此得到逐字段基。
                    let outer_segs: Vec<Vec<Segment>> = match types.data(*ty) {
                        l_types::TyData::Struct(sid) => types
                            .struct_def(*sid)
                            .map(|sd| {
                                sd.fields
                                    .iter()
                                    .map(|f| vec![Segment::Field(f.name.clone())])
                                    .collect()
                            })
                            .unwrap_or_default(),
                        l_types::TyData::Tuple(ts) => (0..ts.len())
                            .map(|i| vec![Segment::Field(i.to_string())])
                            .collect(),
                        l_types::TyData::Array { .. } => (0..fields.len())
                            .map(|i| vec![Segment::Field(format!("#{i}"))])
                            .collect(),
                        _ => Vec::new(),
                    };
                    let inner: Vec<(u32, Vec<Segment>, RefBase)> = field_list
                        .iter()
                        .filter(|(v, p, _)| *v != target && !p.is_empty())
                        .cloned()
                        .collect();
                    for (i, op) in fields.iter().enumerate() {
                        if bases.get(i).and_then(|b| b.as_ref()).is_some() {
                            continue;
                        }
                        let (Operand::Copy(p) | Operand::Move(p)) = op else {
                            continue;
                        };
                        if !p.projections.is_empty() {
                            continue;
                        }
                        let Some(oseg) = outer_segs.get(i) else {
                            continue;
                        };
                        for (v, iprefix, b) in &inner {
                            if *v != p.local.0 {
                                continue;
                            }
                            let mut np = oseg.clone();
                            np.extend(iprefix.iter().cloned());
                            if let std::collections::hash_map::Entry::Vacant(e) =
                                field_base.entry((target, np.clone()))
                            {
                                e.insert(b.clone());
                                field_list.push((target, np, b.clone()));
                            }
                        }
                    }
                }
                continue;
            }
            // B6-R5：`vec_push(v, &mut a)` —— 入口块按推入序号记元素基（`[Field("#i")]`）；非入口块 → 歧义。
            if let Rvalue::VecPush { vec: v, value, .. } = value {
                // B6-R8：vec place 可以是裸局部 `v`（前缀 []）或字段 `s.v`（前缀 `[Field v]`）；只支持纯字段前缀。
                let vl = v.local.0;
                let vp: Vec<Segment> = v.projections.iter().map(seg_of).collect();
                let plain = vp.iter().all(|s| matches!(s, Segment::Field(_)));
                if plain {
                    let vb = match value {
                        Operand::Copy(p) | Operand::Move(p) if p.projections.is_empty() => {
                            ref_bases.get(&p.local.0).cloned().flatten()
                        }
                        _ => None,
                    };
                    let vk = (vl, vp.clone());
                    if bi != 0 && !straight_blocks.contains(&bi) {
                        vec_ambig.insert(vk.clone());
                        // B6-R23（IR-43）：记录该 push 的候选元素基（多候选 → 重借用保守多基）。
                        if let Some(vb) = vb {
                            let list = vec_candidates.entry(vk).or_default();
                            if !list.iter().any(|b| b.root == vb.root && b.path == vb.path) {
                                list.push(vb);
                            }
                        }
                    } else if !vec_ambig.contains(&vk) {
                        let idx = *vec_next.entry(vk.clone()).or_insert(0);
                        if let Some(vb) = vb {
                            let mut seg = vp;
                            seg.push(Segment::Field(format!("#{idx}")));
                            field_base.insert((vl, seg.clone()), vb.clone());
                            field_list.push((vl, seg, vb));
                        }
                        vec_next.insert(vk, idx + 1);
                    }
                }
                continue;
            }
            // B6-R5：`VecNew` → 重置该 vec 的推入计数与元素基。
            if let Rvalue::VecNew { .. } = value {
                field_base.retain(|(v, _), _| *v != target);
                field_list.retain(|(v, _, _)| *v != target);
                vec_next.retain(|(v, _), _| *v != target);
                vec_ambig.retain(|(v, _)| *v != target);
                vec_candidates.retain(|(v, _), _| *v != target);
                vec_next.insert((target, Vec::new()), 0);
                fresh_vec.insert(target);
                continue;
            }
            // B6-R15：`v = vec_new()` lowering 为 `_t = vec_new(); v = _t`——fresh 临时赋值视同 Vec 重置。
            if let Rvalue::Use(p) = value {
                if p.projections.is_empty()
                    && fresh_vec.contains(&p.local.0)
                    && local_is_vec(f, types, target)
                    && !non_straight
                {
                    // B6-R16：`v = w` 且 w 虽来自 VecNew、但已经 push 过（有元素映射/计数）→ 不是空重置，
                    // 要把 w 的映射/计数复制到 v（`v = vec_new()` 的空临时才计数归 0）。
                    let src = p.local.0;
                    let has_state = field_base.keys().any(|(v, _)| *v == src)
                        || vec_next.get(&(src, Vec::new())).copied().unwrap_or(0) > 0
                        || vec_ambig.iter().any(|(v, _)| *v == src);
                    field_base.retain(|(v, _), _| *v != target);
                    field_list.retain(|(v, _, _)| *v != target);
                    vec_next.retain(|(v, _), _| *v != target);
                    vec_ambig.retain(|(v, _)| *v != target);
                    vec_candidates.retain(|(v, _), _| *v != target);
                    if has_state {
                        let entries: Vec<((u32, Vec<Segment>), RefBase)> = field_base
                            .iter()
                            .filter(|((v, _), _)| *v == src)
                            .map(|(k, b)| (k.clone(), b.clone()))
                            .collect();
                        for ((_, k), b) in entries {
                            field_base.insert((target, k.clone()), b.clone());
                            field_list.push((target, k, b));
                        }
                        let vn: Vec<((u32, Vec<Segment>), u32)> = vec_next
                            .iter()
                            .filter(|((v, _), _)| *v == src)
                            .map(|(k, c)| (k.clone(), *c))
                            .collect();
                        for ((_, k), c) in vn {
                            vec_next.insert((target, k), c);
                        }
                        let va: Vec<(u32, Vec<Segment>)> = vec_ambig
                            .iter()
                            .filter(|(v, _)| *v == src)
                            .cloned()
                            .collect();
                        for (_, k) in va {
                            vec_ambig.insert((target, k));
                        }
                        let vc: VecCandSnapshot = vec_candidates
                            .iter()
                            .filter(|((v, _), _)| *v == src)
                            .map(|(k, l)| (k.clone(), l.clone()))
                            .collect();
                        for ((_, k), l) in vc {
                            let dst = vec_candidates.entry((target, k)).or_default();
                            for b in l {
                                if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                    dst.push(b);
                                }
                            }
                        }
                    } else {
                        vec_next.insert((target, Vec::new()), 0);
                    }
                    fresh_vec.remove(&src);
                    fresh_vec.insert(target);
                    continue;
                }
            }
            // B6-R5：其它对 Vec 局部的裸赋值（移动/复制/未知构造）→ 元素基来源不明 → 歧义（清掉映射）。
            let target_is_vec = f
                .locals
                .get(target as usize)
                .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Vec(_)));
            if target_is_vec {
                if non_straight {
                    // B6-R25：条件分支多次 Vec 赋值（`if c { v=w } else { v=u }`）——旧基 ∪ RHS 源基 记候选，
                    // 清精确映射；重借用走多基（写任一分支值拒）。
                    let mut cands: Vec<RefBase> = Vec::new();
                    for ((v, _), b) in field_base.iter() {
                        if *v == target {
                            cands.push(b.clone());
                        }
                    }
                    for (v, _, b) in field_list.iter() {
                        if *v == target {
                            cands.push(b.clone());
                        }
                    }
                    if let Some(prev) = vec_candidates.get(&(target, Vec::new())) {
                        cands.extend(prev.iter().cloned());
                    }
                    match value {
                        Rvalue::Use(p) if p.projections.is_empty() => {
                            let src = p.local.0;
                            for ((v2, _), b) in field_base.iter() {
                                if *v2 == src {
                                    cands.push(b.clone());
                                }
                            }
                            for (v2, _, b) in field_list.iter() {
                                if *v2 == src {
                                    cands.push(b.clone());
                                }
                            }
                            if let Some(c) = vec_candidates.get(&(src, Vec::new())) {
                                cands.extend(c.iter().cloned());
                            }
                            fresh_vec.remove(&src);
                        }
                        Rvalue::Use(p) if !p.projections.is_empty() => {
                            let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                            let sr = p.local.0;
                            for ((v2, k), b) in field_base.iter() {
                                if *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                    cands.push(b.clone());
                                }
                            }
                            for (v2, k, b) in field_list.iter() {
                                if *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                    cands.push(b.clone());
                                }
                            }
                            if let Some(c) = vec_candidates.get(&(sr, sp)) {
                                cands.extend(c.iter().cloned());
                            }
                        }
                        _ => {}
                    }
                    field_base.retain(|(v, _), _| *v != target);
                    field_list.retain(|(v, _, _)| *v != target);
                    vec_next.retain(|(v, _), _| *v != target);
                    let dst = vec_candidates.entry((target, Vec::new())).or_default();
                    for b in cands {
                        if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                            dst.push(b);
                        }
                    }
                    vec_ambig.insert((target, Vec::new()));
                    continue;
                }
                let src_vec = match value {
                    Rvalue::Use(p)
                        if p.projections.is_empty() && local_is_vec(f, types, p.local.0) =>
                    {
                        Some(p.local.0)
                    }
                    _ => None,
                };
                // B6-R18：`sa.v = sb.v` lowering 为 `_11 = _7.v; _3.v = _11`——`_11 = <字段 Vec>`：
                // 源是纯字段前缀的 Vec（`sb.v`），从 `(sb, [Field v])` 复制元素映射/计数到 `_11`。
                let src_field: Option<(u32, Vec<Segment>)> = match value {
                    Rvalue::Use(p) if !p.projections.is_empty() => {
                        let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                        if sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                            Some((p.local.0, sp))
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                field_base.retain(|(v, _), _| *v != target);
                field_list.retain(|(v, _, _)| *v != target);
                vec_next.retain(|(v, _), _| *v != target);
                vec_ambig.retain(|(v, _)| *v != target);
                vec_candidates.retain(|(v, _), _| *v != target);
                let mut copied = false;
                if let Some(src) = src_vec {
                    // B6-R15：`v = w`（Vec 局部移动）——把 w 的元素映射/推入计数复制到 v。
                    let entries: Vec<((u32, Vec<Segment>), RefBase)> = field_base
                        .iter()
                        .filter(|((v2, _), _)| *v2 == src)
                        .map(|(k, b)| (k.clone(), b.clone()))
                        .collect();
                    for ((_, k), b) in entries {
                        field_base.insert((target, k.clone()), b.clone());
                        field_list.push((target, k, b));
                        copied = true;
                    }
                    let vn: Vec<((u32, Vec<Segment>), u32)> = vec_next
                        .iter()
                        .filter(|((v2, _), _)| *v2 == src)
                        .map(|(k, c)| (k.clone(), *c))
                        .collect();
                    for ((_, k), c) in vn {
                        vec_next.insert((target, k), c);
                    }
                    let va: Vec<(u32, Vec<Segment>)> = vec_ambig
                        .iter()
                        .filter(|(v2, _)| *v2 == src)
                        .cloned()
                        .collect();
                    for (_, k) in va {
                        vec_ambig.insert((target, k));
                    }
                    let vc: VecCandSnapshot = vec_candidates
                        .iter()
                        .filter(|((v2, _), _)| *v2 == src)
                        .map(|(k, l)| (k.clone(), l.clone()))
                        .collect();
                    for ((_, k), l) in vc {
                        let dst = vec_candidates.entry((target, k)).or_default();
                        for b in l {
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                        }
                    }
                    fresh_vec.remove(&src);
                }
                if let Some((sr, sp)) = src_field {
                    let entries: Vec<((u32, Vec<Segment>), RefBase)> = field_base
                        .iter()
                        .filter(|((v2, k), _)| {
                            *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..]
                        })
                        .map(|(k, b)| (k.clone(), b.clone()))
                        .collect();
                    for ((_, k), b) in entries {
                        let tail = k[sp.len()..].to_vec();
                        field_base.insert((target, tail.clone()), b.clone());
                        field_list.push((target, tail, b));
                        copied = true;
                    }
                    let fl: Vec<(Vec<Segment>, RefBase)> = field_list
                        .iter()
                        .filter(|(v2, k, _)| {
                            *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..]
                        })
                        .map(|(_, k, b)| (k.clone(), b.clone()))
                        .collect();
                    for (k, b) in fl {
                        let tail = k[sp.len()..].to_vec();
                        field_list.push((target, tail, b));
                        copied = true;
                    }
                    if let Some(c) = vec_next.get(&(sr, sp.clone())).copied() {
                        vec_next.insert((target, Vec::new()), c);
                    }
                    if vec_ambig.contains(&(sr, sp.clone())) {
                        vec_ambig.insert((target, Vec::new()));
                    }
                    let va: Vec<(u32, Vec<Segment>)> = vec_ambig
                        .iter()
                        .filter(|(v2, k)| {
                            *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..]
                        })
                        .cloned()
                        .collect();
                    for (_, k) in va {
                        vec_ambig.insert((target, k[sp.len()..].to_vec()));
                    }
                    if let Some(cands) = vec_candidates.get(&(sr, sp.clone())).cloned() {
                        let dst = vec_candidates.entry((target, Vec::new())).or_default();
                        for b in cands {
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                        }
                    }
                    let vc: VecCandSnapshot = vec_candidates
                        .iter()
                        .filter(|((v2, k), _)| {
                            *v2 == sr && k.len() > sp.len() && k[..sp.len()] == sp[..]
                        })
                        .map(|(k, l)| (k.clone(), l.clone()))
                        .collect();
                    for ((_, k), l) in vc {
                        let tail = k[sp.len()..].to_vec();
                        let dst = vec_candidates.entry((target, tail)).or_default();
                        for b in l {
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                        }
                    }
                }
                if !copied {
                    vec_ambig.insert((target, Vec::new()));
                }
                fresh_vec.remove(&target);
                continue;
            }
            // B6-R19：`sa.a = sb.a` lowering 为 `_11 = _7.a; _3.a = _11`——`_11` 是数组/聚合临时，
            // 从源字段前缀复制 `field_list`/`field_base`（y1/y2 → `_11`），供 `_3.a = _11` 字段传播与重挂。
            if place.projections.is_empty() {
                let tgt_agg = f.locals.get(target as usize).is_some_and(|l| {
                    matches!(
                        types.data(l.ty),
                        l_types::TyData::Array { .. }
                            | l_types::TyData::Struct(_)
                            | l_types::TyData::Tuple(_)
                    )
                });
                if tgt_agg {
                    if let Rvalue::Use(p) = value {
                        let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                        if !sp.is_empty() && sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                            let sr = p.local.0;
                            let entries: Vec<(Vec<Segment>, RefBase)> = field_list
                                .iter()
                                .filter(|(v, k, _)| {
                                    *v == sr && k.len() > sp.len() && k[..sp.len()] == sp[..]
                                })
                                .map(|(_, k, b)| (k.clone(), b.clone()))
                                .collect();
                            for (k, b) in entries {
                                let tail = k[sp.len()..].to_vec();
                                if let std::collections::hash_map::Entry::Vacant(e) =
                                    field_base.entry((target, tail.clone()))
                                {
                                    e.insert(b.clone());
                                }
                                field_list.push((target, tail, b));
                            }
                        }
                    }
                }
            }
            // B6-R8：match 绑定**嵌套枚举 payload**（`E::A(Inner)` → `h = payload(e, v, f)` 为聚合局部）：
            // 把 payload 内层基（`Inner.r` 的 `[Field r]`）传播为 `h` 的字段基（祖先补 e）→ `&mut *h.r` 可解析。
            if let Rvalue::EnumPayload {
                place: src,
                variant,
                index,
                ..
            } = value
            {
                if src.projections.is_empty() {
                    let entries = enum_base
                        .get(&(src.local.0, *variant, *index))
                        .cloned()
                        .unwrap_or_default();
                    for (iprefix, b) in entries {
                        if iprefix.is_empty() {
                            continue; // 直接引用 payload 由下面 ref 目标路径处理
                        }
                        let mut anc = vec![src.local.0];
                        anc.extend(b.ancestors.iter().copied());
                        let rb = RefBase {
                            ancestors: anc,
                            ..b
                        };
                        if let std::collections::hash_map::Entry::Vacant(e2) =
                            field_base.entry((target, iprefix.clone()))
                        {
                            e2.insert(rb.clone());
                            field_list.push((target, iprefix, rb));
                        }
                    }
                }
            }
            let target_is_ref = f
                .locals
                .get(target as usize)
                .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }));
            if !target_is_ref {
                continue;
            }
            let inherit = |src: u32| -> Option<RefBase> {
                ref_bases.get(&src).cloned().flatten().map(|rb| {
                    let mut anc = vec![src];
                    anc.extend(rb.ancestors.iter().copied());
                    RefBase {
                        ancestors: anc,
                        ..rb
                    }
                })
            };
            let base: Option<RefBase> = match value {
                Rvalue::Ref {
                    place: p, mutable, ..
                } => {
                    let root = p.local.0;
                    let path = path_of(p);
                    let root_is_ref = f
                        .locals
                        .get(root as usize)
                        .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }));
                    if root_is_ref && matches!(path.first(), Some(Segment::Deref)) {
                        // B6-R20：经引用链解析基（`&mut **r`、`&mut ***r2`）——逐层经 ref_bases 解到最终基
                        //（`r→r0→x`）；若基 root 仍是引用局部且路径以 Deref 开头则继续解。
                        let mut cur_root = root;
                        let mut cur_path = path;
                        let mut anc: Vec<u32> = Vec::new();
                        let mut resolved: Option<(u32, Vec<Segment>, bool)> = None;
                        while matches!(cur_path.first(), Some(Segment::Deref)) {
                            let Some(rb) = ref_bases.get(&cur_root).cloned().flatten() else {
                                break;
                            };
                            anc.push(cur_root);
                            anc.extend(rb.ancestors.iter().copied());
                            let rest: Vec<Segment> = cur_path[1..].to_vec();
                            let mut bp = rb.path.clone();
                            bp.extend(rest);
                            resolved = Some((rb.root, bp.clone(), rb.base_mut));
                            let nr_ref = f.locals.get(rb.root as usize).is_some_and(|l| {
                                matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                            });
                            if nr_ref && matches!(bp.first(), Some(Segment::Deref)) {
                                cur_root = rb.root;
                                cur_path = bp;
                                continue;
                            }
                            break;
                        }
                        resolved.map(|(rr, bp, bm)| RefBase {
                            root: rr,
                            path: bp,
                            ancestors: anc,
                            base_mut: bm || *mutable,
                        })
                    } else {
                        Some(RefBase {
                            root,
                            path,
                            ancestors: Vec::new(),
                            base_mut: *mutable,
                        })
                    }
                }
                Rvalue::Use(p) if p.projections.is_empty() => inherit(p.local.0),
                // B6-R4：match 绑定枚举 payload（`E::A(r)` → `r = payload(e, v, f)`）继承该变体字段的基；
                // 祖先补上枚举源 e（创建重借事实时排除 e 的旧事实；`&mut *r` 改挂 x）。
                Rvalue::EnumPayload {
                    place: src,
                    variant,
                    index,
                    ..
                } if src.projections.is_empty() => enum_base
                    .get(&(src.local.0, *variant, *index))
                    .and_then(|v| v.iter().find(|(p, _)| p.is_empty()).map(|(_, b)| b.clone()))
                    .map(|rb| {
                        let mut anc = vec![src.local.0];
                        anc.extend(rb.ancestors.iter().copied());
                        RefBase {
                            ancestors: anc,
                            ..rb
                        }
                    }),
                Rvalue::StrFromString {
                    string: Operand::Copy(p) | Operand::Move(p),
                    ..
                } if p.projections.is_empty() => inherit(p.local.0),
                Rvalue::Cast {
                    operand: Operand::Copy(p) | Operand::Move(p),
                    ..
                } if p.projections.is_empty() => inherit(p.local.0),
                _ => None,
            };
            // B6-R27：引用局部重赋值（`r = &mut x`；必经直写 / 条件分支写）——
            // 直写：覆盖为本次基并重置候选（旧值可写，如 M0b）；条件写：候选累积、ref_bases 置歧义
            //（创建期 `*r` 走多基 → 写任一候选/旧值拒，如 M1–M3）。
            let mut new_cands: Vec<RefBase> = Vec::new();
            if let Some(rb) = base.clone() {
                new_cands.push(rb);
            } else if let Rvalue::Use(p) = value {
                if p.projections.is_empty() {
                    if let Some(c) = ref_candidates.get(&p.local.0) {
                        new_cands.extend(c.iter().cloned());
                    }
                }
            }
            if non_straight {
                let dst = ref_candidates.entry(target).or_default();
                for b in new_cands {
                    if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                        dst.push(b);
                    }
                }
                // 仅**多候选**才置歧义（`r = &mut x` 两分支/旧值+新值）；单候选（分支里的 ref 临时
                // `_t = &mut a3`、循环内单基）保持精确 Some，避免破坏 vec_push/聚合 RHS 的基解析（R23/R25 回归）。
                if dst.len() > 1 {
                    ref_bases.insert(target, None);
                } else if let Some(b) = dst.first() {
                    ref_bases.insert(target, Some(b.clone()));
                }
            } else {
                match base {
                    Some(rb) => {
                        ref_candidates.insert(target, vec![rb.clone()]);
                        ref_bases.insert(target, Some(rb));
                    }
                    None => {
                        let dst = ref_candidates.entry(target).or_default();
                        for b in new_cands {
                            if !dst.iter().any(|x| x.root == b.root && x.path == b.path) {
                                dst.push(b);
                            }
                        }
                        ref_bases.insert(target, None);
                    }
                }
            }
        }
    }
    // B2-R7（GAP-25 H3 回归修复）：只有存在「待定义持有者」事实（传递链/字段目标/非简单目标）时才需要
    // `may_def_after`；纯 `let r = &x` 事实的持有者由创建语句自身定义 → 不需要。旧实现无条件对每个
    // 多块函数做 may-def 不动点（每块 clone BTreeSet）→ H3/readall 多块场景 O(n²)。
    let mut need_maydef = !pass_edges.is_empty();
    // B5-R28：`&mut T` 参数的合成基贷款事实（入口即活跃；见上面 param_base 说明）。
    let mut param_facts: Vec<usize> = Vec::new();
    let mut param_defs: Vec<u32> = Vec::new();
    for &local in &param_base {
        let id = facts.len();
        let mut b = Borrow::new(local, Vec::new(), BorrowKind::Mut, 0, local_name(f, local));
        b.holder = Some(local);
        killed_by.entry(local).or_default().push(id);
        facts.push(b);
        param_facts.push(id);
        param_defs.push(local);
    }
    // B6-R1（GAP-03 续）：**聚合/字段/数组元素中的引用重借用链**——`let w = Rm(&mut s);
    // let q: &mut String = &mut *w.r; s = ...; *q`：q 的事实 root 旧为 `w`（字段路径），
    // w 的贷款（root=s holder=w，R6 传播）在 w 最后使用（q 创建）后 NLL 释放 → 写 s 不冲突。
    // 修：记录每个**持有引用的局部** h 的“基贷款”（由 R6 传播事实给出：root/path/祖先/base_mut；
    // 多个不同基 → 歧义 None）；新建事实若经 `h.字段/下标.*` 重借用（root=h 非 ref 局部、路径在
    // Deref 前有字段/下标前缀）且 h 有唯一基 → 改挂基 root + 祖先链 [h, ...]，与 R26/R27 同一套冲突规则。
    // B8-R4：**`q = vec_pop(v)` / `vec_remove(v, i)` 取出的 `&mut` 元素**未建事实→根写/读漏检（L1/L5/L7/L9；rustc E0506）。
    // 扫描期按推入/弹出栈跟踪容器元素基：`vec_pop_roots[(bi,si)] = (容器, 被弹出元素基列表)`；`vec_remove` 取全部栈基。
    // 仅直线/入口块（非直线/循环清栈，保守不建）；聚合元素（Vec<WR>）不追（R5 候选）；`vec_push` 的 `&mut` 值基来自 `ref_bases`。
    let mut vec_pop_roots: HashMap<(usize, usize), (u32, Vec<RefBase>)> = HashMap::new();
    let mut scan_deref_base: HashMap<(usize, usize), (u32, Option<RefBase>)> = HashMap::new();
    {
        // B8-R6：**引用局部重赋值前的程序点基**（`r=&mut z1; q=&mut *r; r=&mut z2`——q 应挂 z1 而非最终 z2；
        // G1 旧 FP）。顺序扫描维护每个 ref 局部当前基；`&mut *r`/`&*r` 语句记录快照 `scan_deref_base`；
        // 非直线块赋值/分支 → 置 None（回退既有 ref_bases/多候选保守路径）。
        {
            let mut cur_base: HashMap<u32, Option<RefBase>> = HashMap::new();
            for prm in &f.params {
                let pl = prm.0;
                if let Some(l) = f.locals.get(pl as usize) {
                    if let l_types::TyData::Ref { mutable, .. } = types.data(l.ty) {
                        cur_base.insert(
                            pl,
                            Some(RefBase {
                                root: pl,
                                path: Vec::new(),
                                ancestors: Vec::new(),
                                base_mut: *mutable,
                            }),
                        );
                    }
                }
            }
            for (bi, block) in f.blocks.iter().enumerate() {
                let straight = bi == 0 || straight_blocks.contains(&bi);
                for (si, stmt) in block.stmts.iter().enumerate() {
                    let Statement::Assign { place, value } = stmt else {
                        continue;
                    };
                    if let Rvalue::Ref {
                        place: rp, mutable, ..
                    } = value
                    {
                        let rp_is_ref_local = f.locals.get(rp.local.0 as usize).is_some_and(|l| {
                            matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                        });
                        if straight
                            && rp_is_ref_local
                            && matches!(rp.projections.first(), Some(Projection::Deref { .. }))
                        {
                            if let Some(Some(b)) = cur_base.get(&rp.local.0).cloned() {
                                scan_deref_base.insert((bi, si), (rp.local.0, Some(b)));
                            }
                        }
                        if place.projections.is_empty() {
                            let tgt = place.local.0;
                            let tgt_is_ref = f.locals.get(tgt as usize).is_some_and(|l| {
                                matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                            });
                            if tgt_is_ref {
                                let base = if !straight {
                                    None
                                } else if rp.projections.is_empty() {
                                    // 直接取某局部地址：`&mut z1` → root=z1；`r = &mut r0`（r0 为引用局部）→ r 指向 r0 本身
                                    //（不是 r0 的基！`&mut **r`/`&mut ***r2` 需保留中间引用层，R20：祖先含 r0）→ root=rp.local/[]。
                                    Some(RefBase {
                                        root: rp.local.0,
                                        path: Vec::new(),
                                        ancestors: Vec::new(),
                                        base_mut: *mutable,
                                    })
                                } else {
                                    // 经解引用链（`r2 = &mut *r`）：按 cur_base 逐层解析（最多 6 层）。
                                    let mut cur = rp.local.0;
                                    let mut cpath: Vec<Segment> =
                                        rp.projections.iter().map(seg_of).collect();
                                    let mut anc: Vec<u32> = Vec::new();
                                    let mut res: Option<RefBase> = None;
                                    let mut guard = 0usize;
                                    while matches!(cpath.first(), Some(Segment::Deref)) && guard < 6
                                    {
                                        let Some(Some(rb)) = cur_base.get(&cur).cloned() else {
                                            break;
                                        };
                                        anc.push(cur);
                                        anc.extend(rb.ancestors.iter().copied());
                                        let rest: Vec<Segment> = cpath[1..].to_vec();
                                        let mut bp = rb.path.clone();
                                        bp.extend(rest);
                                        res = Some(RefBase {
                                            root: rb.root,
                                            path: bp.clone(),
                                            ancestors: anc.clone(),
                                            base_mut: rb.base_mut || *mutable,
                                        });
                                        let nr = f.locals.get(rb.root as usize).is_some_and(|l| {
                                            matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                                        });
                                        if nr && matches!(bp.first(), Some(Segment::Deref)) {
                                            cur = rb.root;
                                            cpath = bp;
                                            guard += 1;
                                            continue;
                                        }
                                        break;
                                    }
                                    res
                                };
                                cur_base.insert(tgt, base);
                            }
                        }
                    } else if place.projections.is_empty() {
                        let tgt = place.local.0;
                        if f.locals.get(tgt as usize).is_some_and(|l| {
                            matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                        }) {
                            cur_base.insert(tgt, None);
                        }
                    }
                }
            }
        }
        // B8-R5：**含 &mut 的聚合元素**（`Vec<WR>`/`Vec<WR2>`）——聚合构造根表（`WR(&mut z1)` → [z1]；`WR2` → [z1,z2]；
        // 字段 ref 基来自 `ref_bases`，内层聚合递归）。`vec_push(v, WR(&mut z1))` 的聚合临时/局部据此压栈，pop/remove 取出后为 w 建根事实。
        let mut agg_roots_scan: HashMap<u32, Vec<u32>> = HashMap::new();
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign {
                    place,
                    value: Rvalue::Aggregate { ty, fields },
                } = stmt
                else {
                    continue;
                };
                if !place.projections.is_empty()
                    || !ty_contains_mut_ref(types, *ty, 0)
                    || ty_contains_vec(types, *ty, 0)
                {
                    continue;
                }
                let mut rs: Vec<u32> = Vec::new();
                for fld in fields {
                    if let Some(p) = operand_place(fld) {
                        if let Some(Some(rb)) = ref_bases.get(&p.local.0) {
                            if !rs.contains(&rb.root) {
                                rs.push(rb.root);
                            }
                        } else if let Some(v) = agg_roots_scan.get(&p.local.0) {
                            for r in v {
                                if !rs.contains(r) {
                                    rs.push(*r);
                                }
                            }
                        }
                    }
                }
                if !rs.is_empty() {
                    agg_roots_scan.insert(place.local.0, rs);
                }
            }
        }
        let mut vec_stack: HashMap<(u32, Vec<Segment>), Vec<Vec<RefBase>>> = HashMap::new();
        let vec_key = |p: &Place| -> Option<(u32, Vec<Segment>)> {
            let segs: Vec<Segment> = p.projections.iter().map(seg_of).collect();
            if segs.iter().all(|s| matches!(s, Segment::Field(_))) {
                Some((p.local.0, segs))
            } else {
                None
            }
        };
        for (bi, block) in f.blocks.iter().enumerate() {
            let straight = bi == 0 || straight_blocks.contains(&bi);
            for (si, stmt) in block.stmts.iter().enumerate() {
                let Statement::Assign { place, value } = stmt else {
                    continue;
                };
                let mut clear_key: Option<(u32, Vec<Segment>)> = None;
                match value {
                    Rvalue::VecPush { vec, value: op, .. } => {
                        if let Some(k) = vec_key(vec) {
                            let roots: Vec<RefBase> = if straight {
                                let mut rs = Vec::new();
                                if let Some(p) = operand_place(op) {
                                    if p.projections.is_empty() {
                                        if let Some(Some(rb)) = ref_bases.get(&p.local.0) {
                                            rs.push(rb.clone());
                                        } else if let Some(roots) = agg_roots_scan.get(&p.local.0) {
                                            for r in roots {
                                                rs.push(RefBase {
                                                    root: *r,
                                                    path: Vec::new(),
                                                    ancestors: Vec::new(),
                                                    base_mut: true,
                                                });
                                            }
                                        }
                                    }
                                }
                                rs
                            } else {
                                Vec::new()
                            };
                            if straight && !roots.is_empty() {
                                vec_stack.entry(k).or_default().push(roots);
                            } else {
                                vec_stack.remove(&k);
                            }
                        }
                    }
                    Rvalue::VecPop { vec, .. } => {
                        if let Some(k) = vec_key(vec) {
                            let popped = if straight {
                                vec_stack.get_mut(&k).and_then(|st| st.pop())
                            } else {
                                None
                            };
                            let q_tracked = place.projections.is_empty()
                                && place_ty_of(f, place).is_some_and(|ty| {
                                    matches!(
                                        types.data(ty),
                                        l_types::TyData::Ref { mutable: true, .. }
                                    ) || (ty_contains_mut_ref(types, ty, 0)
                                        && !ty_contains_vec(types, ty, 0))
                                });
                            if let Some(rs) = popped {
                                if q_tracked {
                                    vec_pop_roots.insert((bi, si), (k.0, rs));
                                }
                            } else {
                                vec_stack.remove(&k);
                            }
                        }
                    }
                    Rvalue::VecRemove { vec, index, .. }
                    | Rvalue::VecSwapRemove { vec, index, .. } => {
                        if let Some(k) = vec_key(vec) {
                            let all = if straight {
                                let mut rs: Vec<RefBase> = Vec::new();
                                if let Some(st) = vec_stack.get(&k) {
                                    // 常量下标取该元素基；动态/越界 → 取全部元素基（保守多基）。
                                    let cidx = match index {
                                        Operand::Constant(l_mir::mir::ConstValue::Int {
                                            value,
                                            ..
                                        }) => Some(*value as usize),
                                        _ => None,
                                    };
                                    if let Some(i) = cidx {
                                        if let Some(grp) = st.get(i) {
                                            rs = grp.clone();
                                        }
                                    }
                                    if rs.is_empty() {
                                        for grp in st.iter() {
                                            for rb in grp {
                                                if !rs
                                                    .iter()
                                                    .any(|x| x.root == rb.root && x.path == rb.path)
                                                {
                                                    rs.push(rb.clone());
                                                }
                                            }
                                        }
                                    }
                                }
                                rs
                            } else {
                                Vec::new()
                            };
                            let q_tracked = place.projections.is_empty()
                                && place_ty_of(f, place).is_some_and(|ty| {
                                    matches!(
                                        types.data(ty),
                                        l_types::TyData::Ref { mutable: true, .. }
                                    ) || (ty_contains_mut_ref(types, ty, 0)
                                        && !ty_contains_vec(types, ty, 0))
                                });
                            if straight && !all.is_empty() && q_tracked {
                                vec_pop_roots.insert((bi, si), (k.0, all));
                            }
                            vec_stack.remove(&k);
                        }
                    }
                    Rvalue::VecClear { vec, .. }
                    | Rvalue::VecTruncate { vec, .. }
                    | Rvalue::VecDrain { vec, .. }
                    | Rvalue::VecSet { vec, .. }
                    | Rvalue::VecInsert { vec, .. }
                    | Rvalue::VecExtend { vec, .. }
                    | Rvalue::VecSort { vec, .. }
                    | Rvalue::VecRetain { vec, .. }
                    | Rvalue::VecReverse { vec, .. }
                    | Rvalue::VecShrinkToFit { vec, .. } => {
                        if let Some(k) = vec_key(vec) {
                            clear_key = Some(k);
                        }
                    }
                    _ => {}
                }
                if let Some(k) = clear_key {
                    vec_stack.remove(&k);
                }
            }
        }
    }
    // B8-R5：聚合 pop 出 q（`let w: WR = vec_pop(v)`）→ 预计算 q 的基（单根=基；多根=歧义），供 R26 在事实构建循环里
    // **先于** holder_base 建立时解析 `&mut *w.r` 重借用（P4：q 事实 root=z1 祖先 [w]；无此则 q 事实 root=w 漏报）。
    let mut agg_pop_base: HashMap<u32, Option<RefBase>> = HashMap::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            let Statement::Assign { place, value } = stmt else {
                continue;
            };
            if !place.projections.is_empty()
                || !matches!(
                    value,
                    Rvalue::VecPop { .. } | Rvalue::VecRemove { .. } | Rvalue::VecSwapRemove { .. }
                )
            {
                continue;
            }
            let Some((_c, roots)) = vec_pop_roots.get(&(bi, si)) else {
                continue;
            };
            let q = place.local.0;
            let q_is_agg = f.locals.get(q as usize).is_some_and(|l| {
                ty_contains_mut_ref(types, l.ty, 0) && !ty_contains_vec(types, l.ty, 0)
            });
            if !q_is_agg {
                continue;
            }
            let hb = if roots.len() == 1 {
                Some(RefBase {
                    root: roots[0].root,
                    path: roots[0].path.clone(),
                    ancestors: Vec::new(),
                    base_mut: true,
                })
            } else {
                None
            };
            agg_pop_base.insert(q, hb);
        }
    }
    let mut holder_base: HashMap<u32, Option<RefBase>> = HashMap::new();
    // B8-R3：**重赋值 `&mut` 字段后旧根仍被借用**（F1 `w.r=&mut z2; z1=5; *w.r=7` → rustc E0506）：记录被覆盖的旧根，
    // 窗口（重赋值后、聚合最后一次使用前）内写/读旧根 → 拒（放在写根检查之前；旧事实仍按原逻辑杀，避免干扰 `*w.r` 解析）。
    let mut stale_field_roots: Vec<(u32, u32, (usize, usize))> = Vec::new();
    // B10-R22（A55）：**闭包 env 捕获的 `&mut` 聚合临时引用**（FnMut 写 env 字段时 lowering 发 `_t = ref mut sa`；
    // env 聚合 `_env = (&mut SA,){copy _t}`；closure 聚合引用 `_env`）——这些 `_t` 的整根 `&mut sa` 事实会
    // 把「闭包只写 `sa.arr…` 时外部移动/读/写不相交 `sa.w`」也拒（A55 保守 FP；Rust 2021 不相交捕获允）。
    // 捕获窗口已由「路径精确捕获窗口 + 根规则（p1..p6）」覆盖，故此事实跳过，由路径规则判定。
    let mut env_capture_temps: std::collections::HashSet<u32> = std::collections::HashSet::new();
    {
        let mut env_of: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
        for block in &f.blocks {
            for stmt in &block.stmts {
                if let Statement::Assign {
                    place,
                    value: Rvalue::Aggregate { fields: ef, .. },
                } = stmt
                {
                    if !place.projections.is_empty() {
                        continue;
                    }
                    let mut temps = Vec::new();
                    for fld in ef {
                        if let Some(src) = operand_place(fld) {
                            if src.projections.is_empty()
                                && is_internal_name(f, src)
                                && f.locals.get(src.local.0 as usize).is_some_and(|l| {
                                    matches!(
                                        types.data(l.ty),
                                        l_types::TyData::Ref { mutable: true, .. }
                                    )
                                })
                            {
                                temps.push(src.local.0);
                            }
                        }
                    }
                    if !temps.is_empty() {
                        env_of.insert(place.local.0, temps);
                    }
                }
            }
        }
        for block in &f.blocks {
            for stmt in &block.stmts {
                if let Statement::Assign {
                    value: Rvalue::Aggregate { ty, fields },
                    ..
                } = stmt
                {
                    if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                        continue;
                    }
                    if let Some(ev) = fields.iter().find_map(operand_place) {
                        if let Some(ts) = env_of.get(&ev.local.0) {
                            for t in ts {
                                env_capture_temps.insert(*t);
                            }
                        }
                    }
                }
            }
        }
    }
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            if let Statement::Assign { place, value } = stmt {
                let mut bs = Vec::new();
                collect_refs(value, &mut bs, f);
                if matches!(value, Rvalue::Ref { .. }) && env_capture_temps.contains(&place.local.0)
                {
                    bs.clear();
                }
                // B10-R3（A16/D10）：**隐式重借用**——`let g: &mut T = place`（目标具名 &mut 局部、来源是投影
                // `&mut` 场所）等价于 `let g: &mut T = &mut *place`；合成同形 Borrow（root=来源局部、path=投影+Deref），
                // 后续事实映射/持有者/NLL 与显式 `&mut *place` 完全一致（A16/D10 FP 修复）。
                if let Rvalue::Use(src) = value {
                    let target_mut_named = place.projections.is_empty()
                        && !is_internal_name(f, place)
                        && f.locals.get(place.local.0 as usize).is_some_and(|l| {
                            matches!(types.data(l.ty), l_types::TyData::Ref { mutable: true, .. })
                        });
                    if target_mut_named
                        && !src.projections.is_empty()
                        && place_ty_of(f, src).is_some_and(|ty| {
                            matches!(types.data(ty), l_types::TyData::Ref { mutable: true, .. })
                        })
                    {
                        let mut path = path_of(src);
                        path.push(Segment::Deref);
                        bs.push(Borrow::new(
                            src.local.0,
                            path,
                            BorrowKind::Mut,
                            0,
                            local_name(f, src.local.0),
                        ));
                    }
                }
                for b in bs {
                    // B5-R26：经 ref 局部重借用（`&*a`/`&mut *a`，事实路径以 Deref 开头且 root 是 ref 局部）
                    // → 改挂到最终被借用根，并记祖先 ref 链（创建/访问时排除它们的事实）。
                    let mut b = b;
                    let orig_kind = b.kind;
                    let mut anc: Vec<u32> = Vec::new();
                    let mut rewritten = false;
                    // B6-R27：引用局部重赋值多候选（条件写）→ 直接 `*r` 走多基（元素基 + 整引用局部代理）。
                    let mut multi_ref: Option<Vec<RefBase>> = None;
                    // B7-R19：动态多基数组（R14）——声明前置供 R18/R19 的 vec_get 重借用分支使用。
                    let mut dyn_whole: Option<Vec<Segment>> = None;
                    let mut dyn_elem_bases: Vec<RefBase> = Vec::new();
                    // B7-R18：`&mut *vec_get(v,i)` / `&*vec_get(v,i)`——重借用 VecGet 临时（`_8.*`）：
                    // q 事实挂元素基 + 祖先 [容器]（同 R1 `&mut *sv.v[0]`）；否则容器替换/变更漏报（XA/XB）。
                    if matches!(b.path.first(), Some(Segment::Deref)) {
                        // B7-R20：`vec_get` 重借用统一走动态多基（R14 代理 + 逐元素基）；**常量下标也含兄弟
                        // 元素**（YD：idx 恒 0 写兄弟根 z2 → 拒；与 R1 K4/Rust/YC 一致）。R18 常量精确路径保留为回退。
                        if let Some((container, prefix, snap)) =
                            vecget_dyn_origin.get(&b.root).cloned()
                        {
                            // B7-R19：动态下标/无精确映射的 `&mut *vec_get(v, i)` → 走 R14 动态多基
                            //（整聚合代理 root=容器 + 逐元素基事实；元素基取扫描期快照）。
                            for eb in snap {
                                if !dyn_elem_bases
                                    .iter()
                                    .any(|x| x.root == eb.root && x.path == eb.path)
                                {
                                    dyn_elem_bases.push(eb);
                                }
                            }
                            let container_is_ref =
                                f.locals.get(container as usize).is_some_and(|l| {
                                    matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                                });
                            if !dyn_elem_bases.is_empty() || container_is_ref {
                                dyn_whole = Some(prefix.clone());
                                let mut pth = prefix;
                                pth.push(Segment::Deref);
                                pth.push(Segment::Index);
                                b.root = container;
                                b.path = pth;
                                b.label = local_name(f, container);
                                rewritten = true;
                            }
                        } else if let Some((container, hb)) =
                            vecget_temp_origin.get(&b.root).cloned()
                        {
                            let rest: Vec<Segment> = b.path[1..].to_vec();
                            let mut bp = hb.path.clone();
                            bp.extend(rest);
                            let mut a = vec![container];
                            a.extend(hb.ancestors.iter().copied());
                            b.root = hb.root;
                            b.path = bp;
                            b.label = local_name(f, b.root);
                            anc = a;
                            rewritten = true;
                            if orig_kind == BorrowKind::Shared && hb.base_mut {
                                b.kind = BorrowKind::Mut;
                                b.soft_shared = true;
                            }
                        }
                    }
                    if !rewritten && matches!(b.path.first(), Some(Segment::Deref)) {
                        // B6-R20：**引用链解析**——`&mut **r`/`&mut ***r2` 逐层经 `ref_bases` 解到最终基
                        //（`r→r0→x`）；每过一层把该引用局部记入 ancestors（重借用链，创建冲突/读豁免按链）。
                        let mut cur_root = b.root;
                        let mut cur_path = b.path.clone();
                        let mut a: Vec<u32> = Vec::new();
                        let mut bm = false;
                        let mut first_layer = true;
                        while matches!(cur_path.first(), Some(Segment::Deref)) {
                            let snap = if first_layer {
                                scan_deref_base
                                    .get(&(bi, si))
                                    .filter(|(r, _)| *r == cur_root)
                                    .and_then(|(_, ob)| ob.clone())
                            } else {
                                None
                            };
                            first_layer = false;
                            let rb_opt = match snap {
                                Some(rb) => Some(rb),
                                None => ref_bases.get(&cur_root).cloned().flatten(),
                            };
                            let Some(rb) = rb_opt else {
                                if a.is_empty() && cur_path.len() == 1 {
                                    if let Some(cands) = ref_candidates.get(&cur_root).cloned() {
                                        if !cands.is_empty() {
                                            multi_ref = Some(cands);
                                        }
                                    }
                                }
                                break;
                            };
                            a.push(cur_root);
                            a.extend(rb.ancestors.iter().copied());
                            let rest: Vec<Segment> = cur_path[1..].to_vec();
                            let mut bp = rb.path.clone();
                            bp.extend(rest);
                            cur_root = rb.root;
                            cur_path = bp;
                            bm = bm || rb.base_mut;
                            let nr_ref = f.locals.get(cur_root as usize).is_some_and(|l| {
                                matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                            });
                            if nr_ref && matches!(cur_path.first(), Some(Segment::Deref)) {
                                continue;
                            }
                            break;
                        }
                        if !a.is_empty() {
                            b.root = cur_root;
                            b.path = cur_path;
                            b.label = local_name(f, b.root);
                            anc = a;
                            // B5-R27：共享重借用自 `&mut` 基础贷款 → 有效 kind=Mut（直接读/写根拒绝），
                            // 标 soft_shared 以便渲染为 `&`、经源/派生读豁免、按共享传播持有者。
                            if orig_kind == BorrowKind::Shared && bm {
                                b.kind = BorrowKind::Mut;
                                b.soft_shared = true;
                            }
                            rewritten = true;
                        }
                    }
                    // B6-R1：经聚合/字段/数组元素里保存的引用重借用（root=h 非 ref 局部；路径在
                    // Deref 前有字段/下标前缀）→ 基贷款：B6-R2 先按**字段前缀**查（多基字段各归各的
                    // `&mut *w.a`/`&mut *w.b`），再回退 R1 的整持有者唯一基（holder_base）；改挂基 root + 祖先链。
                    // B6-R14（GAP-03）：运行时下标（无法常量解析的 Index）在**多基聚合**上保守化——
                    // 无法确定借的是哪个元素基 → 整聚合代理事实（覆盖 arr[i]/arr[0]/v.len() 等整聚合访问）
                    // + 逐元素基事实（覆盖写/读 a、b 等被借元素）。`dyn_whole = Some(聚合前缀)` 表示启用。
                    let has_multi_ref = multi_ref.is_some();
                    if let Some(cands) = multi_ref {
                        dyn_elem_bases = cands;
                        dyn_whole = Some(Vec::new());
                        rewritten = true;
                    }
                    if !rewritten {
                        // B6-R1/R2/R4/R5：经聚合/字段/数组/Vec 元素里保存的引用重借用（root=h 非 ref 局部）
                        // → 用**最后一个 Deref** 作重借用点；前缀 key：含 Index → 最后一个 Index 的常量下标
                        //（`[Field("#i")]`）；否则前缀本身（`[Field r]` / tuple `[Field "0"]`）。
                        // 先查字段/元素基（field_base），回退 R1 的整持有者唯一基（holder_base）。
                        if let Some(dpos) = b.path.iter().rposition(|s| matches!(s, Segment::Deref))
                        {
                            if dpos > 0 {
                                // 注：`place` 是赋值目标（`_q = ref mut ...`），不是 Ref 自身的 place；实际投影在
                                // `value = Rvalue::Ref { place, .. }` 里（下标常量信息在那里）。非直接 Ref 值回退路径段。
                                let key = match value {
                                    Rvalue::Ref { place: rp, .. }
                                        if rp.projections.len() >= dpos =>
                                    {
                                        key_from_projections(&rp.projections[..dpos], f)
                                    }
                                    _ => b.path[..dpos].to_vec(),
                                };
                                // B7-R6：优先用扫描期程序点提示（q 早于后续替换时不被最终映射污染）；
                                // 无提示（普通字段/元素借用的顺序/静态场景）回退原 field_base/holder_base。
                                let hb = scan_ref_base
                                    .get(&(bi, si))
                                    .filter(|(r, _)| *r == b.root)
                                    .map(|(_, hb)| hb.clone())
                                    .or_else(|| field_base.get(&(b.root, key.clone())).cloned())
                                    .or_else(|| match holder_base.get(&b.root) {
                                        Some(Some(h)) => Some(h.clone()),
                                        _ => None,
                                    })
                                    .or_else(|| match agg_pop_base.get(&b.root) {
                                        Some(Some(h)) => Some(h.clone()),
                                        _ => None,
                                    });
                                if hb.is_none() && key == vec![Segment::Index] {
                                    // B6-R14：运行时下标 + 多基/未解析 → 收集该聚合下所有元素基（`#i` 键，
                                    // 与动态下标前缀一致的）+ 记整聚合前缀（供代理事实）。
                                    let h = b.root;
                                    let prefix = match value {
                                        Rvalue::Ref { place: rp, .. }
                                            if rp.projections.len() >= dpos =>
                                        {
                                            prefix_from_projections(&rp.projections[..dpos])
                                        }
                                        _ => prefix_from_path(&b.path[..dpos]),
                                    };
                                    let mut seen: Vec<(u32, Vec<Segment>)> = Vec::new();
                                    for ((g, k), eb) in field_base.iter() {
                                        let elem_key = matches!(
                                            k.last(),
                                            Some(Segment::Field(n)) if n.starts_with('#')
                                        );
                                        if *g == h
                                            && elem_key
                                            && k.len() > prefix.len()
                                            && k[..prefix.len()] == prefix[..]
                                            && !seen
                                                .iter()
                                                .any(|(r, p)| *r == eb.root && *p == eb.path)
                                        {
                                            seen.push((eb.root, eb.path.clone()));
                                            dyn_elem_bases.push(eb.clone());
                                        }
                                    }
                                    if !dyn_elem_bases.is_empty() {
                                        dyn_whole = Some(prefix);
                                    }
                                } else if hb.is_none() {
                                    // B6-R23（IR-43）：条件/循环块 `vec_push` 多候选基（vec_ambig）——
                                    // 重借用经该 Vec 元素（`&mut *sv.v[0]`）时映射缺失 → 保守改挂全部候选基
                                    // + 整 Vec 代理（dyn_whole 用 Vec 前缀），写任一候选基都冲突；`*q` 仍允许。
                                    let h = b.root;
                                    let prefix = match value {
                                        Rvalue::Ref { place: rp, .. }
                                            if rp.projections.len() >= dpos =>
                                        {
                                            prefix_from_projections(&rp.projections[..dpos])
                                        }
                                        _ => prefix_from_path(&b.path[..dpos]),
                                    };
                                    let mut best: Option<(Vec<Segment>, Vec<RefBase>)> = None;
                                    for ((vg, vk), list) in vec_candidates.iter() {
                                        if *vg == h
                                            && !list.is_empty()
                                            && (key.starts_with(vk) || prefix.starts_with(vk))
                                        {
                                            let better = best
                                                .as_ref()
                                                .map(|(bp, _)| vk.len() > bp.len())
                                                .unwrap_or(true);
                                            if better {
                                                best = Some((vk.clone(), list.clone()));
                                            }
                                        }
                                    }
                                    if let Some((vk, list)) = best {
                                        let mut seen: Vec<(u32, Vec<Segment>)> = Vec::new();
                                        for eb in list {
                                            if !seen
                                                .iter()
                                                .any(|(r, p)| *r == eb.root && *p == eb.path)
                                            {
                                                seen.push((eb.root, eb.path.clone()));
                                                dyn_elem_bases.push(eb);
                                            }
                                        }
                                        if !dyn_elem_bases.is_empty() {
                                            dyn_whole = Some(vk);
                                        }
                                    }
                                }
                                if let Some(hb) = hb {
                                    let h = b.root;
                                    let rest: Vec<Segment> = b.path[dpos + 1..].to_vec();
                                    // B9-R17：记录祖先 h → 被引用点的字段来源（Deref 前路径）。
                                    b.origin = b.path[..dpos].to_vec();
                                    let mut bp = hb.path.clone();
                                    bp.extend(rest);
                                    let mut a = vec![h];
                                    a.extend(hb.ancestors.iter().copied());
                                    b.root = hb.root;
                                    b.path = bp;
                                    b.label = local_name(f, b.root);
                                    anc = a;
                                    if orig_kind == BorrowKind::Shared && hb.base_mut {
                                        b.kind = BorrowKind::Mut;
                                        b.soft_shared = true;
                                    }
                                }
                            }
                        }
                    }
                    b.ancestors = anc;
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
                    if b.kind == BorrowKind::Mut && !b.soft_shared {
                        let chosen = holders
                            .iter()
                            .copied()
                            .find(|h| f.locals[*h as usize].name != "tmp")
                            .unwrap_or(place.local.0);
                        holders = vec![chosen];
                    }
                    if holders.len() != 1
                        || holders.first() != Some(&place.local.0)
                        || !place.projections.is_empty()
                    {
                        need_maydef = true;
                    }
                    let base_anc = b.ancestors.clone();
                    // B6-R27：引用局部多候选（`*r` 多基）时**不建主事实**（root=r/[Deref]）——整引用局部
                    // 代理事实（root=r, path=[]）+ 逐候选元素基事实已覆盖；否则主事实与代理/元素事实同
                    // `r` 根触发“中间引用 r 正被借用”误报（M1–M3）。
                    let skip_main = has_multi_ref;
                    if !skip_main {
                        for (hi, h) in holders.iter().copied().enumerate() {
                            let mut bb = b.clone();
                            bb.holder = Some(h);
                            // 下游持有者（pass_edges 传播/拷贝）：祖先链补上其上游持有者，读豁免/创建排除按链生效。
                            if hi > 0 {
                                let mut a = base_anc.clone();
                                a.extend(holders[..hi].iter().copied());
                                bb.ancestors = a;
                            }
                            // B6-R1：记录“持有引用的局部 h”的基贷款（供经其字段/下标重借用解析）。
                            if bb.root != h && bb.root != u32::MAX {
                                let rec = RefBase {
                                    root: bb.root,
                                    path: bb.path.clone(),
                                    ancestors: bb.ancestors.clone(),
                                    base_mut: bb.kind == BorrowKind::Mut || bb.soft_shared,
                                };
                                let ok = match holder_base.get(&h) {
                                    None => {
                                        holder_base.insert(h, Some(rec.clone()));
                                        true
                                    }
                                    Some(Some(prev)) => {
                                        prev.root == rec.root && prev.path == rec.path
                                    }
                                    Some(None) => false,
                                };
                                if !ok && holder_base.contains_key(&h) {
                                    holder_base.insert(h, None);
                                }
                            }
                            let id = facts.len();
                            if bb.root != u32::MAX {
                                killed_by.entry(bb.root).or_default().push(id);
                            }
                            killed_by.entry(h).or_default().push(id);
                            facts.push(bb);
                            stmt_new[bi][si].push(id);
                        }
                    }
                    // B6-R14：运行时下标 + 多基聚合——补建「整聚合代理事实」（root=h，path=聚合前缀）
                    // 与「逐元素基事实」（root=eb.root，path=eb.path，祖先 [h]+eb.ancestors）。
                    // 效果：`let q=&mut *arr[i]` 后写/读 `a`/`b`、`arr[0]`、`arr[i]`、`v[0]`、`v.len()`、
                    // `vec_push(v,..)` 等均冲突（与 Rust 一致）；`*q` 读写仍允许（map 多事实歧义 → 走 probe 自身）。
                    if let Some(prefix) = dyn_whole {
                        let h = b.root;
                        // B6-R27：引用局部多候选时**先建逐候选元素基事实、后建整引用局部代理**——否则代理
                        // 事实（root=r）先入 state 后，元素基事实（祖先首=r）触发“中间引用 r 正被借用”误报。
                        let mut entries: Vec<(u32, Vec<Segment>)> = Vec::new();
                        if has_multi_ref {
                            for eb in &dyn_elem_bases {
                                entries.push((eb.root, eb.path.clone()));
                            }
                            entries.push((h, prefix.clone()));
                        } else {
                            entries.push((h, prefix.clone()));
                            for eb in &dyn_elem_bases {
                                entries.push((eb.root, eb.path.clone()));
                            }
                        }
                        for (eroot, epath) in entries {
                            let is_whole = eroot == h && epath == prefix;
                            for (hi, hh) in holders.iter().copied().enumerate() {
                                let mut bb = b.clone();
                                bb.holder = Some(hh);
                                bb.root = eroot;
                                bb.path = epath.clone();
                                bb.label = local_name(f, eroot);
                                // B7-R20：容器本身是 `&mut` 引用局部（参数 `&mut SV`/`&mut Vec`）时，代理事实
                                // root=容器；**祖先不放容器**（否则「中间引用」规则会把容器当中间引用误报）——
                                // 该情况由 R2/R3 的 ref-local 容器特例（root==容器）识别。
                                // B7-R20：仅「非多候选 + 容器本身是 `&mut` 引用局部（参数容器）」时祖先不放容器
                                //（否则 R27 多候选引用局部 r 的代理/元素事实祖先链变化 → 重复 &mut x 误报）。
                                let ref_container = !has_multi_ref
                                    && f.locals.get(h as usize).is_some_and(|l| {
                                        matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                                    });
                                let mut a: Vec<u32> =
                                    if ref_container { Vec::new() } else { vec![h] };
                                if is_whole {
                                    // B6-R14：整聚合代理事实的祖先含本语句持有者——跳过同语句主事实
                                    //（root=h/[Index,Deref]，与代理事实是同一笔贷款）的自冲突。
                                    a.extend(holders.iter().copied());
                                } else if let Some(eb) = dyn_elem_bases
                                    .iter()
                                    .find(|eb| eb.root == eroot && eb.path == epath)
                                {
                                    a.extend(eb.ancestors.iter().copied());
                                }
                                if hi > 0 {
                                    a.extend(holders[..hi].iter().copied());
                                }
                                bb.ancestors = a;
                                if bb.root != hh && bb.root != u32::MAX {
                                    let rec = RefBase {
                                        root: bb.root,
                                        path: bb.path.clone(),
                                        ancestors: bb.ancestors.clone(),
                                        base_mut: bb.kind == BorrowKind::Mut || bb.soft_shared,
                                    };
                                    let ok = match holder_base.get(&hh) {
                                        None => {
                                            holder_base.insert(hh, Some(rec.clone()));
                                            true
                                        }
                                        Some(Some(prev)) => {
                                            prev.root == rec.root && prev.path == rec.path
                                        }
                                        Some(None) => false,
                                    };
                                    if !ok && holder_base.contains_key(&hh) {
                                        holder_base.insert(hh, None);
                                    }
                                }
                                let id = facts.len();
                                if bb.root != u32::MAX {
                                    killed_by.entry(bb.root).or_default().push(id);
                                }
                                killed_by.entry(hh).or_default().push(id);
                                facts.push(bb);
                                stmt_new[bi][si].push(id);
                            }
                        }
                    }
                }
            }
        }
    }

    // B7-R22：**match/枚举 payload 移动取出的 `&mut` 绑定别名**（`let r = match e { EV::A(q) => q, EV::B(q) => q }`）：
    // `EnumPayload`/临时链把 &mut 移到具名 ref 局部 r 时只更新 ref_bases/ref_candidates、**未建事实** → 写被借根
    // （`z1=5` while r live）漏报（Q2g/Q2j/Q2k 旧允 FN；rustc E0506）。为具名 mut-ref 目标补事实（root=各候选基，
    // holder=r，祖先=基链+[r]）；限定候选基链含 Enum（避免影响 R14/R17 既有 match 引用路径）。
    {
        for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                let Statement::Assign { place, value } = stmt else {
                    continue;
                };
                if !place.projections.is_empty() {
                    continue;
                }
                let target = place.local.0;
                let is_mut_ref_named = f.locals.get(target as usize).is_some_and(|l| {
                    matches!(types.data(l.ty), l_types::TyData::Ref { mutable: true, .. })
                        && l.name != "tmp"
                });
                if !is_mut_ref_named {
                    continue;
                }
                let from_enum_or_temp = match value {
                    Rvalue::EnumPayload { .. } => true,
                    Rvalue::Use(p) if p.projections.is_empty() => f
                        .locals
                        .get(p.local.0 as usize)
                        .is_some_and(|l| l.name == "tmp"),
                    _ => false,
                };
                if !from_enum_or_temp {
                    continue;
                }
                let mut bases: Vec<RefBase> =
                    ref_candidates.get(&target).cloned().unwrap_or_default();
                if bases.is_empty() {
                    if let Some(Some(rb)) = ref_bases.get(&target).cloned() {
                        bases.push(rb);
                    }
                }
                for rb in bases {
                    let has_enum_anc = rb.ancestors.iter().any(|&a| {
                        f.locals
                            .get(a as usize)
                            .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Enum(_)))
                    });
                    if !has_enum_anc && !matches!(value, Rvalue::EnumPayload { .. }) {
                        continue;
                    }
                    if facts.iter().any(|fc| {
                        fc.holder == Some(target) && fc.root == rb.root && fc.path == rb.path
                    }) {
                        continue;
                    }
                    let mut nf = Borrow::new(
                        rb.root,
                        rb.path.clone(),
                        BorrowKind::Mut,
                        0,
                        local_name(f, rb.root),
                    );
                    nf.holder = Some(target);
                    let mut a = rb.ancestors.clone();
                    a.push(target);
                    nf.ancestors = a;
                    let id = facts.len();
                    killed_by.entry(rb.root).or_default().push(id);
                    killed_by.entry(target).or_default().push(id);
                    facts.push(nf);
                    stmt_new[bi][si].push(id);
                }
            }
        }
    }

    // B7-R23：**枚举 payload 聚合移动取出的 `&mut` 事实重挂**——`enum EW { A(WR), B(WR) }`（WR 含 `&mut i64`）/
    // `EVV { A(Vec<&mut i64>), ... }`：`let w = match e { EW::A(w) => w, EW::B(w) => w }` 后，构造期事实 holder 仍在
    // 被搬进枚举的源局部（`v`/`&mut` 临时），match 移动 e 后事实随源结束，payload 结果 `w`（聚合）未继承 →
    // 写被借根 `z1=5` 漏报（R1f/R2c/R2d 旧允 FN；rustc E0506）。
    // 做法：顺序扫描赋值，维护 `moved[局部]` = 已搬入该局部的源局部集合（Aggregate/Use 聚合移动/EnumPayload 传播）；
    // 在 **EnumPayload → 聚合目标**处，把 holder ∈ moved[枚举源]∪{源} 的事实改挂到 payload 目标（后续 `Use` 聚合移动链
    // 由 B6-R16 继续改挂到 w）；重算 holder_base[目标]。ref 目标（`EV{A(&mut i64)}`）仍由 R22 处理（避免 R3 误报）。
    {
        let mut moved: std::collections::HashMap<u32, std::collections::BTreeSet<u32>> =
            std::collections::HashMap::new();
        // payload 聚合派生链（payload 目标及其后续 Use 聚合/Vec 移动目标）
        let mut derived: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign { place, value } = stmt else {
                    continue;
                };
                if !place.projections.is_empty() {
                    continue;
                }
                let def = place.local.0;
                let sources: std::collections::BTreeSet<u32> = match value {
                    Rvalue::Aggregate { fields, .. } => {
                        let mut s = std::collections::BTreeSet::new();
                        for fld in fields {
                            if let Some(p) = operand_place(fld) {
                                s.insert(p.local.0);
                                if let Some(ms) = moved.get(&p.local.0) {
                                    s.extend(ms.iter().copied());
                                }
                            }
                        }
                        s
                    }
                    Rvalue::Use(p) if p.projections.is_empty() => {
                        let mut s = std::collections::BTreeSet::new();
                        s.insert(p.local.0);
                        if let Some(ms) = moved.get(&p.local.0) {
                            s.extend(ms.iter().copied());
                        }
                        s
                    }
                    Rvalue::EnumPayload { place: src, .. } if src.projections.is_empty() => {
                        let mut s = std::collections::BTreeSet::new();
                        s.insert(src.local.0);
                        if let Some(ms) = moved.get(&src.local.0) {
                            s.extend(ms.iter().copied());
                        }
                        s
                    }
                    _ => std::collections::BTreeSet::new(),
                };
                // B7-R24：**聚合构造（`O(w)`/`(w,1)` 等）里的聚合/引用搬入**同样重挂 holder 到目标 `o`——
                // `let o=O(w); z1=5; *o.w.r=7` 中 w 被搬入 o 后事实 holder=w 随 w 结束 → 写 z1 漏报（S6 旧允 FN；
                // rustc E0506）。payload 聚合/Vec 目标（R23）与 Aggregate 聚合目标共用重挂逻辑。
                // B8-R12：Aggregate 重挂仅限**含引用的聚合**（`O(w)`/`WR`/元组/数组含 `&mut`）——普通数据聚合
                // （`[i64;2]`/`(i64,i64)`/`P2(i64,i64)`）里 `*q` 只是读穿引用（q 未被搬入），把 q 事实重挂到
                // 聚合目标会让它在聚合前按 NLL 释放 → `[*q, z1]`/`(*q,z1)` 后续字段/后续读漏检（D2/D6 旧 FN）。
                let agg_has_ref =
                    matches!(value, Rvalue::Aggregate { ty, .. } if ty_contains_ref(types, *ty, 0));
                let rehome_here = (matches!(value, Rvalue::EnumPayload { .. })
                    && (local_is_aggregate(f, types, def) || local_is_vec(f, types, def)))
                    || (matches!(value, Rvalue::Aggregate { .. })
                        && local_is_aggregate(f, types, def)
                        && agg_has_ref);
                if rehome_here {
                    let mut moved_any = false;
                    for fc in facts.iter_mut() {
                        if let Some(h) = fc.holder {
                            if sources.contains(&h) {
                                fc.holder = Some(def);
                                fc.ancestors.push(h);
                                moved_any = true;
                            }
                        }
                    }
                    if moved_any {
                        derived.insert(def);
                        let mut uniq: Option<(u32, Vec<Segment>)> = None;
                        let mut multi = false;
                        for fc in facts.iter() {
                            if fc.holder == Some(def) {
                                match &uniq {
                                    None => uniq = Some((fc.root, fc.path.clone())),
                                    Some((r, pth)) if *r == fc.root && *pth == fc.path => {}
                                    Some(_) => multi = true,
                                }
                            }
                        }
                        let rb = if multi {
                            None
                        } else {
                            uniq.map(|(root, path)| RefBase {
                                root,
                                path,
                                ancestors: Vec::new(),
                                base_mut: true,
                            })
                        };
                        holder_base.insert(def, rb);
                    }
                }
                if !sources.is_empty() {
                    let e = moved.entry(def).or_default();
                    e.extend(sources);
                }
                // B7-R26：**`vec_push(p, v)` 把含 &mut 的聚合/Vec 搬进 Vec p**——元素事实 holder 仍在 v（或临时），
                // 移动后随 v 结束；p 未继承 → `Vec<Vec<&mut>>`/`Vec<WRV>` push 后写被借根漏报（C1/C3 旧允 FN；
                // rustc E0506）。按 value 源集合把 holder 重挂到容器 p（derived+holder_base）；p 未使用/死后按 NLL 放行
                //（A2/C7 允）；`Vec<WR>`（C4）保持 R2 既有元素事实。
                if let Rvalue::VecPush { vec, value: op, .. } = value {
                    if vec.projections.is_empty() {
                        let target = vec.local.0;
                        let mut srcs: std::collections::BTreeSet<u32> =
                            std::collections::BTreeSet::new();
                        if let Some(vp) = operand_place(op) {
                            srcs.insert(vp.local.0);
                            if vp.projections.is_empty() {
                                if let Some(ms) = moved.get(&vp.local.0) {
                                    srcs.extend(ms.iter().copied());
                                }
                            }
                        }
                        if !srcs.is_empty() && local_is_vec(f, types, target) {
                            let mut moved_any = false;
                            for fc in facts.iter_mut() {
                                if let Some(h) = fc.holder {
                                    if srcs.contains(&h) {
                                        fc.holder = Some(target);
                                        fc.ancestors.push(h);
                                        moved_any = true;
                                    }
                                }
                            }
                            if moved_any {
                                derived.insert(target);
                                let mut uniq: Option<(u32, Vec<Segment>)> = None;
                                let mut multi = false;
                                for fc in facts.iter() {
                                    if fc.holder == Some(target) {
                                        match &uniq {
                                            None => uniq = Some((fc.root, fc.path.clone())),
                                            Some((r, pth)) if *r == fc.root && *pth == fc.path => {}
                                            Some(_) => multi = true,
                                        }
                                    }
                                }
                                let rb = if multi {
                                    None
                                } else {
                                    uniq.map(|(root, path)| RefBase {
                                        root,
                                        path,
                                        ancestors: Vec::new(),
                                        base_mut: true,
                                    })
                                };
                                holder_base.insert(target, rb);
                            }
                            let e = moved.entry(target).or_default();
                            e.extend(srcs);
                        }
                    }
                }
                if let Rvalue::Use(p) = value {
                    if p.projections.is_empty()
                        && derived.contains(&p.local.0)
                        && (local_is_aggregate(f, types, def) || local_is_vec(f, types, def))
                        && (local_is_aggregate(f, types, p.local.0)
                            || local_is_vec(f, types, p.local.0))
                    {
                        let src = p.local.0;
                        for fc in facts.iter_mut() {
                            if fc.holder == Some(src) {
                                fc.holder = Some(def);
                                fc.ancestors.push(src);
                            }
                        }
                        derived.insert(def);
                        let mut uniq: Option<(u32, Vec<Segment>)> = None;
                        let mut multi = false;
                        for fc in facts.iter() {
                            if fc.holder == Some(def) {
                                match &uniq {
                                    None => uniq = Some((fc.root, fc.path.clone())),
                                    Some((r, pth)) if *r == fc.root && *pth == fc.path => {}
                                    Some(_) => multi = true,
                                }
                            }
                        }
                        let rb = if multi {
                            None
                        } else {
                            uniq.map(|(root, path)| RefBase {
                                root,
                                path,
                                ancestors: Vec::new(),
                                base_mut: true,
                            })
                        };
                        holder_base.insert(def, rb);
                    }
                }
            }
        }
        // 后处理（R24）：`vec_get(w.v, i)` 的临时根（`vecget_dyn_origin` 键）且容器是派生聚合 h、扫描快照为空
        // （嵌套 WRV 的 `w.v` 元素基未建）→ 引用事实改挂 root=h + 祖先 [h]（w 的事实经祖先链保活；`vec_push(w.v)`
        // 与写被借根 z1 都能命中；S2b/S3b 旧允 FN）。
        // R25：枚举 payload 派生聚合（w=WRV）的嵌套 Vec 元素基未进扫描快照 → 上面只把 q 事实改挂 root=w；
        // 写兄弟/同元素根 z1/z2（Q1/Q2/Q7）仍不命中。按容器 w 的当前元素根（holder==w 的事实 root）为 q
        // 追加**代理事实** root=z1/z2（holder=q，祖先含 w）——`z1/z2=5` while q live 命中；`*q` 仍允（多持有者事实）；
        // `vec_push(w.v)` 仍由原 root=w 事实命中；q 死/NLL 后代理随 q 结束（Q6 允）。
        let mut holder_roots: std::collections::HashMap<u32, Vec<u32>> =
            std::collections::HashMap::new();
        for fc in facts.iter() {
            if let Some(h) = fc.holder {
                if fc.root != h {
                    holder_roots.entry(h).or_default().push(fc.root);
                }
            }
        }
        let mut proxies: Vec<(usize, Borrow)> = Vec::new();
        for (idx, fc) in facts.iter_mut().enumerate() {
            let t = fc.root;
            if let Some((cont, _, bases)) = vecget_dyn_origin.get(&t) {
                if derived.contains(cont) && bases.is_empty() {
                    fc.ancestors.push(*cont);
                    fc.root = *cont;
                    fc.label = local_name(f, *cont);
                    // 仅**多元素根**（holder_base 歧义）才需代理；唯一根时下方第二段已把 q 事实 root 改挂到该根
                    //（再加代理会重复事实并在 push/&mut y 处产生多余自冲突诊断）。
                    if let Some(rs) = holder_roots.get(cont).filter(|rs| rs.len() > 1) {
                        for r in rs.iter().copied() {
                            if r == *cont {
                                continue;
                            }
                            let mut nf = fc.clone();
                            nf.root = r;
                            nf.path = Vec::new();
                            nf.label = local_name(f, r);
                            proxies.push((idx, nf));
                        }
                    }
                }
            }
        }
        for (orig, nf) in proxies {
            let id = facts.len();
            facts.push(nf);
            for stmts in stmt_new.iter_mut() {
                for st in stmts.iter_mut() {
                    if st.contains(&orig) {
                        st.push(id);
                    }
                }
            }
        }
        // 后处理：payload 派生局部（w）上建立的经元素重借用事实（root==w，如 `q=&mut *w[0]`）→ 改挂到 w 的
        // 基 root（`z1`）+ 祖先含 w；否则写 z1 时 q 事实 root=w 无法命中（R2c 旧允 FN）。
        for h in derived.iter().copied() {
            let Some(Some(rb)) = holder_base.get(&h).cloned() else {
                continue;
            };
            if rb.root == h {
                continue;
            }
            for fc in facts.iter_mut() {
                if fc.root == h && fc.holder != Some(h) {
                    let mut np = rb.path.clone();
                    np.extend(fc.path.iter().cloned());
                    fc.root = rb.root;
                    fc.path = np;
                    fc.ancestors.push(h);
                    fc.label = local_name(f, rb.root);
                }
            }
        }
    }

    // B6-R3：给聚合字段事实标 `holder_path`（holder==w 且 root/path 与字段基一致）——`*w.a`/`*w.b` 读写
    // 映射据此按字段选基（多基字段各归各的），不再依赖“整持有者唯一基”。
    for (w, prefix, base) in &field_list {
        for fct in facts.iter_mut() {
            if fct.holder == Some(*w)
                && fct.root == base.root
                && fct.path == base.path
                && fct.holder_path.is_empty()
            {
                fct.holder_path = prefix.clone();
            }
        }
    }

    // B6-R16（GAP-03）：**移动/字段移动时的贷款持有者重挂**——`v = w`（Vec 移动）、`s.v = w`（Vec 移到字段）、
    // `s = s2`（聚合移动）后，原 ref 事实 holder=源局部，源被移动后其贷款会随源 NLL 结束 → 目标局部仍持有引用
    // 却无事实（`s = s2; x=5; *s.a=6` 写新 x 旧允许）。按赋值顺序把 holder==源 的事实改挂到目标
    //（字段移动同时把字段前缀拼到 holder_path），随后运行期「旧贷款结束」按新根保留这些新事实。
    {
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign { place, value } = stmt else {
                    continue;
                };
                let Rvalue::Use(p) = value else { continue };
                if !p.projections.is_empty() {
                    // B6-R18：`_11 = _7.v`（字段 Vec 移到临时）——把 sb 在 [Field v] 前缀下的 ref 事实
                    // 改挂到临时 `_11`（hp 去掉前缀、ancestors+=sb）；随后 `_3.v = _11` 再重挂到 sa。
                    let sp: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                    if place.projections.is_empty()
                        && sp.iter().all(|s| matches!(s, Segment::Field(_)))
                    {
                        let def = place.local.0;
                        let srcroot = p.local.0;
                        let def_agg = f.locals.get(def as usize).is_some_and(|l| {
                            matches!(
                                types.data(l.ty),
                                l_types::TyData::Array { .. }
                                    | l_types::TyData::Struct(_)
                                    | l_types::TyData::Tuple(_)
                                    | l_types::TyData::Vec(_)
                            )
                        });
                        if def_agg {
                            let mut map_roots: Vec<u32> = Vec::new();
                            for ((v2, k), b) in &field_base {
                                if *v2 == srcroot && k.len() > sp.len() && k[..sp.len()] == sp[..] {
                                    map_roots.push(b.root);
                                }
                            }
                            for fc in facts.iter_mut() {
                                if fc.holder == Some(srcroot)
                                    && fc.holder_path.len() > sp.len()
                                    && fc.holder_path[..sp.len()] == sp[..]
                                    && (map_roots.is_empty() || map_roots.contains(&fc.root))
                                {
                                    fc.holder = Some(def);
                                    fc.holder_path = fc.holder_path[sp.len()..].to_vec();
                                    fc.ancestors.push(srcroot);
                                }
                            }
                            let mut uniq: Option<(u32, Vec<Segment>)> = None;
                            let mut multi = false;
                            for fc in facts.iter() {
                                if fc.holder == Some(def) {
                                    match &uniq {
                                        None => uniq = Some((fc.root, fc.path.clone())),
                                        Some((r, pth)) if *r == fc.root && *pth == fc.path => {}
                                        Some(_) => multi = true,
                                    }
                                }
                            }
                            let rb = if multi {
                                None
                            } else {
                                uniq.map(|(root, path)| RefBase {
                                    root,
                                    path,
                                    ancestors: Vec::new(),
                                    base_mut: true,
                                })
                            };
                            holder_base.insert(def, rb);
                        }
                    }
                    continue;
                }
                let src = p.local.0;
                if place.projections.is_empty() {
                    let def = place.local.0;
                    let vec_move = local_is_vec(f, types, def) && local_is_vec(f, types, src);
                    let agg_move = local_is_aggregate(f, types, def)
                        && local_is_aggregate(f, types, src)
                        && !local_is_vec(f, types, src);
                    if vec_move || agg_move {
                        // B6-R17：**只重挂“当前值”的事实**——源局部可能还残留已被前一次赋值丢弃的旧事实
                        //（多级移动链 `a=b; c=a`：z/w 旧事实 holder 还是 a，但 a 当前映射已是 x/y）。
                        // 以源当前的 `field_base` 映射根（或 `ref_bases` 根）判定；无映射（如 `Holder<&dyn>`）
                        // 时退回全量重挂。
                        let mut map_roots: Vec<u32> = Vec::new();
                        for ((v, _), b) in &field_base {
                            if *v == src {
                                map_roots.push(b.root);
                            }
                        }
                        if let Some(Some(rb)) = ref_bases.get(&src) {
                            map_roots.push(rb.root);
                        }
                        for fc in facts.iter_mut() {
                            if fc.holder == Some(src)
                                && (map_roots.is_empty() || map_roots.contains(&fc.root))
                            {
                                fc.holder = Some(def);
                                fc.ancestors.push(src);
                            }
                        }
                        // 重算 holder_base[def]（唯一基 or 歧义）——旧值（源）事实已改挂。
                        let mut uniq: Option<(u32, Vec<Segment>)> = None;
                        let mut multi = false;
                        for fc in facts.iter() {
                            if fc.holder == Some(def) {
                                match &uniq {
                                    None => uniq = Some((fc.root, fc.path.clone())),
                                    Some((r, pth)) if *r == fc.root && *pth == fc.path => {}
                                    Some(_) => multi = true,
                                }
                            }
                        }
                        let rb = if multi {
                            None
                        } else {
                            uniq.map(|(root, path)| RefBase {
                                root,
                                path,
                                ancestors: Vec::new(),
                                base_mut: true,
                            })
                        };
                        holder_base.insert(def, rb);
                    }
                } else {
                    let vp: Vec<Segment> = place.projections.iter().map(seg_of).collect();
                    if vp.iter().all(|s| matches!(s, Segment::Field(_))) {
                        // 字段移动的源：`s.v = w`（src 为 Vec/聚合局部）；或字段到字段
                        // `sa.a = sb.a`（RHS 非空投影：srcroot=sb、sp=[Field a]）。
                        let psegs: Vec<Segment> = p.projections.iter().map(seg_of).collect();
                        if !psegs.is_empty() && psegs.iter().all(|s| matches!(s, Segment::Field(_)))
                        {
                            let srcroot = p.local.0;
                            let root = place.local.0;
                            let mut map_roots: Vec<u32> = Vec::new();
                            for ((v2, k), b) in &field_base {
                                if *v2 == srcroot
                                    && k.len() > psegs.len()
                                    && k[..psegs.len()] == psegs[..]
                                {
                                    map_roots.push(b.root);
                                }
                            }
                            for fc in facts.iter_mut() {
                                if fc.holder == Some(srcroot)
                                    && fc.holder_path.len() > psegs.len()
                                    && fc.holder_path[..psegs.len()] == psegs[..]
                                    && (map_roots.is_empty() || map_roots.contains(&fc.root))
                                {
                                    fc.holder = Some(root);
                                    let mut nhp = vp.clone();
                                    nhp.extend(fc.holder_path[psegs.len()..].iter().cloned());
                                    fc.holder_path = nhp;
                                    fc.ancestors.push(srcroot);
                                }
                            }
                        } else if local_is_vec(f, types, src) || local_is_aggregate(f, types, src) {
                            // 字段 Vec/聚合移动（`s.v = w`、`s.a = _11`）：holder src → root s，holder_path 前加字段前缀。
                            // 同样只重挂 w 当前映射根的事实（陈旧旧事实不重挂）。
                            let root = place.local.0;
                            let mut map_roots: Vec<u32> = Vec::new();
                            for ((v, _), b) in &field_base {
                                if *v == src {
                                    map_roots.push(b.root);
                                }
                            }
                            for fc in facts.iter_mut() {
                                if fc.holder == Some(src)
                                    && (map_roots.is_empty() || map_roots.contains(&fc.root))
                                {
                                    fc.holder = Some(root);
                                    let mut nhp = vp.clone();
                                    nhp.extend(fc.holder_path.iter().cloned());
                                    fc.holder_path = nhp;
                                    fc.ancestors.push(src);
                                }
                            }
                        }
                    } else if vp.iter().any(|s| matches!(s, Segment::Index)) {
                        // B6-R28：元素/下标目标移动（`sv.v[0] = r`、`sc.a[0] = r2`）——源引用局部事实重挂到
                        // 元素槽：holder=root，holder_path=元素 key（`[Field v, #0]` / `[Field a, #0]`）。
                        let root = place.local.0;
                        let key = key_from_projections(&place.projections, f);
                        if key != vec![Segment::Index] {
                            let mut map_roots: Vec<u32> = Vec::new();
                            for ((v, k), b) in &field_base {
                                if *v == src && k.len() > key.len() && k[..key.len()] == key[..] {
                                    map_roots.push(b.root);
                                }
                            }
                            for fc in facts.iter_mut() {
                                if fc.holder == Some(src)
                                    && (map_roots.is_empty() || map_roots.contains(&fc.root))
                                {
                                    fc.holder = Some(root);
                                    fc.holder_path = key.clone();
                                    fc.ancestors.push(src);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    // B5-R23（GAP-03 缺陷修复）：**`&mut` 引用不能直接复制**（`let b = a` / `b = a`，源局部类型是裸 `&mut T`）。
    // 复制会产生两个独占别名（a、b 都能写同一处），借用事实无法用一个 root 同时约束两者；Rust 语义是 move。
    // 允许：重借用 `let b: &mut T = &mut *a`、共享重借用 `let b: &T = &*a`、`&mut→&` 隐式共享（Cast）。
    // 放在 `facts.is_empty()` 早退之前：函数参数 `fn f(a: &mut T) { let b = a }` 可能无任何 `Rvalue::Ref` 事实。
    for block in &f.blocks {
        for stmt in &block.stmts {
            if let Statement::Assign { place, value } = stmt {
                let mut bad = false;
                match value {
                    // 注：源或目标是编译器内部名（`tmp` 条件 temp/调用返回值 temp、`_` 通配丢弃 `let _ = r`、
                    // `<for-iter>` 等 `for x in xs` 循环迭代器临时）→ 跳过；用户可见的裸 `&mut` 复制
                    // 是「具名 &mut 局部 → 具名 &mut 局部」（`let b: &mut T = a` / `b = a`）。
                    Rvalue::Use(src) => {
                        if is_bare_mut_ref(types, f, src)
                            && !is_internal_name(f, src)
                            && is_mut_ref_ty(types, f, place)
                            && place.projections.is_empty()
                            && !is_internal_name(f, place)
                        {
                            bad = true;
                        }
                    }
                    // 聚合字段拷贝裸 `&mut` 局部也拒绝（如 `HM(a)`/`(a,)` 存进用户局部 h/t）；
                    // **例外**：目标为编译器临时 `tmp` —— 闭包 env 构造 `env_tmp = (&mut C,){copy a}`
                    //（FnMut 捕获语义，编译器内部；不走用户可见别名）。用户聚合目标为具名局部（见 MIR
                    // `_3 = aggregate HM { copy _2 }`）→ 仍拒绝。
                    // 注：**胖引用构造** `_2 = aggregate &mut [T] { copy ptr, const len }` 的 `ty` 是
                    // `Ref{..}`，字段是「指针+长度」表示（不是用户可见的 &mut 别名）→ 跳过；`&mut` 胖引用
                    // 直接复制仍走上面的 `Use` 拒绝。
                    Rvalue::Aggregate { ty, fields }
                        if ty_contains_mut_ref(types, *ty, 0)
                            && !matches!(types.data(*ty), l_types::TyData::Ref { .. })
                            && place.projections.is_empty()
                            && !is_internal_name(f, place) =>
                    {
                        for fld in fields {
                            if let Some(p) = operand_place(fld) {
                                // 字段来自**具名 &mut 局部**才是用户可见别名（`HM(a)`/`[a, a]`）；
                                // 字段来自编译器 temp（`Rm(&mut m)` 的 `_tmp = ref mut m`）→ 不是复制用户别名。
                                if is_bare_mut_ref(types, f, p) && !is_internal_name(f, p) {
                                    bad = true;
                                }
                            }
                        }
                    }
                    _ => {}
                }
                if bad {
                    diags.push(
                        Diagnostic::error(
                            codes::BORROW_CONFLICT,
                            f.span,
                            "`&mut` 引用不能直接复制（`let b = a` / `b = a`）——会得到两个独占别名",
                        )
                        .with_help(
                            "重借用写 `let b: &mut T = &mut *a`；共享写 `let b: &T = &*a`；或让 `b` 接管后不再用 `a`",
                        ),
                    );
                }
            }
        }
    }
    // B8-R4：为弹/删出的 `&mut` 元素建事实（root=元素根，holder=q；q 为新持有者）——`*q` 写、根写/读、再次 push 同根均按事实冲突。
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            let Statement::Assign { place, value } = stmt else {
                continue;
            };
            if !place.projections.is_empty()
                || !matches!(
                    value,
                    Rvalue::VecPop { .. } | Rvalue::VecRemove { .. } | Rvalue::VecSwapRemove { .. }
                )
            {
                continue;
            }
            let Some((_cont, roots)) = vec_pop_roots.get(&(bi, si)).cloned() else {
                continue;
            };
            let q = place.local.0;
            // B8-R5：聚合 q（`let w: WR = vec_pop(v)` / `WR2`）设 `holder_base[w]`（单根=基；多根=歧义），
            // 使 `&mut *w.r` 重借用按 R26 改挂根 z1 + 祖先 [w]（P4 拒），`*w.r` 写仍按基/自身事实（P2 允）。
            let q_is_agg = f.locals.get(q as usize).is_some_and(|l| {
                ty_contains_mut_ref(types, l.ty, 0) && !ty_contains_vec(types, l.ty, 0)
            });
            if q_is_agg {
                let hb = if roots.len() == 1 {
                    Some(RefBase {
                        root: roots[0].root,
                        path: roots[0].path.clone(),
                        ancestors: Vec::new(),
                        base_mut: true,
                    })
                } else {
                    None
                };
                holder_base.insert(q, hb);
            }
            for rb in roots {
                let mut b = Borrow::new(
                    rb.root,
                    rb.path.clone(),
                    BorrowKind::Mut,
                    0,
                    local_name(f, rb.root),
                );
                b.holder = Some(q);
                b.label = local_name(f, q);
                let id = facts.len();
                killed_by.entry(b.root).or_default().push(id);
                killed_by.entry(q).or_default().push(id);
                facts.push(b);
                stmt_new[bi][si].push(id);
            }
        }
    }
    // B7-R15：闭包捕获具名 `&mut` 局部后原局部仍可用/可再次捕获 → 与 env 别名（独立于 facts，放在早退之前）。
    check_closure_mut_capture(f, fns, types, diags);
    // B9-R22（IR-83 残留）：含 `&mut` 聚合裸局部移出后源再用 → 拒（rustc E0382）。
    check_aggregate_move_uses(f, fns, types, diags);
    // B9-R37（D332/D333 FN-2）：FnOnce 闭包只能消费一次（重复调用/复制/循环调用 → 拒）。
    check_closure_consumption(f, fns, types, diags, inherited_caps);
    // B2-R7：**没有任何借用事实 → 借用检查不可能报任何诊断**（全部 BORROW-CONFLICT 都需 facts/state）。
    // 跳过 may-def / NLL / 数据流（对无借用的大函数（H3 100k 行、readall 等）是纯开销；旧实现 O(n²)）。
    // B8-R1：**无 Ref 事实但含引用/函数指针/闭包局部或参数**（`fn g(a:&mut i64){ two(a,a) }` / `apply_mut` 的 `f(a,a)`）
    // 也要跑运行期调用点检查——否则引用参数别名漏检（R1/P16 旧允 FN）。平凡无引用函数仍走快路径。
    // B9-R34（D325 必修 FN）：**闭包体**即使无 `Ref` 事实/无引用局部也不能走事实空早退——
    // 闭包体 `_1 = _0.*.cap0` 后 `take_wn(_1.arr[idx].inner)` 等“元素来源按值复制/移出”必须由
    // 主循环的 `check_mut_ref_copy_out`（R21 ①）/元素规则拒绝（rustc E0507/E0508）。
    // 闭包体小（少 locals/语句），走完整循环开销可忽略。
    let closure_body = f.name.starts_with("__closure");
    if facts.is_empty()
        && !closure_body
        && !f.locals.iter().any(|l| {
            matches!(
                types.data(l.ty),
                l_types::TyData::Ref { .. }
                    | l_types::TyData::Fn { .. }
                    | l_types::TyData::Closure { .. }
            )
        })
    {
        return;
    }
    // GAP-03 新批 R6：沿 pass_edges 预登记的「下游持有者」事实在其定义语句之前是 pending（不能按活跃性
    // 释放）。但若某条路径**永远不会定义**该持有者（如 `let w = R(&s); if .. { return 1 }; let w2 = w` 的
    // 提前返回路径：来源事实已复制给 w2/x，但它们在此路径未定义），pending 事实会一路留到 `drop(s)` →
    // 对合法 NLL 误报「无法析构 s」。用 may-def-after（本块或可达后继定义过的局部）判断：pending 持有者
    // 若在本块/可达后继都不会被定义，则释放该事实。
    let mut may_def_after: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    if need_maydef {
        let mut def_blocks: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
        for (bi, block) in f.blocks.iter().enumerate() {
            for stmt in &block.stmts {
                let (_, defs) = stmt_use_def(f, types, stmt);
                for d in defs {
                    def_blocks[bi].insert(d);
                }
            }
        }
        loop {
            let mut changed = false;
            for bi in (0..n).rev() {
                let mut s = def_blocks[bi].clone();
                for succ in successors(&f.blocks[bi].terminator) {
                    if let Some(x) = may_def_after.get(succ.0 as usize) {
                        s.extend(x.iter().copied());
                    }
                }
                if s != may_def_after[bi] {
                    may_def_after[bi] = s;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    // GL-11b 主线 R23：NLL 活跃性——借用事实活到持有者最后一次使用（而非 StorageDead/作用域末）。
    let nll = compute_nll(f, types);

    // 2. 块级数据流：in[b] = ∪ out[pred]；worklist 迭代到不动点。
    // B8-R10：**实参临时 `&mut` 借用活到调用**——`tmp = ref mut a[0]`/`&mut z1` 作为后续 Call 的实参时，
    // lowering 在续实参求值语句之前创建临时；若仍按「tmp 语句结束即释放」，`take(&mut a[0], a[0])`、
    // `take(&mut a[0], a[0]+a[1])`、`take(&mut *vec_get(v,0), *vec_get(v,0))` 的后续实参读取看不到借用 → FN。
    // 识别「tmp 引用临时 → 后续同块首次使用为 Call 的 arg j」：其事实保留到调用语句末；Call 实参检查按
    // 实参次序排除「更后实参 / 两阶段接收者」的临时事实（M1/M1b/p.bump(p.b) 保持允）。
    let mut arg_tmp_keep: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut call_arg_tmps: HashMap<(usize, usize), Vec<(u32, usize)>> = HashMap::new();
    // B8-R13：**方法接收者两阶段借用**（`p.bump(p.b + 1)`）——接收者临时 `_t = ref mut p` 在实参求值语句
    // 期间是「保留」阶段（Rust 两阶段）：允许共享读 `p.*`（`*_t` 的根/字段），不参与读冲突；独占写/借仍冲突。
    // 仅直接地点接收者（事实 ancestors 为空：`p`/`s.a`）；经引用局部接收者（`r.bump(p.b)`，ancestors 含 r）不豁免。
    let mut receiver_reserved: Vec<ReservedReceiver> = Vec::new();
    for (bi, block) in f.blocks.iter().enumerate() {
        for (si, stmt) in block.stmts.iter().enumerate() {
            let Statement::Assign {
                place,
                value: Rvalue::Ref { .. },
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty() || !holder_is_tmp(f, place.local.0) {
                continue;
            }
            let tgt = place.local.0;
            // B8-R10：跨块（`take(&mut a[0], a[0]+a[1])` 的 add 溢出检查把 call 放到后续块）按块序找
            // tgt 的首次使用；仅当首次使用是 Call 的实参（arg j）时保留。
            'find_tmp_use: for (bj, block2) in f.blocks.iter().enumerate() {
                for (sj, stmt2) in block2.stmts.iter().enumerate() {
                    if (bj, sj) <= (bi, si) {
                        continue;
                    }
                    let (uses2, _) = stmt_use_def(f, types, stmt2);
                    if !uses2.contains(&tgt) {
                        continue;
                    }
                    if let Statement::Assign {
                        value:
                            Rvalue::Call {
                                callee,
                                args: cargs,
                                ..
                            },
                        ..
                    } = stmt2
                    {
                        if let Some(j) = cargs
                            .iter()
                            .position(|op| operand_place(op).is_some_and(|p| p.local.0 == tgt))
                        {
                            arg_tmp_keep.insert((bi, si));
                            call_arg_tmps.entry((bj, sj)).or_default().push((tgt, j));
                            let is_method_call = matches!(
                                callee,
                                l_mir::Callee::Fn(fid)
                                    if fns
                                        .get(fid.0 as usize)
                                        .is_some_and(|cf| is_method_name(&cf.name))
                            );
                            if is_method_call && j == 0 {
                                receiver_reserved.push(((bi, si), tgt, (bj, sj)));
                            }
                        }
                    }
                    break 'find_tmp_use;
                }
            }
        }
    }
    let mut in_state: Vec<Option<BTreeSet<usize>>> = vec![None; n];
    in_state[0] = Some(param_facts.iter().copied().collect());
    // GL-11b NLL：每个块入口「已经执行过赋值」的局部（may-defined）。传递链里下游持有者（如
    // `t = (&s) as &str` 的 `t`）的借用事实在创建点就登记，但它的**定义语句**还没执行；
    // 在定义之前不能按活跃性释放（否则 `_2` 在 `_2 = cast` 之前不 live 会被立刻释放）。
    let mut defined_in: Vec<Option<BTreeSet<u32>>> = vec![None; n];
    defined_in[0] = Some(param_defs.iter().copied().collect());
    let mut work: VecDeque<usize> = VecDeque::new();
    work.push_back(0);
    let mut queued = vec![false; n];
    queued[0] = true;
    // 诊断去重：同一 (code, message) 只报一次（循环会多次经过同一冲突点）。
    let mut found: BTreeMap<String, Diagnostic> = BTreeMap::new();

    while let Some(bi) = work.pop_front() {
        queued[bi] = false;
        let mut state = in_state[bi].clone().unwrap_or_default();
        let mut defined = defined_in[bi].clone().unwrap_or_default();
        // GL-11b NLL：进入块时，持有者已定义且在到达路径上都不再活跃 → 借用已结束，先释放。
        // R6：pending 持有者若本块/可达后继都不会定义 → 也释放（提前返回路径上未定义的传递持有者）。
        // B7-R1：**祖先链保活**——活跃事实的 `ancestors` 含持有者 h 时（如 `q = &mut *sv.v[1]` 的
        // 祖先含 `sv`），h 必须视为活跃：否则 `sv` 在 MIR 里无后续使用 → 同聚合其它元素贷款
        //（`sv.v[0]` 持 `&mut z1`）被提前释放 → 写 `z1` 误放行（rustc 拒）。仅在带该祖先的事实
        // 活跃（其持有者为 MIR 活跃的命名局部；tmp/pending 不计）期间保活；事实释放后恢复正常 NLL。
        let anc_live: BTreeSet<u32> = state
            .iter()
            .filter_map(|id| {
                let fd = &facts[*id];
                let h0 = fd.holder?;
                if holder_is_tmp(f, h0) || !nll.live_in[bi].contains(&h0) {
                    return None;
                }
                Some(fd.ancestors.iter().copied())
            })
            .flatten()
            .collect();
        state.retain(|id| match facts[*id].holder {
            Some(h) => {
                (holder_live_or_pending(f, &nll.live_in[bi], &defined, h) || anc_live.contains(&h))
                    && (defined.contains(&h) || may_def_after[bi].contains(&h))
            }
            None => true,
        });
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
                    // B8-R4：`vec_pop`/`vec_remove` 取出元素后，容器不再持有该元素的旧事实（弹/删出）；先释放再检查新 q 事实。
                    if let Some((cont, roots)) = vec_pop_roots.get(&(bi, si)) {
                        state.retain(|id| {
                            !(facts[*id].holder == Some(*cont)
                                && roots.iter().any(|rb| rb.root == facts[*id].root))
                        });
                    }
                    // B7-R10：记录从 Vec 元素 / `vec_get` 复制出的临时 `&mut`（容器根局部）。
                    if place.projections.is_empty() {
                        let tl = place.local.0;
                        let is_tmp = f.locals.get(tl as usize).is_some_and(|l| l.name == "tmp");
                        let is_mut_ref = place_ty_of(f, place).is_some_and(|ty| {
                            matches!(types.data(ty), l_types::TyData::Ref { mutable: true, .. })
                        });
                        if is_tmp && is_mut_ref {
                            match value {
                                Rvalue::VecGet { vec, .. } => {
                                    vec_elem_temps.insert(tl, vec.local.0);
                                    vecget_container.insert(tl, vec.local.0);
                                    if let Some((c, er)) = scan_vecget_root.get(&(bi, si)) {
                                        if *c == vec.local.0 {
                                            vecget_elem.insert(tl, *er);
                                        }
                                    }
                                }
                                Rvalue::Use(src) if !src.projections.is_empty() => {
                                    // 仅当场所在字段链在首个 Index 前出现 Vec 字段 → Vec 元素（数组字段不记）。
                                    let mut container: Option<u32> = None;
                                    for proj in &src.projections {
                                        match proj {
                                            Projection::Field { ty, .. } => {
                                                if matches!(
                                                    types.data(*ty),
                                                    l_types::TyData::Vec(_)
                                                ) {
                                                    container = Some(src.local.0);
                                                    break;
                                                }
                                            }
                                            Projection::Index { .. } => break,
                                            _ => {}
                                        }
                                    }
                                    if let Some(c) = container {
                                        vec_elem_temps.insert(tl, c);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    // B7-R10：经临时 `&mut` 写 Vec 元素 while 容器有活跃元素借用 → 拒（HE/FB）。
                    if let Some(&container) = vec_elem_temps.get(&place.local.0) {
                        if matches!(place.projections.first(), Some(Projection::Deref { .. })) {
                            if let Some(&qid) = state.iter().find(|&&id| {
                                let fd = &facts[id];
                                let Some(h) = fd.holder else {
                                    return false;
                                };
                                h != place.local.0
                                    && f.locals.get(h as usize).is_some_and(|l| {
                                        matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                                    })
                                    && fd.root != container
                                    && fd.ancestors.first() == Some(&container)
                            }) {
                                record(
                                    &mut found,
                                    Some(
                                        Diagnostic::error(
                                            codes::BORROW_CONFLICT,
                                            f.span,
                                            format!(
                                                "不能通过元素临时 `&mut` 写元素（`{}`）：容器正被 `{}` 借用；改用 `&mut *v[i]` 重借用（受借用检查）",
                                                render_place(place, f),
                                                facts[qid].render()
                                            ),
                                        )
                                        .with_help(
                                            "元素借用活跃期间（容器仍被借用）不能经元素引用/`vec_get` 临时写元素；先结束借用（NLL）或直接 `&mut *v[i]` 重借用",
                                        ),
                                    ),
                                );
                            }
                        }
                    }
                    // B7-R11：`*vec_get(v, idx)` 经临时**读**——同元素 q（或动态下标未知）→ 拒（ID；
                    // 与 `*sv.v[0]` 同元素读被拒 HF 一致；兄弟常量读 EA/FC 仍允）。
                    if let Rvalue::Use(src) = value {
                        if !src.projections.is_empty()
                            && matches!(src.projections.first(), Some(Projection::Deref { .. }))
                        {
                            if let Some(&container) = vecget_container.get(&src.local.0) {
                                let same = vecget_elem.get(&src.local.0).copied();
                                if let Some(&qid) = state.iter().find(|&&id| {
                                    let fd = &facts[id];
                                    let Some(h) = fd.holder else {
                                        return false;
                                    };
                                    h != src.local.0
                                        && f.locals.get(h as usize).is_some_and(|l| {
                                            matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                                        })
                                        && fd.root != container
                                        && fd.ancestors.first() == Some(&container)
                                        && match same {
                                            Some(er) => fd.root == er,
                                            None => true,
                                        }
                                }) {
                                    let msg = if same.is_some() {
                                        format!(
                                            "不能经 `vec_get` 临时读被借用的同一元素（`{}`）：它正被 `{}` 借用；改用 `&mut *v[i]` 重借用或先结束借用",
                                            render_place(src, f),
                                            facts[qid].render()
                                        )
                                    } else {
                                        format!(
                                            "不能经 `vec_get` 动态下标临时读（下标未知）：容器正被 `{}` 借用；先把下标取为常量或结束借用",
                                            facts[qid].render()
                                        )
                                    };
                                    record(
                                        &mut found,
                                        Some(
                                            Diagnostic::error(
                                                codes::BORROW_CONFLICT,
                                                f.span,
                                                msg,
                                            )
                                            .with_help(
                                                "元素借用活跃期间不能经 `vec_get` 临时读被借用元素；兄弟元素常量读仍允许（R1 语义）",
                                            ),
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    // B7-R7：`&mut` 引用不能从容器元素/字段/下标按值复制出来（别名 FN）。
                    record(&mut found, check_mut_ref_copy_out(f, types, place, value));
                    // B8-R19：赋值是**先求值 RHS、再写目标**（rustc）：`let q=&mut z1; z1 = *q`、
                    // `let q=&mut p.a; p.a = *q` —— 直接 RHS（`Rvalue::Use`）读穿 `*q` 且 q 的最后使用即本
                    // 语句、q 不在写目标（`*q = ..` 的 place.local==q 不算）→ 写检查前剥离 q 事实（RHS 读后
                    // q 借用结束；rustc 允）；q 本语句后仍用（`z1=*q; *q=7`）不剥离、仍拒。
                    let mut rhs_strip_holders: Vec<u32> = Vec::new();
                    if matches!(value, Rvalue::Use(_)) {
                        for loc in l_mir::verify::used_locals(value) {
                            let h = loc.0;
                            // 仅**引用局部**（`let q=&mut z1`）且 q 本身未被再借（`let r=&mut r0; *r0`
                            // 里 r0 被 r 借 → 不剥离；`*w.a` 的 w 是聚合局部 → 不剥离）。
                            let h_is_ref = f.locals.get(h as usize).is_some_and(|l| {
                                matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                            });
                            let h_borrowed = state
                                .iter()
                                .any(|&aid| facts[aid].root == h && facts[aid].holder != Some(h));
                            if h != place.local.0
                                && h_is_ref
                                && !h_borrowed
                                && !holder_used_after_call(f, types, &nll, h, (bi, si))
                            {
                                rhs_strip_holders.push(h);
                            }
                        }
                    }
                    let assign_state = if rhs_strip_holders.is_empty() {
                        state.clone()
                    } else {
                        let mut s = state.clone();
                        s.retain(|id| {
                            !facts[*id]
                                .holder
                                .is_some_and(|h| rhs_strip_holders.contains(&h))
                        });
                        s
                    };
                    record(
                        &mut found,
                        check_write_place(f, place, &facts, &assign_state, types),
                    );
                    // B8-R13/R16：方法接收者两阶段保留期（接收者临时语句之后、调用语句之前）的共享读不与被保留的
                    // 接收者事实冲突：① 直接地点接收者（ancestors 空：`p.bump(p.b+1)`/`s.a.bump(s.a.b+1)`）；
                    // ② B8-R16：经 `&mut` 参数/引用/字段的接收者（ancestors 非空，如 `fn g(s:&mut SA){ s.a.bump(s.a.b+1) }`
                    //、`let r=&mut s; r.a.bump(r.a.b+1)`）——**当本 stmt 的读都经该祖先引用**时豁免（读经原地点 `s.b`
                    // 则经祖先 `r` 仍被借 → 拒）。
                    let reserved_temps: Vec<u32> = receiver_reserved
                        .iter()
                        .filter(|(tp, _, cp)| *tp <= (bi, si) && (bi, si) < *cp)
                        .map(|(_, tg, _)| *tg)
                        .collect();
                    // 聚合/引用型读局部（忽略标量索引/常量临时）。
                    let read_locals: BTreeSet<u32> = l_mir::verify::used_locals(value)
                        .into_iter()
                        .map(|l| l.0)
                        .filter(|l| {
                            f.locals.get(*l as usize).is_some_and(|loc| {
                                matches!(
                                    types.data(loc.ty),
                                    l_types::TyData::Ref { .. }
                                        | l_types::TyData::Struct(_)
                                        | l_types::TyData::Enum(_)
                                        | l_types::TyData::Tuple(_)
                                        | l_types::TyData::Array { .. }
                                        | l_types::TyData::Vec(_)
                                        | l_types::TyData::Box(_)
                                )
                            })
                        })
                        .collect();
                    let read_state = if reserved_temps.is_empty() {
                        assign_state.clone()
                    } else {
                        let mut rs = assign_state.clone();
                        rs.retain(|id| {
                            let fd = &facts[*id];
                            let reserved = fd.holder.is_some_and(|h| reserved_temps.contains(&h));
                            if !reserved {
                                return true;
                            }
                            if fd.ancestors.is_empty() {
                                return false;
                            }
                            // 经祖先引用访问（`r.a.b`/`s.a.b` 经 `r`/`s`）：读局部全在 ancestors 内 → 豁免。
                            // B8-R18：从祖先共享重借用出的引用（`let r:&SA=&*s`，r 事实 ancestors 含 s）也算
                            // 经祖先访问（`s.a.bump(r.b+1)`/`s.a.bump(r.a.b+1)`；rustc 允）。
                            let via_anc = !read_locals.is_empty()
                                && read_locals.iter().all(|u| {
                                    fd.ancestors.contains(u)
                                        || facts.iter().any(|f2| {
                                            f2.holder == Some(*u)
                                                && f2
                                                    .ancestors
                                                    .iter()
                                                    .any(|x| fd.ancestors.contains(x))
                                        })
                                });
                            !via_anc
                        });
                        rs
                    };
                    // B8-R16：经**原地点**读祖先借用的根（`r=&mut s; r.a.bump(s.b+1)`：读 `s.b` 而非经 `r`）→ 拒
                    //（rustc E0503；祖先引用 `r`/`s` 的 &mut 仍借整根）。仅接收者事实 ancestors 非空时适用。
                    let stmt_pos = (bi, si);
                    if receiver_reserved
                        .iter()
                        .any(|(tp, _, cp)| *tp <= stmt_pos && stmt_pos <= *cp)
                    {
                        let mut orig_hit: Option<(u32, u32)> = None;
                        'chk_orig: for (tp, tmp, cp) in &receiver_reserved {
                            if *tp > stmt_pos || stmt_pos > *cp {
                                continue;
                            }
                            let Some(ft) = facts
                                .iter()
                                .find(|fc| fc.holder == Some(*tmp) && !fc.ancestors.is_empty())
                            else {
                                continue;
                            };
                            for &a in &ft.ancestors {
                                for fa in facts.iter().filter(|fc| fc.holder == Some(a)) {
                                    let ra = fa.root;
                                    if read_locals.contains(&ra) && !ft.ancestors.contains(&ra) {
                                        orig_hit = Some((ra, *tmp));
                                        break 'chk_orig;
                                    }
                                }
                            }
                        }
                        if let Some((ra, tmp)) = orig_hit {
                            record(
                                &mut found,
                                Some(
                                    Diagnostic::error(
                                        codes::BORROW_CONFLICT,
                                        f.span,
                                        format!(
                                            "无法读取 `{}`：它正被 `{}` 借用（经 `&mut` 接收者重借用）",
                                            local_name(f, ra),
                                            local_name(f, tmp)
                                        ),
                                    )
                                    .with_help(
                                        "方法接收者 `&mut` 重借用期间（两阶段）只能经同一引用/参数读被借对象；\n\
                                         经原地点访问（如 `r=&mut s; r.a.bump(s.b+1)`）在 Rust 中仍冲突；\n\
                                         改用经该引用的访问（`r.b`）或先结束借用",
                                    ),
                                ),
                            );
                        }
                    }
                    for d in
                        check_reads_in_rvalue(f, fns, types, value, &facts, &read_state, bi, si)
                    {
                        record(&mut found, Some(d));
                    }
                    // B6-R28：元素/下标目标赋值（`sv.v[0] = ...`）——替换该槽旧值，结束旧值借用
                    //（holder==root 且 holder_path==key 的旧事实；保留 RHS Use 重挂来的事实：anc 含 src）。
                    if !place.projections.is_empty()
                        && place
                            .projections
                            .iter()
                            .any(|p| matches!(p, Projection::Index { .. }))
                    {
                        let def = place.local.0;
                        let key = key_from_projections(&place.projections, f);
                        if key != vec![Segment::Index] {
                            let keep_src = match value {
                                Rvalue::Use(p) if p.projections.is_empty() => Some(p.local.0),
                                _ => None,
                            };
                            let old_roots: Vec<u32> =
                                slot_old_roots.get(&(bi, si)).cloned().unwrap_or_default();
                            state.retain(|id| {
                                let fc = &facts[*id];
                                let kept = keep_src.is_some_and(|s| fc.ancestors.contains(&s));
                                if kept {
                                    return true;
                                }
                                // 槽替换：结束旧槽事实（holder_path==key）与旧基 root 的贷款事实
                                //（push 事实 holder=s、holder_path 为空，靠 old_roots 命中）。
                                !(fc.holder == Some(def)
                                    && (fc.holder_path == key || old_roots.contains(&fc.root)))
                            });
                        }
                    }
                    // B6-R15：重赋值结束旧值的借用贷款（旧引用被覆盖/丢弃）——
                    // 聚合重赋值：杀 holder==目标 且 root 不在新聚合字段基中的旧事实（保留前面 ref 临时语句已登记的
                    // 新事实；`s = P(&mut x,&mut y)` 后写旧 z/w 允许、写新 x/y 仍拒）；
                    // Vec 重赋值：杀 holder==目标的旧元素事实；纯字段重赋值：杀 holder==根 且 holder_path 以该字段前缀开头的旧事实。
                    if place.projections.is_empty() {
                        let def = place.local.0;
                        let mut new_roots: Vec<u32> = Vec::new();
                        let mut agg_like = false;
                        match value {
                            Rvalue::Aggregate { fields, .. } => {
                                agg_like = true;
                                for op in fields {
                                    let (Operand::Copy(p) | Operand::Move(p)) = op else {
                                        continue;
                                    };
                                    if !p.projections.is_empty() {
                                        continue;
                                    }
                                    if let Some(Some(rb)) = ref_bases.get(&p.local.0) {
                                        new_roots.push(rb.root);
                                    }
                                    for (v, _, b) in &field_list {
                                        if *v == p.local.0 {
                                            new_roots.push(b.root);
                                        }
                                    }
                                }
                            }
                            Rvalue::Use(p)
                                if p.projections.is_empty()
                                    && local_is_aggregate(f, types, def)
                                    && !local_is_vec(f, types, p.local.0) =>
                            {
                                agg_like = true;
                                if let Some(Some(rb)) = ref_bases.get(&p.local.0) {
                                    new_roots.push(rb.root);
                                }
                                for (v, _, b) in &field_list {
                                    if *v == p.local.0 {
                                        new_roots.push(b.root);
                                    }
                                }
                                // B6-R16：`s = s2` 的 s2 事实已重挂 holder=s（ancestors 含 s2）→ 纳入新根。
                                for fc in facts.iter() {
                                    if fc.holder == Some(def) && fc.ancestors.contains(&p.local.0) {
                                        new_roots.push(fc.root);
                                    }
                                }
                            }
                            _ => {}
                        }
                        if agg_like {
                            // 只有**重赋值**（该局部此前已定义）才结束旧贷款；首次定义（`let h = Holder(&c as &dyn Op)`）
                            // 的新事实 holder 就是目标局部，不能误杀（R15 回归：closure_owned_capture::dyn_holder_drop）。
                            if defined.contains(&def) {
                                state.retain(|id| {
                                    !(facts[*id].holder == Some(def)
                                        && !new_roots.contains(&facts[*id].root))
                                });
                            }
                        } else if local_is_vec(f, types, def) {
                            // 仅重赋值（已定义）才结束旧元素事实；首次定义（`let mut v = vec_new()`）不杀
                            //（R15 回归：`let d = &c as &dyn Op; let mut v = ...; vec_push(v, d)` 的 holder=v
                            // 新事实在 v 首定义前已登记，无条件杀会使后续 `v[0]` 映射到根 c 误报移动冲突）。
                            // B6-R16：`v = w` 的 w 事实已重挂到 v（新根）→ 只杀 root 不在 RHS 新根集的旧事实。
                            if defined.contains(&def) {
                                let mut new_roots: Vec<u32> = Vec::new();
                                if let Rvalue::Use(p) = value {
                                    if p.projections.is_empty() {
                                        let src = p.local.0;
                                        for (_, b) in
                                            field_base.iter().filter(|((v, _), _)| *v == src)
                                        {
                                            new_roots.push(b.root);
                                        }
                                        for (v, _, b) in &field_list {
                                            if *v == src {
                                                new_roots.push(b.root);
                                            }
                                        }
                                        for (v, _, b) in &field_list {
                                            if *v == def && !new_roots.is_empty() {
                                                let _ = b;
                                            }
                                        }
                                        // 重挂后的新事实（holder==def，root 来自 w 的映射）：
                                        for ((_, _), b) in
                                            field_base.iter().filter(|((v, _), _)| *v == src)
                                        {
                                            let _ = b;
                                        }
                                    }
                                }
                                // 重挂后 holder==def 的新事实 root 集合 = RHS 源的元素基（从映射取）。
                                let rehomed: Vec<u32> = facts
                                    .iter()
                                    .filter(|fc| {
                                        fc.holder == Some(def)
                                            && fc.ancestors.iter().any(|a| {
                                                matches!(value, Rvalue::Use(p) if p.projections.is_empty() && *a == p.local.0)
                                            })
                                    })
                                    .map(|fc| fc.root)
                                    .collect();
                                new_roots.extend(rehomed);
                                state.retain(|id| {
                                    !(facts[*id].holder == Some(def)
                                        && !new_roots.contains(&facts[*id].root))
                                });
                            }
                        }
                    } else {
                        let vp: Vec<Segment> = place.projections.iter().map(seg_of).collect();
                        if vp.iter().all(|s| matches!(s, Segment::Field(_))) {
                            let def = place.local.0;
                            // 字段重赋值：结束该字段前缀下的旧事实；保留 RHS 新元素基对应的事实
                            //（`s.a = [&mut z,&mut w]` 的 z/w 新事实 holder 可能已是 s 且 holder_path 前缀命中）。
                            let mut new_roots: Vec<u32> = Vec::new();
                            match value {
                                Rvalue::Aggregate { fields, .. } => {
                                    for op in fields {
                                        let (Operand::Copy(p) | Operand::Move(p)) = op else {
                                            continue;
                                        };
                                        if !p.projections.is_empty() {
                                            continue;
                                        }
                                        if let Some(Some(rb)) = ref_bases.get(&p.local.0) {
                                            new_roots.push(rb.root);
                                        }
                                        for (v, _, b) in &field_list {
                                            if *v == p.local.0 {
                                                new_roots.push(b.root);
                                            }
                                        }
                                    }
                                }
                                Rvalue::Use(p) if p.projections.is_empty() => {
                                    if let Some(Some(rb)) = ref_bases.get(&p.local.0) {
                                        new_roots.push(rb.root);
                                    }
                                    for (v, _, b) in &field_list {
                                        if *v == p.local.0 {
                                            new_roots.push(b.root);
                                        }
                                    }
                                    // B6-R16：`s.v = w`（Vec 局部移动，事实已重挂 holder=s）——新根来自 w 的元素映射。
                                    for (v, _, b) in &field_list {
                                        if *v == place.local.0 {
                                            let _ = b;
                                        }
                                    }
                                    for ((v, _), b) in &field_base {
                                        if *v == p.local.0 {
                                            new_roots.push(b.root);
                                        }
                                    }
                                    for fc in facts.iter() {
                                        if fc.holder == Some(place.local.0)
                                            && fc.ancestors.contains(&p.local.0)
                                        {
                                            new_roots.push(fc.root);
                                        }
                                    }
                                }
                                Rvalue::Use(p) if !p.projections.is_empty() => {
                                    // B6-R19：字段到字段 `sa.a = sb.a`——新根来自源字段前缀下的映射与重挂事实。
                                    let sp: Vec<Segment> =
                                        p.projections.iter().map(seg_of).collect();
                                    if sp.iter().all(|s| matches!(s, Segment::Field(_))) {
                                        for ((v2, k), b) in &field_base {
                                            if *v2 == p.local.0
                                                && k.len() > sp.len()
                                                && k[..sp.len()] == sp[..]
                                            {
                                                new_roots.push(b.root);
                                            }
                                        }
                                        for fc in facts.iter() {
                                            if fc.holder == Some(place.local.0)
                                                && fc.ancestors.contains(&p.local.0)
                                            {
                                                new_roots.push(fc.root);
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                            // B8-R3：重赋值 **`&mut` 引用字段**前记录被覆盖的旧根（旧 `&mut` 借用不随字段覆盖结束，随聚合存活）；
                            // 聚合/Vec 字段整值替换（`sa.v = sb.v` / `s.a = WR(..)`）旧值被 drop，旧根借用结束（R12 combo 允）→ 不记。
                            let mut stale_add: Vec<u32> = Vec::new();
                            let is_mut_ref_field = place_ty_of(f, place).is_some_and(|ty| {
                                matches!(types.data(ty), l_types::TyData::Ref { mutable: true, .. })
                            });
                            if is_mut_ref_field {
                                for id in state.iter() {
                                    let fc = &facts[*id];
                                    let hp_match = (fc.holder_path.len() >= vp.len()
                                        && fc.holder_path[..vp.len()] == vp[..])
                                        || fc.holder_path.is_empty();
                                    if fc.holder == Some(def)
                                        && hp_match
                                        && !new_roots.contains(&fc.root)
                                        && fc.kind == BorrowKind::Mut
                                    {
                                        stale_add.push(fc.root);
                                    }
                                }
                            }
                            state.retain(|id| {
                                let fc = &facts[*id];
                                let hp_match = (fc.holder_path.len() >= vp.len()
                                    && fc.holder_path[..vp.len()] == vp[..])
                                    || fc.holder_path.is_empty();
                                !(fc.holder == Some(def)
                                    && hp_match
                                    && !new_roots.contains(&fc.root))
                            });
                            for old_root in stale_add {
                                stale_field_roots.push((def, old_root, (bi, si)));
                            }
                        }
                    }
                    // GL-11b NLL：简单局部被重新赋值 = 旧值生命周期结束，旧持有者的借用事实先释放
                    //（放在冲突检查之后、新事实插入之前：`x = *r` 仍在检查时把 r 当活跃，符合 NLL）。
                    if place.projections.is_empty() {
                        let def = place.local.0;
                        // 只有当本语句**为这个持有者新建了事实**（`r = &x` / `r = &mut x` / 转引用目标就是 r）
                        // 才把旧持有者事实当作「旧值生命周期结束」释放；沿传递链来的 pass-through 赋值
                        //（如 `t = (&s) as &str` 的 `_2 = cast(copy _4)`，事实在源头 `_3 = ref _0` 就已登记）
                        // 没有新事实，保留下来的 pending 事实仍代表当前值。
                        let replaced = stmt_new[bi][si]
                            .iter()
                            .any(|id| facts[*id].holder == Some(def));
                        if replaced {
                            state.retain(|id| facts[*id].holder != Some(def));
                        }
                        defined.insert(def);
                    }
                    for &id in &stmt_new[bi][si] {
                        let new = &facts[id];
                        // B6-R20：经**直接**解引用某引用局部 `*r0` 建新借用，而 `r0` 本身正被借用（`r=&mut r0`
                        // 或 `s=&r0`）→ 拒绝。新事实首祖先即被直接解引用的引用局部（`&mut **r` 首祖先
                        // 为 r；`&mut *r0` 首祖先为 r0；只有 `r0` 被借时才冲突）。
                        if let Some(&a) = new.ancestors.first() {
                            if f.locals.get(a as usize).is_some_and(|l| {
                                matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                            }) {
                                if let Some(ex) = state.iter().find(|&&aid| {
                                    facts[aid].root == a
                                        && facts[aid].holder != Some(a)
                                        // B8-R10：兼容的**共享**重借用可共存（`f(r,r)` 中 `&*r` 两次；
                                        // 现有事实为共享/soft 且新事实亦共享/soft → 不按「中间引用被借用」拒；
                                        // 独占重借用（`&mut *r0` twice / 与共享冲突）仍拒）。
                                        && !((facts[aid].kind == BorrowKind::Shared
                                            || facts[aid].soft_shared)
                                            && (new.kind == BorrowKind::Shared || new.soft_shared))
                                        // B8-R17：方法接收者两阶段保留创建（`&mut s.a` 保留）期间，经 &mut
                                        // 参数对**不相交字段**再借（`s.a.add_mut(&mut s.b)`；`&mut s.b`
                                        // 路径 [b] 与保留事实 [a] disjoint）→ 不按「中间引用被借用」拒；
                                        // 同字段 `&mut s.a`、整对象 `s.add_all(&mut s.b)` 仍拒（路径相交）。
                                        && !(receiver_reserved.iter().any(|(tp, tmp, cp)| {
                                            *tp <= (bi, si)
                                                && (bi, si) < *cp
                                                && facts[aid].holder == Some(*tmp)
                                        }) && paths_disjoint(&new.path, &facts[aid].path))
                                        // B8-R18：接收者保留创建期间，现有事实是**共享/soft 重借用**且其持有者
                                        // 在调用后不再活跃（`let r:&SA=&*s; s.a.bump(r.b+1)`；r 最后用于实参）
                                        // → 不按「中间引用 s 正被 &s 借」拒；r 调用后仍用（H5）→ 仍拒。
                                        && !((facts[aid].kind == BorrowKind::Shared
                                            || facts[aid].soft_shared)
                                            && receiver_reserved.iter().any(|(tp, _, cp)| {
                                                *tp == (bi, si)
                                                    && !holder_used_after_call(
                                                        f,
                                                        types,
                                                        &nll,
                                                        facts[aid].holder.unwrap_or(u32::MAX),
                                                        *cp,
                                                    )
                                            }))
                                }) {
                                    record(
                                        &mut found,
                                        Some(
                                            Diagnostic::error(
                                                codes::BORROW_CONFLICT,
                                                f.span,
                                                format!(
                                                    "无法借用 `{}`：中间引用 `{}` 正被 `{}` 借用",
                                                    local_name(f, new.root),
                                                    local_name(f, a),
                                                    facts[*ex].render()
                                                ),
                                            )
                                            .with_help(
                                                "经被借用的引用再重借用需独占；先把中间引用的借用结束（NLL）或缩小作用域",
                                            ),
                                        ),
                                    );
                                }
                            }
                        }
                        // B7-R3：**借用容器（`&sv`/`&sv.v`/`&mut sv`）与元素借用互斥**——q 经容器元素
                        // 重借用期间，容器本身仍被 q 的祖先链借用（rustc 拒）；共享/独占新借用均冲突。
                        if let Some(&ex_id) = state.iter().find(|&&aid| {
                            let fd = &facts[aid];
                            let Some(h) = fd.holder else {
                                return false;
                            };
                            let h_is_ref = f.locals.get(h as usize).is_some_and(|l| {
                                matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                            });
                            let new_root_is_container = !matches!(
                                types.data(f.locals[new.root as usize].ty),
                                l_types::TyData::Ref { .. }
                            );
                            // B9-R2：**经同一字段引用再重借用**（`r=&mut *w.r; r2=&mut *r`；MIR 把 `*r` 内联成
                            // `w.r.*` → new.root=w、new.path=[Field r, Deref]）——被引用的 r 事实（root p、
                            // ancestors 首 w）与 w 的字段事实（holder w、root p、holder_path [Field r]）同源；
                            // 这是续借同一字段引用，不是「元素借用期间借容器整体」→ 不按 B7-R3 拒。
                            let field_reborrow = matches!(
                                (new.path.first(), new.path.get(1)),
                                (Some(Segment::Field(_)), Some(Segment::Deref))
                            ) && new.path.len() == 2
                                && facts.iter().any(|wf| {
                                    wf.holder == Some(new.root)
                                        && wf.root == fd.root
                                        && wf.holder_path.len() == 1
                                        && matches!(
                                            (&new.path[0], &wf.holder_path[0]),
                                            (Segment::Field(a), Segment::Field(b)) if a == b
                                        )
                                });
                            // B9-R17/R18：新借用路径与既有事实的「祖先→根字段来源」路径逐段比较，
                            // 首个不同段两侧均为字段且字段名不同 → 不同字段兄弟区（`sa.arr[0].r` vs
                            // `sa.w.r`；嵌套 `sa.inner.arr[0].r` vs `sa.inner.w.r`），不按 B7-R3
                            // 「借容器整体」判冲突（Rust 字段模型允许）。
                            let origin_disjoint = {
                                let mut i = 0;
                                let mut dis = false;
                                while i < new.path.len() && i < fd.origin.len() {
                                    if new.path[i] != fd.origin[i] {
                                        dis = matches!(
                                            (&new.path[i], &fd.origin[i]),
                                            (Segment::Field(a), Segment::Field(b)) if a != b
                                        );
                                        break;
                                    }
                                    i += 1;
                                }
                                dis
                            };
                            new_root_is_container
                                && h_is_ref
                                && fd.root != new.root
                                && fd.ancestors.first() == Some(&new.root)
                                && !field_reborrow
                                && !origin_disjoint
                        }) {
                            record(
                                &mut found,
                                Some(
                                    Diagnostic::error(
                                        codes::BORROW_CONFLICT,
                                        f.span,
                                        format!(
                                            "无法借用 `{}`：它正被 `{}` 借用",
                                            local_name(f, new.root),
                                            facts[ex_id].render()
                                        ),
                                    )
                                    .with_help(
                                        "元素借用（`&mut *sv.v[i]`）期间容器整体仍被借用；\n\
                                         先结束元素借用（NLL）再借用/替换容器",
                                    ),
                                ),
                            );
                        }
                        // B8-R9：**实参临时 `&mut` 借用创建点延迟**——`f2(*q, &mut z1)`（M1）： lowering 把
                        // `tmp = ref mut z1` 放在调用前语句，而 q 的最后使用是调用 arg0 `*q`；Rust 求值顺序为
                        // arg0 读 *q → arg1 借 &mut z1（允）。若本 stmt 新建的是「将被下一调用用作 arg j 的临时
                        // `&mut`」，且冲突事实的持有者 h 是较早实参 i<j 的读穿引用（`*h`/`*r`）且 h 在该调用
                        // args[j..]/后续 stmt 不再使用 → 延迟到 arg j 再判（跳过该冲突）；q 后续仍用/引用实参
                        // （M1d）/具名局部（非 tmp）不延迟。
                        let mut defer_tmp_holder: Option<u32> = None;
                        let mut defer_holders: BTreeSet<u32> = BTreeSet::new();
                        if let Statement::Assign {
                            place: dp,
                            value: Rvalue::Ref { .. },
                        } = stmt
                        {
                            if dp.projections.is_empty() && holder_is_tmp(f, dp.local.0) {
                                let tgt = dp.local.0;
                                let mut found_call: Option<(usize, usize, &Vec<Operand>)> = None;
                                for (sj, stmt2) in block.stmts.iter().enumerate().skip(si + 1) {
                                    let (uses2, _) = stmt_use_def(f, types, stmt2);
                                    if !uses2.contains(&tgt) {
                                        continue;
                                    }
                                    if let Statement::Assign {
                                        value: Rvalue::Call { args: cargs, .. },
                                        ..
                                    } = stmt2
                                    {
                                        if let Some(j) = cargs.iter().position(|op| {
                                            operand_place(op).is_some_and(|p| p.local.0 == tgt)
                                        }) {
                                            found_call = Some((bi, sj, cargs));
                                            let _ = j;
                                        }
                                    }
                                    break;
                                }
                                if let Some((cb, cs, cargs)) = found_call {
                                    let jpos = cargs
                                        .iter()
                                        .position(|op| {
                                            operand_place(op).is_some_and(|p| p.local.0 == tgt)
                                        })
                                        .unwrap_or(0);
                                    for op in cargs.iter().take(jpos) {
                                        let Some(p) = operand_place(op) else {
                                            continue;
                                        };
                                        let h = p.local.0;
                                        let is_ref = f.locals.get(h as usize).is_some_and(|x| {
                                            matches!(types.data(x.ty), l_types::TyData::Ref { .. })
                                        });
                                        if !is_ref
                                            || !matches!(
                                                p.projections.first(),
                                                Some(Projection::Deref { .. })
                                            )
                                        {
                                            continue;
                                        }
                                        let mut used_later = false;
                                        for op2 in cargs.iter().skip(jpos) {
                                            if let Some(p2) = operand_place(op2) {
                                                if p2.local.0 == h {
                                                    used_later = true;
                                                    break;
                                                }
                                            }
                                        }
                                        if !used_later {
                                            'scan_after_call: for (bj, block2) in
                                                f.blocks.iter().enumerate()
                                            {
                                                for (sj, stmt2) in block2.stmts.iter().enumerate() {
                                                    if (bj, sj) <= (cb, cs) {
                                                        continue;
                                                    }
                                                    let (uses2, _) = stmt_use_def(f, types, stmt2);
                                                    if uses2.contains(&h) {
                                                        used_later = true;
                                                        break 'scan_after_call;
                                                    }
                                                }
                                            }
                                        }
                                        if !used_later {
                                            defer_holders.insert(h);
                                        }
                                    }
                                    if !defer_holders.is_empty() {
                                        defer_tmp_holder = Some(tgt);
                                    }
                                }
                            }
                        }
                        // B8-R14：**方法接收者两阶段「保留」创建**（`_t = ref mut p`）与**共享借用**可共存——
                        // `let r=&p; p.bump(r.b)`（X3/X5/X6）：接收者保留期允许共享借用到调用激活前；若共享持有者
                        // h 在调用语句之后仍使用（X4 `...; let x=r.a`）→ 激活时仍借 → 不豁免、仍拒。
                        let receiver_call_pos: Option<(usize, usize)> = receiver_reserved
                            .iter()
                            .find(|(tp, _, _)| *tp == (bi, si))
                            .map(|(_, _, cp)| *cp);
                        // B8-R14：共享借用在**调用之后是否仍活跃**以 NLL 为准（含循环回边/分支；X15
                        // `while { p.bump(r.b) }` 中 r 跨迭代活跃 → 激活时仍借 → 不豁免、仍拒）。
                        let recv_live_after: Option<&BTreeSet<u32>> = receiver_call_pos
                            .and_then(|(cb, cs)| nll.live_after.get(cb).and_then(|v| v.get(cs)));
                        for &aid in &state {
                            // B5-R26：重借用链的祖先持有者事实与 new 是**同一条贷款** → 不自冲突。
                            if defer_tmp_holder == new.holder
                                && facts[aid]
                                    .holder
                                    .is_some_and(|h| defer_holders.contains(&h))
                            {
                                continue;
                            }
                            if let Some(call_pos) = receiver_call_pos {
                                if let Some(h) = facts[aid].holder {
                                    let shared = facts[aid].kind == BorrowKind::Shared
                                        || facts[aid].soft_shared;
                                    if shared && h != new.holder.unwrap_or(u32::MAX) {
                                        let mut used_after = false;
                                        'scan_after_recv: for (bj, block2) in
                                            f.blocks.iter().enumerate()
                                        {
                                            for (sj, stmt2) in block2.stmts.iter().enumerate() {
                                                if (bj, sj) <= call_pos {
                                                    continue;
                                                }
                                                let (uses2, _) = stmt_use_def(f, types, stmt2);
                                                if uses2.contains(&h) {
                                                    used_after = true;
                                                    break 'scan_after_recv;
                                                }
                                            }
                                        }
                                        if !used_after
                                            && !recv_live_after.is_some_and(|l| l.contains(&h))
                                        {
                                            continue;
                                        }
                                    }
                                }
                            }
                            if let Some(h) = facts[aid].holder {
                                if new.ancestors.contains(&h) {
                                    continue;
                                }
                            }
                            // B5-R27：两个 soft 共享视图（均源自同一 `&mut` 基础贷款，如 `[r, r]` /
                            // `let s1=&*r; let s2=&*r` / `let s2=&*s1`）可共存（祖先链相交）→ 不自冲突。
                            if new.soft_shared
                                && facts[aid].soft_shared
                                && !new.ancestors.is_empty()
                                && facts[aid]
                                    .ancestors
                                    .iter()
                                    .any(|x| new.ancestors.contains(x))
                            {
                                continue;
                            }
                            if let Some(reason) = crate::explain(&facts[aid], new) {
                                record(
                                    &mut found,
                                    Some(
                                        Diagnostic::error(codes::BORROW_CONFLICT, f.span, reason)
                                            .with_help(
                                                "借用活到持有者（引用变量）的最后一次使用（NLL）；仍活跃时不能写入/移走被借用值",
                                            ),
                                    ),
                                );
                            }
                        }
                        state.insert(id);
                    }
                    // 编译器临时引用（`tmp`）按语句作用域处理：语句结束即释放。
                    // lowering 对临时引用也是这么承诺的；否则 `f(&mut a); a[0]` 会误报。
                    // B8-R10：作为后续 Call 实参的 tmp 引用事实保留到调用语句末（见 arg_tmp_keep）。
                    if !arg_tmp_keep.contains(&(bi, si)) {
                        for &id in &stmt_new[bi][si] {
                            if let Some(h) = facts[id].holder {
                                if f.locals[h as usize].name == "tmp" {
                                    state.remove(&id);
                                }
                            }
                        }
                    }
                    if let Some(list) = call_arg_tmps.get(&(bi, si)) {
                        for &(t, _) in list {
                            state.retain(|id| facts[*id].holder != Some(t));
                        }
                    }
                }
                Statement::Asm { args, outputs, .. } => {
                    for (_, op) in args {
                        record(&mut found, check_read_operand(f, op, &facts, &state));
                    }
                    for (_, place) in outputs {
                        record(
                            &mut found,
                            check_write_place(f, place, &facts, &state, types),
                        );
                    }
                }
                Statement::Drop { place } => {
                    record(&mut found, check_drop(f, types, place, &facts, &state));
                }
                _ => {}
            }
            // GL-11b NLL：语句之后，持有者若已定义且不再可能活跃（最后一次使用已过/被重赋值），释放借用事实。
            if let Some(live) = nll.live_after[bi].get(si) {
                // B7-R1：祖先链保活（同块入口）；仅计数自身活跃（MIR 活跃的命名持有者）的事实。
                let anc_live: BTreeSet<u32> = state
                    .iter()
                    .filter_map(|id| {
                        let fd = &facts[*id];
                        let h0 = fd.holder?;
                        if holder_is_tmp(f, h0) || !live.contains(&h0) {
                            return None;
                        }
                        Some(fd.ancestors.iter().copied())
                    })
                    .flatten()
                    .collect();
                state.retain(|id| match facts[*id].holder {
                    Some(h) => {
                        (holder_live_or_pending(f, live, &defined, h) || anc_live.contains(&h))
                            && (defined.contains(&h) || may_def_after[bi].contains(&h))
                    }
                    None => true,
                });
            }
        }
        match &block.terminator {
            Terminator::Return { value: Some(op) } => {
                // GAP-03 R30：`return s` 把 owned 值移出函数（所有权转移）→ 按移动判冲突。
                record(
                    &mut found,
                    check_move_or_read_operand(f, types, op, &facts, &state),
                );
            }
            Terminator::SwitchInt { discriminant, .. } => {
                record(
                    &mut found,
                    check_read_operand(f, discriminant, &facts, &state),
                );
            }
            _ => {}
        }
        // GL-11b NLL：终结符之后，持有者已定义且在所有后继都不再活跃 → 借用结束，先释放再传播。
        let anc_live: BTreeSet<u32> = state
            .iter()
            .filter_map(|id| {
                let fd = &facts[*id];
                let h0 = fd.holder?;
                if holder_is_tmp(f, h0) || !nll.live_out[bi].contains(&h0) {
                    return None;
                }
                Some(fd.ancestors.iter().copied())
            })
            .flatten()
            .collect();
        state.retain(|id| match facts[*id].holder {
            Some(h) => {
                (holder_live_or_pending(f, &nll.live_out[bi], &defined, h) || anc_live.contains(&h))
                    && (defined.contains(&h) || may_def_after[bi].contains(&h))
            }
            None => true,
        });
        for succ in successors(&block.terminator) {
            let s = succ.0 as usize;
            if s >= n {
                continue;
            }
            let mut changed = match &mut in_state[s] {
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
            // may-defined 同样按后继并集传播（只增不减）。
            match &mut defined_in[s] {
                None => {
                    defined_in[s] = Some(defined.clone());
                    changed = true;
                }
                Some(old) => {
                    let before = old.len();
                    old.extend(defined.iter().copied());
                    if old.len() != before {
                        changed = true;
                    }
                }
            }
            if changed && !queued[s] {
                queued[s] = true;
                work.push_back(s);
            }
        }
    }

    // B8-R3：重赋值 `&mut` 字段后旧根窗口检查（F1/m2/m4/m6/nested：旧 root 在聚合 w 最后使用前被写/读 → 拒；
    // H1/H2/H3 在最后使用后写根允；H5 仅 `*q` 不涉旧 root 允；旧 root 写/读由已有 facts 或本窗口覆盖）。
    for (owner, old_root, pos) in &stale_field_roots {
        let mut last = *pos;
        for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                let (uses, _) = stmt_use_def(f, types, stmt);
                if uses.contains(owner) && (bi, si) > last {
                    last = (bi, si);
                }
            }
        }
        if last == *pos {
            continue;
        }
        let mut bad = false;
        'outer: for (bi, block) in f.blocks.iter().enumerate() {
            for (si, stmt) in block.stmts.iter().enumerate() {
                let p = (bi, si);
                if p <= *pos || p > last {
                    continue;
                }
                let (uses, defs) = stmt_use_def(f, types, stmt);
                if uses.contains(old_root) || defs.contains(old_root) {
                    bad = true;
                    break 'outer;
                }
            }
        }
        if bad {
            diags.push(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!(
                        "重赋值 `{}` 的 `&mut` 字段后，旧根 `{}` 在聚合仍被使用期间被写/读——覆盖字段不结束旧 `&mut` 借用（Rust 语义）",
                        local_name(f, *owner),
                        local_name(f, *old_root)
                    ),
                )
                .with_help(
                    "重赋值 `&mut` 字段后、在聚合最后一次使用前不要再写/读旧根；先让聚合最后一次使用完成（NLL）或改用局部 `&mut` 变量重赋值",
                ),
            );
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

/// B6-R5：重借用/访问前缀 key——含 Index 时取**最后一个 Index** 的常量下标 → `[Field("#i")]`；
/// `const_index` 缺失（Vec/数组下标经局部中继）时尝试从该局部唯一的常量赋值解析；仍未知 → `[Index]`；
/// 无 Index → 前缀本身（struct 字段 `[Field r]`、tuple `[Field "0"]`）。
fn key_from_projections(ps: &[Projection], f: &MirFn) -> Vec<Segment> {
    // 找最后一个 Index（`o.a[0]`：`[Field a, Index]`；`*v[0]`：`[Field ptr, Deref, Index]`）。
    let mut idx_pos: Option<usize> = None;
    for (i, p) in ps.iter().enumerate() {
        if matches!(p, Projection::Index { .. }) {
            idx_pos = Some(i);
        }
    }
    if let Some(pos) = idx_pos {
        let Projection::Index {
            const_index, index, ..
        } = &ps[pos]
        else {
            unreachable!()
        };
        let resolved = const_index.or_else(|| const_local_value(f, index.0));
        if let Some(i) = resolved {
            // B6-R6/R8：Index 之前的前缀 key——
            // - Vec 的 `ptr` 字段 + Deref 紧邻在 Index 前（`*v[0]`/`*s.v[0]`）：取 `ptr` 之前的 Field 段
            //   （`s.v` → `Field v`；裸 `v` → 空），跳过 `ptr`/Deref → `[Field v, #0]` / `[#0]`；
            // - 否则取“最后一个 Deref 之后”的 Field 段（`o.a[0]` → `[Field a, #0]`）。
            let vec_ptr = pos >= 2
                && matches!(&ps[pos - 1], Projection::Deref { .. })
                && matches!(&ps[pos - 2], Projection::Field { name, .. } if name == "ptr");
            let mut acc: Vec<Segment> = Vec::new();
            let upto = if vec_ptr { pos - 2 } else { pos };
            for p in &ps[..upto] {
                match p {
                    Projection::Deref { .. } => acc.clear(),
                    Projection::Field { name, .. } => acc.push(Segment::Field(name.clone())),
                    Projection::Index { .. } => {}
                }
            }
            acc.push(Segment::Field(format!("#{i}")));
            return acc;
        }
        return vec![Segment::Index];
    }
    ps.iter().map(seg_of).collect()
}

/// B6-R14（GAP-03 动态下标保守化）：取投影中「最后一个 Index 之前」的聚合前缀（Field 段）。
/// - Vec 的 `ptr` 字段 + Deref 紧邻在 Index 前（`*v[i]`/`*s.v[i]`）→ 取 `ptr` 之前的 Field 段（裸 `v` → []；`s.v` → `[Field v]`）；
/// - 否则取「最后一个 Deref 之后」的 Field 段（`arr[i]` → []；`s.arr[i]` → `[Field arr]`）。
///
/// 供运行时下标（`key == [Index]`，无法常量解析）做「整聚合代理事实」的路径（只覆盖该聚合/字段，不波及兄弟字段）。
fn prefix_from_projections(ps: &[Projection]) -> Vec<Segment> {
    let mut idx_pos: Option<usize> = None;
    for (i, p) in ps.iter().enumerate() {
        if matches!(p, Projection::Index { .. }) {
            idx_pos = Some(i);
        }
    }
    let Some(pos) = idx_pos else {
        return ps.iter().map(seg_of).collect();
    };
    let vec_ptr = pos >= 2
        && matches!(&ps[pos - 1], Projection::Deref { .. })
        && matches!(&ps[pos - 2], Projection::Field { name, .. } if name == "ptr");
    let upto = if vec_ptr { pos - 2 } else { pos };
    let mut acc: Vec<Segment> = Vec::new();
    for p in &ps[..upto] {
        match p {
            Projection::Deref { .. } => acc.clear(),
            Projection::Field { name, .. } => acc.push(Segment::Field(name.clone())),
            Projection::Index { .. } => {}
        }
    }
    acc
}

/// B6-R14：`prefix_from_projections` 的段级版本（重借用路径回退用；规则同：取最后一个 Index 前的聚合 Field 前缀）。
fn prefix_from_path(segs: &[Segment]) -> Vec<Segment> {
    let mut idx_pos: Option<usize> = None;
    for (i, s) in segs.iter().enumerate() {
        if matches!(s, Segment::Index) {
            idx_pos = Some(i);
        }
    }
    let Some(pos) = idx_pos else {
        return segs.to_vec();
    };
    let vec_ptr = pos >= 2
        && matches!(segs[pos - 1], Segment::Deref)
        && matches!(&segs[pos - 2], Segment::Field(n) if n == "ptr");
    let upto = if vec_ptr { pos - 2 } else { pos };
    let mut acc: Vec<Segment> = Vec::new();
    for s in &segs[..upto] {
        match s {
            Segment::Deref => acc.clear(),
            Segment::Field(n) => acc.push(Segment::Field(n.clone())),
            Segment::Index => {}
        }
    }
    acc
}

/// B6-R5：从函数 MIR 找局部唯一的常量整数赋值（`_9 = const 0u64`；Vec/数组下标中继局部）。
fn const_local_value(f: &MirFn, local: u32) -> Option<u64> {
    resolve_const_local(f, local, 0)
}

/// B6-R7：沿 `const`/`cast`/`use` 链解析下标局部（`let i = 0i64; arr[i as usize]` → `_8 = cast(copy _6)`）；
/// 只在该局部**唯一**赋值、链上无环（深度 8）时返回，否则 None（保守）。
fn resolve_const_local(f: &MirFn, local: u32, depth: u32) -> Option<u64> {
    if depth > 8 {
        return None;
    }
    let mut found: Option<u64> = None;
    for block in &f.blocks {
        for stmt in &block.stmts {
            if let Statement::Assign { place, value } = stmt {
                if place.projections.is_empty() && place.local.0 == local {
                    let v = match value {
                        Rvalue::Const(l_mir::mir::ConstValue::Int { value, .. }) => *value,
                        Rvalue::Cast { operand, .. } => match operand {
                            Operand::Copy(p) | Operand::Move(p) if p.projections.is_empty() => {
                                resolve_const_local(f, p.local.0, depth + 1)?
                            }
                            _ => return None,
                        },
                        Rvalue::Use(p) if p.projections.is_empty() => {
                            resolve_const_local(f, p.local.0, depth + 1)?
                        }
                        _ => return None,
                    };
                    match found {
                        None => found = Some(v),
                        Some(prev) if prev == v => {}
                        Some(_) => return None,
                    }
                }
            }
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

/// B8-R23：实参/聚合字段读若为「读穿引用」（`*h`：引用局部首投影 Deref；或经结构体 `&mut` 引用字段
/// `w.r.b`：第一处 Deref 前的字段段 = holder_path 命中事实）→ 返回应剥离的 holder_path 前缀
///（空 Vec = 剥离 holder 的全部事实，旧 R8/R12 行为；非空 = 仅该字段借用，另按是否后续经 w 决定其它字段）。
/// B9-R3：**循环回边持有者使用**——R22/R8/R12 的 `used_later` 只按程序顺序线性扫后续 stmt，漏掉循环回边
///（`for i in 0..3 { w.r.b + p.b }`：w.r.b 是 lhs，但下一轮还会再借 w.r；Rust E0503 拒，旧 Man 允 = FN）。
/// 保守判定：若当前 (bi,si) 位于某循环内（存在回边 u→v 且 v 可达 u），且该循环的 stmts/终结符使用 holders
///（h 或其祖先）任一局部 → 视为「后续仍用」→ 不剥离（拒）。`for` 的 range 在 preheader（不在循环块内）不受影响；
/// `while ... { ...; break }` 等 Rust 可允的 break 场景会保守拒（FP，B9-R4+ 可细化）。
#[allow(clippy::needless_range_loop, clippy::collapsible_match)]
fn loop_uses_any(
    f: &MirFn,
    types: &TypeTable,
    bi: usize,
    _si: usize,
    holders: &BTreeSet<u32>,
) -> bool {
    let n = f.blocks.len();
    let succ = |b: usize| -> Vec<usize> {
        match &f.blocks[b].terminator {
            Terminator::Goto { target } => vec![target.0 as usize],
            Terminator::SwitchInt {
                targets, otherwise, ..
            } => {
                let mut v: Vec<usize> = targets.iter().map(|(_, t)| t.0 as usize).collect();
                v.push(otherwise.0 as usize);
                v
            }
            Terminator::Return { .. } | Terminator::Unreachable => Vec::new(),
        }
    };
    // 可达表（n 小；每轮 O(n^2) 可接受）。
    let mut reach = vec![vec![false; n]; n];
    for s in 0..n {
        let mut stack = vec![s];
        while let Some(x) = stack.pop() {
            if reach[s][x] {
                continue;
            }
            reach[s][x] = true;
            for y in succ(x) {
                stack.push(y);
            }
        }
    }
    let op_uses = |op: &Operand, holders: &BTreeSet<u32>| -> bool {
        operand_place(op).is_some_and(|p| holders.contains(&p.local.0))
            || l_mir::verify::used_locals_operand(op)
                .iter()
                .any(|l| holders.contains(&l.0))
    };
    for u in 0..n {
        for v in succ(u) {
            if !reach[v][u] {
                continue;
            }
            // 回边 u→v 的循环体：v 可达且可达 u 的块（含 u）。
            let mut in_loop = vec![false; n];
            for x in 0..n {
                if x == u || (reach[v][x] && reach[x][u]) {
                    in_loop[x] = true;
                }
            }
            if !in_loop[bi] {
                continue;
            }
            for x in 0..n {
                if !in_loop[x] {
                    continue;
                }
                for stmt in &f.blocks[x].stmts {
                    let (uses, _) = stmt_use_def(f, types, stmt);
                    if uses.iter().any(|l| holders.contains(l)) {
                        return true;
                    }
                }
                match &f.blocks[x].terminator {
                    Terminator::SwitchInt { discriminant, .. } => {
                        if op_uses(discriminant, holders) {
                            return true;
                        }
                    }
                    Terminator::Return { value: Some(op) } => {
                        if op_uses(op, holders) {
                            return true;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    false
}

/// B8-R29：重借用局部（`r = &mut *w.r`；`r.b + p.b`）——剥离后代事实 `holder==h` 时，若其祖先事实
///（`r` 事实 `ancestors` 含 `w`）的持有者在剩余操作数/后续 stmt 不再用，则一并剥离该祖先持有的同根
/// 事实（`w` 的 root p 事实）→ `r.b + p.b`/`f(r.b,p.b)`/`(r.b,p.b)` 允（rustc 允）；祖先后续仍用
///（`w.s.b`/`w.r.a`）或 `r` 后续仍用 → 保留 → 仍拒（r2–r4/r7）。
fn holder_used_in_ops_or_later(
    f: &MirFn,
    types: &TypeTable,
    ops: &[&Operand],
    bi: usize,
    si: usize,
    h: u32,
    skip_overflow: bool,
) -> bool {
    if ops.iter().any(|op| {
        operand_place(op).is_some_and(|p| p.local.0 == h)
            || l_mir::verify::used_locals_operand(op)
                .iter()
                .any(|l| l.0 == h)
    }) {
        return true;
    }
    for (bj, block2) in f.blocks.iter().enumerate() {
        for (sj, stmt2) in block2.stmts.iter().enumerate() {
            if (bj, sj) <= (bi, si) {
                continue;
            }
            if skip_overflow
                && matches!(
                    stmt2,
                    Statement::Assign {
                        value: Rvalue::OverflowFlag { .. },
                        ..
                    }
                )
            {
                continue;
            }
            let (uses, _) = stmt_use_def(f, types, stmt2);
            if uses.contains(&h) {
                return true;
            }
        }
    }
    false
}

fn ref_field_strip_prefix(
    f: &MirFn,
    types: &TypeTable,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
    p: &Place,
) -> Option<Vec<Segment>> {
    let h = p.local.0;
    let is_ref = f
        .locals
        .get(h as usize)
        .is_some_and(|x| matches!(types.data(x.ty), l_types::TyData::Ref { .. }));
    if is_ref && matches!(p.projections.first(), Some(Projection::Deref { .. })) {
        return Some(Vec::new());
    }
    let d_opt = p
        .projections
        .iter()
        .position(|x| matches!(x, Projection::Deref { .. }));
    let is_array = f
        .locals
        .get(h as usize)
        .is_some_and(|x| matches!(types.data(x.ty), l_types::TyData::Array { .. }));
    let Some(d) = d_opt else {
        // B8-R26：数组元素**普通字段**读（`a[0].k + p.b`）无 Deref（投影 `[Index(0), Field k]`）——按常量
        // Index 归一为 `Field("#i")` 找元素前缀；若存在该 holder 的元素事实（holder_path 以 `[Field "#i"]`
        // 开头）→ 返空前缀（a 最后使用且 rhs 不经 a → 该 holder 借用已死；与 Vec Y1 同）。
        if is_array {
            let mut pref: Vec<Segment> = Vec::new();
            let mut last_elem: Option<usize> = None;
            for pr in &p.projections {
                match pr {
                    Projection::Index {
                        const_index, index, ..
                    } => {
                        if let Some(i) = const_index.or_else(|| const_local_value(f, index.0)) {
                            pref.push(Segment::Field(format!("#{i}")));
                            last_elem = Some(pref.len() - 1);
                        } else {
                            pref.push(Segment::Index);
                        }
                    }
                    _ => pref.push(seg_of(pr)),
                }
            }
            if let Some(ep) = last_elem {
                let elem_prefix = &pref[..=ep];
                if state.iter().any(|&aid| {
                    facts[aid].holder == Some(h)
                        && facts[aid].holder_path.len() >= elem_prefix.len()
                        && facts[aid].holder_path[..elem_prefix.len()] == *elem_prefix
                }) {
                    return Some(Vec::new());
                }
            }
        }
        return None;
    };
    if d == 0 {
        return None;
    }
    // B8-R26：**数组元素里的 `&mut` 引用字段**（`a[0].r.b + p.b`；a: [W;1]）——R6 数组元素事实
    // `holder==a, holder_path==[Field "#0", Field r]`；投影 `[Index(0), Field r, Deref, ...]`。前缀把
    // **常量** Index 归一为 `Field("#i")`（与 R6 key_from_projections 一致）；动态下标保留 Index（不匹配，
    // 保守）。嵌套数组 `o.arr[0]...` 同（`[Field arr, Field "#0", ...]`）。
    let prefix: Vec<Segment> = p.projections[..d]
        .iter()
        .map(|pr| match pr {
            Projection::Index {
                const_index, index, ..
            } => {
                if let Some(i) = const_index.or_else(|| const_local_value(f, index.0)) {
                    Segment::Field(format!("#{i}"))
                } else {
                    Segment::Index
                }
            }
            _ => seg_of(pr),
        })
        .collect();
    // B8-R24：**Vec 元素里的 `&mut` 引用字段**（`v[0].r.b + p.b`；v: Vec<W>）——投影 `[Field ptr, Deref,
    // Index, Field r, Deref, ...]`；R5 推入聚合的元素事实 `holder==v, holder_path==[]`（root p/q）。
    // 首 Deref 前为 `[Field "ptr"]` 且 v 为 Vec → 与 `*h` 同视为剥离 holder 全部事实（v 的 r/s 两借用；
    // rustc：`v[0].r.b + p.b`/`+ q.b` 允；`v[0].r.b + v[0].s.b` 自身读冲突豁免）。
    // B8-R27：Vec 元素读不止裸 Vec（`v[0]`），也含 **结构体/元组字段里的 Vec**（`o.v[0]`/`t.0[0]`）——
    // 投影 `[Field v, Field ptr, Deref, Index, ...]`，首 Deref 前前缀以 `Field "ptr"` 结尾；R5 元素事实
    // `holder==o, holder_path==[]`（与裸 Vec 同）。故只要前缀以 `Field "ptr"` 结尾且 holder_path 为空
    // → 与 `*h` 同剥 holder 全部事实（o 最后使用且 rhs 不经 o；`o.v[0].r.b+p.b` 允；o 后续仍用不剥）。
    let vec_ptr_tail = matches!(prefix.last(), Some(Segment::Field(n)) if n == "ptr");
    if vec_ptr_tail
        && state
            .iter()
            .any(|&aid| facts[aid].holder == Some(h) && facts[aid].holder_path.is_empty())
    {
        return Some(Vec::new());
    }
    if state
        .iter()
        .any(|&aid| facts[aid].holder == Some(h) && facts[aid].holder_path == prefix)
    {
        return Some(prefix);
    }
    // B8-R26：数组元素**普通字段**读（`a[0].k + p.b`；无 holder_path 精确命中）——若前缀含常量元素段
    // `Field("#i")`（裸数组或嵌套字段数组），且存在该 holder 的数组元素事实（holder_path 以元素前缀开头：
    // 如 `[Field "#0"]` / `[Field arr, Field "#0"]`）→ 与 Vec 普通字段读（Y1）同：整个 holder 的借用按
    // a 的最后使用（a 之后不用且 rhs 不经 a）视为已死 → 返回空前缀（剥 holder 全部事实）。
    if is_array {
        if let Some(ep) = prefix
            .iter()
            .rposition(|s| matches!(s, Segment::Field(n) if n.starts_with('#')))
        {
            let elem_prefix = &prefix[..=ep];
            if state.iter().any(|&aid| {
                facts[aid].holder == Some(h)
                    && facts[aid].holder_path.len() >= elem_prefix.len()
                    && facts[aid].holder_path[..elem_prefix.len()] == *elem_prefix
            }) {
                return Some(Vec::new());
            }
        }
    }
    None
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
            let mut root = facts[fid].root;
            let segs: Vec<Segment> = rest.iter().map(seg_of).collect();
            let mut path = facts[fid].path.clone();
            path.extend(segs.iter().cloned());
            // B6-R20：`**r`/`***r2`（`r: &mut &mut T`）——首层 Deref 得到 `r` 的基（r0，引用局部）；
            // 若 `state` 中有唯一 holder==r0、holder_path 空的事实（传递活跃性保留的 r0 事实），继续解一层到 T。
            // 例：`r0=&mut x; r=&mut r0; q=&mut *r0; **r=5` → probe root x → 与 q 冲突。
            loop {
                if !matches!(path.first(), Some(Segment::Deref)) {
                    break;
                }
                let mut hit: Option<usize> = None;
                let mut cnt = 0usize;
                for &id in state {
                    if facts[id].holder == Some(root) && facts[id].holder_path.is_empty() {
                        if hit.is_none() {
                            hit = Some(id);
                        }
                        cnt += 1;
                    }
                }
                if cnt != 1 {
                    break;
                }
                let id = hit.unwrap();
                let rest: Vec<Segment> = path[1..].to_vec();
                let mut np = facts[id].path.clone();
                np.extend(rest);
                root = facts[id].root;
                path = np;
            }
            return Some((
                Borrow::new(root, path, kind, 0, local_name(f, root)),
                Some(fid),
            ));
        }
        // B6-R1/R3/R5：经**聚合/字段/数组/Vec 元素里保存的引用**访问（`*w.r` / `*arr[i]` / `*v[i]`）——
        // 根局部 w 不是 ref 局部；用**最后一个 Deref** 作被重借用点，前缀 key 见 `key_from_projections`
        //（含 Index → 常量下标 `[Field("#i")]`）；先按 `holder_path == key` 选事实，再回退唯一基。
        let segs: Vec<Segment> = place.projections.iter().map(seg_of).collect();
        if let Some(dpos) = segs.iter().rposition(|s| matches!(s, Segment::Deref)) {
            if dpos > 0 {
                let key = key_from_projections(&place.projections[..dpos], f);
                let mut matched = None;
                let mut n = 0usize;
                for &id in state {
                    let fct = &facts[id];
                    if fct.holder == Some(place.local.0) && fct.holder_path == key {
                        if matched.is_none() {
                            matched = Some(id);
                        }
                        n += 1;
                    }
                }
                let fid = if n == 1 {
                    matched
                } else {
                    holder_fact(facts, state, place.local.0)
                };
                if let Some(fid) = fid {
                    let mut path = facts[fid].path.clone();
                    path.extend(segs[dpos + 1..].iter().cloned());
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
    // B5-R26：`exclude` 事实的祖先持有者事实与它是同一条贷款（经派生引用访问时不自冲突）。
    let excl_anc: &[u32] = exclude
        .and_then(|e| facts.get(e))
        .map(|f| f.ancestors.as_slice())
        .unwrap_or(&[]);
    let excl_holder: Option<u32> = exclude.and_then(|e| facts.get(e)).and_then(|f| f.holder);
    state.iter().find_map(|&id| {
        if Some(id) == exclude {
            return None;
        }
        if let Some(h) = facts[id].holder {
            if excl_anc.contains(&h) {
                return None;
            }
        }
        // B6-R20：经引用链**直接**解引用访问（probe 路径以 Deref 开头，如 `**r` 写/读 `**r`）时，
        // 若某活跃事实是经同一引用局部派生的（`facts[id].ancestors` 含 probe.root），则冲突——
        // `r0=&mut x; r=&mut r0; q=&mut **r; **r=5` 的 `**r` probe root=r0 → 与 q（root=x, anc 含 r0）冲突。
        // 仅当 probe.root 自身**没有**活跃的引用事实时（`**r` 的 r0 已死/未保留 → probe 停在 r0；
        // 若 r0 事实还在，map_read_place 已解析到最终根）；`*a` 的 orig 回退 probe root=a 而 a 事实活跃 →
        // 不触发（共享重借用读源 `*a` 由 B5-R27 豁免）。
        if matches!(probe.path.first(), Some(Segment::Deref))
            && facts[id].root != probe.root
            && facts[id].ancestors.contains(&probe.root)
            && !state.iter().any(|&j| facts[j].holder == Some(probe.root))
        {
            return Some(&facts[id]);
        }
        // B5-R27：经源/派生**读**时跳过“从被访问 ref 派生的 soft 共享重借用”事实——
        // `let a=&mut x; let b=&*a; let y=*a` / `let c=&*b; let y=*b` 允许（与 Rust 一致），
        // 但写（probe=Mut）不跳过（`a.push`/`b.push` 与 shared 视图冲突）→ 由 kind=Mut 拒。
        if probe.kind == BorrowKind::Shared && facts[id].soft_shared {
            if let (Some(eh), Some(h)) = (excl_holder, facts[id].holder) {
                if h != eh && facts[id].ancestors.contains(&eh) {
                    return None;
                }
            }
        }
        conflicts(&facts[id], probe).then_some(&facts[id])
    })
}

/// B7-R2：**Vec 变更与元素借用互斥**——`q = &mut *sv.v[0]`（或 `*v[0]`/`*o.i.v[0]`）的
/// 借用事实 `ancestors` 含容器根（`sv`/`v`/`o`）；push/set/insert/clear/pop/sort/... 会变更容器
/// （可能重分配/搬移元素 → q 悬垂），rustc 拒（E0499）；Man 旧允许（FN）。对写 `vec` 的
/// `check_write_place` 未命中时补此祖先冲突检查。
fn vec_mut_conflict_diag(
    f: &MirFn,
    types: &TypeTable,
    vec: &Place,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    let root = vec.local.0;
    let hit = state.iter().find_map(|&id| {
        let fd = &facts[id];
        // 仅「引用局部 q 经容器元素重借用」的事实（holder 是 &/&mut 类型局部）才算元素借用；
        // R18 字段移动重挂的事实 holder 是结构体/临时（ancestors 记原持有者用于溯源），不算。
        let h = fd.holder?;
        let h_is_ref = f
            .locals
            .get(h as usize)
            .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }));
        // 仅「直接经该容器元素重借用」：`ancestors.first() == 容器根`（`&mut *sv.v[i]` 的 a=[sv,...]）；
        // `let r = v[0]` 复制引用值出来（holder=r、ancestors=[来源链] 首个非容器）不算；R18 重挂
        //（holder 结构体/临时）由 h_is_ref 排除。
        // B7-R20：`&mut` 容器参数上的元素借用事实（root=容器；或代理事实 root=容器）——
        // 不再要求 root != 容器：分别按「祖先首=容器」或「容器为 ref 局部且事实 root=容器」识别。
        let root_is_ref = f
            .locals
            .get(root as usize)
            .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }));
        (h_is_ref
            && (fd.ancestors.first() == Some(&root)
                || (root_is_ref && fd.root == root && fd.ancestors.first().copied() == fd.holder)))
            .then_some(fd)
    })?;
    Some(
        Diagnostic::error(
            codes::BORROW_CONFLICT,
            f.span,
            format!(
                "无法写入 `{}`：它正被 `{}` 借用",
                render_place(vec, f),
                hit.render()
            ),
        )
        .with_help(
            "Vec 元素借用期间不能变更容器（push/clear/set/sort 等可能重分配使元素引用悬垂）；\
             借用结束（NLL）后再变更",
        ),
    )
}

/// B7-R2：写 Vec 地点——先普通写冲突；未命中时补「元素借用经该容器派生」的祖先冲突。
fn check_vec_mut(
    f: &MirFn,
    vec: &Place,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
    types: &TypeTable,
) -> Option<Diagnostic> {
    check_write_place(f, vec, facts, state, types)
        .or_else(|| vec_mut_conflict_diag(f, types, vec, facts, state))
}

/// B7-R17：`local` 是否是闭包 env 内层聚合的临时（其值被某个 `aggregate closure { code, env }` 使用）——
/// 闭包 env 的 `&mut` 捕获由 `check_closure_mut_capture` 单独跟踪，不在裸聚合复制规则内重复报。
fn is_closure_env_temp(f: &MirFn, types: &TypeTable, local: u32) -> bool {
    for block in &f.blocks {
        for stmt in &block.stmts {
            let Statement::Assign { value, .. } = stmt else {
                continue;
            };
            let Rvalue::Aggregate { ty, fields } = value else {
                continue;
            };
            if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                continue;
            }
            for fld in fields {
                if operand_place(fld).is_some_and(|p| p.local.0 == local) {
                    return true;
                }
            }
        }
    }
    false
}

/// B7-R17：`local` 是否由 `Rvalue::VecGet` 定义（`vec_get` 临时）——`match` 分支把 `&mut` 元素复制出来时
/// 目标具名局部从该临时取值（RC：`_7 = vec_get(...)`；`r = _7`）；读取/写元素值（`_t.*`）不受影响。
fn is_vecget_temp(f: &MirFn, local: u32) -> bool {
    for block in &f.blocks {
        for stmt in &block.stmts {
            let Statement::Assign { place, value } = stmt else {
                continue;
            };
            if place.projections.is_empty()
                && place.local.0 == local
                && matches!(value, Rvalue::VecGet { .. })
            {
                return true;
            }
        }
    }
    false
}

/// B9-R22/R23/R24（IR-83 残留）：**含 `&mut` 的聚合裸局部移动/复制语义**——`let h: W2 = w2`、`O(w2)`、`(w2,1)`、
/// 调用实参、以及元素来源→字段/元素目标/return 的按值复制/移出。
/// R24：**CFG 路径敏感「可能已移动」数据流**（替代 R22/R23 的线性块序近似）——块内按语句转移；
/// join 取「并集」（任一前驱已移动即 may-moved）；`if` 条件/循环内的重初始化只在对应路径清除 → 之后使用按
/// may-moved 拒（P35b B），互斥分支各自移出/使用不再误拒（路径 FP 收窄）；两分支都重初始化才清除。
/// B9-R24：字段路径键（仅 Field 链；含 Deref/Index 返回 `None`）——字段级移动跟踪用。
fn agg_place_key(p: &Place) -> Option<(u32, Vec<String>)> {
    let mut path: Vec<String> = Vec::new();
    for pr in &p.projections {
        match pr {
            Projection::Field { name, .. } => path.push(name.clone()),
            // 解引用不改变字段前缀（`sa.w.inner.r.*` 仍属 `sa.w` 字段）；Index 属元素，返回 None。
            Projection::Deref { .. } => {}
            Projection::Index { .. } => return None,
        }
    }
    Some((p.local.0, path))
}

fn agg_push_op(op: &Operand, out: &mut Vec<(u32, Vec<String>)>) {
    if let Operand::Copy(p) | Operand::Move(p) = op {
        if let Some(k) = agg_place_key(p) {
            out.push(k);
        }
    }
}

/// B9-R24：收集 Rvalue 中出现的字段路径（Ref/Use/Aggregate/Call/Binary/Unary/Cast/EnumPayload/EnumTag；
/// 其他变体保守忽略→残余 FN 记 R25+）。
/// B9-R38（FN-2 嵌套传递；D332 同族）：闭包体**使用了哪些捕获字段（cap 索引）**——用于把“捕获并调用/移出
/// 可消费闭包”的外层闭包也标记为可消费（`let f=|| take_w2(sa.w); let g=|| f(); g(); g()`）。
fn closure_body_uses_caps(body: &MirFn) -> Vec<usize> {
    let env_param = body.params.first().map(|l| l.0);
    let cap_field = |pr: &Projection| -> Option<usize> {
        if let Projection::Field { name, .. } = pr {
            name.strip_prefix("cap")
                .and_then(|s| s.parse::<usize>().ok())
        } else {
            None
        }
    };
    let mut cap_local: HashMap<u32, usize> = HashMap::new();
    for block in &body.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                place,
                value: Rvalue::Use(src),
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty() {
                continue;
            }
            let ti = place.local.0;
            if Some(src.local.0) == env_param {
                if let Some(k) = src.projections.last().and_then(cap_field) {
                    if src.projections[..src.projections.len() - 1]
                        .iter()
                        .all(|pr| matches!(pr, Projection::Deref { .. }))
                    {
                        cap_local.insert(ti, k);
                    }
                }
            } else if let Some(&k) = cap_local.get(&src.local.0) {
                if src.projections.is_empty() {
                    cap_local.insert(ti, k);
                }
            }
        }
    }
    let mut caps: Vec<usize> = Vec::new();
    let note = |locals: &[l_hir::LocalId], caps: &mut Vec<usize>| {
        for l in locals {
            if let Some(&k) = cap_local.get(&l.0) {
                caps.push(k);
            }
        }
    };
    for block in &body.blocks {
        for stmt in &block.stmts {
            if let Statement::Assign { value, .. } = stmt {
                let ls = l_mir::verify::used_locals(value);
                note(&ls, &mut caps);
            }
        }
        let mut ls: Vec<l_hir::LocalId> = Vec::new();
        match &block.terminator {
            Terminator::SwitchInt {
                discriminant: Operand::Copy(p) | Operand::Move(p),
                ..
            } => ls.push(p.local),
            Terminator::Return {
                value: Some(Operand::Copy(p) | Operand::Move(p)),
            } => ls.push(p.local),
            _ => {}
        }
        note(&ls, &mut caps);
    }
    caps.sort_unstable();
    caps.dedup();
    caps
}

/// B9-R37（D332/D333 FN-2）：**FnOnce 闭包只能消费一次**——闭包体按值移出捕获的含 `&mut` 聚合字段
/// （`closure_capture_moves` 非空）时，该闭包在 Rust 是 FnOnce：调用会消费闭包、`let g=f` 是移动；
/// 重复调用/复制后调用 → 同一 `&mut` 聚合被重复移出（env 每次调用拷贝 `&mut` 字段）→ 两份独占别名。
/// 规则（静态使用计数；保守）：
/// - 可消费闭包（consuming）：其局部在函数内被使用（RHS/终结符）**>1 次**或**出现在循环块**→ 拒；
///   `let g=f; g()`（f 用 1 次、g 用 1 次）允；只读闭包（`closure_capture_moves` 为空）不受限（可多次调用）。
/// - 不追踪路径敏感分支（`if c { f() } else { f() }` 也按 2 次拒：保守 FP，非 FN）；不进入 return 闭包之后。
fn check_closure_consumption(
    f: &MirFn,
    fns: &[MirFn],
    types: &TypeTable,
    diags: &mut Vec<Diagnostic>,
    inherited_caps: &BTreeSet<usize>,
) {
    // 收集“可消费闭包”局部：closure 聚合体按值移出捕获字段（含 &mut 聚合）。
    let mut consuming: HashMap<u32, u32> = HashMap::new(); // closure_local -> body fid
    for block in &f.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                place,
                value: Rvalue::Aggregate { ty, fields },
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty()
                || !matches!(types.data(*ty), l_types::TyData::Closure { .. })
            {
                continue;
            }
            let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) else {
                continue;
            };
            let Some(body) = fns.get(fid.0 as usize) else {
                continue;
            };
            if !closure_capture_moves(body, types).is_empty() {
                consuming.insert(place.local.0, fid.0);
            }
        }
    }
    // B9-R39：**闭包体内的捕获闭包**（env cap 载入、类型 Closure）视为“可消费候选”——外层闭包体里
    // 重复调用/循环调用内层可消费闭包（`let g=|| { let a=f(); let b=f(); ... }; g()`、`while .. { f() }`）
    // 由本函数（闭包体 `__closure_*` 检查）按使用计数拒；只读外层闭包仅单次使用保持允。
    // 注：保守——外层闭包体内把**只读**捕获闭包用两次也会被拒（Rust 允；FP，记录于矩阵 A47）。
    // B10-R2（A47 修复）：闭包体 cap 载入的 Closure 局部**仅在** `inherited_caps` 含该 cap（外层捕获的闭包是
    // 可消费闭包）时才算可消费候选；只读捕获闭包不再被当可消费 → 体内两次调用不再误报（A47）。
    // 可消费内层闭包在体内 >1/循环仍由下方路径计数拒（FnA/P1/P2/P5/P6 等回归保持）。
    if f.name.starts_with("__closure") {
        let env_param = f.params.first().map(|l| l.0);
        let mut seeds: Vec<u32> = Vec::new();
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign {
                    place,
                    value: Rvalue::Use(src),
                } = stmt
                else {
                    continue;
                };
                if !place.projections.is_empty() {
                    continue;
                }
                let is_cap = Some(src.local.0) == env_param
                    && src.projections.len() >= 2
                    && matches!(src.projections.last(), Some(Projection::Field { name, .. }) if name.starts_with("cap"))
                    && src.projections[..src.projections.len() - 1]
                        .iter()
                        .all(|pr| matches!(pr, Projection::Deref { .. }));
                let is_closure_local = f
                    .locals
                    .get(place.local.0 as usize)
                    .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Closure { .. }));
                let cap_inherited = src.projections.last().is_some_and(|pr| match pr {
                    Projection::Field { name, .. } => name
                        .strip_prefix("cap")
                        .and_then(|s| s.parse::<usize>().ok())
                        .is_some_and(|k| inherited_caps.contains(&k)),
                    _ => false,
                });
                if is_cap && is_closure_local && cap_inherited {
                    seeds.push(place.local.0);
                }
            }
        }
        let mut changed = true;
        while changed {
            changed = false;
            for block in &f.blocks {
                for stmt in &block.stmts {
                    let Statement::Assign {
                        place,
                        value: Rvalue::Use(src),
                    } = stmt
                    else {
                        continue;
                    };
                    if !place.projections.is_empty() || !src.projections.is_empty() {
                        continue;
                    }
                    if seeds.contains(&src.local.0) && !seeds.contains(&place.local.0) {
                        seeds.push(place.local.0);
                        changed = true;
                    }
                }
            }
        }
        for l in seeds {
            consuming.entry(l).or_insert(0);
        }
    }
    // 闭包别名传递：`let g = f`（`_g = copy _f`）使 g 也是同一 FnOnce 闭包；其使用次数同样计入。
    let mut changed = true;
    while changed {
        changed = false;
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign {
                    place,
                    value: Rvalue::Use(src),
                } = stmt
                else {
                    continue;
                };
                if !place.projections.is_empty() || !src.projections.is_empty() {
                    continue;
                }
                if consuming.contains_key(&src.local.0) && !consuming.contains_key(&place.local.0) {
                    let fid = consuming[&src.local.0];
                    consuming.insert(place.local.0, fid);
                    changed = true;
                }
            }
        }
    }
    // B9-R38：嵌套传递——捕获并调用/移出“可消费闭包”的闭包本身也可消费（否则 `g(); g()` 会重复消费内层 f）。
    // 收集 closure 聚合（目标局部、体、env 字段源局部）→ 不动点：体使用 cap i 且 env 字段 i 源为已可消费闭包 ⇒ 可消费。
    let mut cinfo: Vec<(u32, u32, Vec<u32>, Vec<usize>)> = Vec::new(); // (target, fid, env_src_locals, caps_used)
    for block in &f.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                place,
                value: Rvalue::Aggregate { ty, fields },
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty()
                || !matches!(types.data(*ty), l_types::TyData::Closure { .. })
            {
                continue;
            }
            let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) else {
                continue;
            };
            let Some(env_place) = fields.iter().rev().find_map(operand_place) else {
                continue;
            };
            let mut env_src: Vec<u32> = Vec::new();
            for b2 in &f.blocks {
                for s2 in &b2.stmts {
                    if let Statement::Assign {
                        place: p2,
                        value: Rvalue::Aggregate { fields: ef, .. },
                    } = s2
                    {
                        if p2.local.0 == env_place.local.0 && p2.projections.is_empty() {
                            for op in ef {
                                env_src
                                    .push(operand_place(op).map(|p| p.local.0).unwrap_or(u32::MAX));
                            }
                        }
                    }
                }
            }
            let Some(body) = fns.get(fid.0 as usize) else {
                continue;
            };
            let caps = closure_body_uses_caps(body);
            cinfo.push((place.local.0, fid.0, env_src, caps));
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        // 别名链（`let x=g` 等）与外层嵌套传递一起迭代到不动点：x 的源闭包可能在本轮才变为可消费。
        for block in &f.blocks {
            for stmt in &block.stmts {
                let Statement::Assign {
                    place,
                    value: Rvalue::Use(src),
                } = stmt
                else {
                    continue;
                };
                if !place.projections.is_empty() || !src.projections.is_empty() {
                    continue;
                }
                if consuming.contains_key(&src.local.0) && !consuming.contains_key(&place.local.0) {
                    let fid = consuming[&src.local.0];
                    consuming.insert(place.local.0, fid);
                    changed = true;
                }
            }
        }
        for (target, _fid, env_src, caps) in &cinfo {
            if consuming.contains_key(target) {
                continue;
            }
            let hits = caps
                .iter()
                .any(|&k| env_src.get(k).and_then(|src| consuming.get(src)).is_some());
            if hits {
                consuming.insert(*target, 0);
                changed = true;
            }
        }
    }
    if consuming.is_empty() {
        return;
    }
    // 循环块：可从自身到达自身的块（CFG 有环）。
    let n = f.blocks.len();
    let mut loop_block = vec![false; n];
    for (start, slot) in loop_block.iter_mut().enumerate() {
        let mut stack: Vec<usize> = Vec::new();
        let mut seen = vec![false; n];
        let push_succ = |b: usize, stack: &mut Vec<usize>, seen: &mut Vec<bool>| {
            let mut succ: Vec<usize> = Vec::new();
            match &f.blocks[b].terminator {
                Terminator::Goto { target } => succ.push(target.0 as usize),
                Terminator::SwitchInt {
                    targets, otherwise, ..
                } => {
                    for (_, t) in targets {
                        succ.push(t.0 as usize);
                    }
                    succ.push(otherwise.0 as usize);
                }
                _ => {}
            }
            for s in succ {
                if s < n && !seen[s] {
                    seen[s] = true;
                    stack.push(s);
                }
            }
        };
        push_succ(start, &mut stack, &mut seen);
        let mut cyclic = false;
        while let Some(b) = stack.pop() {
            if b == start {
                cyclic = true;
                break;
            }
            push_succ(b, &mut stack, &mut seen);
        }
        *slot = cyclic;
    }
    // B10-R1（R41+ FP 收窄）：**路径敏感**消费计数（替代扁平“出现次数 >1 即拒”）。
    // 旧：`if c { f() } else { f() }`（各分支一次）、`if c { return f() } f()`、分支 alias 各一次 → 计 2 → FP
    //（Rust 允）。新：按 CFG 传播「到达各块时的最大已用次数」（cap 2）；仅当某条路径上**总使用 ≥2**、
    // 或使用位于可回边的循环块（可能重复执行）才拒。分支互斥各一次 → join=max(1,1)=1 → 允；
    // 顺序两次 / 分支后 join 再用 / 同分支两次 / 循环使用 → 仍拒（Rust E0382）。
    // 注：这是 may-count（不跟踪“该路径是否已移动”的精确状态），保守方向保持：只放开**各分支互斥**、
    // **提前返回**等确定安全形状；`f(); if c { f() }` 等仍拒。
    let mut block_use: Vec<HashMap<u32, usize>> = vec![HashMap::new(); n];
    let mut looped_locals: Vec<u32> = Vec::new();
    let note = |locals: &[l_hir::LocalId],
                bi: usize,
                block_use: &mut Vec<HashMap<u32, usize>>,
                looped: &mut Vec<u32>| {
        for l in locals {
            if consuming.contains_key(&l.0) {
                if loop_block[bi] && !looped.contains(&l.0) {
                    looped.push(l.0);
                }
                *block_use[bi].entry(l.0).or_insert(0) += 1;
            }
        }
    };
    for (bi, block) in f.blocks.iter().enumerate() {
        for stmt in &block.stmts {
            if let Statement::Assign { value, .. } = stmt {
                let ls = l_mir::verify::used_locals(value);
                note(&ls, bi, &mut block_use, &mut looped_locals);
            }
        }
        let mut ls: Vec<l_hir::LocalId> = Vec::new();
        match &block.terminator {
            Terminator::SwitchInt {
                discriminant: Operand::Copy(p) | Operand::Move(p),
                ..
            } => ls.push(p.local),
            Terminator::Return {
                value: Some(Operand::Copy(p) | Operand::Move(p)),
            } => ls.push(p.local),
            _ => {}
        }
        note(&ls, bi, &mut block_use, &mut looped_locals);
    }
    // 前向数据流：in_max[b][local] = 任一到达 b 的路径上已用次数的最大值（截到 2）。
    let succs_of = |b: usize| -> Vec<usize> {
        let mut succ: Vec<usize> = Vec::new();
        match &f.blocks[b].terminator {
            Terminator::Goto { target } => succ.push(target.0 as usize),
            Terminator::SwitchInt {
                targets, otherwise, ..
            } => {
                for (_, t) in targets {
                    succ.push(t.0 as usize);
                }
                succ.push(otherwise.0 as usize);
            }
            _ => {}
        }
        succ.retain(|s| *s < n);
        succ
    };
    let mut in_max: Vec<HashMap<u32, usize>> = vec![HashMap::new(); n];
    let mut changed = true;
    let mut guard = 0usize;
    while changed && guard < 64 {
        changed = false;
        guard += 1;
        for b in 0..n {
            let mut out: HashMap<u32, usize> = in_max[b].clone();
            for (l, c) in &block_use[b] {
                let e = out.entry(*l).or_insert(0);
                *e = (*e + *c).min(2);
            }
            for s in succs_of(b) {
                for (l, c) in &out {
                    let e = in_max[s].entry(*l).or_insert(0);
                    if *c > *e {
                        *e = *c;
                        changed = true;
                    }
                }
            }
        }
    }
    let mut max_use: HashMap<u32, usize> = HashMap::new();
    for (b, cu) in block_use.iter().enumerate() {
        for (l, c) in cu {
            let base = in_max[b].get(l).copied().unwrap_or(0);
            let e = max_use.entry(*l).or_insert(0);
            *e = (*e).max((base + *c).min(2));
        }
    }
    let mut sorted: Vec<(u32, usize)> = max_use.into_iter().collect();
    sorted.sort_by_key(|(k, _)| *k);
    for (local, cnt) in sorted {
        let looped = looped_locals.contains(&local);
        if cnt > 1 || looped {
            let name = local_name(f, local);
            let _ = local;
            diags.push(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!(
                        "FnOnce 闭包 `{name}`（体按值移出捕获字段）只能消费一次：不能重复调用/复制，也不能在循环中调用（Rust E0382；否则 env 每次拷贝含 `&mut` 字段 → 重复独占别名）"
                    ),
                )
                .with_help(
                    "只调用一次；`let g=f` 后 f 不再使用（用 g 调用一次）；只读闭包可多次调用；不要把含 `&mut` 字段的闭包放进循环",
                ),
            );
        }
    }
}

/// B9-R35：闭包体中**被移入闭包（按值）**的捕获字段路径（D325 同族 FN：闭包体内 `take_wn(sa.w.inner)`/
/// `take_w2(sa.w)` 等把字段移进闭包 env，外部源字段应视为已移出，闭包最后使用后也不可再用）。
/// 返回 `(cap_idx, 字段前缀)`；仅当按值使用处叶类型为含 `&mut` 的聚合（Wn/W2/元组等）时记移动；
/// 标量读/共享借用/可变写 env 字段不算移动（对应 Rust 读/借用捕获）。
/// B10-R8（A14）：**深捕获移出**——嵌套闭包 `f=|| { let g=|| { take_w2(sa.w) }; g() }` 时，f 体把 env 中的
/// cap 复制进 g 的 env 会被 `closure_capture_moves` 记成“移出整根”（env 复制不是移出）；若 g 实际只读，
/// 外层 sa 不应被标 moved（A14：移动不相交 `sa.w` 被误拒“已移动”）。本函数把「喂内层 env 的复制」替换为
/// 内层闭包真正的移出路径（内层不动 → 不记）；内层移出 → 经外层 cap 前缀拼接后记。
fn closure_capture_moves_deep(
    body: &MirFn,
    fns: &[MirFn],
    types: &TypeTable,
    depth: usize,
) -> Vec<(usize, Vec<String>)> {
    if depth > 6 {
        return closure_capture_moves(body, types);
    }
    let mut out = closure_capture_moves(body, types);
    let env_param = body.params.first().map(|l| l.0);
    let cap_field = |pr: &Projection| -> Option<usize> {
        if let Projection::Field { name, .. } = pr {
            name.strip_prefix("cap")
                .and_then(|s| s.parse::<usize>().ok())
        } else {
            None
        }
    };
    let mut cap_local: HashMap<u32, usize> = HashMap::new();
    for block in &body.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                place,
                value: Rvalue::Use(src),
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty() {
                continue;
            }
            let ti = place.local.0;
            if Some(src.local.0) == env_param {
                if let Some(k) = src.projections.last().and_then(cap_field) {
                    if src.projections[..src.projections.len() - 1]
                        .iter()
                        .all(|pr| matches!(pr, Projection::Deref { .. }))
                    {
                        cap_local.insert(ti, k);
                    }
                }
            } else if let Some(&k) = cap_local.get(&src.local.0) {
                if src.projections.is_empty() {
                    cap_local.insert(ti, k);
                }
            }
        }
    }
    let resolve = |p: &Place| -> Option<(usize, Vec<String>)> {
        if let Some(&k) = cap_local.get(&p.local.0) {
            let mut path: Vec<String> = Vec::new();
            for pr in &p.projections {
                match pr {
                    Projection::Field { name, .. } => path.push(name.clone()),
                    // B10-R22（A55）：FnMut env 捕获 `&mut SA`，体内经 `_1.*` 解引用写/读 → 跳过 Deref 取字段前缀
                    Projection::Deref { .. } => {}
                    _ => break,
                }
            }
            Some((k, path))
        } else if Some(p.local.0) == env_param {
            let mut it = p.projections.iter();
            if matches!(it.next(), Some(Projection::Deref { .. })) {
                if let Some(k) = it.next().and_then(cap_field) {
                    let mut path: Vec<String> = Vec::new();
                    for pr in it {
                        match pr {
                            Projection::Field { name, .. } => path.push(name.clone()),
                            Projection::Deref { .. } => {}
                            _ => break,
                        }
                    }
                    return Some((k, path));
                }
            }
            None
        } else {
            None
        }
    };
    let mut coarse: Vec<(usize, Vec<String>)> = Vec::new();
    let mut extra: Vec<(usize, Vec<String>)> = Vec::new();
    for block in &body.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                value: Rvalue::Aggregate { ty, fields },
                ..
            } = stmt
            else {
                continue;
            };
            if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                continue;
            }
            let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) else {
                continue;
            };
            let Some(env_place) = fields.iter().rev().find_map(operand_place) else {
                continue;
            };
            let env_local = env_place.local.0;
            let mut env_fields: Option<&Vec<Operand>> = None;
            for b2 in &body.blocks {
                for s2 in &b2.stmts {
                    if let Statement::Assign {
                        place,
                        value: Rvalue::Aggregate { fields: ef, .. },
                    } = s2
                    {
                        if place.local.0 == env_local && place.projections.is_empty() {
                            env_fields = Some(ef);
                        }
                    }
                }
            }
            let Some(ef) = env_fields else {
                continue;
            };
            let Some(inner_body) = fns.get(fid.0 as usize) else {
                continue;
            };
            let inner_moves = closure_capture_moves_deep(inner_body, fns, types, depth + 1);
            for (j, op) in ef.iter().enumerate() {
                let Some(src) = operand_place(op) else {
                    continue;
                };
                let Some((k, prefix)) = resolve(src) else {
                    continue;
                };
                coarse.push((k, prefix.clone()));
                let mut any = false;
                for (ci, suffix) in &inner_moves {
                    if *ci == j {
                        let mut p = prefix.clone();
                        p.extend(suffix.clone());
                        extra.push((k, p));
                        any = true;
                    }
                }
                let _ = any;
            }
        }
    }
    // 每个 env 复制各移除一条粗化记录；真实移出（同路径）保留。
    for c in &coarse {
        if let Some(pos) = out.iter().position(|x| x == c) {
            out.remove(pos);
        }
    }
    out.extend(extra);
    out.sort();
    out.dedup();
    out
}

fn closure_capture_moves(body: &MirFn, types: &TypeTable) -> Vec<(usize, Vec<String>)> {
    let env_param = body.params.first().map(|l| l.0);
    let cap_field = |pr: &Projection| -> Option<usize> {
        if let Projection::Field { name, .. } = pr {
            name.strip_prefix("cap")
                .and_then(|s| s.parse::<usize>().ok())
        } else {
            None
        }
    };
    let is_agg_mut = |ty: l_types::TyId| {
        matches!(
            types.data(ty),
            l_types::TyData::Struct(_)
                | l_types::TyData::Tuple(_)
                | l_types::TyData::Array { .. }
                | l_types::TyData::Enum(_)
        ) && ty_agg_contains_mut_ref(types, ty, 0)
    };
    let mut cap_local: HashMap<u32, usize> = HashMap::new();
    for block in &body.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                place,
                value: Rvalue::Use(src),
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty() {
                continue;
            }
            let ti = place.local.0;
            if Some(src.local.0) == env_param {
                if let Some(k) = src.projections.last().and_then(cap_field) {
                    if src.projections[..src.projections.len() - 1]
                        .iter()
                        .all(|pr| matches!(pr, Projection::Deref { .. }))
                    {
                        cap_local.insert(ti, k);
                    }
                }
            } else if let Some(&k) = cap_local.get(&src.local.0) {
                if src.projections.is_empty() {
                    cap_local.insert(ti, k);
                }
            }
        }
    }
    let mut out: Vec<(usize, Vec<String>)> = Vec::new();
    let add_place = |p: &Place, out: &mut Vec<(usize, Vec<String>)>| {
        let cap = if let Some(&k) = cap_local.get(&p.local.0) {
            Some((k, p.projections.clone()))
        } else if Some(p.local.0) == env_param {
            let mut it = p.projections.iter();
            if matches!(it.next(), Some(Projection::Deref { .. })) {
                it.next()
                    .and_then(cap_field)
                    .map(|k| (k, it.cloned().collect::<Vec<_>>()))
            } else {
                None
            }
        } else {
            None
        };
        let Some((k, projs)) = cap else {
            return;
        };
        let mut path: Vec<String> = Vec::new();
        for pr in &projs {
            match pr {
                Projection::Field { name, .. } => path.push(name.clone()),
                _ => break,
            }
        }
        // 叶类型：从根局部类型沿投影求；按值移动只在叶为含 &mut 聚合时记。
        let mut ty = body.locals.get(p.local.0 as usize).map(|l| l.ty);
        if Some(p.local.0) == env_param {
            ty = None;
        }
        for pr in &projs {
            let Some(cur) = ty else { break };
            ty = match pr {
                Projection::Field { name, .. } => match types.data(cur) {
                    l_types::TyData::Struct(sid) => types
                        .struct_def(*sid)
                        .and_then(|sd| sd.fields.iter().find(|f| &f.name == name).map(|f| f.ty)),
                    l_types::TyData::Tuple(ts) => {
                        name.parse::<usize>().ok().and_then(|i| ts.get(i).copied())
                    }
                    _ => None,
                },
                Projection::Deref { .. } => match types.data(cur) {
                    l_types::TyData::Ref { inner, .. } => Some(*inner),
                    l_types::TyData::Ptr { inner, .. } => Some(*inner),
                    _ => None,
                },
                _ => None,
            };
        }
        if ty.is_some_and(is_agg_mut) {
            out.push((k, path));
        }
    };
    let add_op = |op: &Operand, out: &mut Vec<(usize, Vec<String>)>| {
        if let Operand::Copy(p) | Operand::Move(p) = op {
            add_place(p, out);
        }
    };
    for block in &body.blocks {
        for stmt in &block.stmts {
            if let Statement::Assign { place, value } = stmt {
                // cap 载入/传递不是移动；对 cap 子字段的写不是按值移出。
                if cap_local.contains_key(&place.local.0) {
                    continue;
                }
                match value {
                    Rvalue::Use(p) => add_place(p, &mut out),
                    Rvalue::Aggregate { fields, .. } => {
                        for op in fields {
                            add_op(op, &mut out);
                        }
                    }
                    Rvalue::Call { args, .. } => {
                        for op in args {
                            add_op(op, &mut out);
                        }
                    }
                    Rvalue::VecPush { value: v, .. }
                    | Rvalue::VecSet { value: v, .. }
                    | Rvalue::VecInsert { value: v, .. }
                    | Rvalue::HashMapInsert { value: v, .. } => add_op(v, &mut out),
                    Rvalue::HashMapGetOrInsert { default, .. } => add_op(default, &mut out),
                    _ => {}
                }
            }
        }
        if let Terminator::Return {
            value: Some(op @ (Operand::Copy(_) | Operand::Move(_))),
        } = &block.terminator
        {
            add_op(op, &mut out);
        }
    }
    out
}

/// B9-R31：闭包体实际使用的捕获字段路径。
///
/// 闭包 env 是 `aggregate (T0, T1, ...) { copy cap_src... }`；闭包体入口把 env 的各 `capK`
/// 载入临时（`_1 = _0.*.capK`，可能再复制传递），随后按字段访问（`_1.arr[0]...`）。
/// 返回 `(cap_idx, 字段前缀)` 列表；字段前缀 = 根后连续的 `Field` 名直到首个 Index/Deref；
/// 整根使用（如 `return _1` / 传参）→ 空前缀（保守整根）。
/// 闭包体未见某 cap 的读取 → 调用方按整根保守处理。
/// B9-R32：place 的字段前缀（根后连续 Field，直到首个 Index/Deref；[] = 整根使用）。
fn place_field_prefix(p: &Place) -> Vec<String> {
    let mut path: Vec<String> = Vec::new();
    for pr in &p.projections {
        match pr {
            Projection::Field { name, .. } => path.push(name.clone()),
            _ => break,
        }
    }
    path
}

/// B9-R32：两条字段路径是否重叠（空 = 整根；互为前缀）。
fn paths_overlap(a: &[String], b: &[String]) -> bool {
    a.is_empty() || b.is_empty() || a.starts_with(b) || b.starts_with(a)
}

/// B9-R32：语句中对 `root` 的所有使用路径（目标写 / 值读取 / 容器值 / 格式实参 / Drop / Asm）。
/// 未覆盖的变体由调用方（`uses.contains(root)` 时）按整根保守处理。
fn stmt_paths_for_root(f: &MirFn, stmt: &Statement, root: u32) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let add = |p: &Place, out: &mut Vec<Vec<String>>| {
        if p.local.0 == root {
            out.push(place_field_prefix(p));
        }
    };
    let add_op = |op: &Operand, out: &mut Vec<Vec<String>>| {
        if let Operand::Copy(p) | Operand::Move(p) = op {
            add(p, out);
        }
    };
    match stmt {
        Statement::Assign { place, value } => {
            add(place, &mut out);
            match value {
                Rvalue::Use(p) => add(p, &mut out),
                Rvalue::Ref { place, .. }
                | Rvalue::EnumPayload { place, .. }
                | Rvalue::EnumPayloadRef { place, .. }
                | Rvalue::EnumTag { place, .. } => add(place, &mut out),
                Rvalue::Aggregate { fields, .. } => {
                    for op in fields {
                        add_op(op, &mut out);
                    }
                }
                Rvalue::Call { args, .. } => {
                    for op in args {
                        add_op(op, &mut out);
                    }
                }
                Rvalue::Binary { lhs, rhs, .. } => {
                    add_op(lhs, &mut out);
                    add_op(rhs, &mut out);
                }
                Rvalue::EnumEq { a, b, .. } => {
                    add_op(a, &mut out);
                    add_op(b, &mut out);
                }
                Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
                    add_op(operand, &mut out);
                }
                Rvalue::Format { parts, .. }
                | Rvalue::Print { parts, .. }
                | Rvalue::Kprint { parts, .. } => {
                    for part in parts {
                        match part {
                            FormatPart::Int { value, .. } | FormatPart::Float { value, .. } => {
                                add_op(value, &mut out);
                            }
                            FormatPart::Bool { value: op, .. }
                            | FormatPart::Str { value: op, .. }
                            | FormatPart::String { value: op, .. }
                            | FormatPart::Char { value: op, .. } => add_op(op, &mut out),
                            FormatPart::Lit { .. } => {}
                        }
                    }
                }
                Rvalue::FormatInto { buf, parts, .. } => {
                    add_op(buf, &mut out);
                    for part in parts {
                        match part {
                            FormatPart::Int { value, .. } | FormatPart::Float { value, .. } => {
                                add_op(value, &mut out);
                            }
                            FormatPart::Bool { value: op, .. }
                            | FormatPart::Str { value: op, .. }
                            | FormatPart::String { value: op, .. }
                            | FormatPart::Char { value: op, .. } => add_op(op, &mut out),
                            FormatPart::Lit { .. } => {}
                        }
                    }
                }
                Rvalue::VecPush { value: v, .. }
                | Rvalue::VecSet { value: v, .. }
                | Rvalue::VecInsert { value: v, .. }
                | Rvalue::HashMapInsert { value: v, .. } => add_op(v, &mut out),
                Rvalue::HashMapGetOrInsert { default, .. } => add_op(default, &mut out),
                Rvalue::VecGet { vec, .. } => add(vec, &mut out),
                _ => {}
            }
        }
        Statement::Drop { place } => add(place, &mut out),
        Statement::Asm { args, outputs, .. } => {
            for (_, op) in args {
                add_op(op, &mut out);
            }
            for (_, p) in outputs {
                add(p, &mut out);
            }
        }
        _ => {}
    }
    let _ = f;
    out
}

/// B10-R4（A13）：闭包体是否**纯只读**（无投影赋值/无移出/无调用/无可变借用；仅 Use/算术/转换/比较读）。
/// 只用于放行“捕获后共享读同被捕获路径”（A13 FP）；保守：含任何调用/聚合/可变 Ref/写路径 → false。
fn closure_body_is_pure_read(body: &MirFn, fns: &[MirFn], types: &TypeTable, depth: usize) -> bool {
    // B10-R15：嵌套只读闭包时，f 体把 cap 复制进内层 g 的 env 会被浅 moves 误记为“移出整根”；用 deep moves
    //（喂内层 env 的复制不计，内层真正移出才计）判定。
    // B10-R15：嵌套只读闭包时，f 体把 cap 复制进内层 g 的 env 会被浅 moves 误记为“移出整根”；用 deep moves
    //（喂内层 env 的复制不计，内层真正移出才计）判定。
    if !closure_capture_moves_deep(body, fns, types, 0).is_empty() {
        return false;
    }
    // B10-R11（A17）：纯只读体扩展——允许对捕获值取**共享引用**并把它/只读派生值传给函数
    // （`let f=|| rd_sa(&sa); ...`：被调函数只拿 `&SA`，不能改捕获值）；`ro` 记录只读派生的局部：
    // 由 env cap 载入/只读局部派生/共享引用/调用结果得到。仍拒：可变引用、聚合构造、投影赋值、移出。
    if depth > 6 {
        return false;
    }
    let env_param = body.params.first().map(|l| l.0);
    let mut ro: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let allow_call_arg = |op: &Operand, ro: &std::collections::HashSet<u32>| -> bool {
        match op {
            Operand::Constant(_) => true,
            Operand::Copy(p) | Operand::Move(p) => ro.contains(&p.local.0),
        }
    };
    for block in &body.blocks {
        for stmt in &block.stmts {
            match stmt {
                Statement::Assign { place, value } => {
                    if !place.projections.is_empty() {
                        return false;
                    }
                    let ti = place.local.0;
                    let ok = match value {
                        Rvalue::Use(src) => {
                            Some(src.local.0) == env_param || ro.contains(&src.local.0)
                        }
                        Rvalue::Unary { .. }
                        | Rvalue::Binary { .. }
                        | Rvalue::BinaryUnchecked { .. }
                        | Rvalue::OverflowFlag { .. }
                        | Rvalue::Cast { .. }
                        | Rvalue::EnumEq { .. } => true,
                        Rvalue::Const(_) => true,
                        Rvalue::Ref {
                            place: rp,
                            mutable: false,
                            ..
                        } => Some(rp.local.0) == env_param || ro.contains(&rp.local.0),
                        Rvalue::Call { args, .. } => args.iter().all(|op| allow_call_arg(op, &ro)),
                        // B10-R15（A17 嵌套）：允许内层闭包构造/只读 env 复制——内层体纯只读（递归）且字段为常量/只读派生；
                        // `f=|| { let g=|| rd_sa(&sa); g() }` 归类纯只读 → 外部标量读放行（A17 嵌套）；写/移出仍拒。
                        Rvalue::Aggregate { ty, fields } => {
                            if matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                                let fid = fields.iter().find_map(|op| match op {
                                    Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                                    _ => None,
                                });
                                let inner_ok =
                                    fid.and_then(|f| fns.get(f.0 as usize)).is_some_and(|ib| {
                                        closure_body_is_pure_read(ib, fns, types, depth + 1)
                                    });
                                inner_ok && fields.iter().all(|op| allow_call_arg(op, &ro))
                            } else {
                                fields.iter().all(|op| allow_call_arg(op, &ro))
                            }
                        }
                        _ => false,
                    };
                    if !ok {
                        return false;
                    }
                    ro.insert(ti);
                }
                Statement::StorageLive(_) | Statement::StorageDead(_) => {}
                // B10-R15：`Statement::Panic`（检查/断言失败中止）不读写捕获值 → 视为纯只读体的一部分。
                Statement::Panic => {}
                _ => return false,
            }
        }
    }
    true
}

/// B10-R4（A13）：语句是否为对根 `q` 的**只读标量场所读**（`let t = q.field...`；目标为简单局部、值仅 Use 读且
/// 场所类型是标量→不移动聚合/谓词；`let w = q.w` 移出聚合仍拒（R32 捕获后移出））。
fn stmt_is_readonly_root_use(f: &MirFn, types: &TypeTable, stmt: &Statement, q: u32) -> bool {
    let Statement::Assign { place, value } = stmt else {
        return false;
    };
    if !place.projections.is_empty() || place.local.0 == q {
        return false;
    }
    let Rvalue::Use(src) = value else {
        return false;
    };
    if src.local.0 != q {
        return false;
    }
    place_ty_of(f, src).is_some_and(|ty| {
        matches!(
            types.data(ty),
            l_types::TyData::Int { .. }
                | l_types::TyData::Float { .. }
                | l_types::TyData::Bool
                | l_types::TyData::Char
        )
    })
}

fn closure_capture_paths(body: &MirFn) -> Vec<(usize, Vec<String>)> {
    let env_param = body.params.first().map(|l| l.0);
    let cap_field = |pr: &Projection| -> Option<usize> {
        if let Projection::Field { name, .. } = pr {
            name.strip_prefix("cap")
                .and_then(|s| s.parse::<usize>().ok())
        } else {
            None
        }
    };
    // cap 临时 → cap 下标（载入与复制传递）
    let mut cap_local: HashMap<u32, usize> = HashMap::new();
    for block in &body.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                place,
                value: Rvalue::Use(src),
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty() {
                continue;
            }
            let ti = place.local.0;
            if Some(src.local.0) == env_param {
                if let Some(k) = src.projections.last().and_then(cap_field) {
                    if src.projections[..src.projections.len() - 1]
                        .iter()
                        .all(|pr| matches!(pr, Projection::Deref { .. }))
                    {
                        cap_local.insert(ti, k);
                    }
                }
            } else if let Some(&k) = cap_local.get(&src.local.0) {
                if src.projections.is_empty() {
                    cap_local.insert(ti, k);
                }
            }
        }
    }
    let mut out: Vec<(usize, Vec<String>)> = Vec::new();
    let add_place = |p: &Place, out: &mut Vec<(usize, Vec<String>)>| {
        if let Some(&k) = cap_local.get(&p.local.0) {
            let mut path: Vec<String> = Vec::new();
            for pr in &p.projections {
                match pr {
                    Projection::Field { name, .. } => path.push(name.clone()),
                    // B10-R22（A55）：FnMut env 捕获 `&mut SA`，体内经 `_1.*` 解引用访问 → 跳过 Deref 继续取字段前缀
                    Projection::Deref { .. } => {}
                    _ => break,
                }
            }
            out.push((k, path));
        } else if Some(p.local.0) == env_param {
            // 直接 `_0.*.capK.field...`
            let mut it = p.projections.iter();
            if matches!(it.next(), Some(Projection::Deref { .. })) {
                if let Some(k) = it.next().and_then(cap_field) {
                    let mut path: Vec<String> = Vec::new();
                    for pr in it {
                        match pr {
                            Projection::Field { name, .. } => path.push(name.clone()),
                            Projection::Deref { .. } => {}
                            _ => break,
                        }
                    }
                    out.push((k, path));
                }
            }
        }
    };
    let add_op = |op: &Operand, out: &mut Vec<(usize, Vec<String>)>| {
        if let Operand::Copy(p) | Operand::Move(p) = op {
            add_place(p, out);
        }
    };
    for block in &body.blocks {
        for stmt in &block.stmts {
            match stmt {
                Statement::Assign { place, value } => {
                    // cap 载入/传递（place 无投影）不是「读取/写路径」；B10-R22（A55）：FnMut 对 cap 子字段的**写**
                    // （`_1.arr[0]... = 9`）记入写路径（字段前缀、Index/Deref 处截断）→ 捕获窗口可按闭包实际写路径
                    // 判定（写 `sa.arr…` 时不相交 `sa.w` 的移出/读/写允，对齐 Rust 2021 不相交捕获；同路径/根仍拒）。
                    if cap_local.contains_key(&place.local.0) {
                        if !place.projections.is_empty() {
                            let k = cap_local[&place.local.0];
                            let mut path: Vec<String> = Vec::new();
                            for pr in &place.projections {
                                match pr {
                                    Projection::Field { name, .. } => path.push(name.clone()),
                                    Projection::Deref { .. } => {}
                                    _ => break,
                                }
                            }
                            out.push((k, path));
                        }
                        continue;
                    }
                    match value {
                        Rvalue::Use(p) => add_place(p, &mut out),
                        Rvalue::Ref { place, .. }
                        | Rvalue::EnumPayload { place, .. }
                        | Rvalue::EnumPayloadRef { place, .. }
                        | Rvalue::EnumTag { place, .. } => add_place(place, &mut out),
                        Rvalue::Aggregate { fields, .. } => {
                            for op in fields {
                                add_op(op, &mut out);
                            }
                        }
                        Rvalue::Call { args, .. } => {
                            for op in args {
                                add_op(op, &mut out);
                            }
                        }
                        Rvalue::Binary { lhs, rhs, .. } => {
                            add_op(lhs, &mut out);
                            add_op(rhs, &mut out);
                        }
                        Rvalue::EnumEq { a, b, .. } => {
                            add_op(a, &mut out);
                            add_op(b, &mut out);
                        }
                        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
                            add_op(operand, &mut out);
                        }
                        Rvalue::Format { parts, .. }
                        | Rvalue::Print { parts, .. }
                        | Rvalue::Kprint { parts, .. } => {
                            for part in parts {
                                match part {
                                    FormatPart::Int { value, .. }
                                    | FormatPart::Float { value, .. } => {
                                        add_op(value, &mut out);
                                    }
                                    FormatPart::Bool { value: op, .. }
                                    | FormatPart::Str { value: op, .. }
                                    | FormatPart::String { value: op, .. }
                                    | FormatPart::Char { value: op, .. } => {
                                        add_op(op, &mut out);
                                    }
                                    FormatPart::Lit { .. } => {}
                                }
                            }
                        }
                        Rvalue::FormatInto { buf, parts, .. } => {
                            add_op(buf, &mut out);
                            for part in parts {
                                match part {
                                    FormatPart::Int { value, .. }
                                    | FormatPart::Float { value, .. } => {
                                        add_op(value, &mut out);
                                    }
                                    FormatPart::Bool { value: op, .. }
                                    | FormatPart::Str { value: op, .. }
                                    | FormatPart::String { value: op, .. }
                                    | FormatPart::Char { value: op, .. } => {
                                        add_op(op, &mut out);
                                    }
                                    FormatPart::Lit { .. } => {}
                                }
                            }
                        }
                        Rvalue::VecPush { value: v, .. }
                        | Rvalue::VecSet { value: v, .. }
                        | Rvalue::VecInsert { value: v, .. }
                        | Rvalue::HashMapInsert { value: v, .. } => add_op(v, &mut out),
                        Rvalue::HashMapGetOrInsert { default, .. } => add_op(default, &mut out),
                        _ => {}
                    }
                }
                Statement::Drop { place } => add_place(place, &mut out),
                _ => {}
            }
        }
        match &block.terminator {
            Terminator::SwitchInt {
                discriminant: Operand::Copy(p) | Operand::Move(p),
                ..
            } => add_place(p, &mut out),
            Terminator::Return {
                value: Some(Operand::Copy(p) | Operand::Move(p)),
            } => add_place(p, &mut out),
            _ => {}
        }
    }
    out
}

/// B10-R8（A14）：**深捕获路径**——嵌套闭包 `f=|| { let g=|| sa.arr[0]...; g() }` 时，外层闭包 env 复制的是
/// 整根 `sa`，但 f 实际只经内层 g 访问 `sa.arr[0]`；`closure_capture_paths` 只看到 f 体把 cap 复制进 g 的 env
/// （路径=[]），导致捕获后移动不相交字段/读兄弟字段被误拒（A14 保守 FP）。
/// 本函数递归：识别体内的内层闭包 env 构造，把内层闭包的捕获路径（相对其 env 字段）经外层 cap 前缀拼接后计入；
/// 并跳过只用于喂内层 env 的 cap 复制语句（避免粗化整根）。仍保守：路径在 Index/Deref 处截断（前缀判定）。
fn closure_capture_paths_deep(
    body: &MirFn,
    fns: &[MirFn],
    types: &TypeTable,
    depth: usize,
) -> Vec<(usize, Vec<String>)> {
    if depth > 6 {
        return closure_capture_paths(body);
    }
    let env_param = body.params.first().map(|l| l.0);
    let cap_field = |pr: &Projection| -> Option<usize> {
        if let Projection::Field { name, .. } = pr {
            name.strip_prefix("cap")
                .and_then(|s| s.parse::<usize>().ok())
        } else {
            None
        }
    };
    let mut cap_local: HashMap<u32, usize> = HashMap::new();
    for block in &body.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                place,
                value: Rvalue::Use(src),
            } = stmt
            else {
                continue;
            };
            if !place.projections.is_empty() {
                continue;
            }
            let ti = place.local.0;
            if Some(src.local.0) == env_param {
                if let Some(k) = src.projections.last().and_then(cap_field) {
                    if src.projections[..src.projections.len() - 1]
                        .iter()
                        .all(|pr| matches!(pr, Projection::Deref { .. }))
                    {
                        cap_local.insert(ti, k);
                    }
                }
            } else if let Some(&k) = cap_local.get(&src.local.0) {
                if src.projections.is_empty() {
                    cap_local.insert(ti, k);
                }
            }
        }
    }
    let resolve = |p: &Place| -> Option<(usize, Vec<String>)> {
        if let Some(&k) = cap_local.get(&p.local.0) {
            let mut path: Vec<String> = Vec::new();
            for pr in &p.projections {
                match pr {
                    Projection::Field { name, .. } => path.push(name.clone()),
                    // B10-R22（A55）：FnMut env 捕获 `&mut SA`，体内经 `_1.*` 解引用写/读 → 跳过 Deref 取字段前缀
                    Projection::Deref { .. } => {}
                    _ => break,
                }
            }
            Some((k, path))
        } else if Some(p.local.0) == env_param {
            let mut it = p.projections.iter();
            if matches!(it.next(), Some(Projection::Deref { .. })) {
                if let Some(k) = it.next().and_then(cap_field) {
                    let mut path: Vec<String> = Vec::new();
                    for pr in it {
                        match pr {
                            Projection::Field { name, .. } => path.push(name.clone()),
                            Projection::Deref { .. } => {}
                            _ => break,
                        }
                    }
                    return Some((k, path));
                }
            }
            None
        } else {
            None
        }
    };
    let mut out: Vec<(usize, Vec<String>)> = Vec::new();
    let add_place = |p: &Place, out: &mut Vec<(usize, Vec<String>)>| {
        if let Some((k, path)) = resolve(p) {
            out.push((k, path));
        }
    };
    let add_op = |op: &Operand, out: &mut Vec<(usize, Vec<String>)>| {
        if let Operand::Copy(p) | Operand::Move(p) = op {
            add_place(p, out);
        }
    };
    // 体内内层闭包：env 构造语句 → 递归取内层路径；这些语句只喂内层 env，不计入浅层捕获。
    let mut skip_env: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut extra: Vec<(usize, Vec<String>)> = Vec::new();
    for block in &body.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                value: Rvalue::Aggregate { ty, fields },
                ..
            } = stmt
            else {
                continue;
            };
            if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                continue;
            }
            let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) else {
                continue;
            };
            let Some(env_place) = fields.iter().rev().find_map(operand_place) else {
                continue;
            };
            let env_local = env_place.local.0;
            let mut env_fields: Option<&Vec<Operand>> = None;
            for b2 in &body.blocks {
                for s2 in &b2.stmts {
                    if let Statement::Assign {
                        place,
                        value: Rvalue::Aggregate { fields: ef, .. },
                    } = s2
                    {
                        if place.local.0 == env_local && place.projections.is_empty() {
                            env_fields = Some(ef);
                        }
                    }
                }
            }
            let Some(ef) = env_fields else {
                continue;
            };
            let Some(inner_body) = fns.get(fid.0 as usize) else {
                continue;
            };
            let inner_paths = closure_capture_paths_deep(inner_body, fns, types, depth + 1);
            skip_env.insert(env_local);
            for (j, op) in ef.iter().enumerate() {
                let Some(src) = operand_place(op) else {
                    continue;
                };
                let Some((k, prefix)) = resolve(src) else {
                    continue;
                };
                let mut any = false;
                for (ci, suffix) in &inner_paths {
                    if *ci == j {
                        let mut p = prefix.clone();
                        p.extend(suffix.clone());
                        extra.push((k, p));
                        any = true;
                    }
                }
                if !any {
                    // 内层未见对该 env 字段的读取（未用）→ 保守不对应外层路径（避免粗化整根：只当未捕获）。
                    extra.push((k, prefix));
                }
            }
        }
    }
    for block in &body.blocks {
        for stmt in &block.stmts {
            match stmt {
                Statement::Assign { place, value } => {
                    // cap 载入/传递（无投影）由 extra 精确记账；B10-R22（A55）：FnMut 对 cap 子字段的**写**
                    // （`_1.*.arr[...]... = 9`）记入写路径（字段前缀、Index 处截断）→ 捕获窗口按实际写路径判定。
                    if cap_local.contains_key(&place.local.0) {
                        if !place.projections.is_empty() {
                            if let Some((k, path)) = resolve(place) {
                                out.push((k, path));
                            }
                        }
                        continue;
                    }
                    if place.projections.is_empty() && skip_env.contains(&place.local.0) {
                        continue;
                    }
                    // B10-R8：**写入**捕获路径也计入捕获路径（FnMut 闭包写 `sa.w...` → 外部移出/使用 `sa.w` 必须拒；
                    // 只读闭包无此类写，A13/A14 放行不受影响）。
                    if !place.projections.is_empty() {
                        if let Some((k, path)) = resolve(place) {
                            out.push((k, path));
                        }
                    }
                    match value {
                        Rvalue::Use(p) => add_place(p, &mut out),
                        Rvalue::Ref { place, .. }
                        | Rvalue::EnumPayload { place, .. }
                        | Rvalue::EnumPayloadRef { place, .. }
                        | Rvalue::EnumTag { place, .. } => add_place(place, &mut out),
                        Rvalue::Aggregate { fields, .. } => {
                            for op in fields {
                                add_op(op, &mut out);
                            }
                        }
                        Rvalue::Call { args, .. } => {
                            for op in args {
                                add_op(op, &mut out);
                            }
                        }
                        Rvalue::Binary { lhs, rhs, .. } => {
                            add_op(lhs, &mut out);
                            add_op(rhs, &mut out);
                        }
                        Rvalue::EnumEq { a, b, .. } => {
                            add_op(a, &mut out);
                            add_op(b, &mut out);
                        }
                        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
                            add_op(operand, &mut out);
                        }
                        Rvalue::Format { parts, .. }
                        | Rvalue::Print { parts, .. }
                        | Rvalue::Kprint { parts, .. } => {
                            for part in parts {
                                match part {
                                    FormatPart::Int { value, .. }
                                    | FormatPart::Float { value, .. } => {
                                        add_op(value, &mut out);
                                    }
                                    FormatPart::Bool { value: op, .. }
                                    | FormatPart::Str { value: op, .. }
                                    | FormatPart::String { value: op, .. }
                                    | FormatPart::Char { value: op, .. } => {
                                        add_op(op, &mut out);
                                    }
                                    FormatPart::Lit { .. } => {}
                                }
                            }
                        }
                        Rvalue::FormatInto { buf, parts, .. } => {
                            add_op(buf, &mut out);
                            for part in parts {
                                match part {
                                    FormatPart::Int { value, .. }
                                    | FormatPart::Float { value, .. } => {
                                        add_op(value, &mut out);
                                    }
                                    FormatPart::Bool { value: op, .. }
                                    | FormatPart::Str { value: op, .. }
                                    | FormatPart::String { value: op, .. }
                                    | FormatPart::Char { value: op, .. } => {
                                        add_op(op, &mut out);
                                    }
                                    FormatPart::Lit { .. } => {}
                                }
                            }
                        }
                        Rvalue::VecPush { value: v, .. }
                        | Rvalue::VecSet { value: v, .. }
                        | Rvalue::VecInsert { value: v, .. }
                        | Rvalue::HashMapInsert { value: v, .. } => add_op(v, &mut out),
                        Rvalue::HashMapGetOrInsert { default, .. } => add_op(default, &mut out),
                        _ => {}
                    }
                }
                Statement::Drop { place } => add_place(place, &mut out),
                _ => {}
            }
        }
        match &block.terminator {
            Terminator::SwitchInt {
                discriminant: Operand::Copy(p) | Operand::Move(p),
                ..
            } => add_place(p, &mut out),
            Terminator::Return {
                value: Some(Operand::Copy(p) | Operand::Move(p)),
            } => add_place(p, &mut out),
            _ => {}
        }
    }
    out.extend(extra);
    out.sort();
    out.dedup();
    out
}

fn agg_collect_place_paths(rv: &Rvalue, out: &mut Vec<(u32, Vec<String>)>) {
    match rv {
        Rvalue::Ref { place, .. }
        | Rvalue::EnumPayload { place, .. }
        | Rvalue::EnumPayloadRef { place, .. }
        | Rvalue::EnumTag { place, .. } => {
            if let Some(k) = agg_place_key(place) {
                out.push(k);
            }
        }
        Rvalue::Use(place) => {
            if let Some(k) = agg_place_key(place) {
                out.push(k);
            }
        }
        Rvalue::Aggregate { fields, .. } => {
            for op in fields {
                agg_push_op(op, out);
            }
        }
        Rvalue::Call { args, .. } => {
            for op in args {
                agg_push_op(op, out);
            }
        }
        Rvalue::Binary { lhs, rhs, .. } => {
            agg_push_op(lhs, out);
            agg_push_op(rhs, out);
        }
        Rvalue::EnumEq { a, b, .. } => {
            agg_push_op(a, out);
            agg_push_op(b, out);
        }
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
            agg_push_op(operand, out);
        }
        // B9-R27：`@` 插值/print/format 的格式实参也是字段读取（`print("@{sa.w.inner.r.a}")`）；
        // 字段移出后经格式读取同样拒（rustc E0382）。
        Rvalue::Format { parts, .. }
        | Rvalue::Print { parts, .. }
        | Rvalue::Kprint { parts, .. } => {
            for part in parts {
                match part {
                    FormatPart::Int { value, .. } | FormatPart::Float { value, .. } => {
                        agg_push_op(value, out);
                    }
                    FormatPart::Bool { value: op, .. }
                    | FormatPart::Str { value: op, .. }
                    | FormatPart::String { value: op, .. }
                    | FormatPart::Char { value: op, .. } => agg_push_op(op, out),
                    FormatPart::Lit { .. } => {}
                }
            }
        }
        Rvalue::FormatInto { buf, parts, .. } => {
            agg_push_op(buf, out);
            for part in parts {
                match part {
                    FormatPart::Int { value, .. } | FormatPart::Float { value, .. } => {
                        agg_push_op(value, out);
                    }
                    FormatPart::Bool { value: op, .. }
                    | FormatPart::Str { value: op, .. }
                    | FormatPart::String { value: op, .. }
                    | FormatPart::Char { value: op, .. } => agg_push_op(op, out),
                    FormatPart::Lit { .. } => {}
                }
            }
        }
        _ => {}
    }
}

fn agg_block_succs(t: &Terminator) -> Vec<usize> {
    match t {
        Terminator::Goto { target } => vec![target.0 as usize],
        Terminator::SwitchInt {
            targets, otherwise, ..
        } => {
            let mut v: Vec<usize> = targets.iter().map(|(_, b)| b.0 as usize).collect();
            v.push(otherwise.0 as usize);
            v
        }
        _ => Vec::new(),
    }
}

fn check_aggregate_move_uses(
    f: &MirFn,
    fns: &[MirFn],
    types: &TypeTable,
    diags: &mut Vec<Diagnostic>,
) {
    let is_agg_mut = |ty: l_types::TyId| ty_agg_contains_mut_ref(types, ty, 0);
    // 值聚合（结构/元组/数组/枚举，不含裸 `&mut` 引用与闭包）：调用实参按值传递会移动源；
    // 裸 `&mut` 引用实参在 Rust 中是隐式重借用（不移动），故不记 moved。
    let is_agg_val = |ty: l_types::TyId| {
        matches!(
            types.data(ty),
            l_types::TyData::Struct(_)
                | l_types::TyData::Tuple(_)
                | l_types::TyData::Array { .. }
                | l_types::TyData::Enum(_)
        ) && ty_agg_contains_mut_ref(types, ty, 0)
    };
    let local_ty = |id: u32| f.locals.get(id as usize).map(|l| l.ty);
    let user_local = |id: u32| {
        f.locals.get(id as usize).is_some_and(|l| {
            !l.name.starts_with("tmp") && !l.name.starts_with("__env") && !l.name.starts_with("_")
        })
    };
    let env_target = |place: &Place| is_closure_env_temp(f, types, place.local.0);
    let report = |id: u32, verb: &str, diags: &mut Vec<Diagnostic>| {
        let name = local_name(f, id);
        diags.push(
            Diagnostic::error(
                codes::BORROW_CONFLICT,
                f.span,
                format!(
                    "不能{verb}已移动的聚合（`{name}`）：含 `&mut` 引用；移动/复制后源不可再用（否则与副本形成两个独占别名）"
                ),
            )
            .with_help("移走后只使用新持有者；若要继续用源，改为只借用字段（`&mut *…`）或重组聚合"),
        );
    };
    // 计算语句的 (移动源, 使用根)；与目标是否投影无关，不含诊断/元素来源拒绝。
    let collect_moves = |place: &Place, value: &Rvalue| -> (Vec<u32>, Vec<u32>) {
        let tgt_env = env_target(place);
        let mut moved_srcs: Vec<u32> = Vec::new();
        let mut src_roots: Vec<u32> = Vec::new();
        match value {
            Rvalue::Use(src) => {
                src_roots.push(src.local.0);
                if src.projections.is_empty()
                    && !tgt_env
                    && user_local(src.local.0)
                    && local_ty(src.local.0).is_some_and(is_agg_mut)
                {
                    moved_srcs.push(src.local.0);
                }
            }
            Rvalue::Aggregate { fields, .. } => {
                if !tgt_env {
                    for op in fields {
                        if let Operand::Copy(p) | Operand::Move(p) = op {
                            if p.projections.is_empty()
                                && user_local(p.local.0)
                                && local_ty(p.local.0).is_some_and(is_agg_mut)
                            {
                                moved_srcs.push(p.local.0);
                            }
                        }
                    }
                }
                src_roots.extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
            }
            Rvalue::Call { args, .. } => {
                // B9-R23（P35b A）：调用实参按值传递值聚合（含 `&mut`）→ 移动源；裸 `&mut` 引用
                // 实参是隐式重借用，不移动（既有 `g(q); g(q)` 保持）。
                if !tgt_env {
                    for op in args {
                        if let Operand::Copy(p) | Operand::Move(p) = op {
                            if p.projections.is_empty()
                                && user_local(p.local.0)
                                && local_ty(p.local.0).is_some_and(is_agg_val)
                            {
                                moved_srcs.push(p.local.0);
                            }
                        }
                    }
                }
                src_roots.extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
            }
            // B9-R25（P35d）：容器 API 按值接收元素聚合（含 `&mut`）→ 移动源：`vec_push(vv,w2)`、
            // `vec_set(vv,i,w2)`、`vec_insert`、`hashmap_insert`、`hashmap_get_or_insert` 默认值。
            // 只记值聚合（裸 `&mut` 引用入 Vec 已由既有规则拒）；Vec/Box 等容器本身不在此（移动语义另管）。
            Rvalue::VecPush { value: v, .. }
            | Rvalue::VecSet { value: v, .. }
            | Rvalue::VecInsert { value: v, .. }
            | Rvalue::HashMapInsert { value: v, .. } => {
                if !tgt_env {
                    if let Operand::Copy(p) | Operand::Move(p) = v {
                        if p.projections.is_empty()
                            && user_local(p.local.0)
                            && local_ty(p.local.0).is_some_and(is_agg_val)
                        {
                            moved_srcs.push(p.local.0);
                        }
                    }
                }
                src_roots.extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
            }
            Rvalue::HashMapGetOrInsert { default, .. } => {
                if !tgt_env {
                    if let Operand::Copy(p) | Operand::Move(p) = default {
                        if p.projections.is_empty()
                            && user_local(p.local.0)
                            && local_ty(p.local.0).is_some_and(is_agg_val)
                        {
                            moved_srcs.push(p.local.0);
                        }
                    }
                }
                src_roots.extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
            }
            _ => {
                src_roots.extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
            }
        }
        (moved_srcs, src_roots)
    };
    // 块转移（无诊断）：裸局部重初始化 → 清除；移动源 → 插入。
    let reinit = |place: &Place| {
        place.projections.is_empty()
            && !env_target(place)
            && user_local(place.local.0)
            && local_ty(place.local.0).is_some_and(is_agg_mut)
    };
    let transfer = |mut state: BTreeSet<u32>, block: &l_mir::BasicBlock| -> BTreeSet<u32> {
        for stmt in &block.stmts {
            if let Statement::Assign { place, value } = stmt {
                let tgt = place.local.0;
                let (moved_srcs, _) = collect_moves(place, value);
                if reinit(place) {
                    state.remove(&tgt);
                }
                for s in moved_srcs {
                    if s != tgt {
                        state.insert(s);
                    }
                }
            }
        }
        state
    };
    // CFG 数据流：may-moved = 前驱 out 的并集；不动点迭代（单调有限）。
    let n = f.blocks.len();
    let mut in_sets: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    let mut out_sets: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
    let mut work: VecDeque<usize> = (0..n).collect();
    let mut guard = 0usize;
    while let Some(bi) = work.pop_front() {
        guard += 1;
        if guard > n * 64 + 512 {
            break;
        }
        let out = transfer(in_sets[bi].clone(), &f.blocks[bi]);
        if out != out_sets[bi] {
            out_sets[bi] = out.clone();
            for succ in agg_block_succs(&f.blocks[bi].terminator) {
                if succ >= n {
                    continue;
                }
                let before = in_sets[succ].len();
                in_sets[succ].extend(out.iter().copied());
                if in_sets[succ].len() != before {
                    work.push_back(succ);
                }
            }
        }
    }
    // 诊断遍历：每块从不动点 in 集出发（不跨块携带线性 moved）。
    for (bi, block) in f.blocks.iter().enumerate() {
        let mut moved: BTreeSet<u32> = in_sets[bi].clone();
        for stmt in &block.stmts {
            match stmt {
                Statement::Assign { place, value } => {
                    let tgt = place.local.0;
                    let tgt_bare = place.projections.is_empty();
                    let tgt_env = env_target(place);
                    // 本语句按值移出的具名局部（裸局部聚合、含 &mut；env 捕获/内部临时除外）
                    let mut moved_srcs: Vec<u32> = Vec::new();
                    let mut src_roots: Vec<u32> = Vec::new();
                    match value {
                        Rvalue::Use(src) => {
                            src_roots.push(src.local.0);
                            // B9-R23：元素来源（含 Index 投影）按值移出含 `&mut` 聚合到**投影目标**（字段/元素）
                            // → 拒（rustc E0508/E0507）；仅当**来源地点类型**是值聚合才拒（`v[i]` 标量不误伤；
                            // sort_heap 等真实负载）。具名局部目标由 R21 拦、return 在终结符处拦。
                            let elem_src = src
                                .projections
                                .iter()
                                .any(|pr| matches!(pr, Projection::Index { .. }));
                            if elem_src
                                && !tgt_env
                                && user_local(src.local.0)
                                && place_ty_of(f, src).is_some_and(is_agg_val)
                            {
                                let src_txt = render_place(src, f);
                                diags.push(
                                    Diagnostic::error(
                                        codes::BORROW_CONFLICT,
                                        f.span,
                                        format!(
                                            "不能从元素按值移出含 `&mut` 的聚合（`{src_txt}`）到字段/元素目标：数组/容器元素不可移出（rustc E0508/E0507）"
                                        ),
                                    )
                                    .with_help("改为显式重借用（`&mut *…`）或整体移动容器；元素不可按值移出"),
                                );
                            }
                            // B9-R25：经**解引用**按值移出含 `&mut` 聚合（`let h = *r`、`o.w = *r`）→ 拒
                            //（rustc E0507；`r: &mut W` 不可移出被引用值）；字段/元组来源与裸局部由路径/移动跟踪管。
                            let deref_src = src
                                .projections
                                .iter()
                                .any(|pr| matches!(pr, Projection::Deref { .. }));
                            if deref_src
                                && !tgt_env
                                && user_local(src.local.0)
                                && place_ty_of(f, src).is_some_and(is_agg_val)
                            {
                                let src_txt = render_place(src, f);
                                diags.push(
                                    Diagnostic::error(
                                        codes::BORROW_CONFLICT,
                                        f.span,
                                        format!(
                                            "不能经解引用按值移出含 `&mut` 的聚合（`{src_txt}`）：会得到两个独占别名（rustc E0507）"
                                        ),
                                    )
                                    .with_help("改为显式重借用（`&mut *…`）或整体移动；被引用值不可移出"),
                                );
                            }
                            if src.projections.is_empty()
                                && !tgt_env
                                && user_local(src.local.0)
                                && local_ty(src.local.0).is_some_and(is_agg_mut)
                            {
                                moved_srcs.push(src.local.0);
                            }
                        }
                        Rvalue::Aggregate { fields, .. } => {
                            if !tgt_env {
                                for op in fields {
                                    if let Operand::Copy(p) | Operand::Move(p) = op {
                                        if p.projections.is_empty()
                                            && user_local(p.local.0)
                                            && local_ty(p.local.0).is_some_and(is_agg_mut)
                                        {
                                            moved_srcs.push(p.local.0);
                                        }
                                    }
                                }
                            }
                            src_roots
                                .extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
                        }
                        Rvalue::Call { args, .. } => {
                            // B9-R23（P35b A）：调用实参按值传递值聚合（含 `&mut`）→ 移动源；裸 `&mut` 引用
                            // 实参是隐式重借用，不移动（既有 `g(q); g(q)` 保持）。
                            if !tgt_env {
                                for op in args {
                                    if let Operand::Copy(p) | Operand::Move(p) = op {
                                        if p.projections.is_empty()
                                            && user_local(p.local.0)
                                            && local_ty(p.local.0).is_some_and(is_agg_val)
                                        {
                                            moved_srcs.push(p.local.0);
                                        }
                                    }
                                }
                            }
                            src_roots
                                .extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
                        }
                        // B9-R25（P35d）：容器 API 按值接收元素聚合 → 移动源。
                        Rvalue::VecPush { value: v, .. }
                        | Rvalue::VecSet { value: v, .. }
                        | Rvalue::VecInsert { value: v, .. }
                        | Rvalue::HashMapInsert { value: v, .. } => {
                            if !tgt_env {
                                if let Operand::Copy(p) | Operand::Move(p) = v {
                                    if p.projections.is_empty()
                                        && user_local(p.local.0)
                                        && local_ty(p.local.0).is_some_and(is_agg_val)
                                    {
                                        moved_srcs.push(p.local.0);
                                    }
                                }
                            }
                            src_roots
                                .extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
                        }
                        Rvalue::HashMapGetOrInsert { default, .. } => {
                            if !tgt_env {
                                if let Operand::Copy(p) | Operand::Move(p) = default {
                                    if p.projections.is_empty()
                                        && user_local(p.local.0)
                                        && local_ty(p.local.0).is_some_and(is_agg_val)
                                    {
                                        moved_srcs.push(p.local.0);
                                    }
                                }
                            }
                            src_roots
                                .extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
                        }
                        _ => {
                            src_roots
                                .extend(l_mir::rvalue_used_locals(value).into_iter().map(|l| l.0));
                        }
                    }
                    // 目标为投影（`w2.field = ..`）时算作使用已移动源；裸局部目标是重初始化（先判后用）。
                    let mut uses: Vec<u32> = src_roots
                        .into_iter()
                        .filter(|u| !moved_srcs.contains(u))
                        .collect();
                    if !tgt_bare {
                        uses.push(tgt);
                    }
                    uses.sort_unstable();
                    uses.dedup();
                    for u in uses {
                        if moved.contains(&u) {
                            report(u, "使用", diags);
                            break;
                        }
                    }
                    // 裸局部重初始化 → 本路径上重新存活（CFG 合并时由并集决定是否 may-moved）
                    if reinit(place) {
                        moved.remove(&tgt);
                    }
                    for s in moved_srcs {
                        if s == tgt {
                            continue;
                        }
                        if moved.contains(&s) {
                            report(s, "再次移动", diags);
                        } else {
                            moved.insert(s);
                        }
                    }
                }
                Statement::Drop { place } => {
                    if moved.contains(&place.local.0) {
                        report(place.local.0, "使用", diags);
                    }
                }
                Statement::Asm { args, outputs, .. } => {
                    for (_, op) in args {
                        if let Operand::Copy(p) | Operand::Move(p) = op {
                            if moved.contains(&p.local.0) {
                                report(p.local.0, "使用", diags);
                            }
                        }
                    }
                    for (_, p) in outputs {
                        if moved.contains(&p.local.0) {
                            report(p.local.0, "使用", diags);
                        }
                    }
                }
                _ => {}
            }
        }
        match &block.terminator {
            Terminator::SwitchInt {
                discriminant: Operand::Copy(p) | Operand::Move(p),
                ..
            } if moved.contains(&p.local.0) => {
                report(p.local.0, "使用", diags);
            }
            Terminator::Return {
                value: Some(Operand::Copy(p) | Operand::Move(p)),
            } if p
                .projections
                .iter()
                .any(|pr| matches!(pr, Projection::Index { .. }))
                && user_local(p.local.0)
                && place_ty_of(f, p).is_some_and(is_agg_val) =>
            {
                let src_txt = render_place(p, f);
                diags.push(
                    Diagnostic::error(
                        codes::BORROW_CONFLICT,
                        f.span,
                        format!(
                            "不能从元素按值移出含 `&mut` 的聚合（`{src_txt}`）：数组/容器元素不可移出（rustc E0508/E0507）"
                        ),
                    )
                    .with_help("改为显式重借用（`&mut *…`）或整体移动容器；元素不可按值移出"),
                );
            }
            Terminator::Return {
                value: Some(Operand::Copy(p) | Operand::Move(p)),
            } if moved.contains(&p.local.0) => {
                report(p.local.0, "使用", diags);
            }
            _ => {}
        }
    }
    // B9-R24/R25（P35c C + P35d a/b/c）：**字段路径移动（CFG 路径敏感）**——`sa.arr[0] = sa.w`、
    // `let h = sa.w.inner` 等字段来源移动后，源字段/整根不可再用（Rust E0382）；目标/兄弟字段不误拒；
    // 分支互斥的字段移出/使用、两分支各移一次、字段自身重初始化后使用 → 允（P35d a/b/c 修复）。
    // 状态为 `(root, field_path)` 的 may-moved 集合；join 取前驱并集；重初始化清除被重写字段（含其后代）。
    let field_key_of = |p: &Place| -> Option<(u32, Vec<String>)> {
        if p.projections.is_empty()
            || !p
                .projections
                .iter()
                .all(|pr| matches!(pr, Projection::Field { .. }))
            || !user_local(p.local.0)
            || !place_ty_of(f, p).is_some_and(is_agg_val)
        {
            return None;
        }
        agg_place_key(p).filter(|(_, path)| !path.is_empty())
    };
    // B9-R26：一个 Rvalue 中按值移动的**字段/元组来源**（`take_val(sa.w.inner)`、`O2(sa.w)`、
    // `(t.0,..)`、`vec_push(vv, sa.w)` 等）→ 移动字段路径；字段/元组部分移动从实参/聚合字段/容器值进入。
    let field_moves_of_value = |value: &Rvalue| -> Vec<(u32, Vec<String>)> {
        let mut ms: Vec<(u32, Vec<String>)> = Vec::new();
        let mut take_op = |op: &Operand| {
            if let Operand::Copy(p) | Operand::Move(p) = op {
                if let Some(k) = field_key_of(p) {
                    ms.push(k);
                }
            }
        };
        match value {
            Rvalue::Use(p) => {
                if let Some(k) = field_key_of(p) {
                    ms.push(k);
                }
            }
            Rvalue::Call { args, .. } => {
                for op in args {
                    take_op(op);
                }
            }
            Rvalue::Aggregate { fields, .. } => {
                for op in fields {
                    take_op(op);
                }
            }
            Rvalue::VecPush { value: v, .. }
            | Rvalue::VecSet { value: v, .. }
            | Rvalue::VecInsert { value: v, .. }
            | Rvalue::HashMapInsert { value: v, .. } => take_op(v),
            Rvalue::HashMapGetOrInsert { default, .. } => take_op(default),
            _ => {}
        }
        ms
    };
    let field_clear = |state: &mut BTreeSet<(u32, Vec<String>)>, target: &(u32, Vec<String>)| {
        let (tr, tp) = target;
        if tp.is_empty() {
            return;
        }
        state.retain(|(mr, mp)| !(mr == tr && (tp == mp || mp.starts_with(tp.as_slice()))));
    };
    // B9-R35（D325 同族 FN）：闭包体把捕获字段**按值移入** env（`take_wn(sa.w.inner)`/`take_w2(sa.w)` 等）→
    // 外层源字段视为已移出（Rust E0382：闭包最后使用后也不可再用；否则 env 与源字段两份 `&mut` 副本）。
    let mut env_cap_moves: HashMap<u32, Vec<(u32, Vec<String>)>> = HashMap::new();
    for block in &f.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                value: Rvalue::Aggregate { ty, fields },
                ..
            } = stmt
            else {
                continue;
            };
            if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                continue;
            }
            let Some(env_place) = fields.iter().rev().find_map(operand_place) else {
                continue;
            };
            let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) else {
                continue;
            };
            let Some(body) = fns.get(fid.0 as usize) else {
                continue;
            };
            let mut env_fields: Option<&Vec<Operand>> = None;
            for b2 in &f.blocks {
                for s2 in &b2.stmts {
                    if let Statement::Assign {
                        place,
                        value: Rvalue::Aggregate { fields: ef, .. },
                    } = s2
                    {
                        if place.local.0 == env_place.local.0 && place.projections.is_empty() {
                            env_fields = Some(ef);
                        }
                    }
                }
            }
            let Some(ef) = env_fields else {
                continue;
            };
            let body_moves = closure_capture_moves_deep(body, fns, types, 0);
            let mut out: Vec<(u32, Vec<String>)> = Vec::new();
            for (i, op) in ef.iter().enumerate() {
                let Some(src) = operand_place(op) else {
                    continue;
                };
                for (ci, path) in &body_moves {
                    if *ci == i {
                        out.push((src.local.0, path.clone()));
                    }
                }
            }
            env_cap_moves.insert(env_place.local.0, out);
        }
    }

    let transfer_fields = |mut state: BTreeSet<(u32, Vec<String>)>,
                           block: &l_mir::BasicBlock|
     -> BTreeSet<(u32, Vec<String>)> {
        for stmt in &block.stmts {
            if let Statement::Assign { place, value } = stmt {
                let target = if env_target(place) {
                    None
                } else {
                    agg_place_key(place)
                };
                let env_agg = matches!(value, Rvalue::Aggregate { .. })
                    && is_closure_env_temp(f, types, place.local.0);
                let moves = if env_agg {
                    env_cap_moves
                        .get(&place.local.0)
                        .cloned()
                        .unwrap_or_default()
                } else if env_target(place) {
                    Vec::new()
                } else {
                    field_moves_of_value(value)
                };
                for m in &moves {
                    state.insert(m.clone());
                }
                if let Some(t) = &target {
                    field_clear(&mut state, t);
                }
            }
        }
        state
    };
    let mut fin: Vec<BTreeSet<(u32, Vec<String>)>> = vec![BTreeSet::new(); n];
    let mut fout: Vec<BTreeSet<(u32, Vec<String>)>> = vec![BTreeSet::new(); n];
    let mut fwork: VecDeque<usize> = (0..n).collect();
    let mut fguard = 0usize;
    while let Some(bi) = fwork.pop_front() {
        fguard += 1;
        if fguard > n * 64 + 512 {
            break;
        }
        let out = transfer_fields(fin[bi].clone(), &f.blocks[bi]);
        if out != fout[bi] {
            fout[bi] = out.clone();
            for succ in agg_block_succs(&f.blocks[bi].terminator) {
                if succ >= n {
                    continue;
                }
                let before = fin[succ].len();
                fin[succ].extend(out.iter().cloned());
                if fin[succ].len() != before {
                    fwork.push_back(succ);
                }
            }
        }
    }
    let fname = |root: u32, path: &[String]| {
        format!(
            "{}{}",
            local_name(f, root),
            path.iter().map(|s| format!(".{s}")).collect::<String>()
        )
    };
    // 命中已移动字段：使用路径为空（整根）或以已移动字段为前缀；目标写其**子字段**（非整字段重初始化）也算使用。
    let field_hit = |state: &BTreeSet<(u32, Vec<String>)>,
                     paths: &[(u32, Vec<String>)],
                     target: Option<&(u32, Vec<String>)>|
     -> Option<(u32, Vec<String>)> {
        for (mr, mp) in state {
            let use_hit = paths
                .iter()
                .any(|(ur, up)| ur == mr && (up.is_empty() || up.starts_with(mp.as_slice())));
            let target_hit = target
                .is_some_and(|(tr, tp)| tr == mr && tp.starts_with(mp.as_slice()) && tp != mp);
            if use_hit || target_hit {
                return Some((*mr, mp.clone()));
            }
        }
        None
    };
    let same_region = |a: &(u32, Vec<String>), b: &(u32, Vec<String>)| {
        a.0 == b.0
            && (a.1 == b.1 || a.1.starts_with(b.1.as_slice()) || b.1.starts_with(a.1.as_slice()))
    };
    // B9-R29（P35g FP）：`vec_get(vv, i)` 的**值聚合结果**只被**共享读取标量字段**时允许
    // （`vec_get(vv,0).inner.r.a`、`print("@{vec_get(vv,0).inner.r.a}")`；rustc 允：`vv[0].inner.r.a` 读）；
    // 绑定/整体移动/按值传参/可变借用（`&mut vec_get(..).inner.r`）/索引读/无使用仍拒（E0507 族）。
    // MIR 读嵌套字段会先把中间值聚合字段复制进内部临时（`_u = copy _t.inner`）；`safe` 追踪这些只读链
    //（内部临时 ← safe 字段链且叶为值聚合），只有 safe 根上的**标量读/共享标量借用**算读。
    let vec_get_reads_only = |root: u32| -> bool {
        // B9-R30：标量读允许 Index（`vec_get(vv,0).arr[0].inner.r.a`、`ix[1]`）；只读链仍禁止写/可变借用。
        let scalar_read = |p: &Place| -> bool {
            !p.projections.is_empty()
                && place_ty_of(f, p).is_some_and(|ty| {
                    !is_agg_val(ty)
                        && !matches!(types.data(ty), l_types::TyData::Ref { mutable: true, .. })
                })
        };
        // 只读链叶：值聚合（Wn/W2）或 `&mut` 引用字段（`_u.r`）可复制进内部临时继续只读；
        // 之后对 safe 根的可变借用/写/传参/整体移动一律判坏（见下）。
        let chain_leaf = |p: &Place| -> bool {
            place_ty_of(f, p).is_some_and(|ty| {
                is_agg_val(ty)
                    || matches!(types.data(ty), l_types::TyData::Ref { mutable: true, .. })
            })
        };
        // 只读链：safe 根字段（值聚合/`&mut` 字段）复制进内部临时 → 该临时也 safe。
        let mut safe: BTreeSet<u32> = BTreeSet::new();
        safe.insert(root);
        let mut changed = true;
        let mut guard = 0usize;
        while changed {
            changed = false;
            guard += 1;
            if guard > 64 {
                break;
            }
            for block in &f.blocks {
                for stmt in &block.stmts {
                    if let Statement::Assign { place, value } = stmt {
                        if user_local(place.local.0) || safe.contains(&place.local.0) {
                            continue;
                        }
                        if let Rvalue::Use(p) = value {
                            if safe.contains(&p.local.0)
                                && !p.projections.is_empty()
                                && p.projections.iter().all(|pr| {
                                    matches!(
                                        pr,
                                        Projection::Field { .. } | Projection::Index { .. }
                                    )
                                })
                                && chain_leaf(p)
                            {
                                safe.insert(place.local.0);
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
        let in_safe = |p: &Place| safe.contains(&p.local.0);
        let field_copy_def = |tgt: &Place, value: &Rvalue| -> bool {
            if user_local(tgt.local.0) || !safe.contains(&tgt.local.0) {
                return false;
            }
            if let Rvalue::Use(p) = value {
                safe.contains(&p.local.0)
                    && !p.projections.is_empty()
                    && p.projections
                        .iter()
                        .all(|pr| matches!(pr, Projection::Field { .. } | Projection::Index { .. }))
                    && chain_leaf(p)
            } else {
                false
            }
        };
        let mut reads = 0usize;
        let mut bad = false;
        let mut _why = String::new();
        let op_hits = |op: &Operand| -> bool {
            if let Operand::Copy(p) | Operand::Move(p) = op {
                in_safe(p)
            } else {
                false
            }
        };
        for block in &f.blocks {
            for stmt in &block.stmts {
                match stmt {
                    Statement::Assign { place, value } => {
                        if in_safe(place) {
                            // 定义语句：`_t = vec_get(...)`（根）或 `_u = copy _t.field`（安全只读链）→ 跳过。
                            if matches!(value, Rvalue::VecGet { .. })
                                || field_copy_def(place, value)
                            {
                                continue;
                            }
                            bad = true;
                            _why.push_str(&format!("T[{}];", render_place(place, f)));
                            continue;
                        }
                        match value {
                            Rvalue::Use(p) => {
                                if in_safe(p) {
                                    if scalar_read(p) {
                                        reads += 1;
                                    } else {
                                        bad = true;
                                        _why.push_str(&format!("U[{}];", render_place(p, f)));
                                    }
                                }
                            }
                            Rvalue::Ref {
                                place: rp, mutable, ..
                            } => {
                                if in_safe(rp) {
                                    if *mutable || !scalar_read(rp) {
                                        bad = true;
                                        _why.push_str(&format!(
                                            "R{}({})[{}];",
                                            mutable,
                                            "*",
                                            render_place(rp, f)
                                        ));
                                    } else {
                                        reads += 1;
                                    }
                                }
                            }
                            Rvalue::Binary { lhs, rhs, .. } => {
                                if op_hits(lhs) || op_hits(rhs) {
                                    bad = true;
                                }
                            }
                            Rvalue::EnumEq { a, b, .. } => {
                                if op_hits(a) || op_hits(b) {
                                    bad = true;
                                }
                            }
                            Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => {
                                if op_hits(operand) {
                                    bad = true;
                                }
                            }
                            Rvalue::Call { args, .. } => {
                                if args.iter().any(op_hits) {
                                    bad = true;
                                }
                            }
                            Rvalue::Aggregate { fields, .. } => {
                                if fields.iter().any(op_hits) {
                                    bad = true;
                                }
                            }
                            Rvalue::VecPush { value: v, .. }
                            | Rvalue::VecSet { value: v, .. }
                            | Rvalue::VecInsert { value: v, .. }
                            | Rvalue::HashMapInsert { value: v, .. } => {
                                if op_hits(v) {
                                    bad = true;
                                }
                            }
                            Rvalue::HashMapGetOrInsert { default, .. } => {
                                if op_hits(default) {
                                    bad = true;
                                }
                            }
                            Rvalue::Format { parts, .. }
                            | Rvalue::Print { parts, .. }
                            | Rvalue::Kprint { parts, .. } => {
                                for part in parts {
                                    let hit = match part {
                                        FormatPart::Int { value, .. }
                                        | FormatPart::Float { value, .. } => {
                                            if op_hits(value) {
                                                Some(true)
                                            } else {
                                                None
                                            }
                                        }
                                        FormatPart::Bool { value: op, .. }
                                        | FormatPart::Str { value: op, .. }
                                        | FormatPart::String { value: op, .. }
                                        | FormatPart::Char { value: op, .. } => {
                                            if op_hits(op) {
                                                Some(true)
                                            } else {
                                                None
                                            }
                                        }
                                        FormatPart::Lit { .. } => None,
                                    };
                                    if hit == Some(true) {
                                        bad = true;
                                    }
                                }
                            }
                            Rvalue::FormatInto { buf, parts, .. } => {
                                if op_hits(buf) {
                                    bad = true;
                                }
                                for part in parts {
                                    let hit = match part {
                                        FormatPart::Int { value, .. }
                                        | FormatPart::Float { value, .. } => {
                                            if op_hits(value) {
                                                Some(true)
                                            } else {
                                                None
                                            }
                                        }
                                        FormatPart::Bool { value: op, .. }
                                        | FormatPart::Str { value: op, .. }
                                        | FormatPart::String { value: op, .. }
                                        | FormatPart::Char { value: op, .. } => {
                                            if op_hits(op) {
                                                Some(true)
                                            } else {
                                                None
                                            }
                                        }
                                        FormatPart::Lit { .. } => None,
                                    };
                                    if hit == Some(true) {
                                        bad = true;
                                    }
                                }
                            }
                            _ => {
                                let mut paths: Vec<(u32, Vec<String>)> = Vec::new();
                                agg_collect_place_paths(value, &mut paths);
                                if paths.iter().any(|(r, _)| safe.contains(r)) {
                                    bad = true;
                                }
                            }
                        }
                    }
                    Statement::Drop { place } => {
                        if in_safe(place) {
                            bad = true;
                        }
                    }
                    Statement::Asm { args, outputs, .. } => {
                        for (_, op) in args {
                            if op_hits(op) {
                                bad = true;
                            }
                        }
                        for (_, p) in outputs {
                            if in_safe(p) {
                                bad = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
            match &block.terminator {
                Terminator::SwitchInt {
                    discriminant: Operand::Copy(p) | Operand::Move(p),
                    ..
                } if in_safe(p) => {
                    bad = true;
                }
                Terminator::Return {
                    value: Some(Operand::Copy(p) | Operand::Move(p)),
                } if in_safe(p) => {
                    bad = true;
                }
                _ => {}
            }
        }
        !bad && reads > 0
    };
    // B9-R31（P35h/P35j 闭包整根 env 捕获 FP）：闭包 env 实际捕获的是整根 `sa`；
    // 按闭包体实际访问的字段路径精确检查：只把「被闭包体用到的字段路径」计入捕获使用，
    // 从而 `sa.arr[0]=sa.w; || { sa.arr[0].inner.r.a }`（Rust 2021 不相交捕获）允许；
    // 闭包体读已移出源字段（`sa.w`）仍拒；闭包捕获后移出仍由 `check_closure_mut_capture` 拒。
    let mut env_cap_paths: HashMap<u32, Vec<(u32, Vec<String>)>> = HashMap::new();
    for block in &f.blocks {
        for stmt in &block.stmts {
            let Statement::Assign {
                value: Rvalue::Aggregate { ty, fields },
                ..
            } = stmt
            else {
                continue;
            };
            if !matches!(types.data(*ty), l_types::TyData::Closure { .. }) {
                continue;
            }
            let Some(env_place) = fields.iter().rev().find_map(operand_place) else {
                continue;
            };
            let Some(fid) = fields.iter().find_map(|op| match op {
                Operand::Constant(l_mir::ConstValue::FnPtr(id)) => Some(*id),
                _ => None,
            }) else {
                continue;
            };
            let Some(body) = fns.get(fid.0 as usize) else {
                continue;
            };
            // 找 env 定义：`_env = aggregate (SA, ...) { copy sa, ... }`
            let mut env_fields: Option<&Vec<Operand>> = None;
            for b2 in &f.blocks {
                for s2 in &b2.stmts {
                    if let Statement::Assign {
                        place,
                        value: Rvalue::Aggregate { fields: ef, .. },
                    } = s2
                    {
                        if place.local.0 == env_place.local.0 && place.projections.is_empty() {
                            env_fields = Some(ef);
                        }
                    }
                }
            }
            let Some(ef) = env_fields else {
                continue;
            };
            let body_paths = closure_capture_paths_deep(body, fns, types, 0);
            let mut out: Vec<(u32, Vec<String>)> = Vec::new();
            for (i, op) in ef.iter().enumerate() {
                let Some(src) = operand_place(op) else {
                    continue;
                };
                let mut added = false;
                for (ci, path) in &body_paths {
                    if *ci == i {
                        out.push((src.local.0, path.clone()));
                        added = true;
                    }
                }
                if !added {
                    // 闭包体未见对该 cap 的读取（如仅取地址/未用）→ 保守整根。
                    out.push((src.local.0, Vec::new()));
                }
            }
            env_cap_paths.insert(env_place.local.0, out);
        }
    }
    for (bi, block) in f.blocks.iter().enumerate() {
        let mut state: BTreeSet<(u32, Vec<String>)> = fin[bi].clone();
        for stmt in &block.stmts {
            if let Statement::Assign { place, value } = stmt {
                // B9-R26（P35e C）：容器 API 值**元素/解引用来源**（`vec_push(vv, sa.arr[0])`、
                // `vec_push(vv, sa.arr[0].inner)`、`vec_push(vv, *r)`）→ 拒（rustc E0508/E0507；复制 `&mut`
                // 进容器→别名）；字段/元组来源由字段路径跟踪（移出后源再用拒；源不用允）。
                // B9-R28：`vec_extend(v, &[T])` 对**含 `&mut` 的聚合**元素从切片按值复制进容器
                // （`vec_extend(v1, &sa.arr)`、局部 `[W2;2]` 切片）→ 拒（rustc E0507/E0508：切片元素不可
                // 移出；复制 `&mut` 进容器→与源切片元素别名）。标量 `Vec<i64>` 与 `Vec<&mut i64>`
                // （既有规则拒）不受影响。
                if let Rvalue::VecExtend { elem, .. } = value {
                    if is_agg_val(*elem) {
                        diags.push(
                            Diagnostic::error(
                                codes::BORROW_CONFLICT,
                                f.span,
                                "不能按值把含 `&mut` 的聚合从切片复制进容器（`vec_extend`）：会得到两个独占别名（rustc E0507/E0508）",
                            )
                            .with_help("改用 `vec_push` 逐个移动/重组聚合，或只借用元素；切片元素不可按值复制进容器"),
                        );
                    }
                }
                // B9-R27：`vec_get(vv, i)` 对**含 `&mut` 的聚合**元素按值取出 → 拒（rustc E0507：
                // 不能从容器下标移出非 Copy 值；复制 `&mut` 出容器→别名）。`vec_remove`/`vec_pop`
                // 移出元素（所有权转出）保持允许；标量 `Vec<i64>` 的 `vec_get` 保持允许。
                if let Rvalue::VecGet { elem, .. } = value {
                    // 仅**值聚合**元素（结构/元组/数组/枚举含 `&mut`）；`Vec<&mut i64>` 的
                    // `&mut *vec_get(v,i)` 重借用语义由 B7-R19/R25 既有规则管（保持允）。
                    // B9-R29：内部临时 `tmp` 且仅共享读取标量字段（`vec_get(vv,0).inner.r.a`）→ 允；
                    // 其余（绑定到用户局部/整体移动/传参/可变借用/索引/无使用）仍拒。
                    let root = place.local.0;
                    let internal = !user_local(root);
                    if is_agg_val(*elem) && !(internal && vec_get_reads_only(root)) {
                        let src_txt = render_place(place, f);
                        diags.push(
                            Diagnostic::error(
                                codes::BORROW_CONFLICT,
                                f.span,
                                format!(
                                    "不能按值从容器元素取出含 `&mut` 的聚合（`{src_txt}` = `vec_get`）：会得到两个独占别名（rustc E0507）"
                                ),
                            )
                            .with_help("改用 `vec_pop`/`vec_remove` 移出元素（所有权转出），或只借用元素（`&mut *…`）；元素不可按值复制出来"),
                        );
                    }
                }
                let mut c_ops: Vec<&Operand> = Vec::new();
                match value {
                    Rvalue::VecPush { value: v, .. }
                    | Rvalue::VecSet { value: v, .. }
                    | Rvalue::VecInsert { value: v, .. }
                    | Rvalue::HashMapInsert { value: v, .. } => c_ops.push(v),
                    Rvalue::HashMapGetOrInsert { default, .. } => c_ops.push(default),
                    _ => {}
                }
                for op in c_ops {
                    if let Operand::Copy(p) | Operand::Move(p) = op {
                        let elem_deref = p.projections.iter().any(|pr| {
                            matches!(pr, Projection::Index { .. } | Projection::Deref { .. })
                        });
                        if elem_deref
                            && user_local(p.local.0)
                            && place_ty_of(f, p).is_some_and(is_agg_val)
                        {
                            let src_txt = render_place(p, f);
                            diags.push(
                                Diagnostic::error(
                                    codes::BORROW_CONFLICT,
                                    f.span,
                                    format!(
                                        "不能从元素/解引用按值移出含 `&mut` 的聚合（`{src_txt}`）到容器（vec_push/vec_set/vec_insert/hashmap_insert）：会得到两个独占别名（rustc E0508/E0507）"
                                    ),
                                )
                                .with_help("改为显式重借用（`&mut *…`）或整体移动；元素/被引用值不可按值移出"),
                            );
                        }
                    }
                }
                let target = if env_target(place) {
                    None
                } else {
                    agg_place_key(place)
                };
                let env_agg = matches!(value, Rvalue::Aggregate { .. })
                    && is_closure_env_temp(f, types, place.local.0);
                let moves = if env_agg {
                    env_cap_moves
                        .get(&place.local.0)
                        .cloned()
                        .unwrap_or_default()
                } else if env_target(place) {
                    Vec::new()
                } else {
                    field_moves_of_value(value)
                };
                let mut paths: Vec<(u32, Vec<String>)> = Vec::new();
                if env_agg {
                    if let Some(ep) = env_cap_paths.get(&place.local.0) {
                        paths = ep.clone();
                    } else {
                        agg_collect_place_paths(value, &mut paths);
                    }
                } else {
                    agg_collect_place_paths(value, &mut paths);
                }
                let mut reported = false;
                if let Some((mr, mp)) = field_hit(&state, &paths, target.as_ref()) {
                    let mname = fname(mr, &mp);
                    diags.push(
                        Diagnostic::error(
                            codes::BORROW_CONFLICT,
                            f.span,
                            format!(
                                "不能使用已移动的字段/聚合（`{mname}`）：含 `&mut` 引用；字段移出后源字段不可再用（否则与副本形成两个独占别名）"
                            ),
                        )
                        .with_help("移走后只使用新持有者（目标字段/元素）；源字段若要重新使用，先整字段重初始化"),
                    );
                    reported = true;
                }
                for m in &moves {
                    if let Some(prev) = state.iter().find(|p| same_region(p, m)).cloned() {
                        if !reported {
                            let mname = fname(prev.0, &prev.1);
                            diags.push(
                                Diagnostic::error(
                                    codes::BORROW_CONFLICT,
                                    f.span,
                                    format!(
                                        "不能再次移动已移动的字段/聚合（`{mname}`）：含 `&mut` 引用；移动后源不可再用"
                                    ),
                                )
                                .with_help("移走后只使用新持有者；源字段若要重新使用，先整字段重初始化"),
                            );
                            reported = true;
                        }
                    }
                    state.insert(m.clone());
                }
                if let Some(t) = &target {
                    field_clear(&mut state, t);
                }
            }
        }
        let mut paths: Vec<(u32, Vec<String>)> = Vec::new();
        match &block.terminator {
            Terminator::SwitchInt {
                discriminant: Operand::Copy(p) | Operand::Move(p),
                ..
            } => {
                if let Some(k) = agg_place_key(p) {
                    paths.push(k);
                }
            }
            Terminator::Return {
                value: Some(Operand::Copy(p) | Operand::Move(p)),
            } => {
                if let Some(k) = agg_place_key(p) {
                    paths.push(k);
                }
            }
            _ => {}
        }
        if let Some((mr, mp)) = field_hit(&state, &paths, None) {
            let mname = fname(mr, &mp);
            diags.push(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!(
                        "不能使用已移动的字段/聚合（`{mname}`）：含 `&mut` 引用；字段移出后源字段不可再用（否则与副本形成两个独占别名）"
                    ),
                )
                .with_help("移走后只使用新持有者（目标字段/元素）；源字段若要重新使用，先整字段重初始化"),
            );
        }
    }
}

/// B7-R7：**不能把 `&mut` 引用从容器元素/字段/下标复制出来**（`let r = sv.v[0]`、`let r = w.r`、
/// `g(sv.v[0])`、数组/元组字段、数组 for-each 循环变量、`vec_get`/Vec for-each 循环变量）——
/// 会得到两个独占别名（rustc E0507/E0505）；Man 的 Vec 不消费元素（D63），按值 for-each 循环变量是复制
/// 元素引用，同样产生别名。允许：显式重借用 `&mut *place`（受借用检查）、局部 `&mut` 传递、共享 `&`/`&dyn`
/// 复制、编译期临时复制后立即解引用读（`*sv.v[1]` 兄弟读、`*vec_get(v,i)` 读保持原行为）。
fn check_mut_ref_copy_out(
    f: &MirFn,
    types: &TypeTable,
    place: &Place,
    value: &Rvalue,
) -> Option<Diagnostic> {
    let is_mut_ref = |ty| matches!(types.data(ty), l_types::TyData::Ref { mutable: true, .. });
    // 闭包 env 内部（`__env.*.capN`，根为 `*const ()` 原始指针/`__env` 局部）：env 的 `&mut` 捕获字段是闭包
    // 唯一贷款（FnMut 自动改写），复制出来是编译器内部合法访问 → 不套用本规则。
    let env_root = |root: u32| {
        f.locals.get(root as usize).is_some_and(|l| {
            matches!(types.data(l.ty), l_types::TyData::Ptr { .. }) || l.name.starts_with("__env")
        })
    };
    // ①z B7-R13：`vec_extend(v, &w)` 复制 `&mut` 引用元素（slice of `&mut`）→ 重复独占别名（NB/NC/NA/OA；
    // rustc 对 `&mut` 切片 extend 拒）；元素类型为 `&mut` 即拒（普通 i64/String/结构体 vec_extend 保持）。
    if let Rvalue::VecExtend { elem, .. } = value {
        if is_mut_ref(*elem) {
            return Some(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    "不能用 `vec_extend` 复制 `&mut` 引用元素（`&mut T`）：会得到两个独占别名",
                )
                .with_help("改用逐元素 `&mut *w[i]` 重借用（受借用检查），或不要保留源 `&mut`"),
            );
        }
    }
    // ①a B7-R12：`vec_push/vec_set/vec_insert` 的**值**操作数为 `&mut` 引用（局部 q 或投影/元素/字段）——
    // 非编译期重借用临时（`&mut *q`/`&mut y` 落 temp）→ 拒（旧允许 → 与 q 别名；rustc 移动 q 后 *q 拒）。
    // 显式重借用临时保持（KA 拒/KD 允由既有借用事实跟踪）。
    let mut vec_vals: Vec<&Operand> = Vec::new();
    match value {
        Rvalue::VecPush { value: v, .. }
        | Rvalue::VecSet { value: v, .. }
        | Rvalue::VecInsert { value: v, .. } => vec_vals.push(v),
        _ => {}
    }
    for op in vec_vals {
        let (Operand::Copy(p) | Operand::Move(p)) = op else {
            continue;
        };
        let Some(ty) = place_ty_of(f, p) else {
            continue;
        };
        if !is_mut_ref(ty) {
            continue;
        }
        let is_tmp_local = p.projections.is_empty()
            && f.locals
                .get(p.local.0 as usize)
                .is_some_and(|l| l.name == "tmp");
        if is_tmp_local {
            continue;
        }
        let src = render_place(p, f);
        return Some(
            Diagnostic::error(
                codes::BORROW_CONFLICT,
                f.span,
                format!(
                    "不能把 `&mut` 引用（`{src}`）按值放进 Vec（`vec_push`/`vec_set`/`vec_insert`）：会得到两个独占别名"
                ),
            )
            .with_help(
                "改用 `&mut *q` 显式重借用（受借用检查；Vec 持有重借用），或不要保留/再使用原 `&mut`",
            ),
        );
    }
    // ① 实参/聚合字段：把投影场所里的 `&mut` 按值复制出来（`g(sv.v[0])`、`(sv.v[0], ..)`、`[w.r, ..]`）。
    let mut ops: Vec<&Operand> = Vec::new();
    match value {
        Rvalue::Call { args, .. } => ops.extend(args.iter()),
        Rvalue::Aggregate { fields, .. } => ops.extend(fields.iter()),
        _ => {}
    }
    for op in ops {
        let (Operand::Copy(p) | Operand::Move(p)) = op else {
            continue;
        };
        // B7-R17：非闭包 env 的内部临时聚合并发复制具名 `&mut` 局部（`match` 分支 `(q, 1)`、嵌套 `((q,1),2)`）——
        // P6 只查具名目标、跳过内部临时；旧允许 → 与 q 别名（RF/AG_nested FN；rustc 移动 q 后 `*q` 拒）。
        if matches!(value, Rvalue::Aggregate { .. })
            && is_internal_name(f, place)
            && !is_closure_env_temp(f, types, place.local.0)
            && p.projections.is_empty()
            && !is_internal_name(f, p)
            && place_ty_of(f, p).is_some_and(is_mut_ref)
        {
            let src = render_place(p, f);
            return Some(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!(
                        "不能把 `&mut` 引用（`{src}`）放进聚合/临时（`match` 分支/嵌套聚合）：会得到两个独占别名"
                    ),
                )
                .with_help("改用 `&mut *q` 显式重借用（受借用检查），或让分支直接 `&mut *q`"),
            );
        }
        if p.projections.is_empty() || env_root(p.local.0) {
            continue;
        }
        let Some(ty) = place_ty_of(f, p) else {
            continue;
        };
        if is_mut_ref(ty) {
            let src = render_place(p, f);
            return Some(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!("不能把 `&mut` 引用（`{src}`）按值复制出来：会得到两个独占别名"),
                )
                .with_help(
                    "改用显式重借用 `&mut *place`（受借用检查），或 `for x in &v` 借用遍历；共享 `&`/`&dyn` 仍可复制",
                ),
            );
        }
        // B9-R21/R26：**含 `&mut` 的嵌套聚合**从**元素/解引用**投影来源按值复制进实参/聚合字段
        //（`g(a[0])`、`(a[0],..)`、`O2(sa.arr[0])`、`g(*r)`）→ 拒（rustc E0508/E0507）。
        // 字段/元组来源（`g(sa.w.inner)`、`O2(sa.w)`、`(t.0,..)`）R26 起改为允（rustc 允：移动），
        // 由 `check_aggregate_move_uses` 字段路径跟踪（移出后源字段再用拒；目标/兄弟字段允）。
        // 裸局部移动（`g(w)`、`(w,..)`、`O(w)`）保持既有移动/重挂语义。
        if !p.projections.is_empty()
            && p.projections
                .iter()
                .any(|pr| matches!(pr, Projection::Index { .. } | Projection::Deref { .. }))
            && ty_agg_contains_mut_ref(types, ty, 0)
            && !is_closure_env_temp(f, types, place.local.0)
        {
            let src = render_place(p, f);
            return Some(
                Diagnostic::error(
                    codes::BORROW_CONFLICT,
                    f.span,
                    format!(
                        "不能按值复制含 `&mut` 的聚合（`{src}`）到实参/聚合字段：会得到两个独占别名"
                    ),
                )
                .with_help(
                    "改用显式重借用 `&mut *place`（受借用检查），或把聚合整体移动/只借用字段；闭包捕获与聚合字面量构造保持",
                ),
            );
        }
    }
    // ② 目标为 `&mut` 场所：局部或字段/元素（`let r = sv.v[0]`、`let r = w.r`、`w.r = q`、`w.r = sv.v[0]`、
    //    `sv.v[0] = q`、`w.r = vec_get(..)`、数组 for-each 循环变量）。
    let target_ty = place_ty_of(f, place)?;
    if !is_mut_ref(target_ty) {
        // B9-R21：目标是**含 `&mut` 的嵌套聚合**（`let h: Wn = sa.arr[0].inner`、`let h: W2 = w2`、
        // `let h = t.0`、`let h = a[0]`）——旧只处理裸 `&mut` 目标；嵌套聚合复制后源与副本都可用
        // → 两个独占别名（rustc E0507/E0382）。闭包 env 目标/来源保持豁免；聚合字面量构造
        //（`Wn(&mut p,&mut q)`、`O12(w)`）是 Aggregate 值、不在此分支（保持允许）。
        // 仅拦「**具名局部目标 ← 投影来源**」（`let h: Wn = sa.arr[0].inner`、`let h = w2.inner`、
        // `let h = t.0`、`let h = a[0]`、`let h: W2 = sa.w`）；裸局部移动链（`let b = a; c = b`）、
        // 字段到字段移动（`sa.a = sb.a`，既有重挂）与闭包值复制保持既有语义。
        // B9-R25：原 R21 ②「具名局部目标 ← 投影来源」一律拒（含合法局部部分移动 `let h = sa.w.inner`/
        // `sa.w`/`w2.inner`/`t.0`，R21 4 保守 FP）已移除——字段/元组来源由 `check_aggregate_move_uses`
        // 字段路径跟踪（移出后源字段再用拒；目标/兄弟字段允）；元素来源/经解引用移出由该处拒（E0508/E0507）。
        return None;
    }
    let tl = place.local.0;
    let tname = f
        .locals
        .get(tl as usize)
        .map(|l| l.name.as_str())
        .unwrap_or("");
    let target_is_local = place.projections.is_empty();
    let target_named = target_is_local && tname != "tmp";
    let target_projected = !target_is_local;
    // B7-R14：内部临时（`tmp`）← 具名 `&mut` 局部（`match` 分支 `_7 = _4` 等）——P6 只查「具名 → 具名」，
    // 匹配分支把 q 复制到临时后未移动/未建事实 → 两个独占别名（QA 旧允；rustc 移动 q 后 `*q` 拒）。
    // 只拒「内部临时 ← 具名 &mut 局部」；具名 ← 具名仍由 P6 报既有消息；`&mut *q` 走 Ref 不受影响。
    if target_is_local && !target_named {
        if let Rvalue::Use(src) = value {
            let src_mut = place_ty_of(f, src).is_some_and(is_mut_ref);
            if src_mut && !env_root(src.local.0) {
                if src.projections.is_empty() && !is_internal_name(f, src) {
                    let src_txt = render_place(src, f);
                    return Some(
                        Diagnostic::error(
                            codes::BORROW_CONFLICT,
                            f.span,
                            format!(
                                "不能复制 `&mut` 引用（`{src_txt}`）到临时：`match` 分支/临时传递会得到两个独占别名"
                            ),
                        )
                        .with_help("改用 `&mut *q` 显式重借用（受借用检查）；或让分支直接 `&mut *q`"),
                    );
                }
                // B7-R17：内部临时 ← 投影 `&mut`（`match { 0 => w.r, .. }`；RB）→ 拒。
                // B9-R29：源本身是**内部临时**（`_v = copy _u.r`，VecGet 只读链的中间传播；非用户可见）
                // → 允许；带 `&mut` 的用户可见复制仍由具名源/其它规则拦（可变借用/传参/写另判）。
                if !src.projections.is_empty() && !is_internal_name(f, src) {
                    let src_txt = render_place(src, f);
                    return Some(
                        Diagnostic::error(
                            codes::BORROW_CONFLICT,
                            f.span,
                            format!(
                                "不能复制 `&mut` 引用（`{src_txt}`）到临时：`match` 分支/临时传递会得到两个独占别名"
                            ),
                        )
                        .with_help(
                            "改用 `&mut *q`/`&mut *w.r` 显式重借用（受借用检查），或让分支直接 `&mut *q`",
                        ),
                    );
                }
            }
        }
    }
    let target_txt = render_place(place, f);
    match value {
        Rvalue::Use(src) => {
            if env_root(src.local.0) {
                return None;
            }
            let ty = place_ty_of(f, src)?;
            if !is_mut_ref(ty) {
                return None;
            }
            let src_txt = render_place(src, f);
            if target_named {
                if !src.projections.is_empty() && !is_internal_name(f, place) {
                    // B10-R3（A16/D10）：`let g: &mut Pair = sa.w.r`（字段/元组/下标/经解引用投影）在 Rust 中是
                    // **隐式重借用**（`&mut *sa.w.r`），不是复制；函数体事实层会为它合成等价重借事实
                    //（见隐式重借扫描），此处放行；后续别名由借用事实约束（写源/根仍冲突）。
                    return None;
                }
                if src.projections.is_empty() {
                    // B7-R17：`match` 分支把 `vec_get` 临时 &mut 复制给具名局部（RC：`r = _7`，`_7 = vec_get(...)`）→ 拒；
                    // 读取/写元素值（`_7.*`）目标类型非 &mut，不在此路径；显式重借用 `&mut *v[i]` 落 Ref 临时，不受影响。
                    if src.local.0 != tl && is_vecget_temp(f, src.local.0) {
                        return Some(
                            Diagnostic::error(
                                codes::BORROW_CONFLICT,
                                f.span,
                                format!(
                                    "不能把 `Vec<&mut T>` 的元素复制出来（`vec_get` 到 `match` 分支/临时 `{}`）：会得到两个独占别名",
                                    local_name(f, tl)
                                ),
                            )
                            .with_help("改用 `&mut *v[i]` 重借用（受借用检查），或让分支直接 `&mut *v[i]`"),
                        );
                    }
                    // 局部 `&mut` 复制（`let r = q` / `r = q`）由既有「`&mut` 不能直接复制」规则处理。
                    return None;
                }
                Some(
                    Diagnostic::error(
                        codes::BORROW_CONFLICT,
                        f.span,
                        format!(
                            "不能复制 `&mut` 引用（`{src_txt}`）：容器元素/字段/下标里的 `&mut` 复制出来会得到两个独占别名"
                        ),
                    )
                    .with_help(
                        "改用显式重借用 `&mut *place`（受借用检查）；共享 `&`/`&dyn` 仍可复制；或移动/借用遍历容器",
                    ),
                )
            } else if target_projected {
                // B7-R8：`&mut` 按值赋给字段/元素（`w.r = q`、`w.r = sv.v[0]`、`sv.v[0] = q`）——
                // 既不是移动（q 未失效）也不是显式重借用（无借用事实），旧允许 → 两个独占别名
                // （`w.r = q; *q=7; *w.r=6` 等 FN；rustc 视为重借用/移动并受借用检查）。
                // 编译期临时（`w.r = &mut y` / `w.r = &mut *q` 落 temp）保持允许（既有重借用规则已跟踪）。
                let src_is_tmp = f
                    .locals
                    .get(src.local.0 as usize)
                    .is_some_and(|l| l.name == "tmp");
                if src_is_tmp {
                    return None;
                }
                Some(
                    Diagnostic::error(
                        codes::BORROW_CONFLICT,
                        f.span,
                        format!(
                            "不能把 `&mut` 引用（`{src_txt}`）按值赋给字段/元素（`{target_txt}`）：不会建立移动/重借用跟踪，会得到两个独占别名"
                        ),
                    )
                    .with_help(
                        "改用显式重借用 `&mut *q`（受借用检查；已跟踪），或移动整个持有者；`w.r = &mut y` 形式仍允许",
                    ),
                )
            } else {
                None
            }
        }
        Rvalue::VecGet { .. } => {
            if target_named {
                Some(
                    Diagnostic::error(
                        codes::BORROW_CONFLICT,
                        f.span,
                        format!(
                            "不能把 `Vec<&mut T>` 的元素复制出来（`vec_get` / 按值 for-each 循环变量 `{}`）：会得到两个独占别名",
                            local_name(f, tl)
                        ),
                    )
                    .with_help(
                        "改用 `&mut *v[i]` 重借用（受借用检查）或 `for x in &v` 借用遍历；Vec 不消费元素（D63）",
                    ),
                )
            } else if target_projected {
                Some(
                    Diagnostic::error(
                        codes::BORROW_CONFLICT,
                        f.span,
                        format!(
                            "不能把 `Vec<&mut T>` 的元素复制进字段/元素（`{target_txt}`）：会得到两个独占别名"
                        ),
                    )
                    .with_help("改用 `&mut *v[i]` 重借用（受借用检查）；Vec 不消费元素（D63）"),
                )
            } else {
                None
            }
        }
        _ => None,
    }
}

fn check_write_place(
    f: &MirFn,
    place: &Place,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
    types: &TypeTable,
) -> Option<Diagnostic> {
    let kind = write_kind(place)?;
    // R18：Box 根 Deref（`b.s = ..`/`*b = ..`）不映射到借用 referent；按 place 路径对照借用
    //（`let r = &b.s; b.s = new` → E-BORROW-CONFLICT）。读路径不改（见 Use 分支注释）。
    let (probe, exclude) = match map_read_place(f, place, kind, facts, state) {
        Some(x) => x,
        None if box_deref_root(f, types, place) => (make_probe(place, kind, f), None),
        None => {
            // B7-R21：`&mut` 参数（ref 局部）经字段/嵌套容器写/析构——`o.i.v=nv`、`o.i=Inner(..)`、`*o=Outer(..)`、
            // `o.i.v[0]=..`：map_read_place 无「holder==参数」事实 → 用「去首 Deref」探针（root=参数、path=剩余路径）
            // 对照经参数元素重借用的代理/主事实（root=参数；`&mut *vec_get(o.i.v,..)`/`&mut *o.i.v[i]`）。
            match alt_deref_param_probe(f, types, place, kind) {
                Some(alt) if conflict_with_excluding(facts, state, &alt, None).is_some() => {
                    (alt, None)
                }
                _ => return None,
            }
        }
    };
    // 经引用写：既要对照 referent 上的事实，也要对照「该引用本身」上的 reborrow 事实。
    if std::env::var("MAN_DBG_R23C").is_ok() {
        eprintln!(
            "DBG R23C write local={} proj={} root={} state={:?} facts={:?}",
            place.local.0,
            place.projections.len(),
            probe.root,
            state,
            state
                .iter()
                .map(|&i| (
                    i,
                    facts[i].render(),
                    facts[i].root,
                    facts[i].holder,
                    facts[i].ancestors.clone(),
                    facts[i].path.clone()
                ))
                .collect::<Vec<_>>()
        );
    }
    let existing = conflict_with_excluding(facts, state, &probe, exclude).or_else(|| {
        let orig = make_probe(place, kind, f);
        conflict_with_excluding(facts, state, &orig, exclude)
    });
    // B7-R3：**写容器本身/整体替换**（`sv.v = sb.v`、`sv.v = vec_new()`、`sv = SV(..)`）与元素借用互斥——
    // 替换 Vec 会 drop 旧缓冲区 → q 悬垂/UAF（rustc 拒）；旧写检查只匹配 root/path，不识别
    // 「q 经容器元素重借用」的祖先链。命中条件同 R2：q 事实 holder 引用局部、root≠容器根、
    // ancestors.first()==容器根（probe.root）。元素槽写 `sv.v[0]=..` 由 R28 单独处理（probe.root 为元素基则
    // 不命中；为容器根时保守拒，rustc 对 Vec 亦拒）。
    // 仅「写容器/整体替换」：目标为整个局部或首个字段类型是 Vec（`sv.v = ..`、`sv = ..`、`sv.v[0] = ..`）；
    // 写同结构体其它标量/数组字段（`s.x = ..`、`sa.a[1] = ..`）不算容器整体借用（rustc 对数组字段亦允许）。
    // B7-R4：嵌套容器/整体替换——目标类型（递归）含 Vec（`o.i.v=..`、`o.i=Inner(..)`、`sv=..`），
    // 或 Index 前的前缀字段含 Vec（`sv.v[0]=..`、`o.i.v[0]=..`）；标量字段 `o.i.x`/`s.x`、数组字段
    // `sa.a[1]=..`/`sa.a=[..]` 不含 Vec → 不触发（rustc 对数组字段允许）。
    let target_has_vec = place_ty_of(f, place).is_some_and(|ty| ty_contains_vec(types, ty, 0));
    let any_index = place
        .projections
        .iter()
        .any(|p| matches!(p, Projection::Index { .. }));
    let field_vec_before_index = place
        .projections
        .iter()
        .take_while(|p| !matches!(p, Projection::Index { .. }))
        .any(|p| {
            matches!(p, Projection::Field { ty, .. }
                if matches!(types.data(*ty), l_types::TyData::Vec(_)))
        });
    // B8-R6：**祖先冲突仅针对 Vec 容器写/整体替换**——整聚合（非 Vec，如 `w=WR(&mut z2)`、`o=O(..)`、`WR2`、元组）
    // 重赋值不使 `q=&mut *w.r` 悬垂（q 指向 z1；旧 WR 被 drop），Rust 允（g2/g2o/k8/t1）；Vec 整体/字段替换仍拒
    //（v1/v2/ov1：drop 旧缓冲区 → E0506）。`place.projections.is_empty()` 仅当局部类型含 Vec 才算容器写。
    let local_whole_has_vec = place.projections.is_empty()
        && f.locals
            .get(place.local.0 as usize)
            .is_some_and(|l| ty_contains_vec(types, l.ty, 0));
    let container_write =
        local_whole_has_vec || target_has_vec || (any_index && field_vec_before_index);
    let existing = existing.or_else(|| {
        if !container_write {
            return None;
        }
        state.iter().find_map(|&id| {
            let fd = &facts[id];
            let h = fd.holder?;
            let h_is_ref = f
                .locals
                .get(h as usize)
                .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }));
            // B7-R20：同 R2——参数容器元素借用事实（祖先首=容器，或容器为 ref 局部且事实 root=容器）。
            let root_is_ref = f
                .locals
                .get(probe.root as usize)
                .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }));
            (h_is_ref
                && (fd.ancestors.first() == Some(&probe.root)
                    || (root_is_ref
                        && fd.root == probe.root
                        && fd.ancestors.first().copied() == fd.holder)))
                .then_some(fd)
        })
    });
    // B7-R10：**经元素引用写元素**（`*sv.v[0] = 6`、`*vec_get(sv.v,0)=6` 落 temp）——写场所含 Deref 且
    // 其前缀在首个 Index 前有 Vec 字段（`sv.v[...]`/`o.i.v[...]`/`t.0[...]`；数组字段 `sa.a[...]` 不记，
    // rustc 对数组允许兄弟写）→ 若该 Vec 容器有活跃元素借用 q（holder 引用局部、root≠容器根、
    // ancestors.first()==容器根）→ 拒（R1 兄弟根写拒 / rustc IndexMut；修 FB 旧允 FN）。
    let existing = existing.or_else(|| {
        let has_deref = place
            .projections
            .iter()
            .any(|p| matches!(p, Projection::Deref { .. }));
        if !has_deref {
            return None;
        }
        let container = place
            .projections
            .iter()
            .take_while(|p| !matches!(p, Projection::Index { .. }))
            .find_map(|p| match p {
                Projection::Field { ty, .. }
                    if matches!(types.data(*ty), l_types::TyData::Vec(_)) =>
                {
                    Some(place.local.0)
                }
                _ => None,
            })?;
        state.iter().find_map(|&id| {
            let fd = &facts[id];
            let h = fd.holder?;
            (h != place.local.0
                && f.locals
                    .get(h as usize)
                    .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }))
                && fd.root != container
                && fd.ancestors.first() == Some(&container))
            .then_some(fd)
        })
    });
    let existing = existing?;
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
            "借用活到持有者的最后一次使用（NLL）：最后一次使用之后即可写/移走；\
             仍活跃时可把引用限制在更小的 `{ }` 作用域里提前结束",
        ),
    )
}

/// B7-R21：`&mut` 参数（ref 局部）经字段/嵌套容器访问的「去首 Deref」探针——`_0.*.i.v` → root=`_0`、path=`[Field i, Field v]`。
/// 仅用于 `check_write_place`/`check_drop` 在 `map_read_place` 无 holder 事实时的回退；对照经参数元素重借用的
/// 代理/主事实（root=参数）与容器写（R3）。非 ref-root 或空投影返回 None（保持原 early-return 行为）。
fn alt_deref_param_probe(
    f: &MirFn,
    types: &TypeTable,
    place: &Place,
    kind: BorrowKind,
) -> Option<Borrow> {
    let (first, rest) = place.projections.split_first()?;
    if !matches!(first, Projection::Deref { .. }) {
        return None;
    }
    if !f
        .locals
        .get(place.local.0 as usize)
        .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { .. }))
    {
        return None;
    }
    let segs: Vec<Segment> = rest.iter().map(seg_of).collect();
    Some(Borrow::new(
        place.local.0,
        segs,
        kind,
        0,
        local_name(f, place.local.0),
    ))
}

fn check_drop(
    f: &MirFn,
    types: &TypeTable,
    place: &Place,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    let probe = make_probe(place, BorrowKind::Mut, f);
    // B7-R21：`drop(_0.*.i.v)` 等经 `&mut` 参数字段/嵌套容器析构——首 Deref 无 holder 事实 → 去首 Deref 探针。
    let existing = conflict_with_excluding(facts, state, &probe, None).or_else(|| {
        let alt = alt_deref_param_probe(f, types, place, BorrowKind::Mut)?;
        conflict_with_excluding(facts, state, &alt, None)
    })?;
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
        .with_help("借用结束（持有者最后一次使用之后（NLL）／离开 `{ }` 作用域）后才能析构"),
    )
}

/// GAP-03 主线 R30：这个操作数是否在**移动**一个 owned 值。
///
/// MIR 里 move 与 copy 多数都写 `Operand::Copy(place)`（move 由 move_check/lower 另记）；
/// borrow 侧按根局部类型判：`needs_drop`（String/Vec/Box/Shared/Cap/含堆聚合/令牌）→ 移动。
/// 纯数据（`needs_drop=false`）按复制读，不算移动。
fn operand_moves(op: &Operand, f: &MirFn, types: &TypeTable) -> bool {
    match op {
        Operand::Copy(p) | Operand::Move(p) => {
            p.local.0 != u32::MAX
                && types
                    .data(f.locals[p.local.0 as usize].ty)
                    .needs_drop(types)
        }
        Operand::Constant(_) => false,
    }
}

/// GAP-03 新批 R18：地点是否从 **Box 根** 直接解引用（`b.s`/`*b`）——`map_read_place` 只映射「经引用/指针」
/// 的 Deref；Box 自有堆解引用没有持有者借用事实。移动/写入 `b.s` 时仍需对照 `&b.s`/`&b` 借用（见下）。
fn box_deref_root(f: &MirFn, types: &TypeTable, place: &Place) -> bool {
    place
        .projections
        .first()
        .map(|p| matches!(p, Projection::Deref { .. }))
        .unwrap_or(false)
        && f.locals
            .get(place.local.0 as usize)
            .map(|l| matches!(types.data(l.ty), l_types::TyData::Box(_)))
            .unwrap_or(false)
}

/// 移动一个 owned 值：所有权整体转移 → 与活跃的共享/可变借用都冲突（`无法移动 …`）。
/// 用于 `Rvalue::Use` 之外的移动点：调用实参、聚合字段、`box_new`、`vec_push/set/insert` 的
/// owned 元素、`return`。
fn check_move_place(
    f: &MirFn,
    place: &Place,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    if place.local.0 == u32::MAX {
        return None;
    }
    let probe = make_probe(place, BorrowKind::Mut, f);
    let existing = conflict_with_excluding(facts, state, &probe, None)?;
    Some(
        Diagnostic::error(
            codes::BORROW_CONFLICT,
            f.span,
            format!(
                "无法移动 `{}`：它正被 `{}` 借用",
                render_place(place, f),
                existing.render()
            ),
        )
        .with_help(
            "借用活到持有者的最后一次使用（NLL）：最后一次使用之后即可移动；\
             仍活跃时可把引用限制在更小的 `{ }` 作用域里提前结束",
        ),
    )
}

/// 移动点上的操作数检查：owned 值走 `check_move_place`，其余按普通读。
fn check_move_or_read_operand(
    f: &MirFn,
    types: &TypeTable,
    op: &Operand,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
) -> Option<Diagnostic> {
    if operand_moves(op, f, types) {
        if let Operand::Copy(p) | Operand::Move(p) = op {
            return check_move_place(f, p, facts, state);
        }
    }
    check_read_operand(f, op, facts, state)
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
    // B5-R28：读/拷贝 `&mut` 参数值本身（`g(a)` 传 `copy a`）不是访问被借用值——排除该参数自己的
    // 合成基贷款事实；且这是把独占引用交出去（潜在写）→ 探针按 Mut，与派生的 b/c 事实冲突
    //（`let b=&*a; g(a)` / `let b=&mut *a; g(a)` 应拒，与 Rust 一致）。
    let mut kind = kind;
    let mut self_base: Option<usize> = None;
    if place.projections.is_empty() {
        if let Some(pid) = state.iter().copied().find(|&id| {
            facts[id].root == place.local.0
                && facts[id].holder == Some(place.local.0)
                && facts[id].path.is_empty()
                && facts[id].kind == BorrowKind::Mut
                && !facts[id].soft_shared
        }) {
            self_base = Some(pid);
            kind = BorrowKind::Mut;
        }
    }
    // 经引用的读（`m.x`）：映射到被借用根，且不与「做这次读的借用事实」冲突。
    // 直接 place / 字段 / 下标读正常按路径判冲突（`&mut` 参数值本身见上）。
    let (probe, exclude) = map_read_place(f, place, kind, facts, state)?;
    let exclude = exclude.or(self_base);
    let existing = conflict_with_excluding(facts, state, &probe, exclude).or_else(|| {
        let orig = make_probe(place, kind, f);
        conflict_with_excluding(facts, state, &orig, exclude)
    });
    let existing = existing?;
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
            "可变借用期间（持有者仍活跃）不能读取/移走被借用值；\
             等最后一次使用结束（NLL）或开新的 `{ }` 作用域后再读",
        ),
    )
}

#[allow(clippy::too_many_arguments)]
fn check_reads_in_rvalue(
    f: &MirFn,
    fns: &[MirFn],
    types: &TypeTable,
    rv: &Rvalue,
    facts: &[Borrow],
    state: &BTreeSet<usize>,
    bi: usize,
    si: usize,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    // 第 297 轮（A2）：数组/切片/Vec 断言——a/b/msg 均按读检查（不 move、不写）。
    if let Rvalue::AssertSeq { a, b, msg, .. } = rv {
        for op in [Some(a), Some(b), msg.as_ref()].into_iter().flatten() {
            if let Some(d) = check_read_operand(f, op, facts, state) {
                out.push(d);
            }
        }
        return out;
    }
    if let Rvalue::Asm { args, outputs, .. } = rv {
        for (_, op) in args {
            if let Some(d) = check_read_operand(f, op, facts, state) {
                out.push(d);
            }
        }
        for (_, place) in outputs {
            if let Some(d) = check_write_place(f, place, facts, state, types) {
                out.push(d);
            }
        }
        return out;
    }
    // 读枚举 tag/payload 也是读 place（`match e` 等）；否则 `&mut e` 期间 match 会漏报。
    if let Rvalue::EnumTag { place, .. }
    | Rvalue::EnumPayload { place, .. }
    | Rvalue::EnumPayloadRef { place, .. } = rv
    {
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
            check_vec_mut(f, vec, facts, state, types)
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
    // GL-11c R26：`box_take(b)` 消费并释放 Box（load + free）→ 按**写 b**检查：
    // 与 `&b` / `&*b` / `&mut *b` 活跃借用冲突（否则 `let r=&*b; box_take(b); *r` 悬垂）。
    if let Rvalue::BoxTake { value, .. } = rv {
        if let Operand::Copy(p) | Operand::Move(p) = value {
            if let Some(d) = check_write_place(f, p, facts, state, types) {
                out.push(d);
            }
        }
        return out;
    }
    // OQ-U-10（R34）：`cap_revoke(cap)` 消费 Cap 句柄（自身+派生子树失效）→ 按**移动**检查：
    // 与 `&cap` 活跃借用冲突（否则 `let r=&cap; cap_revoke(cap); r` 悬垂）。
    if let Rvalue::CapRevoke { cap, .. } = rv {
        if let Some(d) = check_move_or_read_operand(f, types, cap, facts, state) {
            out.push(d);
        }
        return out;
    }
    // GAP-03 主线 R30：**移动进调用实参 / 聚合字段 / box_new** 的 owned 值 = 所有权转移 →
    // 与活跃借用冲突（此前这些点只按共享读检查：`let r=&s; take(s); r`、`let r=&s; H(s, ..)`、
    // `let r=&s; box_new(s)` 都能绕过「无法移动」）。
    match rv {
        Rvalue::Call { callee, args, .. } => {
            if let l_mir::Callee::Indirect { ptr } = callee {
                if let Some(d) = check_read_operand(f, ptr, facts, state) {
                    out.push(d);
                }
            }
            // B7-R27：**同一调用的多个实参别名**——`two(&mut z1, &mut z1)`（G1）、`two(&mut *r, &mut *r)`（G3）、
            // `take(&mut z1, z1)`（G5）、`field(&mut w, &mut w)`（G7）、`two(&mut *r, &mut z1)`（G8）旧 exit 0（FN；
            // rustc E0499/E0503）。实参 `&mut z1` 的引用临时事实在各自语句末被 tmp 作用域移出 state，调用点看不到；
            // 这里按实参收集事实（tmp 持有者/活跃事实）或非引用地点的读访问，两两用 `conflicts` 判定。
            {
                // 形参引用种类（直接 Fn 调用）：`&mut` 实参传给 `&` 形参是共享重借用（B5-R3），按 Shared 计；
                // 方法调用（`inherent_*`）的接收者 `&mut self` 为两阶段借用（`p.bump(p.b)`；nll_driver #3）：
                // 接收者 Mut 与后续**非引用读实参**（arg_reads）不判冲突（与 Rust 两阶段一致）；自由函数
                // `take(&mut p, p.b)`（p3）仍拒。
                let ref_kind_of = |ty: l_types::TyId| -> Option<BorrowKind> {
                    match types.data(ty) {
                        l_types::TyData::Ref { mutable: true, .. } => Some(BorrowKind::Mut),
                        l_types::TyData::Ref { mutable: false, .. } => Some(BorrowKind::Shared),
                        _ => None,
                    }
                };
                // B7-R29：**间接调用（fn 指针）/闭包调用**的形参种类——R27 只看直接 Fn，导致 `f(r,r)`（`fn(&i64,&i64)`，
                // r:&mut）与闭包 `g(r,r)`（`&Pair` 参数）被按 Mut 误报（P1/P3/P9 FP；rustc 允）。从被调地点类型
                // `TyData::Fn{params}`/`Closure{params}` 取形参；闭包调用 args[0] 是 env 指针（跳过，偏移 1）。
                let mut callee_formal: Vec<Option<BorrowKind>> = Vec::new();
                let mut formal_offset = 0usize;
                match callee {
                    l_mir::Callee::Fn(fid) => {
                        if let Some(cf) = fns.get(fid.0 as usize) {
                            callee_formal = cf
                                .params
                                .iter()
                                .map(|pid| {
                                    cf.locals
                                        .get(pid.0 as usize)
                                        .map(|l| ref_kind_of(l.ty))
                                        .unwrap_or(None)
                                })
                                .collect();
                        }
                    }
                    l_mir::Callee::Indirect { ptr } => {
                        if let Some(p) = operand_place(ptr) {
                            if let Some(ty) = place_ty_of(f, p) {
                                callee_formal = match types.data(ty) {
                                    l_types::TyData::Fn { params, .. }
                                    | l_types::TyData::Closure { params, .. } => {
                                        params.iter().map(|ty| ref_kind_of(*ty)).collect()
                                    }
                                    _ => Vec::new(),
                                };
                            }
                        }
                    }
                    l_mir::Callee::Closure { code } => {
                        formal_offset = 1;
                        if let Some(p) = operand_place(code) {
                            if let Some(ty) = place_ty_of(f, p) {
                                callee_formal = match types.data(ty) {
                                    l_types::TyData::Fn { params, .. }
                                    | l_types::TyData::Closure { params, .. } => {
                                        params.iter().map(|ty| ref_kind_of(*ty)).collect()
                                    }
                                    _ => Vec::new(),
                                };
                            }
                        }
                    }
                    _ => {}
                }
                let formal_at = |ai: usize| -> Option<BorrowKind> {
                    if ai < formal_offset {
                        return None;
                    }
                    callee_formal.get(ai - formal_offset).copied().flatten()
                };
                let _ = formal_offset;
                let is_method = match callee {
                    l_mir::Callee::Fn(fid) => fns
                        .get(fid.0 as usize)
                        .is_some_and(|cf| is_method_name(&cf.name)),
                    _ => false,
                };
                let mut arg_entries: Vec<Vec<Borrow>> = Vec::new();
                let mut arg_reads: Vec<bool> = Vec::new();
                // B8-R1：**直接引用参数**（`fn g(a:&mut i64){ two(a,a) }`）——arg_direct 仅标函数参数（非局部 r），
                // 与后续**非引用读**（`take(a,*a)`/`sh2(a,*a)`；Rust 两阶段允）放行；同根两次直接参数（R1）或与
                // 显式重借用（T2/T3）仍冲突拒；t4 `take(r,*a)`（r 局部）不豁免。
                let mut arg_direct: Vec<bool> = Vec::new();
                for (ai, op) in args.iter().enumerate() {
                    let Some(p) = operand_place(op) else {
                        arg_entries.push(Vec::new());
                        arg_reads.push(false);
                        arg_direct.push(false);
                        continue;
                    };
                    let l = p.local.0;
                    let is_ref_local = f
                        .locals
                        .get(l as usize)
                        .is_some_and(|x| matches!(types.data(x.ty), l_types::TyData::Ref { .. }));
                    let is_param = f.params.iter().any(|x| x.0 == l);
                    let mut ents: Vec<Borrow> = Vec::new();
                    let mut is_read = false;
                    let mut is_direct = false;
                    if !p.projections.is_empty() {
                        // 经地点访问（`*a`/`a.f`/`o.b`）：按根+投影读（Shared）；`*a` 读与显式重借用冲突（t4 拒）。
                        let path = key_from_projections(&p.projections, f);
                        ents.push(Borrow::new(
                            l,
                            path,
                            BorrowKind::Shared,
                            0,
                            local_name(f, l),
                        ));
                        is_read = true;
                    } else {
                        let mut any_ref_fact = false;
                        for (i, fc) in facts.iter().enumerate() {
                            if fc.holder == Some(l) && (state.contains(&i) || holder_is_tmp(f, l)) {
                                any_ref_fact = true;
                                ents.push(fc.clone());
                            }
                        }
                        if !any_ref_fact {
                            if is_ref_local {
                                // 引用参数/局部直接按值传：root=该局部；仅参数标 direct（两阶段读豁免）。
                                let kind = match f.locals.get(l as usize).map(|x| types.data(x.ty))
                                {
                                    Some(l_types::TyData::Ref { mutable: true, .. }) => {
                                        BorrowKind::Mut
                                    }
                                    _ => BorrowKind::Shared,
                                };
                                ents.push(Borrow::new(l, Vec::new(), kind, 0, local_name(f, l)));
                                is_direct = is_param;
                            } else {
                                ents.push(Borrow::new(
                                    l,
                                    Vec::new(),
                                    BorrowKind::Shared,
                                    0,
                                    local_name(f, l),
                                ));
                                is_read = true;
                            }
                        } else if is_param && is_ref_local {
                            is_direct = true;
                        }
                    }
                    // &mut 实参 → & 形参：共享重借用（B5-R3），按 Shared 计，避免 `read2(r,1,r)`/`C::sum(r,r)`/T1 误报。
                    if formal_at(ai) == Some(BorrowKind::Shared) {
                        for e in ents.iter_mut() {
                            if e.kind == BorrowKind::Mut {
                                e.kind = BorrowKind::Shared;
                            }
                        }
                    }
                    arg_entries.push(ents);
                    arg_reads.push(is_read);
                    arg_direct.push(is_direct);
                }
                for i in 0..arg_entries.len() {
                    for j in (i + 1)..arg_entries.len() {
                        // 两阶段接收者：arg0（&mut self）与后续非引用读实参不判冲突。
                        if is_method && i == 0 && arg_reads[j] {
                            continue;
                        }
                        // B8-R1：直接引用参数（`take(a,*a)`/`sh2(a,*a)`）与后续非引用读：Rust 两阶段放行（R3/T1 允）。
                        if (arg_direct[i] && arg_reads[j]) || (arg_direct[j] && arg_reads[i]) {
                            continue;
                        }
                        // B8-R9：较早实参为**非引用读**、较后实参为**临时 `&mut`**（`f2(z1, &mut z1)`；M1b）——
                        // 求值顺序：先读 z1 完成，再借 &mut z1 → Rust 允（反序 `f3(&mut z1, z1)` M1c 仍拒）。
                        if arg_reads[i]
                            && !arg_reads[j]
                            && !arg_entries[j].is_empty()
                            && arg_entries[j].iter().all(|e| {
                                e.kind == BorrowKind::Mut
                                    && e.holder.is_some_and(|h| holder_is_tmp(f, h))
                            })
                        {
                            continue;
                        }
                        let mut hit: Option<String> = None;
                        for a in &arg_entries[i] {
                            for b in &arg_entries[j] {
                                if let Some(reason) = crate::explain(a, b) {
                                    hit = Some(reason);
                                    break;
                                }
                            }
                            if hit.is_some() {
                                break;
                            }
                        }
                        if let Some(reason) = hit {
                            out.push(
                                Diagnostic::error(
                                    codes::BORROW_CONFLICT,
                                    f.span,
                                    format!("同一调用的实参冲突：{reason}"),
                                )
                                .with_help(
                                    "同一调用里多个实参不能指向同一处可变借用/读写同一处；拆成两次调用或缩小借用范围",
                                ),
                            );
                        }
                    }
                }
            }
            // B8-R8：**实参从左到右的 NLL**——`add2(*q, z1)`（q=&mut z1）：arg0 `*q` 是 q 的最后使用（读穿引用），
            // 之后 arg1 读 z1 不再与 q 冲突（rustc 允；N1a 旧 FP）；若 q 在后续实参/后续语句仍用（N1l）或 arg0 是
            // 引用值传递（N1e `take2(q, z1)`，借用持续到调用返回）→ 不移除 q 事实，仍拒。
            let arg_places: Vec<Option<(u32, Option<Vec<Segment>>)>> = args
                .iter()
                .map(|op| {
                    operand_place(op).map(|p| {
                        let h = p.local.0;
                        let pref = ref_field_strip_prefix(f, types, facts, state, p);
                        (h, pref)
                    })
                })
                .collect();
            let arg_temp_holders: Vec<(u32, usize)> = args
                .iter()
                .enumerate()
                .filter_map(|(ai, op)| {
                    operand_place(op)
                        .filter(|p| holder_is_tmp(f, p.local.0))
                        .map(|p| (p.local.0, ai))
                })
                .collect();
            // B8-R10：当前调用是否方法接收者（两阶段）与各实参是否「非引用读」（与 R27 判定一致，供接收者豁免）。
            let arg_directs: Vec<bool> = args
                .iter()
                .map(|op| {
                    operand_place(op).is_some_and(|p| {
                        p.projections.is_empty()
                            && f.params.iter().any(|x| x.0 == p.local.0)
                            && f.locals.get(p.local.0 as usize).is_some_and(|l| {
                                matches!(types.data(l.ty), l_types::TyData::Ref { .. })
                            })
                    })
                })
                .collect();
            let is_method_here = match callee {
                l_mir::Callee::Fn(fid) => fns
                    .get(fid.0 as usize)
                    .is_some_and(|cf| is_method_name(&cf.name)),
                _ => false,
            };
            let arg_is_read = |op: &Operand| -> bool {
                let Some(p) = operand_place(op) else {
                    return false;
                };
                if !p.projections.is_empty() {
                    return true;
                }
                let l = p.local.0;
                if f.locals
                    .get(l as usize)
                    .is_some_and(|x| matches!(types.data(x.ty), l_types::TyData::Ref { .. }))
                {
                    return false;
                }
                !facts.iter().any(|fc| fc.holder == Some(l))
            };
            for (ai, op) in args.iter().enumerate() {
                let mut st = state.clone();
                for &(th, taj) in &arg_temp_holders {
                    let temp_is_shared = facts.iter().any(|fc| fc.holder == Some(th))
                        && facts
                            .iter()
                            .filter(|fc| fc.holder == Some(th))
                            .all(|fc| fc.kind == BorrowKind::Shared || fc.soft_shared);
                    if taj > ai
                        || ((is_method_here && taj == 0 || arg_directs[taj]) && arg_is_read(op))
                        // B8-R10：较早实参是**共享重借用**临时（`&*r`/`&z1`）时，后续非引用读（`f(r, *r)`）
                        // 与其共存（共享视图）；独占临时（`&mut *r`）不豁免。
                        || (temp_is_shared && arg_is_read(op))
                    {
                        st.retain(|id| facts[*id].holder != Some(th));
                    }
                }
                for ap in arg_places.iter().take(ai) {
                    if let Some((h, Some(prefix))) = ap {
                        let h = *h;
                        // B8-R23：实参经 `&mut` 引用字段读（`f(w.r.b, p.b)`/`(w.r.b, p.b)`/`[w.r.b, p.b]`）：
                        // 该实参是 w.r 借用的最后使用（w 在后续实参/后续 stmt 不再用）→ 剥离该 holder_path
                        // 事实；后续实参不经 w 时，w 的其它字段借用一并剥离（`f(w.r.b, q.b)` 允；rustc 允）。
                        let mut holders = BTreeSet::new();
                        holders.insert(h);
                        for &id in st.iter() {
                            let fd = &facts[id];
                            if fd.holder == Some(h) {
                                holders.extend(fd.ancestors.iter().copied());
                            }
                        }
                        let mut used_later = loop_uses_any(f, types, bi, si, &holders);
                        for op2 in args.iter().skip(ai) {
                            if operand_place(op2).is_some_and(|p2| p2.local.0 == h)
                                || l_mir::verify::used_locals_operand(op2)
                                    .iter()
                                    .any(|l| l.0 == h)
                            {
                                used_later = true;
                                break;
                            }
                        }
                        if !used_later {
                            'scan_later: for (bj, block2) in f.blocks.iter().enumerate() {
                                for (sj, stmt2) in block2.stmts.iter().enumerate() {
                                    if (bj, sj) <= (bi, si) {
                                        continue;
                                    }
                                    let (uses, _) = stmt_use_def(f, types, stmt2);
                                    if uses.contains(&h) {
                                        used_later = true;
                                        break 'scan_later;
                                    }
                                }
                            }
                        }
                        if !used_later {
                            let later_uses_h = args.iter().skip(ai).any(|op2| {
                                operand_place(op2).is_some_and(|p2| p2.local.0 == h)
                                    || l_mir::verify::used_locals_operand(op2)
                                        .iter()
                                        .any(|l| l.0 == h)
                            });
                            let mut strip_ancs: BTreeSet<u32> = BTreeSet::new();
                            for &id in st.iter() {
                                let fd = &facts[id];
                                if fd.holder == Some(h) {
                                    for a in &fd.ancestors {
                                        strip_ancs.insert(*a);
                                    }
                                }
                            }
                            st.retain(|id| {
                                let fd = &facts[*id];
                                if fd.holder != Some(h) {
                                    return true;
                                }
                                if prefix.is_empty() {
                                    return false;
                                }
                                if fd.holder_path.as_slice() == prefix.as_slice() {
                                    return false;
                                }
                                later_uses_h
                            });
                            let rest: Vec<&Operand> = args.iter().skip(ai).collect();
                            for a in strip_ancs {
                                if !holder_used_in_ops_or_later(f, types, &rest, bi, si, a, false) {
                                    st.retain(|id| facts[*id].holder != Some(a));
                                }
                            }
                        }
                    }
                }
                if let Some(d) = check_move_or_read_operand(f, types, op, facts, &st) {
                    out.push(d);
                }
            }
            return out;
        }
        // B8-R11：**二元操作数从左到右 NLL**——`*q + z1` / `*q == z1`：lhs 为读穿引用 `*h` 且 h 的最后使用
        // 在 lhs（rhs/后续 stmt 不再用 h）→ 求值 rhs 时剥离 holder==h 的事实（Rust 允）；`z1 + *q`（根在
        // 前）/`*q + z1 + *q`（后续仍用 q）→ 不剥离，仍拒（rustc E0503）。
        Rvalue::Binary { lhs, rhs, .. } | Rvalue::BinaryUnchecked { lhs, rhs, .. } => {
            if let Some(d) = check_move_or_read_operand(f, types, lhs, facts, state) {
                out.push(d);
            }
            let mut rhs_state = state.clone();
            if let Some(p) = operand_place(lhs) {
                let h = p.local.0;
                // B8-R22/R24：lhs 经**结构体字段 `&mut` 引用**（`w.r.b`）或 **Vec 元素字段 `&mut` 引用**
                //（`v[0].r.b`）读——由 `ref_field_strip_prefix` 给出剥离前缀（引用局部/Vec 元素 = 空 = 剥
                // holder 全部；结构体字段 = holder_path 前缀）；lhs 为该借用最后使用（w/v 在 rhs/后续不再用）
                // → 求值 rhs 时剥离；rhs 不经 w/v 读写则其它字段借用一并剥离（`w.r.b + q.b`/`v[0].r.b + q.b`）。
                let strip_prefix = ref_field_strip_prefix(f, types, facts, state, p);
                if let Some(prefix) = strip_prefix {
                    let mut holders = BTreeSet::new();
                    holders.insert(h);
                    for &id in state.iter() {
                        let fd = &facts[id];
                        if fd.holder == Some(h) {
                            holders.extend(fd.ancestors.iter().copied());
                        }
                    }
                    let mut used_later = loop_uses_any(f, types, bi, si, &holders)
                        || operand_place(rhs).is_some_and(|q| q.local.0 == h)
                        || l_mir::verify::used_locals_operand(rhs)
                            .iter()
                            .any(|l| l.0 == h);
                    if !used_later {
                        'scan_after_bin: for (bj, block2) in f.blocks.iter().enumerate() {
                            for (sj, stmt2) in block2.stmts.iter().enumerate() {
                                if (bj, sj) <= (bi, si) {
                                    continue;
                                }
                                // overflow_flag 是同一算术表达式的溢出检查（重读两操作数；不另做借用检查）
                                // → 不算 h 的「后续使用」（`*q + z1` 后紧跟 overflow_flag 仍应剥离 q）。
                                if let Statement::Assign {
                                    value: Rvalue::OverflowFlag { .. },
                                    ..
                                } = stmt2
                                {
                                    continue;
                                }
                                let (uses2, _) = stmt_use_def(f, types, stmt2);
                                if uses2.contains(&h) {
                                    used_later = true;
                                    break 'scan_after_bin;
                                }
                            }
                        }
                    }
                    if !used_later {
                        // B8-R22：rhs 若**不经 w** 读（`w.r.b + p.b`/`+ q.b`）：w 的其它字段借用（未再使用）
                        // 也视为已死 → 一并剥离（`w.r.b + q.b` rustc 允；S6d）；rhs 经 w 读（`w.s.b`/`w.r.a`）
                        // 则保留其它字段事实（`w.r.b + w.s.b` S6b）；lhs 为引用局部 `*h` 时保持旧行为（剥离 h 全部）。
                        let rhs_uses_h = operand_place(rhs).is_some_and(|q| q.local.0 == h)
                            || l_mir::verify::used_locals_operand(rhs)
                                .iter()
                                .any(|l| l.0 == h);
                        let mut strip_ancs: BTreeSet<u32> = BTreeSet::new();
                        for &id in state.iter() {
                            let fd = &facts[id];
                            if fd.holder == Some(h) {
                                for a in &fd.ancestors {
                                    strip_ancs.insert(*a);
                                }
                            }
                        }
                        rhs_state.retain(|id| {
                            let fd = &facts[*id];
                            if fd.holder != Some(h) {
                                return true;
                            }
                            if prefix.is_empty() {
                                return false;
                            }
                            if fd.holder_path == prefix {
                                return false;
                            }
                            rhs_uses_h
                        });
                        // B8-R29/B9-R1：重借用局部祖先事实（`r=&mut *w.r` → r 事实 ancestors 含 w）随 r 剥离（若 w 不再用）。
                        // B9-R1：祖先 w 不再用时剥离其**全部**根事实（w.r 的 p 与 w.s 的 q 均随 w 死）——`r.b + q.b`
                        // / `f(r.b, q.b)` / `(r.b, q.b)` 允（rustc 允）；w 后续仍用则保留（E0503）。
                        for a in strip_ancs {
                            if !holder_used_in_ops_or_later(f, types, &[rhs], bi, si, a, true) {
                                rhs_state.retain(|id| facts[*id].holder != Some(a));
                            }
                        }
                    }
                }
            }
            if let Some(d) = check_move_or_read_operand(f, types, rhs, facts, &rhs_state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::Aggregate { fields, .. } => {
            // B8-R12：**聚合字段从左到右 NLL**——`(*q, z1)`/`[*q, z1]`/`P2(*q, z1)`：字段 i 为读穿引用 `*h` 且 h 在
            // 后续字段/后续 stmt 不再用 → 剥离 holder==h 事实后查后续字段（Rust 允）；`[z1, *q]`（根在前）、
            // `[*q, z1]; *q`（后续仍用 q）→ 不剥离，仍拒（rustc E0503）。`&mut` 聚合字段（`Pm(&mut z1, z1)`）不剥离 → 仍拒。
            let mut st = state.clone();
            for (fi, op) in fields.iter().enumerate() {
                if let Some(d) = check_move_or_read_operand(f, types, op, facts, &st) {
                    out.push(d);
                }
                if let Some(p) = operand_place(op) {
                    let h = p.local.0;
                    if let Some(prefix) = ref_field_strip_prefix(f, types, facts, &st, p) {
                        // B8-R23：聚合字段经 `&mut` 引用字段读（`(w.r.b, p.b)`/`[w.r.b, p.b]`）：字段 i 是
                        // w.r 借用最后使用（w 在后续字段/后续 stmt 不再用）→ 剥离该 holder_path 事实；
                        // 后续字段不经 w 时 w 其它字段借用一并剥离（`(w.r.b, w.s.b)` 保留其它字段）。
                        let mut holders = BTreeSet::new();
                        holders.insert(h);
                        for &id in st.iter() {
                            let fd = &facts[id];
                            if fd.holder == Some(h) {
                                holders.extend(fd.ancestors.iter().copied());
                            }
                        }
                        let mut used_later = loop_uses_any(f, types, bi, si, &holders)
                            || fields.iter().skip(fi + 1).any(|op2| {
                                operand_place(op2).is_some_and(|q| q.local.0 == h)
                                    || l_mir::verify::used_locals_operand(op2)
                                        .iter()
                                        .any(|l| l.0 == h)
                            });
                        if !used_later {
                            'scan_after_agg: for (bj, block2) in f.blocks.iter().enumerate() {
                                for (sj, stmt2) in block2.stmts.iter().enumerate() {
                                    if (bj, sj) <= (bi, si) {
                                        continue;
                                    }
                                    let (uses2, _) = stmt_use_def(f, types, stmt2);
                                    if uses2.contains(&h) {
                                        used_later = true;
                                        break 'scan_after_agg;
                                    }
                                }
                            }
                        }
                        if !used_later {
                            let later_uses_h = fields.iter().skip(fi + 1).any(|op2| {
                                operand_place(op2).is_some_and(|q| q.local.0 == h)
                                    || l_mir::verify::used_locals_operand(op2)
                                        .iter()
                                        .any(|l| l.0 == h)
                            });
                            let mut strip_ancs: BTreeSet<u32> = BTreeSet::new();
                            for &id in st.iter() {
                                let fd = &facts[id];
                                if fd.holder == Some(h) {
                                    for a in &fd.ancestors {
                                        strip_ancs.insert(*a);
                                    }
                                }
                            }
                            st.retain(|id| {
                                let fd = &facts[*id];
                                if fd.holder != Some(h) {
                                    return true;
                                }
                                if prefix.is_empty() {
                                    return false;
                                }
                                if fd.holder_path == prefix {
                                    return false;
                                }
                                later_uses_h
                            });
                            let rest: Vec<&Operand> = fields.iter().skip(fi + 1).collect();
                            for a in strip_ancs {
                                if !holder_used_in_ops_or_later(f, types, &rest, bi, si, a, false) {
                                    st.retain(|id| facts[*id].holder != Some(a));
                                }
                            }
                        }
                    }
                }
            }
            return out;
        }
        Rvalue::BoxNew { value, .. }
        | Rvalue::BoxTryNew { value, .. }
        | Rvalue::StringFromUtf8 { bytes: value, .. } => {
            if let Some(d) = check_move_or_read_operand(f, types, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        _ => {}
    }
    // 第 237 轮：place 语义的 Vec 内建也要查对 Vec 地点的读写——否则 `let s = &v; vec_push(v, 2)`、
    // `let s = v[0..1]; vec_push(v, 2)` 漏报（切片视图可能悬垂/迭代越界）。
    match rv {
        Rvalue::MemReplace { place, value, .. } => {
            if let Some(d) = check_write_place(f, place, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_move_or_read_operand(f, types, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::MemSwap { a, b, .. } => {
            if let Some(d) = check_write_place(f, a, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_write_place(f, b, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecPush { vec, value, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            // GAP-03 R30：owned 元素（String/Vec/Box/含堆聚合/令牌）移动进 Vec → 按移动判冲突；
            // 纯数据元素仍是复制读。
            if let Some(d) = check_move_or_read_operand(f, types, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecTryPush { vec, value, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        // B5-R16：`vec_extend(v, xs)`——写 `v`（可能增长）+ 读 `xs` 视图；`vec_extend(v, &v)` 自扩展会被
        // 写 `v` 与 `&v` 共享借用冲突拦下（与 `vec_push(v, &v[0])` 同类）。
        Rvalue::VecExtend { vec, src, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, src, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecPop { vec, .. }
        | Rvalue::VecClear { vec, .. }
        | Rvalue::VecShrinkToFit { vec, .. }
        | Rvalue::VecReverse { vec, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        // GL-11c R36：HashMap 第一刀（i64 键/值，Copy）——insert/remove/clear 写接收者，
        // get/contains/len 只读接收者；key/value 是标量读。
        Rvalue::HashMapInsert {
            map, key, value, ..
        } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, key, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapTryInsert {
            map, key, value, ..
        } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, key, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapRemove { map, key, .. } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, key, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapGet { map, key, .. } | Rvalue::HashMapContains { map, key, .. } => {
            if let Some(d) = check_place_read(f, map, BorrowKind::Shared, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, key, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapLen { map, .. } => {
            if let Some(d) = check_place_read(f, map, BorrowKind::Shared, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapClear { map, .. } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        // GL-11c R38：容量 API + keys/values 快照——reserve 写接收者；capacity/keys/values 共享读；
        // with_capacity 只读 n（不碰任何接收者）。
        Rvalue::HashMapWithCapacity { n, .. } => {
            if let Some(d) = check_read_operand(f, n, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 2027-01-01 GL-11c：`hashmap_try_with_capacity(n)` 只读 `n`（新表由返回值产生）。
        Rvalue::HashMapTryWithCapacity { n, .. } => {
            if let Some(d) = check_read_operand(f, n, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapReserve {
            map, additional, ..
        } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, additional, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapCapacity { map, .. }
        | Rvalue::HashMapKeys { map, .. }
        | Rvalue::HashMapValues { map, .. }
        | Rvalue::HashMapEntries { map, .. } => {
            if let Some(d) = check_place_read(f, map, BorrowKind::Shared, facts, state) {
                out.push(d);
            }
            return out;
        }
        // B2-R2：Entry-lite 写接收者 + 读 key/default；shrink 写接收者；try_reserve 写接收者 + 读 additional。
        Rvalue::HashMapGetOrInsert {
            map, key, default, ..
        } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, key, facts, state) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, default, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapShrinkToFit { map, .. } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        Rvalue::HashMapTryReserve {
            map, additional, ..
        } => {
            if let Some(d) = check_write_place(f, map, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, additional, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 258 轮：`vec_truncate` 写 Vec + 读新长度；`vec_drain` 写 Vec + 读起止下标
        // （owned 元素析构在 helper 里；借用侧按写 Vec 处理）。
        Rvalue::VecTruncate { vec, new_len, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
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
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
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
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            // GAP-03 R30：写入 Vec 的 value 若是 owned 元素 → 移动进 Vec（与活跃借用冲突）。
            if let Some(d) = check_move_or_read_operand(f, types, value, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecRemove { vec, index, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 2027-01-02 OQ-U-09：`v[i]` owned move-out / 墓碑存活查询 / 墓碑压缩。
        Rvalue::VecTake { vec, index, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecAlive { vec, index, .. } => {
            // 编译器插入的存活位检查：只读 Vec 头部/位图（不触碰元素），与元素借用兼容
            //（与降级期边界检查读 len 字段同口径；`vec` 不参与借用冲突）。
            let _ = vec;
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecCompact { vec, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        // 第 260 轮：`vec_swap_remove` 写 Vec + 读下标；`vec_retain` 写 Vec + 读谓词 fn 指针
        // （回调只拿元素值，不捕获 Vec；写冲突照常按写 Vec 处理）。
        Rvalue::VecSwapRemove { vec, index, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, index, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::VecRetain { vec, pred, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, pred, facts, state) {
                out.push(d);
            }
            return out;
        }
        // 第 261 轮：`vec_sort` 原地写 Vec（无其它操作数；`&str` 元素比较只读内容）。
        Rvalue::VecSort { vec, .. } => {
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        // 第 263 轮：`vec_contains`/`vec_position` 只读 Vec 地点 + 读查找值（无写冲突）。
        Rvalue::VecContains { vec, value, .. }
        | Rvalue::VecPosition { vec, value, .. }
        | Rvalue::VecBinarySearch { vec, value, .. } => {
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
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, s, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringTryPushStr { string, s, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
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
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, additional, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringClear { string, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        // 第 253 轮：`string_push_char` 写 String 地点 + 读字符；`string_truncate` 写 + 读新长度；
        // `string_shrink_to_fit` 只写 String 地点。
        Rvalue::StringPushChar { string, ch, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, ch, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringTryPushChar { string, ch, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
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
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, new_len, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringTryTruncate {
            string, new_len, ..
        } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            if let Some(d) = check_read_operand(f, new_len, facts, state) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringShrinkToFit { string, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        // 第 257 轮：`string_pop` / `string_remove` / `string_insert` 写 String 地点；
        // remove 读字节下标；insert 读下标与字符。
        Rvalue::StringPop { string, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
                out.push(d);
            }
            return out;
        }
        Rvalue::StringRemove { string, index, .. } => {
            if let Some(d) = check_write_place(f, string, facts, state, types) {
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
            if let Some(d) = check_write_place(f, string, facts, state, types) {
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
            if let Some(d) = check_vec_mut(f, vec, facts, state, types) {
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
        // 2027-01-01 GL-11c：`vec_try_with_capacity(n)` 只读 `n`（新 Vec 由返回值产生，无既有地点可借）。
        Rvalue::VecTryWithCapacity { n, .. } => {
            if let Some(d) = check_read_operand(f, n, facts, state) {
                out.push(d);
            }
            return out;
        }
        // `vec_free(v)` 释放整个缓冲：等于移走 Vec（对活跃共享借用也要拒绝）。
        Rvalue::VecFree { value, .. } => {
            if let Operand::Copy(p) | Operand::Move(p) = value {
                if let Some(d) = check_write_place(f, p, facts, state, types) {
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
                // B7-R9：根聚合含堆（needs_drop）但**场所类型是引用**（`sr.v[0]` 的 `&i64`、`&mut i64`、
                // 字段/数组/元组里的引用）——复制出引用不是移动聚合；按场所类型决定读/移动：
                // 共享引用 `&T` 按 Shared 拷贝读（修 GE FP：`let r: &i64 = sr.v[0]` 旧报「无法移动」；
                // rustc 允）；`&mut` 仍由 R7/R8 复制规则拒（此处按 Shared 读，冲突可补报）。
                let place_ty = place_ty_of(f, place).unwrap_or(ty);
                if matches!(types.data(place_ty), l_types::TyData::Ref { .. }) {
                    BorrowKind::Shared
                } else {
                    BorrowKind::Mut
                }
            } else {
                BorrowKind::Shared
            }
        };
        if let Some(d) = check_place_read(f, place, kind, facts, state) {
            out.push(d);
        } else if kind == BorrowKind::Mut && box_deref_root(f, types, place) {
            // R18：`let s = b.s`（Box 字段移出）——`map_read_place` 对 Box 根 Deref 不映射；
            // 按 place 路径对照 `&b.s`/`&b` 借用（`let r = &b.s; let s = b.s` → E-BORROW-CONFLICT）。
            // 只对**移动**（Mut）启用；Box 根的读（如 `*wb` 读）仍沿用旧「map None 跳过」以免
            // 破坏既有 NLL/`&mut *b` 用例（box_heap L149-151）。
            if let Some(d) = check_move_place(f, place, facts, state) {
                out.push(d);
            }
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
        | Rvalue::NullPtr
        | Rvalue::PtrOffset { .. }
        | Rvalue::OverflowFlag { .. }
        | Rvalue::Ref { .. }
        | Rvalue::EnumPayloadRef { .. } => {}
        Rvalue::Binary { lhs, rhs, .. } | Rvalue::BinaryUnchecked { lhs, rhs, .. } => {
            out.push(lhs);
            out.push(rhs);
        }
        Rvalue::EnumEq { a, b, .. } => {
            out.push(a);
            out.push(b);
        }
        Rvalue::Unary { operand, .. } | Rvalue::Cast { operand, .. } => out.push(operand),
        // GL-11c R25/R26：`box_new(x)` 读 `x`（元素不含引用；不产生借用事实）；`box_take(b)` 读 `b`
        Rvalue::BoxNew { value, .. }
        | Rvalue::BoxTryNew { value, .. }
        | Rvalue::BoxTake { value, .. } => out.push(value),
        // GL-04c M1：隐藏布局构造读 payload（若有；T 为 Copy 白名单，不产生借用/移动）
        Rvalue::MakeHidden { payload, .. } => {
            if let Some(v) = payload {
                out.push(v);
            }
        }
        // GL-04c M1：spin_lock 读 ptr 操作数
        Rvalue::SpinAcquire { ptr, .. } => out.push(ptr),
        Rvalue::CallOnce { once, .. } => out.push(once),
        Rvalue::OnceGet { once, .. } => out.push(once),
        // GAP-07 R27：用户地址句柄构造/取地址/切片（读标量操作数）
        Rvalue::UserPtrFrom { addr, .. } => out.push(addr),
        Rvalue::UserPtrAddr { ptr, .. } => out.push(ptr),
        Rvalue::UserSliceAddr { slice, .. } => out.push(slice),
        Rvalue::UserSliceFrom { addr, len, .. } => {
            out.push(addr);
            out.push(len);
        }
        // GAP-07 R28：显式用户内存拷贝（读两个切片操作数；写内核缓冲经其 `&mut [T]` 借用表达）
        Rvalue::UserCopyIn { dst, src, .. } | Rvalue::UserCopyOut { dst, src, .. } => {
            out.push(dst);
            out.push(src);
        }
        // GAP-07 新一批 R2：checked 单元素用户内存读/写（读三个操作数；`&mut out` 借用由 Ref 表达）
        Rvalue::UserReadChecked {
            slice,
            index,
            out: out_op,
            ..
        } => {
            out.push(slice);
            out.push(index);
            out.push(out_op);
        }
        Rvalue::UserWriteChecked {
            slice,
            index,
            value,
            ..
        } => {
            out.push(slice);
            out.push(index);
            out.push(value);
        }
        // GAP-07 新一批 R14：字节级批量 checked 读/写（四个操作数按读）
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
            out.push(slice);
            out.push(offset);
            out.push(len);
            out.push(buf);
        }
        // GAP-07 R29：范围算术校验（读一个地址句柄操作数）
        Rvalue::UserPtrInRange { ptr, .. } => out.push(ptr),
        Rvalue::UserSliceInRange { slice, .. } => out.push(slice),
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
        | Rvalue::VecCompact { .. }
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
                    | l_mir::FormatPart::Bool { value, .. }
                    | l_mir::FormatPart::Str { value, .. }
                    | l_mir::FormatPart::String { value, .. }
                    | l_mir::FormatPart::Char { value, .. } => out.push(value),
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
                    | l_mir::FormatPart::Bool { value, .. }
                    | l_mir::FormatPart::Str { value, .. }
                    | l_mir::FormatPart::String { value, .. }
                    | l_mir::FormatPart::Char { value, .. } => out.push(value),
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
        // OQ-U-10（R34）：Cap 生命周期（派生读 parent/read/write/off/len；撤销/查询读 cap）
        Rvalue::CapDerive {
            parent,
            read,
            write,
            off,
            len,
            ..
        } => {
            out.push(parent);
            out.push(read);
            out.push(write);
            out.push(off);
            out.push(len);
        }
        Rvalue::CapRevoke { cap, .. } | Rvalue::CapValid { cap, .. } => out.push(cap),
        Rvalue::VolatileWrite { value, .. } => out.push(value),
        Rvalue::StrToOwned { s, .. } | Rvalue::StrTryToOwned { s, .. } => out.push(s),
        Rvalue::StringFromUtf8 { bytes, .. } => out.push(bytes),
        Rvalue::StringLen { value, .. }
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::StringFree { value, .. }
        | Rvalue::VecLen { value, .. }
        | Rvalue::VecFree { value, .. } => out.push(value),
        Rvalue::StrFromString { string, .. } => out.push(string),
        Rvalue::StringPushStr { s, .. } => out.push(s),
        Rvalue::StringTryPushStr { s, .. } => out.push(s),
        Rvalue::StringTryWithCapacity { n, .. } => out.push(n),
        Rvalue::StringWithCapacity { n, .. } => out.push(n),
        Rvalue::StringReserve { additional, .. } | Rvalue::StringTryReserve { additional, .. } => {
            out.push(additional)
        }
        Rvalue::StringPushChar { ch, .. } => out.push(ch),
        Rvalue::StringTryPushChar { ch, .. } => out.push(ch),
        Rvalue::StringTruncate { new_len, .. } => out.push(new_len),
        Rvalue::StringTryTruncate { new_len, .. } => out.push(new_len),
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
        Rvalue::AssertSeq { a, b, msg, .. } => {
            out.push(a);
            out.push(b);
            if let Some(m) = msg {
                out.push(m);
            }
        }
        Rvalue::StrTrim { s, .. } => out.push(s),
        Rvalue::StrTrimStart { s, .. } | Rvalue::StrTrimEnd { s, .. } => out.push(s),
        Rvalue::StrIsCharBoundary { s, index, .. } => {
            out.push(s);
            out.push(index);
        }
        Rvalue::StrGet { s, start, end, .. } => {
            out.push(s);
            out.push(start);
            out.push(end);
        }
        Rvalue::StrFromUtf8 { bytes, .. } => out.push(bytes),
        Rvalue::StrReverse { s, .. } => out.push(s),
        Rvalue::StrReplace { s, from, to, .. } => {
            out.push(s);
            out.push(from);
            out.push(to);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            out.push(string);
            out.push(s);
        }
        Rvalue::MemReplace { value, .. } => out.push(value),
        Rvalue::MemSwap { .. } => {}
        Rvalue::VecPush { value, .. } => out.push(value),
        Rvalue::VecTryPush { value, .. } => out.push(value),
        Rvalue::VecExtend { src, .. } => out.push(src),
        // GL-11c R36：HashMap 操作数（Create 无；接收者地点不在此列）
        Rvalue::HashMapInsert { key, value, .. } => {
            out.push(key);
            out.push(value);
        }
        Rvalue::HashMapTryInsert { key, value, .. } => {
            out.push(key);
            out.push(value);
        }
        Rvalue::HashMapGet { key, .. }
        | Rvalue::HashMapContains { key, .. }
        | Rvalue::HashMapRemove { key, .. } => out.push(key),
        Rvalue::HashMapNew { .. } | Rvalue::HashMapLen { .. } | Rvalue::HashMapClear { .. } => {}
        Rvalue::HashMapWithCapacity { n, .. } => out.push(n),
        Rvalue::HashMapTryWithCapacity { n, .. } => out.push(n),
        Rvalue::HashMapReserve { additional, .. } => out.push(additional),
        Rvalue::HashMapCapacity { .. }
        | Rvalue::HashMapKeys { .. }
        | Rvalue::HashMapValues { .. }
        | Rvalue::HashMapEntries { .. }
        | Rvalue::HashMapShrinkToFit { .. } => {}
        Rvalue::HashMapGetOrInsert { key, default, .. } => {
            out.push(key);
            out.push(default);
        }
        Rvalue::HashMapTryReserve { additional, .. } => out.push(additional),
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
        Rvalue::VecTake { index, .. } | Rvalue::VecAlive { index, .. } => out.push(index),
        Rvalue::VecTruncate { new_len, .. } => out.push(new_len),
        Rvalue::VecDrain { start, end, .. } => {
            out.push(start);
            out.push(end);
        }
        Rvalue::VecSwapRemove { index, .. } => out.push(index),
        Rvalue::VecRetain { pred, .. } => out.push(pred),
        Rvalue::VecContains { value, .. }
        | Rvalue::VecPosition { value, .. }
        | Rvalue::VecBinarySearch { value, .. } => out.push(value),
        Rvalue::VecCapacity { value, .. } => out.push(value),
        Rvalue::VecReserve { additional, .. } | Rvalue::VecTryReserve { additional, .. } => {
            out.push(additional)
        }
        Rvalue::VecShrinkToFit { .. } => {}
        // 第 261 轮：`vec_sort` 原地写 Vec，没有额外只读操作数。
        Rvalue::VecSort { .. } => {}
        Rvalue::VecWithCapacity { n, .. } => out.push(n),
        Rvalue::VecTryWithCapacity { n, .. } => out.push(n),
        Rvalue::VecSlice { start, end, .. } => {
            out.push(start);
            out.push(end);
        }
        Rvalue::Alloc { size, .. } => out.push(size),
        Rvalue::AllocZeroed { size, .. } => out.push(size),
        Rvalue::Free { ptr, .. } => out.push(ptr),
    }
}

/// 写一个 place：有活跃借用就报 `E-BORROW-CONFLICT`。
/// B6-R15：局部类型是否为 `Vec<T>`（重赋值清映射/贷款判定用）。
fn local_is_vec(f: &MirFn, types: &TypeTable, local: u32) -> bool {
    f.locals
        .get(local as usize)
        .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Vec(_)))
}

/// B6-R15：局部类型是否为聚合（Struct/Tuple/Array/Enum）——聚合重赋值清旧映射/旧贷款判定用。
fn local_is_aggregate(f: &MirFn, types: &TypeTable, local: u32) -> bool {
    f.locals.get(local as usize).is_some_and(|l| {
        matches!(
            types.data(l.ty),
            l_types::TyData::Struct(_)
                | l_types::TyData::Tuple(_)
                | l_types::TyData::Array { .. }
                | l_types::TyData::Enum(_)
        )
    })
}

fn write_kind(place: &Place) -> Option<BorrowKind> {
    // 所有 Assign 的左边都是"写"，需要独占
    if place.local.0 == u32::MAX {
        return None;
    }
    Some(BorrowKind::Mut)
}

/// B5-R23：目标是否是**编译器内部局部**（`tmp`/`_`/`<for-...>`/`<for-elem*>`/`closure_tmp`/`cap`/`binding`/
/// `unbound*`/`<init-flag...>` 等）——这些是 lowering 生成、用户不可直接别名的临时，跳过 `&mut` 复制拒绝。
fn is_internal_name(f: &MirFn, place: &Place) -> bool {
    let Some(name) = f
        .locals
        .get(place.local.0 as usize)
        .map(|l| l.name.as_str())
    else {
        return true;
    };
    matches!(
        name,
        "tmp" | "_" | "cap" | "binding" | "unbound" | "unbound_enum" | "closure_tmp"
    ) || name.starts_with("<for-")
        || name.starts_with("unbound")
        || name.starts_with("<init-flag")
}

/// B5-R23：该局部类型是否「裸 `&mut T`」（直接引用且可变；不含切片/胖指针/聚合）。
fn is_mut_ref_ty(types: &TypeTable, f: &MirFn, place: &Place) -> bool {
    let Some(t) = place_ty_of(f, place) else {
        return false;
    };
    matches!(types.data(t), l_types::TyData::Ref { mutable: true, .. })
}

/// B5-R23：操作数/地点是否是**裸 `&mut` 局部**（无投影，直接 `&mut T`）。
fn is_bare_mut_ref(types: &TypeTable, f: &MirFn, place: &Place) -> bool {
    place.projections.is_empty()
        && f.locals
            .get(place.local.0 as usize)
            .is_some_and(|l| matches!(types.data(l.ty), l_types::TyData::Ref { mutable: true, .. }))
}

/// B5-R23：类型是否「含 `&mut` 引用」（用于拒绝把裸 `&mut` 局部复制进聚合字段）。
fn ty_contains_mut_ref(types: &TypeTable, ty: l_types::TyId, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    match types.data(ty) {
        l_types::TyData::Ref { mutable, inner } => {
            *mutable || ty_contains_mut_ref(types, *inner, depth + 1)
        }
        l_types::TyData::Slice(e) | l_types::TyData::Vec(e) | l_types::TyData::Box(e) => {
            ty_contains_mut_ref(types, *e, depth + 1)
        }
        l_types::TyData::Array { elem, .. } => ty_contains_mut_ref(types, *elem, depth + 1),
        l_types::TyData::Tuple(items) => items
            .iter()
            .any(|t| ty_contains_mut_ref(types, *t, depth + 1)),
        l_types::TyData::Struct(sid) => types
            .struct_def(*sid)
            .map(|d| {
                d.fields
                    .iter()
                    .any(|f| ty_contains_mut_ref(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        l_types::TyData::Enum(id) => types
            .enum_def(*id)
            .map(|d| {
                d.variants.iter().any(|v| {
                    v.fields
                        .iter()
                        .any(|t| ty_contains_mut_ref(types, *t, depth + 1))
                })
            })
            .unwrap_or(false),
        _ => false,
    }
}

/// B9-R21：**非堆聚合**（结构/元组/数组/枚举/闭包 env）是否含 `&mut` 引用——只沿值聚合递归，
/// 跳过 `Vec`/`Box`/`HashMap`/`String` 等拥有堆/移动语义的容器（`let v2 = v1` 是移动，不属本规则）。
fn ty_agg_contains_mut_ref(types: &TypeTable, ty: l_types::TyId, depth: u32) -> bool {
    if depth > 32 {
        return false;
    }
    match types.data(ty) {
        l_types::TyData::Ref { mutable: true, .. } => true,
        l_types::TyData::Ref { .. } => false,
        l_types::TyData::Array { elem, .. } => ty_agg_contains_mut_ref(types, *elem, depth + 1),
        l_types::TyData::Tuple(items) => items
            .iter()
            .any(|t| ty_agg_contains_mut_ref(types, *t, depth + 1)),
        l_types::TyData::Struct(id) => types
            .struct_def(*id)
            .map(|d| {
                d.fields
                    .iter()
                    .any(|f| ty_agg_contains_mut_ref(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        l_types::TyData::Enum(id) => types
            .enum_def(*id)
            .map(|d| {
                d.variants.iter().any(|v| {
                    v.fields
                        .iter()
                        .any(|t| ty_agg_contains_mut_ref(types, *t, depth + 1))
                })
            })
            .unwrap_or(false),
        // 闭包值复制/传递是既有语义（env 复制由闭包捕获规则专门处理）；不在此规则内。
        _ => false,
    }
}

fn collect_refs(rv: &Rvalue, out: &mut Vec<Borrow>, f: &MirFn) {
    // v1 的作用域深度固定 0：借用活到被借用者 StorageDead
    let scope = 0;

    match rv {
        // 溢出标志只是读两个操作数，不产生借用
        Rvalue::Repeat { .. } => {}
        Rvalue::GlobalAddr { .. } => {}
        Rvalue::NullPtr => {}
        Rvalue::PtrOffset { .. } => {}
        Rvalue::OverflowFlag { .. } => {}
        // GL-11c R25/R26：`box_new(x)` / `box_take(b)` 不产生借用（元素判据禁止引用/裸指针）
        Rvalue::BoxNew { .. }
        | Rvalue::BoxTryNew { .. }
        | Rvalue::BoxTake { .. }
        | Rvalue::StringFromUtf8 { .. } => {}
        // GL-04c M1：隐藏布局构造不产生借用（payload 是 Copy 纯数据）
        Rvalue::MakeHidden { .. } => {}
        // GL-04c M1：spin_lock 本身不产生新借用（`&lock` 的 Ref 已产生）
        Rvalue::SpinAcquire { .. } => {}
        Rvalue::CallOnce { .. } => {}
        Rvalue::OnceGet { .. } => {}
        // GAP-07 R27：用户地址句柄构造/取地址/切片不产生借用（只是 usize ↔ 地址的转换）
        Rvalue::UserPtrFrom { .. } | Rvalue::UserPtrAddr { .. } | Rvalue::UserSliceFrom { .. } => {}
        Rvalue::UserSliceAddr { .. } => {}
        // GAP-07 R28：显式用户内存拷贝本身不产生借用（切片操作数来自普通 `&[T]`/`&mut [T]` 借用）
        Rvalue::UserCopyIn { .. } | Rvalue::UserCopyOut { .. } => {}
        // GAP-07 新一批 R2：checked 单元素读/写本身不产生借用（`&mut out` 由 Ref 表达）
        Rvalue::UserReadChecked { .. } | Rvalue::UserWriteChecked { .. } => {}
        Rvalue::UserReadBytesChecked { .. } | Rvalue::UserWriteBytesChecked { .. } => {}
        // GAP-07 R29：范围算术校验不产生借用
        Rvalue::UserPtrInRange { .. } | Rvalue::UserSliceInRange { .. } => {}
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
        // 2027-01-03 GL-11c R12：取枚举 payload 字段共享引用——等同对被匹配 place 的共享借用
        // （`&*m`），绑定局部持有该共享借用，后续写被借根由既有事实检查拒绝。
        Rvalue::EnumPayloadRef { place, .. } => out.push(Borrow::new(
            place.local.0,
            path_of(place),
            BorrowKind::Shared,
            scope,
            local_name(f, place.local.0),
        )),
        Rvalue::Binary { lhs, rhs, .. } | Rvalue::BinaryUnchecked { lhs, rhs, .. } => {
            collect_operand_refs(lhs, out, f);
            collect_operand_refs(rhs, out, f);
        }
        Rvalue::EnumEq { a, b, .. } => {
            collect_operand_refs(a, out, f);
            collect_operand_refs(b, out, f);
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
                    | l_mir::FormatPart::Bool { value, .. }
                    | l_mir::FormatPart::Str { value, .. }
                    | l_mir::FormatPart::String { value, .. }
                    | l_mir::FormatPart::Char { value, .. } => collect_operand_refs(value, out, f),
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
                    | l_mir::FormatPart::Bool { value, .. }
                    | l_mir::FormatPart::Str { value, .. }
                    | l_mir::FormatPart::String { value, .. }
                    | l_mir::FormatPart::Char { value, .. } => collect_operand_refs(value, out, f),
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
        // OQ-U-10（R34）：Cap 生命周期操作数里的引用（`&parent` / `&cap`）要登记借用事实
        Rvalue::CapDerive {
            parent,
            read,
            write,
            off,
            len,
            ..
        } => {
            collect_operand_refs(parent, out, f);
            collect_operand_refs(read, out, f);
            collect_operand_refs(write, out, f);
            collect_operand_refs(off, out, f);
            collect_operand_refs(len, out, f);
        }
        Rvalue::CapRevoke { cap, .. } | Rvalue::CapValid { cap, .. } => {
            collect_operand_refs(cap, out, f)
        }
        Rvalue::VolatileRead { .. } => {}
        Rvalue::VolatileWrite { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::StrToOwned { s, .. } | Rvalue::StrTryToOwned { s, .. } => {
            collect_operand_refs(s, out, f)
        }
        Rvalue::StringLen { value, .. }
        | Rvalue::StringCapacity { value, .. }
        | Rvalue::StringFree { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::StrFromString { string, .. } => collect_operand_refs(string, out, f),
        Rvalue::StringPushStr { s, .. } => collect_operand_refs(s, out, f),
        Rvalue::StringTryPushStr { s, .. } => collect_operand_refs(s, out, f),
        Rvalue::StringTryWithCapacity { n, .. } => collect_operand_refs(n, out, f),
        Rvalue::StringWithCapacity { n, .. } => collect_operand_refs(n, out, f),
        Rvalue::StringReserve { additional, .. } | Rvalue::StringTryReserve { additional, .. } => {
            collect_operand_refs(additional, out, f)
        }
        Rvalue::StringPushChar { ch, .. } => collect_operand_refs(ch, out, f),
        Rvalue::StringTryPushChar { ch, .. } => collect_operand_refs(ch, out, f),
        Rvalue::StringTruncate { new_len, .. } => collect_operand_refs(new_len, out, f),
        Rvalue::StringTryTruncate { new_len, .. } => collect_operand_refs(new_len, out, f),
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
        Rvalue::AssertSeq { a, b, msg, .. } => {
            collect_operand_refs(a, out, f);
            collect_operand_refs(b, out, f);
            if let Some(m) = msg {
                collect_operand_refs(m, out, f);
            }
        }
        Rvalue::StrTrim { s, .. } => collect_operand_refs(s, out, f),
        Rvalue::StrTrimStart { s, .. } | Rvalue::StrTrimEnd { s, .. } => {
            collect_operand_refs(s, out, f)
        }
        Rvalue::StrIsCharBoundary { s, index, .. } => {
            collect_operand_refs(s, out, f);
            collect_operand_refs(index, out, f);
        }
        Rvalue::StrGet { s, start, end, .. } => {
            collect_operand_refs(s, out, f);
            collect_operand_refs(start, out, f);
            collect_operand_refs(end, out, f);
        }
        Rvalue::StrFromUtf8 { bytes, .. } => collect_operand_refs(bytes, out, f),
        Rvalue::StrReverse { s, .. } => collect_operand_refs(s, out, f),
        Rvalue::StrReplace { s, from, to, .. } => {
            collect_operand_refs(s, out, f);
            collect_operand_refs(from, out, f);
            collect_operand_refs(to, out, f);
        }
        Rvalue::StringEqStr { string, s, .. } => {
            collect_operand_refs(string, out, f);
            collect_operand_refs(s, out, f);
        }
        Rvalue::VecLen { value, .. } | Rvalue::VecFree { value, .. } => {
            collect_operand_refs(value, out, f)
        }
        // place 语义的 Vec 内建不登记借用（v1 借用是词法的；登记会把连续 push 判成冲突）
        Rvalue::MemReplace { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::MemSwap { .. } => {}
        Rvalue::VecPush { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::VecTryPush { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::VecExtend { src, .. } => collect_operand_refs(src, out, f),
        // GL-11c R36：HashMap（key/value 是标量操作数；接收者地点不产生借用事实）
        Rvalue::HashMapNew { .. } | Rvalue::HashMapLen { .. } | Rvalue::HashMapClear { .. } => {}
        Rvalue::HashMapWithCapacity { n, .. } => collect_operand_refs(n, out, f),
        Rvalue::HashMapTryWithCapacity { n, .. } => collect_operand_refs(n, out, f),
        Rvalue::HashMapReserve { additional, .. } => collect_operand_refs(additional, out, f),
        Rvalue::HashMapCapacity { .. }
        | Rvalue::HashMapKeys { .. }
        | Rvalue::HashMapValues { .. }
        | Rvalue::HashMapEntries { .. }
        | Rvalue::HashMapShrinkToFit { .. } => {}
        Rvalue::HashMapGetOrInsert { key, default, .. } => {
            collect_operand_refs(key, out, f);
            collect_operand_refs(default, out, f);
        }
        Rvalue::HashMapTryReserve { additional, .. } => collect_operand_refs(additional, out, f),
        Rvalue::HashMapInsert { key, value, .. } => {
            collect_operand_refs(key, out, f);
            collect_operand_refs(value, out, f);
        }
        Rvalue::HashMapTryInsert { key, value, .. } => {
            collect_operand_refs(key, out, f);
            collect_operand_refs(value, out, f);
        }
        Rvalue::HashMapGet { key, .. }
        | Rvalue::HashMapContains { key, .. }
        | Rvalue::HashMapRemove { key, .. } => collect_operand_refs(key, out, f),
        Rvalue::VecGet { index, .. } => collect_operand_refs(index, out, f),
        Rvalue::VecPop { .. } => {}
        Rvalue::VecTake { index, .. } | Rvalue::VecAlive { index, .. } => {
            collect_operand_refs(index, out, f)
        }
        Rvalue::VecCompact { .. } => {}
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
        Rvalue::VecContains { value, .. }
        | Rvalue::VecPosition { value, .. }
        | Rvalue::VecBinarySearch { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::VecCapacity { value, .. } => collect_operand_refs(value, out, f),
        Rvalue::VecReserve { additional, .. } | Rvalue::VecTryReserve { additional, .. } => {
            collect_operand_refs(additional, out, f)
        }
        Rvalue::VecShrinkToFit { .. } => {}
        Rvalue::VecWithCapacity { n, .. } => collect_operand_refs(n, out, f),
        Rvalue::VecTryWithCapacity { n, .. } => collect_operand_refs(n, out, f),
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
        Rvalue::AllocZeroed { size, .. } => collect_operand_refs(size, out, f),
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

/// B8-R17：两条投影路径是否互不相交（互不为前缀；`[a]` 与 `[b]` disjoint；`[]` 与 `[b]` 相交）。
fn paths_disjoint(a: &[Segment], b: &[Segment]) -> bool {
    let n = a.len().min(b.len());
    a[..n] != b[..n]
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
