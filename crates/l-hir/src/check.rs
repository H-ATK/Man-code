//! 类型检查：给每个 `HirExpr` 填上 `ty`。
//!
//! 规则来自 [`docs/l0/03-type-system.md`]：
//!
//! - **只认完全相等**（unify），外加**字面量落位**这唯一的隐式转换
//! - 字面量超出目标范围 → **报错**（不是截断）
//! - 符号性是类型的属性，检查结果里带着（后续 codegen 查表）
//! - **不猜**：拿不到类型就报错，不用 `unwrap_or(i64)` 这类兜底

use std::collections::HashMap;

use l_frontend::ast::BinOp;
use l_frontend::{codes, Diagnostic, Span};
use l_types::{TyData, TyId, TypeTable};

use crate::hir::*;

pub fn check(hir: &mut Hir, types: &mut TypeTable) -> Vec<Diagnostic> {
    let impls = hir.impls.clone();
    let inherent_impls = hir.inherent_impls.clone();
    let assoc_fns = hir.assoc_fns.clone();
    let traits = hir.traits.clone();
    let mut checker = Checker {
        types,
        impls,
        inherent_impls,
        assoc_fns,
        traits,
        diags: Vec::new(),
        locals: HashMap::new(),
        muts: HashMap::new(),
        fn_rets: Vec::new(),
        current_ret: TyId(0),
        fn_sigs: Vec::new(),
        fn_flags: Vec::new(),
        fn_unsafe: Vec::new(),
        unsafe_depth: 0,
        in_user_domain: false,
        current_fn_span: l_frontend::Span::empty(0),
        asm_allowed_without_unsafe: false,
        asm_rsp_allowed: false,
        pending_closures: Vec::new(),
        closure_start: hir.closure_start,
        static_ptr_coercion: false,
        static_muts: hir.statics.iter().map(|s| s.mutable).collect(),
        const_tys: hir.consts.iter().map(|c| c.ty).collect(),
        place_ctx: false,
        guard_depth: 0,
        locked_locals: Vec::new(),
        cs_depth: 0,
    };

    // 先记下所有函数签名（调用点要查）
    for f in &hir.fns {
        checker
            .fn_sigs
            .push((f.params.iter().map(|p| p.ty).collect(), f.ret));
        checker.fn_rets.push(f.ret);
        checker.fn_flags.push((f.is_decl, f.blocking, f.no_alloc));
        checker.fn_unsafe.push(f.is_unsafe);
    }

    // 再检查函数体与常量。
    // D67 S3：先查顶层函数（其中的闭包表达式会登记闭包的 env/捕获类型），
    // 应用后再按 FnId 顺序检查闭包函数体（外层闭包先于内层）。
    let closure_start = hir.closure_start;
    let (top, closures) = hir.fns.split_at_mut(closure_start);
    for f in top.iter_mut() {
        checker.check_fn(f);
    }
    let mut next = 0usize;
    while next < closures.len() {
        checker.apply_pending_closures(closures);
        checker.check_fn(&mut closures[next]);
        next += 1;
    }
    checker.apply_pending_closures(closures);

    // GL-11a：`static`/`static mut` 的初值也必须按声明类型检查。
    // 之前只在 lowering 里看初值的形状（Int/Bool/Repeat(0)），
    // `static X: i64 = true` 能过 `--check`，到 codegen 才发错 IR（P0 形状）。
    // 第 266 轮（待修 GL-11a 遗留）：`infer(带期望类型)` 返回 `None` 时不能静默跳过 `expect`
    // （`static B: bool = 0` 曾在 check 放过、到 lower 才报 E-UNSUPPORTED）；改为调用
    // `fallback_init_mismatch` 按字面量默认类型补 `E-TYPE-MISMATCH`。
    for s in &mut hir.statics {
        let declared = s.ty;
        let before = checker.diags.len();
        // B2-R26：static 初值（含数组元素/结构体字段）期间放行 `&T → *const T`（期望 `*const T` 吸收）。
        checker.static_ptr_coercion = true;
        let actual = checker.infer(&mut s.init, Some(declared));
        checker.static_ptr_coercion = false;
        // B2-R25（GL-11a/GAP-28）：非零指针静态初值——`static mut P: *const T = &(*B)[i]` /
        // `= &(*X).a` 的初值类型是 `&T`，与 `*const T` 做一次**仅限 static 初值**的 `&T → *const T`
        // 强转（与 `= N` 的 `*const T` 形态共同组成非零指针初始化；`*mut` 仍不支持非零）。
        let coerced = match actual {
            Some(a) if a != declared && checker.ptr_from_ref_coercion(a, declared) => {
                s.init.ty = Some(declared);
                true
            }
            _ => false,
        };
        if !coerced {
            match actual {
                Some(actual) => checker.expect(actual, declared, s.init.span, "static 初值"),
                None => checker.fallback_init_mismatch(&s.init, declared, "static 初值", before),
            }
        }
    }

    // 常量值（同样：None 不能静默放过——`const B: bool = 0` 未读也要在 check 报 E-TYPE-MISMATCH）
    for c in &mut hir.consts {
        let declared = c.ty;
        let before = checker.diags.len();
        // B2-R27：`const P: *const T = &(*B)[i]` / `&(*X).a` 同样放行 `&T → *const T`。
        checker.static_ptr_coercion = true;
        let actual = checker.infer(&mut c.value, Some(declared));
        checker.static_ptr_coercion = false;
        match actual {
            Some(actual) => checker.expect(actual, declared, c.value.span, "常量初值"),
            None => checker.fallback_init_mismatch(&c.value, declared, "常量初值", before),
        }
    }

    checker.diags
}

/// 第 266 轮（待修 GL-11a 遗留）：表达式是否“纯由整数字面量组成”（无变量/无后缀/无调用）。
/// 这类表达式的类型完全由期望类型决定：`let x: i64 = 2 + 3`、`const N: i64 = 2 + 3`、
/// `2 + 3 * 4`、`-1 + 2`；`2 + n`（有变量）不算，仍走“谁不是字面量就以谁的类型为准”。
fn is_int_lit_expr(e: &HirExpr) -> bool {
    match &e.kind {
        HirExprKind::Int { suffix: None, .. } => true,
        HirExprKind::Unary {
            op: UnOp::Neg,
            expr,
        } => is_int_lit_expr(expr),
        HirExprKind::Binary { op, lhs, rhs } => {
            matches!(
                op,
                BinOp::Add
                    | BinOp::Sub
                    | BinOp::Mul
                    | BinOp::Div
                    | BinOp::Rem
                    | BinOp::BitAnd
                    | BinOp::BitOr
                    | BinOp::BitXor
                    | BinOp::Shl
                    | BinOp::Shr
            ) && is_int_lit_expr(lhs)
                && is_int_lit_expr(rhs)
        }
        _ => false,
    }
}

/// 第 266 轮（待修 GL-11a 遗留）：表达式是否“纯由浮点字面量组成”（无变量/无后缀/无调用）。
/// 例：`let f: f32 = 1.0 + 2.0`、`-1.0 * 2.0`。
fn is_float_lit_expr(e: &HirExpr) -> bool {
    match &e.kind {
        HirExprKind::Float { suffix: None, .. } => true,
        HirExprKind::Unary {
            op: UnOp::Neg,
            expr,
        } => is_float_lit_expr(expr),
        HirExprKind::Binary { op, lhs, rhs } => {
            matches!(
                op,
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
            ) && is_float_lit_expr(lhs)
                && is_float_lit_expr(rhs)
        }
        _ => false,
    }
}

struct Checker<'a> {
    types: &'a mut TypeTable,
    /// D65：impl 表（方法调用的静态分派目标）
    impls: Vec<HirImpl>,
    /// D65 S4：固有 impl（方法调用优先于 trait impl）
    inherent_impls: Vec<HirInherentImpl>,
    /// D65 S5：关联函数（`Ty::new(...)`）
    assoc_fns: Vec<HirAssocFn>,
    /// D67 S3：trait 表（`&dyn Trait` 方法调用查表用）
    traits: Vec<HirTrait>,
    /// D67 S3：闭包表达式处填的元数据（env 类型 / 捕获项类型 / env 指针参数类型），
    /// 顶层函数检查完后应用到闭包 `HirFn` 上，再检查闭包函数体。
    pending_closures: Vec<(u32, TyId, Vec<TyId>, TyId)>,
    /// D67 S3：`hir.fns` 里闭包函数的起始下标（FnId 映射用）
    closure_start: usize,
    /// B2-R26/R27（GL-11a/GAP-28）：正在检查 **static / const 初值**（含聚合元素/字段）——此期间
    /// `&T` 可被期望类型 `*const T` 吸收（指针聚合/字段初值、`const P: *const T = &(*B)[i]`；
    /// 普通表达式不自动强转）。
    static_ptr_coercion: bool,
    /// B2-R29：各 `static` 是否 `mut`（`&mut (*X)` / `&mut (*X).f` / `&mut (*B)[i]` 的根检查：
    /// 不可变 `static` 不能取 `&mut`——否则写只读全局是静默错值/UB）。
    static_muts: Vec<bool>,
    diags: Vec<Diagnostic>,
    /// 局部变量 → 类型
    locals: HashMap<LocalId, TyId>,
    /// 局部变量 → 是否 `let mut`
    muts: HashMap<LocalId, bool>,
    fn_rets: Vec<TyId>,
    current_ret: TyId,
    fn_sigs: Vec<(Vec<TyId>, TyId)>,
    /// GL-04c M1（B14-R24）：`(is_decl, blocking, no_alloc)`（按 FnId 索引；call_once init 检查用）
    fn_flags: Vec<(bool, bool, bool)>,
    /// 2027-01-03 GL-11c R12：按 FnId 索引的函数是否声明为 `unsafe fn`（调用点检查）。
    fn_unsafe: Vec<bool>,
    /// `unsafe` 嵌套深度：>0 时跳过域限制（借用/类型检查照旧）
    unsafe_depth: u32,
    /// 当前函数是否在 user 域（`#[domain(user)]`）
    in_user_domain: bool,
    /// 当前函数的位置：unsafe 语句节点没有自己的 span，拿它兜底报诊断
    current_fn_span: l_frontend::Span,
    /// 当前函数是否属于「天然 unsafe」上下文（unsafe fn / #[naked] / #[interrupt]）
    asm_allowed_without_unsafe: bool,
    /// `asm!` 是否允许出现 RSP/RBP 约束。只有 `#[naked]` 放行（D40）：
    /// 普通函数/`unsafe fn`/中断处理函数都不许碰栈/帧指针。
    asm_rsp_allowed: bool,
    /// GL-11a：`const` 的声明类型表（下标 = `ConstId`）。
    /// 常量初值的类型在 resolve 阶段已确定；读常量时直接查表，
    /// 不再返回 `None` 让 `let x = N` 报 `E-INFER-AMBIGUOUS`。
    const_tys: Vec<TyId>,
    /// B5-R5（GAP-03）：**地点上下文**——`&v[i]`/`&mut v[i]`/`v[i].field`/`v[i].method()`/嵌套 `v[i][j]` 的
    /// 基/操作数允许 `Vec<S>` 非 Copy 元素（只取地点/读 Copy/借用，不按值搬出）；值位置仍 `E-UNSUPPORTED`。
    place_ctx: bool,
    /// GL-04c M1（B14-R19；SL-3）：当前存活的 SpinGuard 数量（`let` 绑定 → 块结束；guard 内禁调用/分配/嵌套/CS）
    guard_depth: usize,
    /// GL-04c M1（B14-R23；SL-2）：已被 `spin_lock(&l)` 锁定的本地 lock id（guard 存活期间不可再被使用/移动/借用；块结束恢复）
    locked_locals: Vec<u32>,
    /// GL-04c M1（B14-R30；SL-6/OC-4）：当前存活的 CriticalSection 令牌数（`let cs: CriticalSection = critical_section_enter()` → 块结束；CS 期间禁 spin_lock/call_once）
    cs_depth: usize,
}

impl Checker<'_> {
    /// D67 S3：把闭包表达式的类型信息应用到闭包 `HirFn`（env 参数/捕获项类型）。
    fn apply_pending_closures(&mut self, closures: &mut [HirFn]) {
        let pending = std::mem::take(&mut self.pending_closures);
        for (fn_id, env_ty, cap_tys, env_ptr) in pending {
            let Some(slot) = (fn_id as usize).checked_sub(self.closure_start) else {
                continue;
            };
            let Some(f) = closures.get_mut(slot) else {
                continue;
            };
            f.env_ty = Some(env_ty);
            if let Some(env_local) = f.env_param {
                for p in f.params.iter_mut() {
                    if p.local == env_local {
                        p.ty = env_ptr;
                    }
                }
            }
            for (cap, ty) in f.captures.iter_mut().zip(cap_tys) {
                cap.ty = ty;
            }
        }
    }

    fn check_fn(&mut self, f: &mut HirFn) {
        self.locals.clear();
        self.muts.clear();
        // GL-04c M1（B14-R23）：每个函数独立——guard 深度与已锁定本地重置
        self.guard_depth = 0;
        self.locked_locals.clear();
        self.cs_depth = 0;
        self.in_user_domain = f.is_user_domain;
        self.current_fn_span = f.span;
        // 规划 D40 / P0-15：`asm!` 要求 unsafe 上下文。
        // 三种函数天然就是 unsafe 上下文：`unsafe fn`、`#[naked]`、`#[interrupt]`。
        self.asm_allowed_without_unsafe =
            f.is_unsafe || f.interrupt.is_some() || f.attrs.iter().any(|a| a == "naked");
        // D40：只有 `#[naked]` 允许 RSP/RBP 约束；`unsafe fn` 仍不许。
        self.asm_rsp_allowed = f.attrs.iter().any(|a| a == "naked");
        for param in &f.params {
            self.locals.insert(param.local, param.ty);
            // 参数一律不可变（L 目前没有 `mut p: T` 的写法）
            self.muts.insert(param.local, false);
        }
        // D67 S3：捕获闭包 body 里的捕获局部 ← env 字段（类型由闭包表达式处填好）
        for cap in &f.captures {
            self.locals.insert(cap.local, cap.ty);
            self.muts.insert(cap.local, false);
        }
        self.current_ret = f.ret;

        // GAP-01：v1 没有生命周期，**返回引用一律拒绝**（保守规则，见 10 章 §5.2）。
        // 否则 `fn f() -> &i64 { let x = 1; return &x }` 会返回悬垂引用；
        // 目标形态（1.x）：允许"返回参数派生的引用"，需要生命周期/borrowck 支持。
        if !f.is_decl && self.ty_contains_ref(f.ret) {
            self.diags.push(
                Diagnostic::error(
                    codes::BORROW_ESCAPE,
                    f.span,
                    "函数不能返回引用（含结构体/枚举/容器/闭包里的引用）：v1 没有生命周期，无法证明引用在调用者那里仍然有效",
                )
                .with_help("返回引用指向的值（复制/移动出来），或在 1.x 生命周期支持后再返回引用"),
            );
        }

        if f.is_decl {
            return;
        }
        self.check_block(&mut f.body);
        // 2027-01-02 GL-04a（D68-R9）：`#[no_alloc]` 函数不得拥有/析构自定义 Drop 类型
        // （自定义析构可能分配；编译器内建 String/Vec 的“只释放不分配”析构不受此限）。
        if f.no_alloc {
            if let Some(ty) = self
                .locals
                .values()
                .copied()
                .find(|ty| type_has_user_drop(self.types, *ty, 0))
            {
                self.diags.push(
                    Diagnostic::error(
                        codes::UNSUPPORTED,
                        f.span,
                        format!(
                            "`#[no_alloc]` 函数不能拥有/析构自定义 Drop 类型 `{}`（自定义析构可能调用分配器；D68-R9）",
                            self.type_name(ty)
                        ),
                    )
                    .with_help(
                        "移除该局部/参数，或去掉 `#[no_alloc]`；不要把自定义 Drop 类型带进 no_alloc 函数",
                    ),
                );
            }
        }

        // 返回类型非 `()` 且没有显式 return：报错（不猜）
        let ret = f.ret;
        if !matches!(self.types.data(ret), TyData::Unit | TyData::Never) {
            let has_return = block_returns(&f.body);
            if !has_return {
                self.diags.push(
                    Diagnostic::error(
                        codes::MISSING_RETURN,
                        f.span,
                        format!("函数 `{}` 声明了返回类型，但没有 `return`", f.name),
                    )
                    .with_help("在末尾补 `return ...`，或把返回类型改成 `()`"),
                );
            }
        }
    }

    fn check_block(&mut self, block: &mut HirBlock) {
        // GL-04c M1（B14-R19）：guard 存活按块计——进入块保存，离开块恢复（guard 作用域 = 所在块）
        let saved_guard = self.guard_depth;
        let saved_locked = self.locked_locals.len();
        let saved_cs = self.cs_depth;
        for stmt in &mut block.stmts {
            self.check_stmt(stmt);
        }
        if let Some(tail) = &mut block.tail {
            // GL-04f（GAP-19 条件 2）：块尾值规则——v1 所有块都是语句位（函数/闭包用显式 `return`；
            // `if` 只能作语句、不是表达式），块尾表达式的值不会成为函数/分支返回值 → 必须为
            // `()` 或 `!`；否则是静默丢弃值，报 `E-BLOCK-TAIL`（err on discard，不猜）。
            let tail_ty = self.infer(tail, None);
            if let Some(t) = tail_ty {
                if !matches!(self.types.data(t), TyData::Unit | TyData::Never) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::BLOCK_TAIL,
                            tail.span,
                            "块尾表达式的值会被丢弃：块尾必须是 `()` 或 `!`（不写隐式返回值）",
                        )
                        .with_help(
                            "函数/闭包请显式 `return ...`；只想丢弃值就写成语句（如 `let _ = expr`），或让块尾返回 `()`",
                        ),
                    );
                }
            }
        }
        self.guard_depth = saved_guard;
        self.locked_locals.truncate(saved_locked);
        self.cs_depth = saved_cs;
    }

    /// GL-04f（GAP-19 条件 3）：`let ... else` 的 else 块是否必发散（保守判定）：
    /// 尾表达式类型 `!`，或最后一条语句必发散（`return`/`break`/`continue`、其内的嵌套块、
    /// 两侧都发散的 `if`、`unsafe`/`unchecked` 块、类型 `!` 的语句表达式/去糖块）。
    fn block_diverges(&self, block: &HirBlock) -> bool {
        if let Some(t) = &block.tail {
            return matches!(t.ty, Some(ty) if matches!(self.types.data(ty), TyData::Never));
        }
        block.stmts.last().is_some_and(|s| self.stmt_diverges(s))
    }

    fn stmt_diverges(&self, s: &HirStmt) -> bool {
        match s {
            HirStmt::Return(_) | HirStmt::Break | HirStmt::Continue => true,
            HirStmt::Unsafe { body } | HirStmt::Unchecked { body } => self.block_diverges(body),
            HirStmt::If {
                then,
                otherwise: Some(o),
                ..
            } => self.block_diverges(then) && self.stmt_diverges(o),
            HirStmt::If {
                cond,
                then,
                otherwise: None,
            } if matches!(cond.kind, HirExprKind::Bool(true)) => self.block_diverges(then),
            HirStmt::Semi(e) => {
                matches!(e.ty, Some(ty) if matches!(self.types.data(ty), TyData::Never))
                    || matches!(&e.kind, HirExprKind::Block(b) if self.block_diverges(b))
            }
            _ => false,
        }
    }

    fn check_stmt(&mut self, stmt: &mut HirStmt) {
        match stmt {
            HirStmt::Let {
                local,
                name,
                mutable,
                ty,
                init,
            } => {
                let mutable = *mutable;
                let declared = *ty;
                let diags_before = self.diags.len();
                let mut actual = match init {
                    Some(expr) => self.infer(expr, declared),
                    None => None,
                };
                // B5-R4（GAP-03）：`let q: &T = r`（`r: &mut T`）→ 共享重借用（R3 实参之外的 let 位置）。
                // B5-R12：`let s: &[T] = &a`（`&[T; N]`）/`let t: &str = &s`（`&String`）——unsized 强转与实参位置一致。
                if let (Some(expr), Some(d)) = (init.as_mut(), declared) {
                    let mut coerced = self.coerce_ref_to_slice(expr, d);
                    coerced |= self.coerce_ref_string_to_str(expr, d);
                    coerced |= self.coerce_mut_ref_to_shared(expr, d);
                    if coerced {
                        actual = Some(d);
                    }
                }
                // B2-R6：元组解构合成临时名 `__man_tup$<id>_<arity>`——校验「模式元数 == 元组元数」；
                // 非元组值给出清晰错误（字段读的「这个类型没有字段」可能作为后续噪声再出现）。
                if let Some(arity) = name
                    .strip_prefix("__man_tup$")
                    .and_then(|rest| rest.split_once('_'))
                    .and_then(|(_, a)| a.parse::<usize>().ok())
                {
                    if let (Some(t), Some(init_expr)) = (actual, init.as_ref()) {
                        // `&`/`Box` 元组解构：字段读自动解引用一层（`let (a, b) = &t`；Copy 元素合法，
                        // owned 元素在字段读处报 `E-MOVE-OUT-OF-REF`）；元数按内层元组/元组结构体校验。
                        // B2-R8：元组结构体（字段名恰为 "0".."n-1"）也按位置解构（`let (a, b) = Pair(1, 2)`）。
                        let tuple_items = tuple_like_items(self.types, t);
                        match tuple_items {
                            Some(items) => {
                                if items.len() != arity {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            init_expr.span,
                                            format!(
                                                "元组模式有 {arity} 项，却匹配 `{}`（{} 项）",
                                                display_type(self.types, t),
                                                items.len()
                                            ),
                                        )
                                        .with_help("元组解构模式的项数必须与元组值的项数一致"),
                                    );
                                }
                            }
                            None => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        init_expr.span,
                                        format!(
                                            "元组模式（{arity} 项）需要元组值/元组结构体（或 `&`/`Box` 元组），却得到 `{}`",
                                            display_type(self.types, t)
                                        ),
                                    )
                                    .with_help("`let (a, b) = ...` 的右侧必须是元组或元组结构体；单值请写 `let a = ...`"),
                                );
                            }
                        }
                    }
                }
                // D1/INV-06：`let b = a`（`a: Cap<T>`）会把能力复制一份
                if let Some(init_expr) = init.as_ref() {
                    self.forbid_cap_copy(init_expr, "`let` 会复制它");
                }
                // `let s = "x=@x"`：Format 不能存——要用户显式写 format(...)
                if let (Some(t), Some(init_expr)) = (actual, init.as_ref()) {
                    if matches!(self.types.data(t), TyData::Format) {
                        self.diags.push(
                            Diagnostic::error(
                                codes::FORMAT_NEEDS_FORMAT,
                                init_expr.span,
                                "含 `@` 的字面量是 `Format`，不能直接存",
                            )
                            .with_help("要保存请写 `format(\"x=@x\")`（显式分配）"),
                        );
                    }
                }

                // 初值已经报过错 → 不要再补一条"没有类型"，那是噪声
                let already_diagnosed = self.diags.len() > diags_before;

                let final_ty = match (declared, actual) {
                    (Some(d), Some(a)) => {
                        self.expect(
                            a,
                            d,
                            init.as_ref().unwrap().span,
                            &format!("`{name}` 的初始值"),
                        );
                        d
                    }
                    (Some(d), None) => d,
                    (None, Some(a)) => self.default_type(a),
                    (None, None) if already_diagnosed => self.types.never(),
                    (None, None) => match init.as_ref() {
                        // 有初值但推断不出类型（例如空数组 `[]`）：
                        // 按规划 §3.8，**不猜**，报「歧义」而不是「没有初值」。
                        Some(expr) => {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::INFER_AMBIGUOUS,
                                    expr.span,
                                    format!("推断不出 `{name}` 的类型：初始值没有类型"),
                                )
                                .with_help(
                                    "给初始值一个类型上下文，例如 `let a: [u8; 0] = []`；\
                                     Man 不做隐式转换、不猜类型",
                                ),
                            );
                            self.types.never()
                        }
                        // 真没有初值也没有类型：这是另一回事，别混成一种错。
                        None => {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::MISSING_TYPE,
                                    Span::empty(0),
                                    format!("`{name}` 既没有类型标注也没有初始值"),
                                )
                                .with_help("写成 `let x: T = ...`"),
                            );
                            self.types.never()
                        }
                    },
                };

                // 23 章 SYN-2/SYN-3（第 153 轮）：令牌类型（或含令牌的聚合）**必须带初值**。
                // 否则 `let cs: CriticalSection` 是一个未初始化令牌，`&cs` 就能绕过
                // `Shared<T>` 的令牌门控（普通标量的未初始化是 GAP-04 的另一问题）。
                if init.is_none() && self.types.contains_critical_section(final_ty) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            Span::empty(0),
                            format!(
                                "`{name}` 含 `CriticalSection` 令牌，必须初始化（不能声明未初始化令牌）"
                            ),
                        )
                        .with_help(
                            "写成 `let cs = critical_section_enter()`；令牌只能由它产生，不能复制/伪造",
                        ),
                    );
                }
                // 22 章 GAP-07（第 157 轮）：能力（或含能力的聚合）**必须带初值**——
                // 未初始化的 `let c: Cap<Mmio<u32>>` 的 `&c`/按值使用就是伪造能力。
                if init.is_none() && self.types.contains_cap(final_ty) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            Span::empty(0),
                            format!(
                                "`{name}` 含 `Cap` 能力，必须初始化（不能声明未初始化的能力）"
                            ),
                        )
                        .with_help(
                            "能力只能由参数/工厂/`cap_from_mmio(addr)`（unsafe）产生；写成 `let c: Cap<Mmio<u32>> = cap_from_mmio(addr)` 或用函数参数",
                        ),
                    );
                }

                if local.0 != u32::MAX {
                    self.locals.insert(*local, final_ty);
                    self.muts.insert(*local, mutable);
                }
                if let Some(expr) = init {
                    // 把落位结果写回表达式（字面量在声明处定型）
                    if expr.ty.is_none() {
                        expr.ty = Some(final_ty);
                    }
                }
                // GL-04c M1（B14-R19；SL-3）：`let [mut] g = ... SpinGuard<T>` → 记录 guard 存活（到本块结束）
                if matches!(self.types.data(final_ty), TyData::SpinGuard(_)) {
                    self.guard_depth += 1;
                }
                // GL-04c M1（B14-R30；SL-6/OC-4）：CS 令牌存活（到本块结束）→ CS 期间禁 spin_lock/call_once
                if self.types.contains_critical_section(final_ty) {
                    self.cs_depth += 1;
                }
            }

            HirStmt::Assign { place, value } => {
                // B5-R7（GAP-03）：赋值左边按地点上下文（`v[i] = S(...)` 非 Copy 元素整体写允许；旧值由
                // lowering `drop_old_for_assign` 通用 Drop-place 析构；RHS 仍值上下文 → `v[i] = v[j]` 搬出拒绝）。
                let place_ty = self.infer_place(place);
                let mut value_ty = self.infer(value, place_ty);
                // B5-R4（GAP-03）：`q = r`（`q: &T`、`r: &mut T`）→ 共享重借用（赋值位置；含字段赋值）。
                // B5-R12：`s = &a`（`&[T; N]`→`&[T]`）/`t = &s`（`&String`→`&str`）与 let/实参一致。
                if let Some(pt) = place_ty {
                    let mut coerced = self.coerce_ref_to_slice(value, pt);
                    coerced |= self.coerce_ref_string_to_str(value, pt);
                    coerced |= self.coerce_mut_ref_to_shared(value, pt);
                    if coerced {
                        value_ty = Some(pt);
                    }
                }
                self.forbid_cap_copy(value, "赋值会复制它");

                if let (Some(pt), Some(vt)) = (place_ty, value_ty) {
                    self.expect(vt, pt, value.span, "赋值的右值");
                }

                // 左边必须是可写的位置，且是可变的
                match self.assign_target_mutability(place) {
                    PlaceMut::Yes => {}
                    PlaceMut::No(reason) => {
                        self.diags.push(
                            Diagnostic::error(codes::ASSIGN_IMMUTABLE, place.span, reason)
                                .with_help("要修改就用 `let mut` 声明，或用 `*mut T` 指针"),
                        );
                    }
                    PlaceMut::NotAPlace => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::NOT_A_PLACE,
                                place.span,
                                "赋值左边必须是变量、字段、下标或解引用",
                            )
                            .with_help("例如 `x = 1`、`p.x = 1`、`(*p) = 1`"),
                        );
                    }
                }
            }

            HirStmt::AssignOp { place, op, value } => {
                let place_ty = self.infer(place, None);
                let value_ty = self.infer(value, place_ty);
                self.forbid_cap_copy(value, "复合赋值会复制它");

                if let (Some(pt), Some(vt)) = (place_ty, value_ty) {
                    // 结果必须能写回 place 的类型（`i32 += i64` 要报，不静默截断）
                    if let Some(result) = self.binary(*op, pt, vt, value.span) {
                        self.expect(result, pt, value.span, "复合赋值的结果");
                    }
                }

                match self.assign_target_mutability(place) {
                    PlaceMut::Yes => {}
                    PlaceMut::No(reason) => {
                        self.diags.push(
                            Diagnostic::error(codes::ASSIGN_IMMUTABLE, place.span, reason)
                                .with_help("要修改就用 `let mut` 声明，或用 `*mut T` 指针"),
                        );
                    }
                    PlaceMut::NotAPlace => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::NOT_A_PLACE,
                                place.span,
                                "复合赋值左边必须是变量、字段、下标或解引用",
                            )
                            .with_help("例如 `x += 1`、`p.x += 1`、`(*p) += 1`"),
                        );
                    }
                }
            }

            HirStmt::Semi(expr) => {
                let ty = self.infer(expr, None);
                // 有返回值的调用被丢弃：Man 的老毛病，这里显式报错
                if let Some(t) = ty {
                    if !matches!(self.types.data(t), TyData::Unit | TyData::Never)
                        && matches!(expr.kind, HirExprKind::Call { .. })
                    {
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNUSED_RESULT,
                                expr.span,
                                "这个调用有返回值，但结果被丢弃了",
                            )
                            .with_help("用 `let` 接住，或去掉分号让它成为块尾值"),
                        );
                    }
                }
            }

            HirStmt::Unsafe { body } => {
                // 规划 D39（10 章 §5.3）：**user 域禁止 `unsafe`**。
                // `unsafe { }` 不能用来绕过域限制——要直接操作硬件就得移到 kernel 域。
                // 报完仍然进入 unsafe 上下文，避免同一个块里再刷一串"域违规"噪声。
                if self.in_user_domain {
                    self.diags.push(
                        Diagnostic::error(
                            codes::DOMAIN_VIOLATION,
                            self.current_fn_span,
                            "user 域不能使用 `unsafe`",
                        )
                        .with_help("`unsafe` 不能绕过域限制；需要裸指针/asm 请把函数标成 `#[domain(kernel)]`"),
                    );
                }
                // 只放开域限制；借用检查/类型检查照常
                self.unsafe_depth += 1;
                self.check_block(body);
                self.unsafe_depth -= 1;
            }

            HirStmt::Unchecked { body } => {
                // 只影响代码生成的溢出假设；域/借用/类型检查照常。
                self.check_block(body);
            }

            HirStmt::If {
                cond,
                then,
                otherwise,
            } => {
                let ty = self.infer(cond, None);
                let bool_ty = self.types.bool();
                if let Some(t) = ty {
                    self.expect(t, bool_ty, cond.span, "`if` 的条件");
                }
                self.check_block(then);
                if let Some(other) = otherwise {
                    self.check_stmt(other);
                }
            }

            // GL-04f（GAP-19 条件 3）：`let P = e else { ... }`——成功时绑定进入当前作用域，
            // 失败时 else 块必须发散（否则拒绝）。模式检查与 `match` 同口径（单层：`_`/变体/字面量）；
            // v1 边界：else 的 owned 载荷绑定显式拒绝（不静默；用 `match`）。
            HirStmt::LetElse {
                pat,
                scrutinee,
                guard,
                else_block,
            } => {
                let scrutinee_ty = self.infer(scrutinee, None);
                let pat_span = scrutinee.span;
                if let Some(scrutinee_ty) = scrutinee_ty {
                    let enum_eid = match self.types.data(scrutinee_ty).clone() {
                        TyData::Enum(eid) => Some(eid),
                        _ => None,
                    };
                    let variants: Vec<(String, Vec<TyId>)> = enum_eid
                        .and_then(|eid| self.types.enum_def(eid))
                        .map(|def| {
                            def.variants
                                .iter()
                                .map(|v| (v.name.clone(), v.fields.clone()))
                                .collect()
                        })
                        .unwrap_or_default();
                    // prelude 模式（`Option::Some(v)`/`Result::Ok(v)`，或 `Some(v)` 形式）→ 变体模式。
                    let resolved = if let HirArmPat::PreludeVariant {
                        enum_name,
                        variant,
                        bindings,
                        ..
                    } = &*pat
                    {
                        Some((enum_name.clone(), variant.clone(), bindings.clone()))
                    } else {
                        None
                    };
                    if let Some((enum_name, variant, bindings)) = resolved {
                        if !self.prelude_instance_of(scrutinee_ty, &enum_name) {
                            self.diags.push(Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                pat_span,
                                format!("模式 `{enum_name}::…` 与实际类型不符"),
                            ));
                        } else if let Some(idx) = self.types.variant_index(scrutinee_ty, &variant) {
                            *pat = HirArmPat::Variant {
                                enum_ty: scrutinee_ty,
                                index: idx as u32,
                                bindings,
                            };
                        } else {
                            self.diags.push(Diagnostic::error(
                                codes::VARIANT_UNKNOWN,
                                pat_span,
                                format!("`{enum_name}` 没有变体 `{variant}`"),
                            ));
                        }
                    }
                    match &mut *pat {
                        HirArmPat::Wild => {}
                        HirArmPat::PreludeVariant { .. } => {}
                        HirArmPat::Variant {
                            enum_ty,
                            index,
                            bindings,
                        } => {
                            if enum_eid.is_none() {
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    pat_span,
                                    "枚举变体模式只能用于枚举类型的 `let ... else`",
                                ));
                            } else {
                                let (ety, idx) = (*enum_ty, *index);
                                if ety != scrutinee_ty {
                                    self.mismatch(ety, scrutinee_ty, pat_span, "模式里的枚举");
                                }
                                let fields = variants
                                    .get(idx as usize)
                                    .map(|(_, f)| f.clone())
                                    .unwrap_or_default();
                                if bindings.len() != fields.len() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::WRONG_ARITY,
                                            pat_span,
                                            format!(
                                                "这个变体有 {} 个字段，模式里绑定了 {} 个",
                                                fields.len(),
                                                bindings.len()
                                            ),
                                        )
                                        .with_help("单元变体不用写括号"),
                                    );
                                }
                                for (local, ty) in bindings.iter().zip(fields.iter()) {
                                    if let Some(local) = local {
                                        if self.types.data(*ty).needs_drop(self.types) {
                                            self.diags.push(
                                                Diagnostic::error(
                                                    codes::UNSUPPORTED,
                                                    pat_span,
                                                    "`let ... else` 暂不支持绑定 owned 载荷（String/Vec/Box 等）；用 `match` 或按值 `if let`",
                                                )
                                                .with_help(
                                                    "改写成 `match e { E::V(s) => { ... }, _ => { return ... } }`",
                                                ),
                                            );
                                        }
                                        self.locals.insert(*local, *ty);
                                        self.muts.insert(*local, false);
                                    }
                                }
                            }
                        }
                        HirArmPat::Lit {
                            kind,
                            ty: pat_ty,
                            value,
                        } => {
                            if enum_eid.is_some() {
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    pat_span,
                                    "枚举 `let ... else` 里不能用字面量模式（用变体名）",
                                ));
                            } else {
                                match kind {
                                    crate::hir::HirArmLit::Int {
                                        value: raw,
                                        suffix,
                                        negative,
                                    } => {
                                        let target = match suffix.as_deref() {
                                            Some(sfx) => self.scalar_from_suffix(sfx),
                                            None => scrutinee_ty,
                                        };
                                        if target != scrutinee_ty {
                                            self.mismatch(
                                                target,
                                                scrutinee_ty,
                                                pat_span,
                                                "模式里的整数字面量",
                                            );
                                        } else if let TyData::Int { signed, bits } =
                                            *self.types.data(scrutinee_ty)
                                        {
                                            let tname = self.type_name(scrutinee_ty);
                                            if *negative && !signed {
                                                self.diags.push(Diagnostic::error(
                                                    codes::LITERAL_RANGE,
                                                    pat_span,
                                                    format!(
                                                        "负数字面量 `-{raw}` 不能匹配无符号类型 `{tname}`"
                                                    ),
                                                ));
                                            } else if *negative {
                                                let limit = 1u64 << (bits - 1);
                                                if *raw > limit {
                                                    self.diags.push(Diagnostic::error(
                                                        codes::LITERAL_RANGE,
                                                        pat_span,
                                                        format!(
                                                            "字面量 `-{raw}` 超出 `{tname}` 的范围"
                                                        ),
                                                    ));
                                                }
                                            } else {
                                                self.check_literal_range(
                                                    *raw,
                                                    scrutinee_ty,
                                                    pat_span,
                                                    false,
                                                );
                                            }
                                            let mask = if bits >= 64 {
                                                u64::MAX
                                            } else {
                                                (1u64 << bits) - 1
                                            };
                                            *pat_ty = scrutinee_ty;
                                            *value = if *negative {
                                                (0u64.wrapping_sub(*raw)) & mask
                                            } else {
                                                *raw & mask
                                            };
                                        }
                                    }
                                    crate::hir::HirArmLit::Bool(b) => {
                                        let want = self.types.bool();
                                        if scrutinee_ty != want {
                                            self.mismatch(
                                                want,
                                                scrutinee_ty,
                                                pat_span,
                                                "模式里的 `bool` 字面量",
                                            );
                                        } else {
                                            *pat_ty = want;
                                            *value = u64::from(*b);
                                        }
                                    }
                                    crate::hir::HirArmLit::Char(c) => {
                                        let want = self.types.char();
                                        if scrutinee_ty != want {
                                            self.mismatch(
                                                want,
                                                scrutinee_ty,
                                                pat_span,
                                                "模式里的 `char` 字面量",
                                            );
                                        } else {
                                            *pat_ty = want;
                                            *value = *c as u32 as u64;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                // GL-04f（2027-01-02）：守卫可读模式绑定；类型必须 bool，false 走 else。
                if let Some(guard) = guard {
                    let bool_ty = self.types.bool();
                    if let Some(got) = self.infer(guard, Some(bool_ty)) {
                        if got != bool_ty {
                            self.mismatch(got, bool_ty, guard.span, "`let ... else` 守卫");
                        }
                    }
                }
                // else 块：必须发散（失败路径不得落到后续语句）。
                self.check_block(else_block);
                if !self.block_diverges(else_block) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            pat_span,
                            "`let ... else` 的 else 块必须发散（以 `return`/`break`/`continue` 结尾，或尾表达式类型为 `!`）",
                        )
                        .with_help(
                            "在 else 块末尾写 `return ...` / `break` / `continue`；不要让它落回后续语句",
                        ),
                    );
                }
            }

            HirStmt::While { cond, body } => {
                let ty = self.infer(cond, None);
                let bool_ty = self.types.bool();
                if let Some(t) = ty {
                    self.expect(t, bool_ty, cond.span, "`while` 的条件");
                }
                self.check_block(body);
            }

            HirStmt::For {
                local,
                start,
                end,
                body,
            } => {
                // 终点先推断，再用它当起点的期望类型：`for i in 0..n`（n: usize）里
                // 字面量 `0` 必须落成 usize，不能默认 i32 后跟 n 不匹配。
                let end_ty = self.infer(end, None);
                let start_ty = match end_ty {
                    Some(t) => self.infer(start, Some(t)),
                    None => self.infer(start, None),
                };
                if let (Some(s), Some(e)) = (start_ty, end_ty) {
                    self.expect(s, e, start.span, "`for` 范围的起点与终点");
                }
                let iter_ty = end_ty.or(start_ty);
                if let Some(t) = iter_ty {
                    if matches!(self.types.data(t), TyData::Int { .. }) {
                        self.locals.insert(*local, t);
                        self.muts.insert(*local, false);
                    } else {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                start.span,
                                "`for` 的 v1 范围只支持整数（`a..b`）",
                            )
                            .with_help(
                                "循环变量是整数；数组/切片遍历与自定义迭代器不在 v1 范围，\
                                 请用 `while` + 下标",
                            ),
                        );
                    }
                }
                self.check_block(body);
            }

            HirStmt::ForEach { local, iter, body } => {
                let iter_ty = self.infer(iter, None);
                // GAP-03 新批 R17（第十刀）：for 借用遍历——
                //  · `&Vec<T>` → 元素 `&T`；`&mut Vec<T>` → 元素 `&mut T`（含非 Copy 元素；Vec 引用为新形态）；
                //  · `&[T;N]`/`&[T]`：Copy 元素保持旧「元素复制」（x: T，兼容）；非 Copy → `&T`；
                //  · `&mut [T;N]`/`&mut [T]`：Copy 元素保持旧复制（x: T，兼容）；非 Copy → `&mut T`；
                //  · 值遍历（`v`/`arr`/切片值）：仍仅 Copy 元素（元素复制；非 Copy 拒绝并提示借用遍历）。
                // B2-R24（GL-11c）：**Box 链自动解引用**——`for x in b`（b: Box<Vec<T>>/Box<[T;N]>/Box<Box<...>>）
                // 与 `&b`/`&mut b`（Ref 内 Box 链）按剥 Box 后的基础容器（Vec/Array/Slice）套用上面同一套规则：
                // 值 Box 链 = 元素复制（仅 Copy）；`&Box<Vec<T>>` → &T；`&mut Box<Vec<T>>` → &mut T；
                // `&Box<[T;N]>`/`&mut Box<[T;N]>`：Copy → 复制（兼容），非 Copy → &T/&mut T。
                let mut elem: Option<TyId> = None;
                let mut mode: u8 = 0; // 0=复制（x: T） 1=共享引用（x: &T） 2=可变引用（x: &mut T）
                if let Some(t) = iter_ty {
                    let mut base = t;
                    while let TyData::Box(inner) = self.types.data(base).clone() {
                        base = inner;
                    }
                    let mut is_ref = false;
                    let mut mutable = false;
                    if let TyData::Ref { mutable: m, inner } = self.types.data(base).clone() {
                        is_ref = true;
                        mutable = m;
                        base = inner;
                        while let TyData::Box(inner) = self.types.data(base).clone() {
                            base = inner;
                        }
                    }
                    match self.types.data(base).clone() {
                        TyData::Slice(e) | TyData::Array { elem: e, .. } | TyData::Vec(e) => {
                            elem = Some(e);
                            if is_ref {
                                if matches!(self.types.data(base), TyData::Vec(_)) {
                                    mode = if mutable { 2 } else { 1 };
                                } else {
                                    // Copy 元素：`&arr`/`&mut arr`/`&[T]`/`&mut [T]`/`&Box<[T;N]>` 保持旧「元素复制」
                                    // （x: T，兼容）；非 Copy：& → &T，&mut → &mut T。
                                    mode = if element_copyable(self.types, e, 0) {
                                        0
                                    } else if mutable {
                                        2
                                    } else {
                                        1
                                    };
                                }
                            } else if matches!(self.types.data(base), TyData::Vec(_))
                                && !element_copyable(self.types, e, 0)
                            {
                                // 2027-01-02 GL-11a：值 Vec 的 owned 元素消费式遍历（逐元素移出并清空 Vec）。
                                mode = 3;
                            }
                        }
                        TyData::HashMap { .. } => {
                            // 2027-01-01 GL-11c：HashMap 直接 for-each——快照式键值对迭代（`for (k, v) in m`/
                            // `&m`/`&mut m`/Box 链）：元素固定 `(i64, i64)`、按值复制、不消费/不借用 m；
                            // 先经 `hashmap_entries(m)` 生成 owned Vec 快照再遍历（循环体内改 m 安全）。
                            let _ = self.check_hashmap_first_cut(base, iter.span);
                            let i64_ty = self.types.i64();
                            let pair_ty = self.types.tuple(vec![i64_ty, i64_ty]);
                            // 预先登记快照 `Vec<(i64, i64)>`：lower 期 TypeTable 只读，按 existing_vec 取用。
                            let _ = self.types.vec_ty(pair_ty);
                            elem = Some(pair_ty);
                            // mode 保持 0：快照复制，(k, v) 均为 i64。
                        }
                        _ => {}
                    }
                }
                match elem {
                    Some(e) => {
                        if mode == 0 && !element_copyable(self.types, e, 0) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    iter.span,
                                    format!(
                                        "`for x in xs` 的值遍历是元素复制，元素类型 `{}` 不是 Copy（也不是无所有权的纯数据枚举/结构体）；v1 的 for-each 是元素复制，暂不支持含所有权/引用元素",
                                        display_type(self.types, e)
                                    ),
                                )
                                .with_help(
                                    "改为借用遍历：`for x in &v`（x: `&T`）或 `for x in &mut v`（x: `&mut T`）；\
                                     Box 链写 `for x in &b`/`&mut b`（b: Box<Vec<T>>/Box<[T;N]>）；\
                                     或 `for i in 0..len` 用下标/`vec_pop`/`vec_remove` 处理 owned 元素；\
                                     元组解构 `for (a, b) in xs` 要求元素可复制（如 `(i64, i64)`/`Pair(i64, i64)`）——含 owned 字段请用下标/`&v` 单变量借用",
                                ),
                            );
                        }
                        // Copy `&arr`/`&[T]`、`&mut arr`/`&mut [T]`：保留旧 copy 语义（x: T，兼容）；
                        // 非 Copy 或 Vec 引用：x = &T / &mut T（借用遍历）。
                        let bind = match mode {
                            1 => self.types.reference(false, e),
                            2 => self.types.reference(true, e),
                            _ => e,
                        };
                        self.locals.insert(*local, bind);
                        self.muts.insert(*local, false);
                    }
                    None => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                iter.span,
                                "`for x in xs` 只能遍历切片、数组、`Vec<T>` 或 `HashMap<i64, i64>`（以及它们的引用 `&v`/`&mut v`/`&arr`/`&mut arr`/`&[T]`；B2-R24 起含 Box 链：`for x in b`/`&b`/`&mut b`，b: Box<Vec<T>>/Box<[T;N]>/Box<HashMap<i64, i64>>/Box<Box<...>>；HashMap 为快照式键值对迭代）",
                            )
                            .with_help(
                                "切片/数组：`xs: &[T]`、`&[T; N]` 或数组值；Vec：`for x in &v`/`&mut v`；\
                                 Box 链：`for x in &b`/`&mut b`（b: Box<Vec<T>>/Box<[T;N]>）或 `for x in b`（Copy 元素）；\
                                 HashMap：`for (k, v) in m`/`&m`/`&mut m`（快照式，键值对 `(i64, i64)` 按值复制；循环内可改 m）；\
                                 整数范围遍历写 `for i in 0..n`",
                            ),
                        );
                    }
                }
                self.check_block(body);
            }

            HirStmt::Loop { body } => self.check_block(body),

            HirStmt::Return(value) => {
                let expected = self.current_ret;
                match value {
                    Some(expr) => {
                        // 注意顺序：先 infer 才有 `expr.ty`，`forbid_cap_copy` 靠它判断
                        let actual = self.infer(expr, Some(expected));
                        self.forbid_cap_copy(expr, "返回值会复制它");
                        if let Some(actual) = actual {
                            self.expect(actual, expected, expr.span, "返回值");
                        }
                    }
                    None => {
                        if !matches!(self.types.data(expected), TyData::Unit | TyData::Never) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::MISSING_RETURN,
                                    Span::empty(0),
                                    "函数有返回类型，`return` 后面不能空着",
                                )
                                .with_help("补上返回值，或把返回类型改成 `()`"),
                            );
                        }
                    }
                }
            }

            HirStmt::Break | HirStmt::Continue | HirStmt::Error => {}
        }
    }

    // ------------------------------------------------------------------
    // 推断
    // ------------------------------------------------------------------

    /// 推断表达式类型；`expected` 用于字面量落位。
    /// 推导表达式类型，并**保证把结果写回 `expr.ty`**。
    ///
    /// `infer_inner` 里有若干 `return`（例如指针算术分支），它们会跳过函数末尾的
    /// `expr.ty = ty`。嵌套表达式（`(p + i) + j`）的内层因此拿不到注解，
    /// 降级阶段会直接失败（见测试 I-16）。包装层负责补齐这一写回。
    /// B10-R6（GL-04a）：drop 实参可为「直接局部」或「自有聚合（Struct/Tuple）的字段链」（非经引用/Box/下标/解引用/临时）。
    /// 2027-01-01 GL-04a：自有地点路径——局部 / 自有聚合字段 / 数组元素链（不含临时聚合、解引用、经引用）。
    /// 用于 `drop(a[0])` 的基：仅 `a`/`p.a`/`b.a`/`a[0]` 这类自有地点，临时值数组 `mk().a[0]` 仍拒。
    fn is_owned_place_path(&self, e: &HirExpr) -> bool {
        match &e.kind {
            HirExprKind::Local(_) => true,
            HirExprKind::Field { base, .. } | HirExprKind::Index { base, .. } => {
                self.is_owned_place_path(base)
            }
            _ => false,
        }
    }

    fn is_drop_place(&self, e: &HirExpr) -> bool {
        // B11-R2（R70；GL-04a）：临时自有聚合值/其字段可 `drop`（Rust 允：`drop(P(..).s)`、`drop(P(..))`、
        // `drop(string_from(..))`）；B11-R3 起经 Box 字段（`drop(b.s)`/`drop(p.b.s)`）允许；2027-01-01 起自有数组
        // 字面量下标元素（`drop(a[0])`/`drop(a[0].s)`/嵌套）允许；仍拒解引用非 Box（`drop(*r)`；E0507）、经引用字段
        // （`drop(r.s)`；E0507）、Vec/切片/动态或 const 名下标/临时聚合数组元素。
        if matches!(
            e.kind,
            HirExprKind::Call { .. }
                | HirExprKind::Tuple { .. }
                | HirExprKind::ArrayLit { .. }
                | HirExprKind::Repeat { .. }
                | HirExprKind::Variant { .. }
        ) {
            return true;
        }
        match &e.kind {
            HirExprKind::Local(_) => true,
            HirExprKind::Field { base, .. } => {
                // B11-R3（R71；GL-04a）：**经 Box 字段**的 drop（`drop(p.b.s)` / `drop(b.s)`；Rust 允——
                // Box 解引用可移出字段；R6 起保守拒 E-DROP-REF）。Box(inner) 的 inner 为 Struct/Tuple
                // 且 base 本身是合法 drop place（直接/自有字段/临时 Box）→ 允许（lowering 的 Box 字段
                // 移出/部分移动已支持：R6 后 `let s: String = p.b.s` 可运行）。
                let base_ty = base.ty.map(|t| self.types.data(t));
                let base_owned_agg = base_ty.is_some_and(|d| {
                    matches!(d, l_types::TyData::Struct(_) | l_types::TyData::Tuple(_))
                });
                let base_box_agg = base_ty.is_some_and(|d| match d {
                    l_types::TyData::Box(inner) => matches!(
                        self.types.data(*inner),
                        l_types::TyData::Struct(_) | l_types::TyData::Tuple(_)
                    ),
                    _ => false,
                });
                (base_owned_agg || base_box_agg)
                    && (self.is_drop_place(base)
                        || matches!(
                            base.kind,
                            HirExprKind::Call { .. }
                                | HirExprKind::Tuple { .. }
                                | HirExprKind::ArrayLit { .. }
                                | HirExprKind::Repeat { .. }
                                | HirExprKind::Variant { .. }
                        ))
            }
            // B11-R4（R72；GL-04a）：**Box 解引用移动** `drop(*b)`（`b: Box<T>` 自有局部/字段/临时 Box；Rust 允——
            // Box 特殊 DerefMove：移出并释放 Box）。仅限被解引用表达式类型为 `Box(_)` 且其为合法 drop place；
            // `&mut T`/`&T` 解引用仍拒（Rust E0507；既有 E-DROP-REF）。
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr,
            } => {
                expr.ty
                    .is_some_and(|t| matches!(self.types.data(t), l_types::TyData::Box(_)))
                    && self.is_drop_place(expr)
            }
            // 2027-01-01 GL-04a：**数组元素 drop**（`drop(a[0])`/`drop(a[0].s)`/嵌套 `drop(a[0][1])`）——
            // 仅自有数组地点（局部/自有聚合字段/数组元素/Box 字段内数组）+ 常量整数下标；元素级 move/drop
            // 由既有地点跟踪/析构路径处理（`let s = a[0]` 已支持）。Vec/切片/动态下标/临时数组/引用解引用仍拒。
            HirExprKind::Index { base, index } => {
                let base_is_array = base
                    .ty
                    .is_some_and(|t| matches!(self.types.data(t), l_types::TyData::Array { .. }));
                let const_index = matches!(index.kind, HirExprKind::Int { .. });
                let base_is_place = self.is_owned_place_path(base);
                base_is_array && const_index && base_is_place && self.is_drop_place(base)
            }
            _ => false,
        }
    }

    /// 2027-01-02 GL-11i：沿 Box 自动解引用剥壳后，该类型是否实现用户 `Drop`。
    fn ty_has_user_drop_through_box(&self, ty: l_types::TyId) -> bool {
        let mut t = ty;
        while let l_types::TyData::Box(inner) = *self.types.data(t) {
            t = inner;
        }
        self.types.has_user_drop(t)
    }

    /// `drop(e)` 的实参是否是“从实现用户 `Drop` 的类型的内部移出字段/元素”——
    /// 如 `drop(i.s)`、`drop(p.a.s)`、`drop(arr[0].s)`；整体 `drop(i)`、`drop(p.a)` 不命中。
    fn drop_moves_out_of_user_drop(&self, e: &HirExpr) -> bool {
        match &e.kind {
            HirExprKind::Field { base, .. } | HirExprKind::Index { base, .. } => {
                base.ty
                    .is_some_and(|t| self.ty_has_user_drop_through_box(t))
                    || self.drop_moves_out_of_user_drop(base)
            }
            _ => false,
        }
    }

    /// GL-08（2027-01-02）：host std 运行时内建的 `&str` 参数检查（允许 `&str`/`&String`，与 `str_*` 同口径）。
    fn check_std_str_arg(&mut self, arg: &mut HirExpr, str_ref: TyId, what: &str) {
        let a = self.infer(arg, Some(str_ref));
        if a.is_some() {
            self.coerce_ref_string_to_str(arg, str_ref);
            if let Some(t) = arg.ty {
                if !self.is_str_ref_like(t) {
                    self.mismatch(t, str_ref, arg.span, what);
                }
            }
        }
    }

    /// GL-08/GL-11i（2027-01-02）：文件 API 的句柄参数——接受 `&mut File`（RAII 文件）或
    /// 裸 i64（`stdin()`/`stdout()`/`stderr()` 的过渡句柄）；其他类型报 E-TYPE-MISMATCH。
    fn check_file_or_i64_arg(
        &mut self,
        arg: &mut HirExpr,
        file_ref: TyId,
        i64_ty: TyId,
        what: &str,
    ) {
        if let Some(t) = self.infer(arg, None) {
            if t != i64_ty && t != file_ref {
                self.mismatch(t, file_ref, arg.span, what);
            }
        }
    }

    /// GL-08（2027-01-02）：host std 运行时内建调用（`Callee::Lib{lib:"std", name:"模块.函数"}`）
    /// 的类型检查。表内 API 按固定签名定型；表外（未知名字）按普通库函数处理（类型未知 None）。
    fn check_std_runtime_call(
        &mut self,
        name: &str,
        args: &mut [HirExpr],
        span: l_frontend::Span,
    ) -> Option<TyId> {
        let string_ty = self.types.string_ty();
        let str_inner = self.types.str_ty();
        let str_ref = self.types.reference(false, str_inner);
        let bool_ty = self.types.bool();
        let i64_ty = self.types.i64();
        let never_ty = self.types.never();
        match name {
            "env.var" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::var` 需要 1 个参数：`std::env::var(name: &str) -> Option<String>`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::env::var 的名字参数");
                }
                Some(option_ty_for(self.types, string_ty))
            }
            "fs.read_to_string" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read_to_string` 需要 1 个参数：`std::fs::read_to_string(path: &str) -> Option<String>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::read_to_string 的路径参数",
                    );
                }
                Some(option_ty_for(self.types, string_ty))
            }
            "fs.read_to_string_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read_to_string_result` 需要 1 个参数：`std::fs::read_to_string_result(path: &Path) -> Result<String, Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::read_to_string_result 的路径参数",
                    );
                }
                // codegen 复用 `__man_std_fs_read_to_string`（写 Option<String> out）。
                let _ = option_ty_for(self.types, string_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, string_ty, error_ty))
            }
            "fs.read_dir" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read_dir` 需要 1 个参数：`std::fs::read_dir(path: &str) -> Option<Vec<String>>`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::read_dir 的路径参数");
                }
                let vec_ty = self.types.vec_ty(string_ty);
                Some(option_ty_for(self.types, vec_ty))
            }
            "fs.read_dir_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read_dir_result` 需要 1 个参数：`std::fs::read_dir_result(path: &Path) -> Result<Vec<String>, Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::read_dir_result 的路径参数",
                    );
                }
                let vec_ty = self.types.vec_ty(string_ty);
                // codegen 复用 `__man_std_fs_read_dir`（写 Option<Vec<String>> out）。
                let _ = option_ty_for(self.types, vec_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, vec_ty, error_ty))
            }
            "fs.write_string" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::write_string` 需要 2 个参数：`std::fs::write_string(path: &str, text: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::write_string 的路径参数",
                    );
                    self.check_std_str_arg(
                        &mut args[1],
                        str_ref,
                        "std::fs::write_string 的文本参数",
                    );
                }
                Some(bool_ty)
            }
            "fs.write_string_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::write_string_result` 需要 2 个参数：`std::fs::write_string_result(path: &Path, text: &str) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::write_string_result 的路径参数",
                    );
                    self.check_std_str_arg(
                        &mut args[1],
                        str_ref,
                        "std::fs::write_string_result 的文本参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "time.unix_seconds" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::time::unix_seconds` 不需要参数：`std::time::unix_seconds() -> i64`",
                    ));
                }
                Some(i64_ty)
            }
            "process.exit" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::process::exit` 需要 1 个参数：`std::process::exit(code: i64) -> !`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::process::exit 的退出码");
                }
                Some(never_ty)
            }
            "env.set_var" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::set_var` 需要 2 个参数：`std::env::set_var(name: &str, value: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::env::set_var 的名字参数");
                    self.check_std_str_arg(&mut args[1], str_ref, "std::env::set_var 的值参数");
                }
                Some(bool_ty)
            }
            "fs.remove" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::remove` 需要 1 个参数：`std::fs::remove(path: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::remove 的路径参数");
                }
                Some(bool_ty)
            }
            "fs.remove_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::remove_result` 需要 1 个参数：`std::fs::remove_result(path: &Path) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::remove_result 的路径参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "fs.rename" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::rename` 需要 2 个参数：`std::fs::rename(from: &str, to: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::rename 的源路径参数");
                    self.check_std_str_arg(&mut args[1], str_ref, "std::fs::rename 的目标路径参数");
                }
                Some(bool_ty)
            }
            "fs.rename_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::rename_result` 需要 2 个参数：`std::fs::rename_result(from: &Path, to: &Path) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::rename_result 的源路径参数",
                    );
                    self.check_std_str_arg(
                        &mut args[1],
                        str_ref,
                        "std::fs::rename_result 的目标路径参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "fs.copy" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::copy` 需要 2 个参数：`std::fs::copy(from: &str, to: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::copy 的源路径参数");
                    self.check_std_str_arg(&mut args[1], str_ref, "std::fs::copy 的目标路径参数");
                }
                Some(bool_ty)
            }
            "fs.copy_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::copy_result` 需要 2 个参数：`std::fs::copy_result(from: &Path, to: &Path) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::copy_result 的源路径参数",
                    );
                    self.check_std_str_arg(
                        &mut args[1],
                        str_ref,
                        "std::fs::copy_result 的目标路径参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "io.print" | "io.eprint" => {
                let what = if name == "io.print" {
                    "std::io::print"
                } else {
                    "std::io::eprint"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(text: &str) -> bool`"),
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, &format!("{what} 的文本参数"));
                }
                Some(bool_ty)
            }
            "env.remove_var" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::remove_var` 需要 1 个参数：`std::env::remove_var(name: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::env::remove_var 的名字参数",
                    );
                }
                Some(bool_ty)
            }
            "fs.append_string" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::append_string` 需要 2 个参数：`std::fs::append_string(path: &str, text: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::append_string 的路径参数",
                    );
                    self.check_std_str_arg(
                        &mut args[1],
                        str_ref,
                        "std::fs::append_string 的文本参数",
                    );
                }
                Some(bool_ty)
            }
            "fs.append_string_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::append_string_result` 需要 2 个参数：`std::fs::append_string_result(path: &Path, text: &str) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::append_string_result 的路径参数",
                    );
                    self.check_std_str_arg(
                        &mut args[1],
                        str_ref,
                        "std::fs::append_string_result 的文本参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "fs.exists" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::exists` 需要 1 个参数：`std::fs::exists(path: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::exists 的路径参数");
                }
                Some(bool_ty)
            }
            "time.sleep_ms" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::time::sleep_ms` 需要 1 个参数：`std::time::sleep_ms(ms: i64) -> bool`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::time::sleep_ms 的毫秒数");
                }
                Some(bool_ty)
            }
            "fs.create_dir" | "fs.remove_dir" => {
                let what = if name == "fs.create_dir" {
                    "std::fs::create_dir"
                } else {
                    "std::fs::remove_dir"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(path: &str) -> bool`"),
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, &format!("{what} 的路径参数"));
                }
                Some(bool_ty)
            }
            "fs.create_dir_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::create_dir_result` 需要 1 个参数：`std::fs::create_dir_result(path: &Path) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::create_dir_result 的路径参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "fs.remove_dir_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::remove_dir_result` 需要 1 个参数：`std::fs::remove_dir_result(path: &Path) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::remove_dir_result 的路径参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "time.unix_millis" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::time::unix_millis` 不需要参数：`std::time::unix_millis() -> i64`",
                    ));
                }
                Some(i64_ty)
            }
            "env.current_dir" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::current_dir` 不需要参数：`std::env::current_dir() -> Option<String>`",
                    ));
                }
                Some(option_ty_for(self.types, string_ty))
            }
            "env.vars" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::vars` 不需要参数：`std::env::vars() -> Vec<(String, String)>`",
                    ));
                }
                let pair_ty = self.types.tuple(vec![string_ty, string_ty]);
                Some(self.types.vec_ty(pair_ty))
            }
            "env.set_current_dir" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::set_current_dir` 需要 1 个参数：`std::env::set_current_dir(path: &str) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::env::set_current_dir 的路径参数",
                    );
                }
                Some(bool_ty)
            }
            "io.ok_result" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::ok_result` 不需要参数：`std::io::ok_result() -> Result<(), Error>`",
                    ));
                }
                let unit_ty = self.types.unit();
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "io.flush" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::flush` 不需要参数：`std::io::flush() -> bool`",
                    ));
                }
                Some(bool_ty)
            }
            "io.stdout" | "io.stderr" | "io.stdin" => {
                let what = if name == "io.stdout" {
                    "std::io::stdout"
                } else if name == "io.stderr" {
                    "std::io::stderr"
                } else {
                    "std::io::stdin"
                };
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!(
                            "`{what}` 不需要参数：`{what}() -> 句柄`（v1 与 `File` 同为 i64 句柄）"
                        ),
                    ));
                }
                Some(i64_ty)
            }
            "io.last_error" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::last_error` 不需要参数：`std::io::last_error() -> IoError`",
                    ));
                }
                Some(i64_ty)
            }
            "io.error_from_last" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::error_from_last` 不需要参数：`std::io::error_from_last() -> Error`",
                    ));
                }
                Some(io_error_ty_for(self.types))
            }
            "io.error_message" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::error_message` 需要 1 个参数：`std::io::error_message(code: IoError) -> Option<String>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::io::error_message 的错误码");
                }
                Some(option_ty_for(self.types, string_ty))
            }
            "io.error_from_code" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::error_from_code` 需要 1 个参数：`std::io::error_from_code(code: IoError) -> Error`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::io::error_from_code 的错误码");
                }
                Some(io_error_ty_for(self.types))
            }
            "io.read_line" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::read_line` 不需要参数：`std::io::read_line() -> Option<String>`",
                    ));
                }
                Some(option_ty_for(self.types, string_ty))
            }
            "io.write_all" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::write_all` 需要 2 个参数：`std::io::write_all(file: &mut File, data: &[u8]) -> bool`",
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        "std::io::write_all 的句柄参数",
                    );
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(false, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(t, want, args[1].span, "std::io::write_all 的字节数据参数");
                        }
                    }
                }
                Some(bool_ty)
            }
            "fs.read" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read` 需要 1 个参数：`std::fs::read(path: &str) -> Option<Vec<u8>>`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::read 的路径参数");
                }
                let u8_ty = self.types.u8();
                let vec_u8_ty = self.types.vec_ty(u8_ty);
                Some(option_ty_for(self.types, vec_u8_ty))
            }
            "fs.read_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read_result` 需要 1 个参数：`std::fs::read_result(path: &Path) -> Result<Vec<u8>, Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::read_result 的路径参数",
                    );
                }
                let u8_ty = self.types.u8();
                let vec_u8_ty = self.types.vec_ty(u8_ty);
                // codegen 复用 `__man_std_fs_read_bytes`（写 Option<Vec<u8>>）；即使只调用
                // `read_result`，也要登记该 Option 布局类型。
                let _ = option_ty_for(self.types, vec_u8_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, vec_u8_ty, error_ty))
            }
            "fs.write" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::write` 需要 2 个参数：`std::fs::write(path: &str, data: &[u8]) -> bool`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::write 的路径参数");
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(false, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(t, want, args[1].span, "std::fs::write 的字节数据参数");
                        }
                    }
                }
                Some(bool_ty)
            }
            "fs.write_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::write_result` 需要 2 个参数：`std::fs::write_result(path: &Path, data: &[u8]) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::write_result 的路径参数",
                    );
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(false, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(
                                t,
                                want,
                                args[1].span,
                                "std::fs::write_result 的字节数据参数",
                            );
                        }
                    }
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "fs.open" | "fs.create" => {
                let what = if name == "fs.open" {
                    "std::fs::open"
                } else {
                    "std::fs::create"
                };
                let open_with_mode = name == "fs.open" && args.len() == 2;
                let arity_ok = if name == "fs.open" {
                    args.len() == 1 || args.len() == 2
                } else {
                    args.len() == 1
                };
                if !arity_ok && name == "fs.open" {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::open` 需要 1 或 2 个参数：`std::fs::open(path: &Path) -> Option<File>` / `std::fs::open(path: &Path, mode: OpenMode) -> Option<File>`",
                    ));
                } else if !arity_ok {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(path: &Path) -> Option<File>`"),
                    ));
                }
                if arity_ok {
                    self.check_std_str_arg(&mut args[0], str_ref, &format!("{what} 的路径参数"));
                }
                if open_with_mode {
                    let mode_ty = open_mode_ty_for(self.types);
                    if let Some(t) = self.infer(&mut args[1], Some(mode_ty)) {
                        self.expect(t, mode_ty, args[1].span, "std::fs::open 的打开模式参数");
                    }
                }
                let file_ty = file_ty_for(self.types);
                Some(option_ty_for(self.types, file_ty))
            }
            "fs.open_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::open_result` 需要 2 个参数：`std::fs::open_result(path: &Path, mode: OpenMode) -> Result<File, Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::open_result 的路径参数",
                    );
                    let mode_ty = open_mode_ty_for(self.types);
                    if let Some(t) = self.infer(&mut args[1], Some(mode_ty)) {
                        self.expect(
                            t,
                            mode_ty,
                            args[1].span,
                            "std::fs::open_result 的打开模式参数",
                        );
                    }
                }
                let error_ty = io_error_ty_for(self.types);
                let file_ty = file_ty_for(self.types);
                Some(result_ty_for(self.types, file_ty, error_ty))
            }
            "fs.read_some" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read_some` 需要 2 个参数：`std::fs::read_some(file: &mut File, buf: &mut [u8]) -> Option<i64>`",
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        "std::fs::read_some 的 File 参数",
                    );
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(true, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(t, want, args[1].span, "std::fs::read_some 的缓冲区参数");
                        }
                    }
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "fs.write_some" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::write_some` 需要 2 个参数：`std::fs::write_some(file: &mut File, data: &[u8]) -> Option<i64>`",
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        "std::fs::write_some 的 File 参数",
                    );
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(false, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(
                                t,
                                want,
                                args[1].span,
                                "std::fs::write_some 的字节数据参数",
                            );
                        }
                    }
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "fs.flush_file" | "fs.close_file" => {
                let what = if name == "fs.flush_file" {
                    "std::fs::flush_file"
                } else {
                    "std::fs::close_file"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(file: &mut File) -> bool`"),
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        &format!("{what} 的 File 参数"),
                    );
                }
                Some(bool_ty)
            }
            "fs.file_size" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::file_size` 需要 1 个参数：`std::fs::file_size(path: &Path) -> Option<i64>`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::file_size 的路径参数");
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "fs.file_size_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::file_size_result` 需要 1 个参数：`std::fs::file_size_result(path: &Path) -> Result<i64, Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::file_size_result 的路径参数",
                    );
                }
                // codegen 复用 `__man_std_fs_file_size`（写 Option<i64> out）。
                let _ = option_ty_for(self.types, i64_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, i64_ty, error_ty))
            }
            "fs.metadata" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::metadata` 需要 1 个参数：`std::fs::metadata(path: &Path) -> Option<Metadata>`",
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, "std::fs::metadata 的路径参数");
                }
                let meta = metadata_ty_for(self.types);
                // codegen 的 metadata helper 复用 `__man_std_fs_file_size`（写 Option<i64> out）；
                // 即使本函数签名只用 Option<Metadata>，也确保 Option<i64> 布局类型已登记。
                let _ = option_ty_for(self.types, i64_ty);
                Some(option_ty_for(self.types, meta))
            }
            "fs.metadata_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::metadata_result` 需要 1 个参数：`std::fs::metadata_result(path: &Path) -> Result<Metadata, Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::fs::metadata_result 的路径参数",
                    );
                }
                let meta = metadata_ty_for(self.types);
                // codegen 复用 `__man_std_fs_metadata`（写 Option<Metadata> out）。
                let _ = option_ty_for(self.types, meta);
                // 该 helper 内部先复用 `__man_std_fs_file_size`（Option<i64> out）。
                let _ = option_ty_for(self.types, i64_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, meta, error_ty))
            }
            "fs.is_dir" | "fs.is_file" | "fs.is_symlink" => {
                let what = if name == "fs.is_dir" {
                    "std::fs::is_dir"
                } else if name == "fs.is_file" {
                    "std::fs::is_file"
                } else {
                    "std::fs::is_symlink"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(path: &Path) -> bool`"),
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, &format!("{what} 的路径参数"));
                }
                Some(bool_ty)
            }
            "alloc.alloc" | "alloc.alloc_zeroed" => {
                let what = if name == "alloc.alloc" {
                    "std::alloc::alloc"
                } else {
                    "std::alloc::alloc_zeroed"
                };
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!(
                            "`{what}` 需要 2 个参数：`{what}(size: usize, align: usize) -> Result<*mut u8, AllocError>`"
                        ),
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[0].span, &format!("{what} 的大小"));
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[1].span, &format!("{what} 的对齐"));
                    }
                    let align_val = match &args[1].kind {
                        HirExprKind::Int { value, .. } => Some(*value),
                        // 2027-01-03 GL-11c R12：`try_alloc(size_of::<T>(), align_of::<T>())`——与 `alloc`
                        // 内建一致，允许编译期可求值的 `align_of::<T>()`（Rc/Arc `try_new` 注入代码使用）。
                        HirExprKind::Layout {
                            kind: l_frontend::ast::LayoutKind::AlignOf,
                            ty,
                            ..
                        } => Some(self.types.layout_of(*ty).align),
                        _ => None,
                    };
                    match align_val {
                        None => self.diags.push(Diagnostic::error(
                            codes::UNSUPPORTED,
                            args[1].span,
                            format!("`{what}` 的对齐必须是编译期整数字面量"),
                        )),
                        Some(v) => {
                            if v == 0 || !v.is_power_of_two() {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[1].span,
                                    format!("对齐 {v} 不是 2 的幂"),
                                ));
                            } else if v > 16 {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[1].span,
                                    format!(
                                        "v1 的 `{what}` 只支持 <=16 对齐（CRT malloc 保证 16），这里是 {v}"
                                    ),
                                ));
                            }
                        }
                    }
                }
                let err_ty = alloc_error_ty_for(self.types);
                Some(result_ty_for(self.types, ptr_u8, err_ty))
            }
            "alloc.pool_new" => {
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 3 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::pool_new` 需要 3 个参数：`std::alloc::pool_new(base: *mut u8, len: usize, slot_size: usize) -> Option<Pool>`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(ptr_u8)) {
                        self.expect(t, ptr_u8, args[0].span, "std::alloc::pool_new 的基址参数");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[1].span, "std::alloc::pool_new 的长度参数");
                    }
                    if let Some(t) = self.infer(&mut args[2], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[2].span,
                            "std::alloc::pool_new 的槽大小参数",
                        );
                    }
                }
                let pool_ty = pool_ty_for(self.types);
                Some(option_ty_for(self.types, pool_ty))
            }
            "alloc.pool_alloc" => {
                let pool_ty = pool_ty_for(self.types);
                let pool_ref = self.types.reference(true, pool_ty);
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::pool_alloc` 需要 1 个参数：`std::alloc::pool_alloc(pool: &mut Pool) -> Option<*mut u8>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(pool_ref)) {
                    self.expect(t, pool_ref, args[0].span, "std::alloc::pool_alloc 的池参数");
                }
                Some(option_ty_for(self.types, ptr_u8))
            }
            "alloc.pool_free" => {
                let pool_ty = pool_ty_for(self.types);
                let pool_ref = self.types.reference(true, pool_ty);
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::pool_free` 需要 2 个参数：`std::alloc::pool_free(pool: &mut Pool, ptr: *mut u8) -> bool`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(pool_ref)) {
                        self.expect(t, pool_ref, args[0].span, "std::alloc::pool_free 的池参数");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(ptr_u8)) {
                        self.expect(t, ptr_u8, args[1].span, "std::alloc::pool_free 的指针参数");
                    }
                }
                Some(bool_ty)
            }
            "alloc.realloc" => {
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 4 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::realloc` 需要 4 个参数：`std::alloc::realloc(ptr: *mut u8, old_size: usize, align: usize, new_size: usize) -> Result<*mut u8, AllocError>`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(ptr_u8)) {
                        self.expect(t, ptr_u8, args[0].span, "std::alloc::realloc 的指针参数");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[1].span,
                            "std::alloc::realloc 的旧大小参数",
                        );
                    }
                    if let Some(t) = self.infer(&mut args[2], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[2].span, "std::alloc::realloc 的对齐参数");
                    }
                    if let Some(t) = self.infer(&mut args[3], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[3].span,
                            "std::alloc::realloc 的新大小参数",
                        );
                    }
                    let align_val = match &args[2].kind {
                        HirExprKind::Int { value, .. } => Some(*value),
                        _ => None,
                    };
                    match align_val {
                        None => self.diags.push(Diagnostic::error(
                            codes::UNSUPPORTED,
                            args[2].span,
                            "`std::alloc::realloc` 的对齐必须是编译期整数字面量",
                        )),
                        Some(v) => {
                            if v == 0 || !v.is_power_of_two() {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[2].span,
                                    format!("对齐 {v} 不是 2 的幂"),
                                ));
                            } else if v > 16 {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[2].span,
                                    format!(
                                        "v1 的 `std::alloc::realloc` 只支持 <=16 对齐（CRT malloc 保证 16），这里是 {v}"
                                    ),
                                ));
                            }
                        }
                    }
                }
                let err_ty = alloc_error_ty_for(self.types);
                Some(result_ty_for(self.types, ptr_u8, err_ty))
            }
            "alloc.dealloc" => {
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 3 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::dealloc` 需要 3 个参数：`std::alloc::dealloc(ptr: *mut u8, size: usize, align: usize)`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(ptr_u8)) {
                        self.expect(t, ptr_u8, args[0].span, "std::alloc::dealloc 的指针参数");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[1].span, "std::alloc::dealloc 的大小参数");
                    }
                    if let Some(t) = self.infer(&mut args[2], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[2].span, "std::alloc::dealloc 的对齐参数");
                    }
                }
                Some(self.types.unit())
            }
            "alloc.try_alloc" | "alloc.try_alloc_zeroed" => {
                let what = if name == "alloc.try_alloc" {
                    "std::alloc::try_alloc"
                } else {
                    "std::alloc::try_alloc_zeroed"
                };
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!(
                            "`{what}` 需要 2 个参数：`{what}(size: usize, align: usize) -> Option<*mut u8>`"
                        ),
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[0].span, &format!("{what} 的大小"));
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[1].span, &format!("{what} 的对齐"));
                    }
                    let align_val = match &args[1].kind {
                        HirExprKind::Int { value, .. } => Some(*value),
                        // 2027-01-03 GL-11c R12：`try_alloc(size_of::<T>(), align_of::<T>())`——与 `alloc`
                        // 内建一致，允许编译期可求值的 `align_of::<T>()`（Rc/Arc `try_new` 注入代码使用）。
                        HirExprKind::Layout {
                            kind: l_frontend::ast::LayoutKind::AlignOf,
                            ty,
                            ..
                        } => Some(self.types.layout_of(*ty).align),
                        _ => None,
                    };
                    match align_val {
                        None => self.diags.push(Diagnostic::error(
                            codes::UNSUPPORTED,
                            args[1].span,
                            format!("`{what}` 的对齐必须是编译期整数字面量"),
                        )),
                        Some(v) => {
                            if v == 0 || !v.is_power_of_two() {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[1].span,
                                    format!("对齐 {v} 不是 2 的幂"),
                                ));
                            } else if v > 16 {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[1].span,
                                    format!(
                                        "v1 的 `{what}` 只支持 <=16 对齐（CRT malloc 保证 16），这里是 {v}"
                                    ),
                                ));
                            }
                        }
                    }
                }
                Some(option_ty_for(self.types, ptr_u8))
            }
            "alloc.layout_new" => {
                let usize_ty = self.types.usize();
                let layout_ty = layout_ty_for(self.types);
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::layout_new` 需要 2 个参数：`std::alloc::layout_new(size: usize, align: usize) -> Layout`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[0].span, "std::alloc::layout_new 的 size");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(t, usize_ty, args[1].span, "std::alloc::layout_new 的 align");
                    }
                }
                Some(layout_ty)
            }
            "alloc.layout_try_new" => {
                let usize_ty = self.types.usize();
                let layout_ty = layout_ty_for(self.types);
                let error_ty = alloc_error_ty_for(self.types);
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::layout_try_new` 需要 2 个参数：`std::alloc::layout_try_new(size: usize, align: usize) -> Result<Layout, AllocError>`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[0].span,
                            "std::alloc::layout_try_new 的 size",
                        );
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[1].span,
                            "std::alloc::layout_try_new 的 align",
                        );
                    }
                }
                Some(result_ty_for(self.types, layout_ty, error_ty))
            }
            "alloc.region_new" => {
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::region_new` 需要 2 个参数：`std::alloc::region_new(base: *mut u8, len: usize) -> Region`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(ptr_u8)) {
                        self.expect(t, ptr_u8, args[0].span, "std::alloc::region_new 的基址参数");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[1].span,
                            "std::alloc::region_new 的长度参数",
                        );
                    }
                }
                Some(region_ty_for(self.types))
            }
            "alloc.region_alloc" => {
                let region_ty = region_ty_for(self.types);
                let region_ref = self.types.reference(true, region_ty);
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 3 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::region_alloc` 需要 3 个参数：`std::alloc::region_alloc(region: &mut Region, size: usize, align: usize) -> Option<*mut u8>`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(region_ref)) {
                        self.expect(
                            t,
                            region_ref,
                            args[0].span,
                            "std::alloc::region_alloc 的区域参数",
                        );
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[1].span,
                            "std::alloc::region_alloc 的大小参数",
                        );
                    }
                    if let Some(t) = self.infer(&mut args[2], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[2].span,
                            "std::alloc::region_alloc 的对齐参数",
                        );
                    }
                }
                Some(option_ty_for(self.types, ptr_u8))
            }
            "alloc.region_try_alloc" => {
                let region_ty = region_ty_for(self.types);
                let region_ref = self.types.reference(true, region_ty);
                let u8_ty = self.types.u8();
                let ptr_u8 = self.types.ptr(true, u8_ty);
                let usize_ty = self.types.usize();
                let err_ty = alloc_error_ty_for(self.types);
                if args.len() != 3 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::region_try_alloc` 需要 3 个参数：`std::alloc::region_try_alloc(region: &mut Region, size: usize, align: usize) -> Result<*mut u8, AllocError>`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(region_ref)) {
                        self.expect(
                            t,
                            region_ref,
                            args[0].span,
                            "std::alloc::region_try_alloc 的区域参数",
                        );
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[1].span,
                            "std::alloc::region_try_alloc 的大小参数",
                        );
                    }
                    if let Some(t) = self.infer(&mut args[2], Some(usize_ty)) {
                        self.expect(
                            t,
                            usize_ty,
                            args[2].span,
                            "std::alloc::region_try_alloc 的对齐参数",
                        );
                    }
                }
                Some(result_ty_for(self.types, ptr_u8, err_ty))
            }
            "alloc.region_reset" => {
                let region_ty = region_ty_for(self.types);
                let region_ref = self.types.reference(true, region_ty);
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::alloc::region_reset` 需要 1 个参数：`std::alloc::region_reset(region: &mut Region)`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(region_ref)) {
                    self.expect(
                        t,
                        region_ref,
                        args[0].span,
                        "std::alloc::region_reset 的区域参数",
                    );
                }
                Some(self.types.unit())
            }
            "ffi.errno" => {
                let i32_ty = self.types.i32();
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::ffi::errno` 不需要参数：`std::ffi::errno() -> i32`",
                    ));
                }
                Some(i32_ty)
            }
            "ffi.set_errno" => {
                let i32_ty = self.types.i32();
                let unit_ty = self.types.unit();
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::ffi::set_errno` 需要 1 个参数：`std::ffi::set_errno(code: i32)`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i32_ty)) {
                    self.expect(t, i32_ty, args[0].span, "std::ffi::set_errno 的错误码");
                }
                Some(unit_ty)
            }
            "ffi.abi_check" => {
                let u32_ty = self.types.u32();
                let unit_ty = self.types.unit();
                let err_ty = abi_error_ty_for(self.types);
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::ffi::abi_check` 需要 2 个参数：`std::ffi::abi_check(version: u32, supported: u32) -> Result<(), AbiError>`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(u32_ty)) {
                        self.expect(t, u32_ty, args[0].span, "std::ffi::abi_check 的版本号");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(u32_ty)) {
                        self.expect(t, u32_ty, args[1].span, "std::ffi::abi_check 的支持版本");
                    }
                }
                Some(result_ty_for(self.types, unit_ty, err_ty))
            }
            "ffi.cstr_len" => {
                let u8_ty = self.types.u8();
                let ptr_ty = self.types.ptr(false, u8_ty);
                let usize_ty = self.types.usize();
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::ffi::cstr_len` 需要 1 个参数：`std::ffi::cstr_len(p: *const u8) -> usize`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(ptr_ty)) {
                    self.expect(t, ptr_ty, args[0].span, "std::ffi::cstr_len 的指针");
                }
                Some(usize_ty)
            }
            "ffi.cstr_to_string" => {
                let u8_ty = self.types.u8();
                let ptr_ty = self.types.ptr(false, u8_ty);
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::ffi::cstr_to_string` 需要 1 个参数：`std::ffi::cstr_to_string(p: *const u8) -> Option<String>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(ptr_ty)) {
                    self.expect(t, ptr_ty, args[0].span, "std::ffi::cstr_to_string 的指针");
                }
                Some(option_ty_for(self.types, string_ty))
            }
            "event.loop_new" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::event::loop_new` 不需要参数：`std::event::loop_new() -> Option<EventLoop>`",
                    ));
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "event.loop_post" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::event::loop_post` 需要 2 个参数：`std::event::loop_post(handle: EventLoop, value: i64) -> bool`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                        self.expect(t, i64_ty, args[0].span, "std::event::loop_post 的句柄");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(i64_ty)) {
                        self.expect(t, i64_ty, args[1].span, "std::event::loop_post 的事件值");
                    }
                }
                Some(bool_ty)
            }
            "event.loop_poll" | "event.loop_try_poll" => {
                let what = if name == "event.loop_poll" {
                    "std::event::loop_poll"
                } else {
                    "std::event::loop_try_poll"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!(
                            "`{what}` 需要 1 个参数：`{what}(handle: EventLoop) -> Option<i64>`"
                        ),
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, &format!("{what} 的句柄"));
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "event.loop_close" | "event.loop_free" => {
                let what = if name == "event.loop_close" {
                    "std::event::loop_close"
                } else {
                    "std::event::loop_free"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(handle: EventLoop) -> bool`"),
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, &format!("{what} 的句柄"));
                }
                Some(bool_ty)
            }
            "sync.condvar_new" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::sync::condvar_new` 不需要参数：`std::sync::condvar_new() -> Option<Condvar>`",
                    ));
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "sync.condvar_wait" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::sync::condvar_wait` 需要 2 个参数：`std::sync::condvar_wait(condvar: Condvar, mutex: Mutex) -> bool`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                        self.expect(
                            t,
                            i64_ty,
                            args[0].span,
                            "std::sync::condvar_wait 的 Condvar",
                        );
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(i64_ty)) {
                        self.expect(t, i64_ty, args[1].span, "std::sync::condvar_wait 的 Mutex");
                    }
                }
                Some(bool_ty)
            }
            "sync.condvar_signal" | "sync.condvar_broadcast" | "sync.condvar_free" => {
                let what = match name {
                    "sync.condvar_signal" => "std::sync::condvar_signal",
                    "sync.condvar_broadcast" => "std::sync::condvar_broadcast",
                    _ => "std::sync::condvar_free",
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(condvar: Condvar) -> bool`"),
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, &format!("{what} 的 Condvar 参数"));
                }
                Some(bool_ty)
            }
            "sync.mutex_new" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::sync::mutex_new` 不需要参数：`std::sync::mutex_new() -> Option<Mutex>`",
                    ));
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "sync.mutex_lock_guard" => {
                let guard_ty = mutex_guard_ty_for(self.types);
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::sync::mutex_lock_guard` 需要 1 个参数：`std::sync::mutex_lock_guard(mutex: Mutex) -> Option<MutexGuard>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(
                        t,
                        i64_ty,
                        args[0].span,
                        "std::sync::mutex_lock_guard 的 Mutex 参数",
                    );
                }
                Some(option_ty_for(self.types, guard_ty))
            }
            "sync.mutex_lock" | "sync.mutex_unlock" | "sync.mutex_free" => {
                let what = match name {
                    "sync.mutex_lock" => "std::sync::mutex_lock",
                    "sync.mutex_unlock" => "std::sync::mutex_unlock",
                    _ => "std::sync::mutex_free",
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!("`{what}` 需要 1 个参数：`{what}(mutex: Mutex) -> bool`"),
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, &format!("{what} 的 Mutex 参数"));
                }
                Some(bool_ty)
            }
            "thread.tls_alloc" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::tls_alloc` 不需要参数：`std::thread::tls_alloc() -> Option<i64>`",
                    ));
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "thread.tls_alloc_dtor" => {
                let unit_ty = self.types.unit();
                let dtor_ty = self.types.fn_ty(vec![i64_ty], unit_ty);
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::tls_alloc_dtor` 需要 1 个参数：`std::thread::tls_alloc_dtor(dtor: fn(i64)) -> Option<i64>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(dtor_ty)) {
                    self.expect(
                        t,
                        dtor_ty,
                        args[0].span,
                        "std::thread::tls_alloc_dtor 的析构函数",
                    );
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "thread.tls_set" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::tls_set` 需要 2 个参数：`std::thread::tls_set(key: i64, value: i64) -> bool`",
                    ));
                } else {
                    if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                        self.expect(t, i64_ty, args[0].span, "std::thread::tls_set 的 key");
                    }
                    if let Some(t) = self.infer(&mut args[1], Some(i64_ty)) {
                        self.expect(t, i64_ty, args[1].span, "std::thread::tls_set 的值");
                    }
                }
                Some(bool_ty)
            }
            "thread.tls_get" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::tls_get` 需要 1 个参数：`std::thread::tls_get(key: i64) -> Option<i64>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::thread::tls_get 的 key");
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "thread.tls_free" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::tls_free` 需要 1 个参数：`std::thread::tls_free(key: i64) -> bool`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::thread::tls_free 的 key");
                }
                Some(bool_ty)
            }
            "thread.spawn_value" => {
                let fn_ty = self.types.fn_ty(vec![], i64_ty);
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::spawn_value` 需要 1 个参数：`std::thread::spawn_value(f: fn() -> i64) -> Option<i64>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(fn_ty)) {
                    self.expect(
                        t,
                        fn_ty,
                        args[0].span,
                        "std::thread::spawn_value 的工作函数",
                    );
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "thread.join_value" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::join_value` 需要 1 个参数：`std::thread::join_value(handle: i64) -> Option<i64>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::thread::join_value 的句柄");
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "thread.detach" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::detach` 需要 1 个参数：`std::thread::detach(thread: Thread) -> bool`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::thread::detach 的 Thread");
                }
                Some(bool_ty)
            }
            "thread.spawn" => {
                let unit_ty = self.types.unit();
                let fn_ty = self.types.fn_ty(vec![], unit_ty);
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::spawn` 需要 1 个参数：`std::thread::spawn(f: fn()) -> Option<Thread>`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(fn_ty)) {
                    self.expect(t, fn_ty, args[0].span, "std::thread::spawn 的工作函数");
                }
                Some(option_ty_for(self.types, i64_ty))
            }
            "thread.join" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::thread::join` 需要 1 个参数：`std::thread::join(thread: Thread) -> bool`",
                    ));
                } else if let Some(t) = self.infer(&mut args[0], Some(i64_ty)) {
                    self.expect(t, i64_ty, args[0].span, "std::thread::join 的 Thread 参数");
                }
                Some(bool_ty)
            }
            "str.chars" | "str.char_indices" | "str.bytes" => {
                let what = match name {
                    "str.chars" => "std::str::chars",
                    "str.char_indices" => "std::str::char_indices",
                    _ => "std::str::bytes",
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!(
                            "`{what}` 需要 1 个参数：`{what}(s: &str) -> Vec<...>`（v1 返回快照）"
                        ),
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, &format!("{what} 的字符串参数"));
                }
                let elem_ty = if name == "str.bytes" {
                    self.types.u8()
                } else if name == "str.chars" {
                    self.types.char()
                } else {
                    let usize_ty = self.types.usize();
                    let char_ty = self.types.char();
                    self.types.tuple(vec![usize_ty, char_ty])
                };
                Some(self.types.vec_ty(elem_ty))
            }
            "env.set_var_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::set_var_result` 需要 2 个参数：`std::env::set_var_result(name: &str, value: &str) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::env::set_var_result 的名字参数",
                    );
                    self.check_std_str_arg(
                        &mut args[1],
                        str_ref,
                        "std::env::set_var_result 的值参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "env.remove_var_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::remove_var_result` 需要 1 个参数：`std::env::remove_var_result(name: &str) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::env::remove_var_result 的名字参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "env.current_dir_result" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::current_dir_result` 不需要参数：`std::env::current_dir_result() -> Result<String, Error>`",
                    ));
                }
                let _ = option_ty_for(self.types, string_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, string_ty, error_ty))
            }
            "env.set_current_dir_result" => {
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::env::set_current_dir_result` 需要 1 个参数：`std::env::set_current_dir_result(path: &Path) -> Result<(), Error>`",
                    ));
                } else {
                    self.check_std_str_arg(
                        &mut args[0],
                        str_ref,
                        "std::env::set_current_dir_result 的路径参数",
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "fs.read_some_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::read_some_result` 需要 2 个参数：`std::fs::read_some_result(file: &mut File, buf: &mut [u8]) -> Result<i64, Error>`",
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        "std::fs::read_some_result 的 File 参数",
                    );
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(true, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(
                                t,
                                want,
                                args[1].span,
                                "std::fs::read_some_result 的缓冲区参数",
                            );
                        }
                    }
                }
                let _ = option_ty_for(self.types, i64_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, i64_ty, error_ty))
            }
            "fs.write_some_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::fs::write_some_result` 需要 2 个参数：`std::fs::write_some_result(file: &mut File, data: &[u8]) -> Result<i64, Error>`",
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        "std::fs::write_some_result 的 File 参数",
                    );
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(false, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(
                                t,
                                want,
                                args[1].span,
                                "std::fs::write_some_result 的字节数据参数",
                            );
                        }
                    }
                }
                let _ = option_ty_for(self.types, i64_ty);
                let error_ty = io_error_ty_for(self.types);
                Some(result_ty_for(self.types, i64_ty, error_ty))
            }
            "fs.flush_file_result" | "fs.close_file_result" => {
                let what = if name == "fs.flush_file_result" {
                    "std::fs::flush_file_result"
                } else {
                    "std::fs::close_file_result"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!(
                            "`{what}` 需要 1 个参数：`{what}(file: &mut File) -> Result<(), Error>`"
                        ),
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        &format!("{what} 的 File 参数"),
                    );
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "io.flush_result" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::flush_result` 不需要参数：`std::io::flush_result() -> Result<(), Error>`",
                    ));
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "io.write_all_result" => {
                if args.len() != 2 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::io::write_all_result` 需要 2 个参数：`std::io::write_all_result(file: &mut File, data: &[u8]) -> Result<(), Error>`",
                    ));
                } else {
                    let file_ty = file_ty_for(self.types);
                    let file_ref = self.types.reference(true, file_ty);
                    self.check_file_or_i64_arg(
                        &mut args[0],
                        file_ref,
                        i64_ty,
                        "std::io::write_all_result 的句柄参数",
                    );
                    let u8_ty = self.types.u8();
                    let slice_ty = self.types.slice(u8_ty);
                    let want = self.types.reference(false, slice_ty);
                    if self.infer(&mut args[1], Some(want)).is_some() {
                        self.coerce_ref_to_slice(&mut args[1], want);
                        if let Some(t) = args[1].ty {
                            self.expect(
                                t,
                                want,
                                args[1].span,
                                "std::io::write_all_result 的字节数据参数",
                            );
                        }
                    }
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "io.print_result" | "io.eprint_result" => {
                let what = if name == "io.print_result" {
                    "std::io::print_result"
                } else {
                    "std::io::eprint_result"
                };
                if args.len() != 1 {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        format!(
                            "`{what}` 需要 1 个参数：`{what}(text: &str) -> Result<(), Error>`"
                        ),
                    ));
                } else {
                    self.check_std_str_arg(&mut args[0], str_ref, &format!("{what} 的文本参数"));
                }
                let error_ty = io_error_ty_for(self.types);
                let unit_ty = self.types.unit();
                Some(result_ty_for(self.types, unit_ty, error_ty))
            }
            "process.args" => {
                if !args.is_empty() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        span,
                        "`std::process::args` 不需要参数：`std::process::args() -> Vec<String>`",
                    ));
                }
                Some(self.types.vec_ty(string_ty))
            }
            _ => {
                for arg in args.iter_mut() {
                    let _ = self.infer(arg, None);
                }
                None
            }
        }
    }

    fn infer(&mut self, expr: &mut HirExpr, expected: Option<TyId>) -> Option<TyId> {
        let t = self.infer_inner(expr, expected);
        if expr.ty.is_none() {
            expr.ty = t;
        }
        t
    }

    /// B5-R5（GAP-03）：地点上下文推断——为 true 时 `Vec<S>` 非 Copy 元素的下标/字段/方法/嵌套下标按地点放行
    /// （不按值搬出）；仅在 `infer` 内部用于 Index 非 Copy 分支判定，调用后立即恢复。
    fn infer_place(&mut self, expr: &mut HirExpr) -> Option<TyId> {
        let saved = self.place_ctx;
        self.place_ctx = true;
        let r = self.infer(expr, None);
        self.place_ctx = saved;
        r
    }

    fn infer_inner(&mut self, expr: &mut HirExpr, expected: Option<TyId>) -> Option<TyId> {
        let ty = match &mut expr.kind {
            // `str`：v1 只作类型占位，不能存/传/返回（见下方 misuse 检查）
            HirExprKind::StrLit { .. } => {
                // L8b-5：字符串字面量是 `&str`（指向只读字节的胖指针）
                let s = self.types.str_ty();
                Some(self.types.reference(false, s))
            }
            // `Format`：编译期格式描述，没有布局
            HirExprKind::Format { parts } => {
                for p in parts.iter_mut() {
                    if let HirFormatPart::Interp { expr: e, spec } = p {
                        if let Some(t) = self.infer(e, None) {
                            // 第 247 轮：`&str`/`&mut str`（运行时胖指针）也可插值——lower 走
                            // `FormatPart::Str`（`__man_string_push_str`/kprint 读 ptr+len）。
                            // 2027-01-01 GL-04f：`String` 值也可直接插值（不消费，读 ptr/len）；`char` 插值 UTF-8 编码输出；裸指针输出 `0x` 十六进制；`&String`/`&[T]`/结构体等仍拒绝。
                            // 2027-01-02 GL-04f：`&str`/`&mut str` 之外，允许引用链
                            //（`&&str`、`&String`、`&mut String`、`&&String` 等）：lower 自动解引用。
                            let mut base = t;
                            let mut refs = 0usize;
                            while let TyData::Ref { inner, .. } = self.types.data(base) {
                                base = *inner;
                                refs += 1;
                            }
                            let str_ref = refs >= 1 && matches!(self.types.data(base), TyData::Str);
                            let string_ref =
                                refs >= 1 && matches!(self.types.data(base), TyData::String);
                            // 2027-01-02 GL-04f：标量引用链（`&i64`/`&&bool`/`&char`/`&f64` 等）也自动解引用。
                            let scalar_ref = refs >= 1
                                && (self.types.is_integer(base)
                                    || self.types.is_float(base)
                                    || matches!(
                                        self.types.data(base),
                                        TyData::Bool | TyData::Char
                                    ));
                            let fmt_ty = if scalar_ref { base } else { t };
                            let ok = self.types.is_integer(t)
                                || self.types.is_float(t)
                                || matches!(
                                    self.types.data(t),
                                    TyData::Bool | TyData::Str | TyData::String | TyData::Char
                                )
                                || matches!(self.types.data(t), TyData::Ptr { .. })
                                || str_ref
                                || string_ref
                                || scalar_ref;
                            if !ok {
                                let span = e.span;
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::FORMAT_TYPE,
                                        span,
                                        "`@{...}` 里只能是整数 / 浮点 / `str` / `&str` / `&&str` / `String` / `&String` / `bool` / `char` / 裸指针",
                                    )
                                    .with_help(
                                        "其他类型先转成字符串，或改用别的方式（`&String`/`&&str` 可直接插值，其余引用先解引用或转 `&str`）",
                                    ),
                                );
                            }
                            // 2027-01-01 GL-04f：`@{}` 格式说明符。整数 v1 支持进制/宽度/对齐/
                            // 零填充/自定义填充；浮点 v1 支持宽度/对齐/零填充/居中/自定义填充
                            // 与精度 `.N`（不支持进制）；`bool`/`str`/`&str`/`String`/`char` v1 支持宽度/对齐/
                            // 居中/自定义填充（`str` 宽度按字节计），进制/精度/零填充显式报错不静默。
                            // 裸指针：只支持纯 `@p`/`@{p}`（`0x` + 小写十六进制），任何说明符显式拒绝。
                            if matches!(self.types.data(t), TyData::Ptr { .. }) {
                                if !spec.is_plain() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::FORMAT_MISUSE,
                                            e.span,
                                            "裸指针插值只支持纯 `@p`/`@{p}`（输出 `0x` 小写十六进制）；不支持格式说明符",
                                        )
                                        .with_help(
                                            "去掉 `:...`；需要宽度/进制/对齐时先把指针 `as u64` 再用整数说明符",
                                        ),
                                    );
                                }
                            } else if self.types.is_integer(fmt_ty) {
                                if spec.precision.is_some() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::FORMAT_MISUSE,
                                            e.span,
                                            "精度说明符 `.N` 只能用于浮点（v1）",
                                        )
                                        .with_help(
                                            "整数去掉 `.N`；要补零/宽度用 `:0宽度` / `:宽度`",
                                        ),
                                    );
                                }
                            } else if self.types.is_float(fmt_ty) {
                                if spec.radix != l_frontend::ast::FormatRadix::Dec {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::FORMAT_TYPE,
                                            e.span,
                                            "浮点格式说明符不支持进制 `:x`/`:X`/`:b`（v1）",
                                        )
                                        .with_help(
                                            "浮点可用宽度/对齐/零填充/居中/自定义填充与精度 `.N`；进制说明符只用于整数",
                                        ),
                                    );
                                }
                            } else if !spec.is_plain() {
                                // `bool`/`str`/`&str`/`String`/`char`：v1 宽度/对齐/居中/自定义填充（`str`/`String`/`char` 宽度按 UTF-8 字节）；
                                // 进制/精度/零填充对非数值类型未做，显式报错。
                                if spec.radix != l_frontend::ast::FormatRadix::Dec {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::FORMAT_TYPE,
                                            e.span,
                                            "进制说明符 `:x`/`:X`/`:b` 只用于整数（v1）",
                                        )
                                        .with_help(
                                            "`bool`/`str`/`&str`/`String`/`char` 去掉进制；可用宽度/对齐/居中/自定义填充（`str`/`String`/`char` 宽度按 UTF-8 字节计）",
                                        ),
                                    );
                                } else if spec.precision.is_some() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::FORMAT_MISUSE,
                                            e.span,
                                            "精度说明符 `.N` 只能用于浮点（v1）",
                                        )
                                        .with_help(
                                            "`bool`/`str`/`&str`/`String`/`char` 去掉 `.N`；可用宽度/对齐/居中/自定义填充",
                                        ),
                                    );
                                } else if spec.zero {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::FORMAT_MISUSE,
                                            e.span,
                                            "零填充 `0` 只支持整数/浮点（v1）",
                                        )
                                        .with_help(
                                            "`bool`/`str`/`&str`/`String`/`char` 用自定义填充（如 `:0>8`）或在宽度前不加 `0`；宽度/对齐仍可用",
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
                let t = self.types.format_ty();
                Some(t)
            }
            // 规划 §3.8：浮点默认 `f64`；后缀/注解/上下文优先。
            HirExprKind::Float { value, suffix } => {
                let target = match suffix {
                    Some(s) => Some(self.float_from_suffix(s)),
                    None => expected.filter(|t| self.types.is_float(*t)),
                };
                let t = match target {
                    Some(t) => t,
                    // 没有浮点上下文就默认 f64（不猜更窄的 f32）
                    None => self.types.f64(),
                };
                // f32 放不下就报（不静默变成 inf）
                if self.types.is_float(t) {
                    let bits = match self.types.data(t) {
                        l_types::TyData::Float { bits } => *bits,
                        _ => 64,
                    };
                    if bits == 32 && (value.abs() > f32::MAX as f64) {
                        self.diags.push(
                            Diagnostic::error(
                                codes::LITERAL_RANGE,
                                expr.span,
                                format!("浮点字面量 {value} 超出 `f32` 的范围"),
                            )
                            .with_help("改用 `f64`（去掉后缀或写 `f64` 后缀）"),
                        );
                    }
                    Some(t)
                } else {
                    None
                }
            }
            HirExprKind::Int { value, suffix } => {
                let target = match suffix {
                    Some(s) => Some(self.scalar_from_suffix(s)),
                    None => expected,
                };
                match target {
                    Some(t) if self.types.is_integer(t) => {
                        self.check_literal_range(*value, t, expr.span, false);
                        Some(t)
                    }
                    Some(_) => None, // 落位失败由调用方 expect 报
                    None => {
                        // 规划 §3.8：无注解时默认 `i32`，但**超出 `i32` 必须报错**——
                        // 不能静默截断（那是错值），也不能"猜"成 `i64`。
                        let t = self.default_int();
                        self.check_literal_range(*value, t, expr.span, true);
                        Some(t)
                    }
                }
            }

            HirExprKind::Char(_) => Some(self.types.char()),
            HirExprKind::Str(_) => None, // `&str` 还没进类型表
            HirExprKind::Bool(_) => Some(self.types.bool()),

            // 解析阶段已经报过 undefined，这里安静收手
            HirExprKind::Local(id) => {
                // GL-04c M1（B14-R23；SL-2）：SpinGuard 存活期间，被 `spin_lock(&l)` 锁定的本地 lock 不可再被使用/移动/借用
                if self.guard_depth > 0 && self.locked_locals.contains(&id.0) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::BORROW_CONFLICT,
                            expr.span,
                            "SL-2：lock 在 SpinGuard 存活期间不可移动/重新使用（先让 guard 离开作用域）",
                        )
                        .with_help(
                            "把 guard 限制在独立函数/块内；guard 离开作用域（drop→release）后再 move/借用 lock",
                        ),
                    );
                    return None;
                }
                self.locals.get(id).copied()
            }

            // GL-11a：本文件常量查声明类型表；库常量的类型要等库签名（仍为 None）。
            HirExprKind::Const(id) => self.const_tys.get(id.0 as usize).copied(),
            HirExprKind::LibConst { .. } => None,

            // GL-11a 主线 R8（2026-12-19）：布局内建（BI-12/13/14）——类型恒为 `usize`；
            // 这里校验 `offset_of` 的结构体/字段与 `size_of`/`align_of` 的无布局类型。
            HirExprKind::Layout { kind, ty, field } => {
                let target = *ty;
                match kind {
                    l_frontend::ast::LayoutKind::OffsetOf => {
                        let fname = field.as_deref().unwrap_or("");
                        let direct = !fname.contains('.');
                        // 2027-01-01 GL-11a：首参扩到**结构体或元组类型**（元组按数字下标 `0..n-1`）；
                        // 2027-01-02 再扩到**固定数组类型**（下标 `0..n-1`，偏移 = 下标 × 元素大小）。
                        if !matches!(
                            self.types.data(target),
                            TyData::Struct(_) | TyData::Tuple(_) | TyData::Array { .. }
                        ) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    expr.span,
                                    "`offset_of` 的第一个参数必须是结构体、元组或固定数组类型（实际不是）",
                                )
                                .with_help("写成 `offset_of(结构体名, 字段路径)`、`offset_of((T1, T2), 下标)` 或 `offset_of([T; N], 下标)`；元组结构体字段用数字下标（如 `offset_of(Pair, 0)`）"),
                            );
                        } else {
                            // 2027-01-01 GL-11a：字段路径可嵌套（`outer.inner.x`）；逐段校验结构体/元组/固定数组/非位域/存在。
                            let mut cur = target;
                            for seg in fname.split('.') {
                                let cur_is_tuple = matches!(self.types.data(cur), TyData::Tuple(_));
                                let cur_is_array =
                                    matches!(self.types.data(cur), TyData::Array { .. });
                                if !matches!(
                                    self.types.data(cur),
                                    TyData::Struct(_) | TyData::Tuple(_) | TyData::Array { .. }
                                ) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            expr.span,
                                            format!(
                                                "`offset_of` 字段路径 `{fname}` 的 `.{}` 基类型不是结构体/元组/固定数组，无法求偏移",
                                                seg
                                            ),
                                        )
                                        .with_help(
                                            "字段路径每段都必须是结构体字段、元组数字下标或固定数组下标（如 `offset_of(Outer, inner.x)`/`offset_of(Wrapper, pair.1)`/`offset_of([[u8; 2]; 2], 1.0)`）",
                                        ),
                                    );
                                    break;
                                }
                                // OQ-U-05：位域没有独立字节偏移 → 显式拒绝（`size_of`/`align_of` 仍用布局）。
                                if self.types.bit_field_named(cur, seg).is_some() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            expr.span,
                                            format!(
                                                "位域 `{seg}` 没有独立字节偏移，不能用于 `offset_of`"
                                            ),
                                        )
                                        .with_help(
                                            "位域没有独立地址/偏移；`size_of`/`align_of` 可正常反映整体布局",
                                        ),
                                    );
                                    break;
                                }
                                match self.types.offset_field_by_name(cur, seg) {
                                    Some((_, _, next)) => cur = next,
                                    None => {
                                        let (msg, help) = if cur_is_tuple {
                                            let n = match self.types.data(cur) {
                                                TyData::Tuple(items) => items.len(),
                                                _ => 0,
                                            };
                                            (
                                                if direct {
                                                    format!("元组没有字段 `{seg}`（`offset_of`；数字下标须小于 {n}）")
                                                } else {
                                                    format!("元组没有字段 `{seg}`（`offset_of` 路径 `{fname}`；数字下标须小于 {n}）")
                                                },
                                                "元组类型用数字下标 `0..n-1`（如 `offset_of((i64, u8), 1)`）；结构体字段用字段名",
                                            )
                                        } else if cur_is_array {
                                            let n = match self.types.data(cur) {
                                                TyData::Array { len, .. } => *len,
                                                _ => 0,
                                            };
                                            (
                                                if direct {
                                                    format!("数组没有下标 `{seg}`（`offset_of`；下标须小于 {n}）")
                                                } else {
                                                    format!("数组没有下标 `{seg}`（`offset_of` 路径 `{fname}`；下标须小于 {n}）")
                                                },
                                                "固定数组用数字下标 `0..n-1`（如 `offset_of([u8; 4], 1)`）；嵌套数组用 `1.0` 路径",
                                            )
                                        } else {
                                            (
                                                if direct {
                                                    format!("结构体没有字段 `{seg}`（`offset_of`）")
                                                } else {
                                                    format!(
                                                        "结构体没有字段 `{seg}`（`offset_of` 路径 `{fname}`）"
                                                    )
                                                },
                                                if direct {
                                                    "字段名必须是该结构体的直接字段；元组结构体用数字下标 `0`/`1`（如 `offset_of(Pair, 0)`）"
                                                } else {
                                                    "字段路径每段都必须是结构体字段；元组结构体可用数字下标（如 `offset_of(Outer, inner.x)`/`offset_of(Wrapper, pair.1)`）"
                                                },
                                            )
                                        };
                                        self.diags.push(
                                            Diagnostic::error(codes::FIELD_UNKNOWN, expr.span, msg)
                                                .with_help(help),
                                        );
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    _ => {
                        if matches!(self.types.data(target), TyData::Format) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    "`Format` 没有布局，不能用于 `size_of`/`align_of`",
                                )
                                .with_help("`Format` 只能传给 print/format"),
                            );
                        }
                    }
                }
                Some(self.types.usize())
            }

            HirExprKind::Call { callee, args } => {
                // GL-04c M1（B14-R19；SL-3）：SpinGuard 存活期间禁止调用（含分配/嵌套锁/CS）；构造器 `Struct` 不算调用。
                if self.guard_depth > 0 && !matches!(callee, Callee::Struct(_)) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            expr.span,
                            "SpinGuard 存活期间禁止调用（SL-3：guard 内禁调用/分配/嵌套锁/CS）",
                        )
                        .with_help(
                            "guard 作用域内只做 `*g` 读/写与局部运算；调用/分配/加锁放到 guard 作用域之外（例如独立函数返回后）",
                        ),
                    );
                    return None;
                }
                // GL-04c M1（B14-R30；SL-6/OC-4）：CriticalSection 令牌存活期间禁止 spin_lock/call_once（CS↔SpinLock 不嵌套）
                if self.cs_depth > 0 && matches!(callee, Callee::SpinLock | Callee::CallOnce) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            expr.span,
                            "CriticalSection 令牌存活期间禁止 `spin_lock`/`call_once`（CS↔SpinLock 不嵌套；SL-6/OC-4）",
                        )
                        .with_help(
                            "先让 CS 令牌离开作用域（drop）再 spin_lock/call_once；guard 存活期也禁 critical_section_enter（SL-3）",
                        ),
                    );
                    return None;
                }
                // 实参按"期望类型"推断，这样字面量能落位到参数/字段类型上
                // （否则 `Point(1, 2)` 里的 1 会默认成 i32）
                match callee {
                    Callee::Fn(id) => {
                        if self.unsafe_depth == 0
                            && self.fn_unsafe.get(id.0 as usize).copied().unwrap_or(false)
                        {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSAFE_REQUIRED,
                                    expr.span,
                                    "安全上下文不能直接调用 `unsafe fn`；请包进 `unsafe { ... }`",
                                )
                                .with_help(
                                    "把该调用放入 `unsafe { ... }`；若整个函数是 unsafe 契约，可声明为 `unsafe fn`",
                                ),
                            );
                        }
                        let sig = self.fn_sigs.get(id.0 as usize).cloned();
                        match sig {
                            Some((params, ret)) => {
                                let arity_ok = params.len() == args.len();
                                for (index, arg) in args.iter_mut().enumerate() {
                                    let expected = params.get(index).copied();
                                    let _ = self.infer(arg, expected);
                                    // L8 C3b2：`&[T; N]` 实参 → `&[T]` 形参的 unsizing 强转。
                                    // 第 210 轮：`&String`/`&mut String` 实参 → `&str` 形参同样隐式强转。
                                    if let Some(want) = expected {
                                        self.coerce_ref_to_slice(arg, want);
                                        self.coerce_ref_string_to_str(arg, want);
                                        self.coerce_mut_ref_to_shared(arg, want);
                                    }
                                }
                                if !arity_ok {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::WRONG_ARITY,
                                            expr.span,
                                            format!(
                                                "这个函数需要 {} 个参数，这里给了 {} 个",
                                                params.len(),
                                                args.len()
                                            ),
                                        )
                                        .with_help("函数调用必须带括号并给全参数"),
                                    );
                                } else {
                                    for (arg, want) in args.iter().zip(params.iter()) {
                                        if let Some(actual) = arg.ty {
                                            self.expect(actual, *want, arg.span, "实参");
                                        }
                                    }
                                }
                                Some(ret)
                            }
                            None => None,
                        }
                    }

                    // D65 S5：`Ty::new(args)` —— 查关联函数表，成功后把 callee 改写成直接调用
                    Callee::AssocName { ty_name, method } => {
                        let found = self
                            .assoc_fns
                            .iter()
                            .find(|a| &a.ty_name == ty_name && &a.method == method)
                            .cloned();
                        let Some(a) = found else {
                            for arg in args.iter_mut() {
                                let _ = self.infer(arg, None);
                            }
                            let mut avail: Vec<String> = self
                                .assoc_fns
                                .iter()
                                .filter(|x| &x.ty_name == ty_name)
                                .map(|x| x.method.clone())
                                .collect();
                            avail.sort();
                            let help = if avail.is_empty() {
                                format!(
                                    "`{ty_name}` 没有关联函数；先写 `impl {ty_name} {{ fn ... }}`"
                                )
                            } else {
                                format!("`{ty_name}` 的关联函数：{}", avail.join("、"))
                            };
                            self.diags.push(
                                Diagnostic::error(
                                    codes::METHOD_NOT_FOUND,
                                    expr.span,
                                    format!("类型 `{ty_name}` 没有关联函数 `{method}`"),
                                )
                                .with_help(help),
                            );
                            return Some(self.types.never());
                        };
                        // 2027-01-03 GL-11c R12/R13：无接收者 `unsafe fn` 关联函数调用点必须处于 unsafe 上下文。
                        if a.is_unsafe && self.unsafe_depth == 0 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSAFE_REQUIRED,
                                    expr.span,
                                    format!(
                                        "安全上下文不能调用 `unsafe fn {method}`；请包进 `unsafe {{ ... }}`"
                                    ),
                                )
                                .with_help("把该关联函数调用放入 `unsafe { ... }`"),
                            );
                        }
                        if args.len() != a.params.len() {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                format!(
                                    "`{ty_name}::{method}` 需要 {} 个参数，却给了 {} 个",
                                    a.params.len(),
                                    args.len()
                                ),
                            ));
                        }
                        for (index, arg) in args.iter_mut().enumerate() {
                            let expected = a.params.get(index).copied();
                            if self.infer(arg, expected).is_some() {
                                if let Some(want) = expected {
                                    // 第 210 轮：先强转再 `expect`（`&[T;N]`→`&[T]` 与 `&String`→`&str`），
                                    // 否则关联函数实参的切片/String 强转会被 `expect` 误报。
                                    self.coerce_ref_to_slice(arg, want);
                                    self.coerce_ref_string_to_str(arg, want);
                                    self.coerce_mut_ref_to_shared(arg, want);
                                    if let Some(actual) = arg.ty {
                                        self.expect(actual, want, arg.span, "实参");
                                    }
                                }
                            }
                        }
                        *callee = Callee::Fn(a.fn_id);
                        Some(a.ret)
                    }

                    Callee::Struct(ty) => {
                        let ty = *ty;
                        let fields: Option<Vec<(String, TyId)>> = match self.types.data(ty) {
                            TyData::Struct(id) => self.types.struct_def(*id).map(|def| {
                                def.fields.iter().map(|f| (f.name.clone(), f.ty)).collect()
                            }),
                            _ => None,
                        };

                        match fields {
                            Some(fields) => {
                                for (index, arg) in args.iter_mut().enumerate() {
                                    let expected = fields.get(index).map(|(_, t)| *t);
                                    let _ = self.infer(arg, expected);
                                    // 第 212 轮：构造器字段也做 `&String`/`&mut String`→`&str`
                                    // 与 `&[T;N]`→`&[T]` 隐式强转（与函数实参一致，第 210 轮）。
                                    if let Some(want) = expected {
                                        self.coerce_ref_to_slice(arg, want);
                                        self.coerce_ref_string_to_str(arg, want);
                                        self.coerce_mut_ref_to_shared(arg, want);
                                    }
                                }
                                if fields.len() != args.len() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::WRONG_ARITY,
                                            expr.span,
                                            format!(
                                                "结构体构造需要 {} 个字段，这里给了 {} 个",
                                                fields.len(),
                                                args.len()
                                            ),
                                        )
                                        .with_help("按声明顺序传全部字段"),
                                    );
                                } else {
                                    for (arg, (fname, fty)) in args.iter().zip(fields.iter()) {
                                        if let Some(actual) = arg.ty {
                                            self.expect(
                                                actual,
                                                *fty,
                                                arg.span,
                                                &format!("字段 `{fname}`"),
                                            );
                                        }
                                    }
                                }
                                Some(ty)
                            }
                            None => None,
                        }
                    }

                    // L8c G3：prelude 变体构造（`Result::Ok(x)` / `Option::Some(x)`）
                    Callee::PreludeVariant {
                        enum_name,
                        variant,
                        enum_ty,
                        index,
                    } => {
                        let enum_name = enum_name.clone();
                        let variant = variant.clone();
                        if args.len() != 1 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::WRONG_ARITY,
                                    expr.span,
                                    format!(
                                        "`{enum_name}::{variant}(值)` 需要 1 个参数，这里给了 {}",
                                        args.len()
                                    ),
                                )
                                .with_help("变体构造要带 payload"),
                            );
                            return None;
                        }
                        let arg_ty = self.infer(&mut args[0], None);
                        let want = match expected {
                            Some(t) if self.prelude_instance_of(t, &enum_name) => t,
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::INFER_AMBIGUOUS,
                                        expr.span,
                                        format!("无法推断 `{enum_name}` 的实例：需要类型上下文"),
                                    )
                                    .with_help(format!(
                                        "给返回类型或 let 标注实参，例如 `Result<i64, i64> = {enum_name}::{variant}(...)`"
                                    )),
                                );
                                return None;
                            }
                        };
                        let Some(idx) = self.types.variant_index(want, &variant) else {
                            self.diags.push(Diagnostic::error(
                                codes::VARIANT_UNKNOWN,
                                expr.span,
                                format!("`{enum_name}` 没有变体 `{variant}`"),
                            ));
                            return None;
                        };
                        let payload = self.variant_payload(want, idx as u32).unwrap_or_default();
                        if payload.len() != args.len() {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                format!(
                                    "变体有 {} 个字段，这里给了 {} 个",
                                    payload.len(),
                                    args.len()
                                ),
                            ));
                        } else if let (Some(actual), Some(want_ty)) = (arg_ty, payload.first()) {
                            // 第 212 轮：prelude 变体 payload 也做 `&String`→`&str` 隐式强转。
                            self.coerce_ref_to_slice(&mut args[0], *want_ty);
                            self.coerce_ref_string_to_str(&mut args[0], *want_ty);
                            let actual = args[0].ty.unwrap_or(actual);
                            self.expect(actual, *want_ty, args[0].span, "变体 payload");
                        }
                        *enum_ty = want;
                        *index = idx as u32;
                        Some(want)
                    }
                    Callee::Variant { enum_ty, index } => {
                        let enum_ty = *enum_ty;
                        let index = *index;
                        let payload = self.variant_payload(enum_ty, index);

                        match payload {
                            Some(fields) => {
                                for (i, arg) in args.iter_mut().enumerate() {
                                    let expected = fields.get(i).copied();
                                    let _ = self.infer(arg, expected);
                                    // 第 212 轮：枚举变体 payload 字段也做 `&String`/`&mut String`→`&str`
                                    // 与 `&[T;N]`→`&[T]` 隐式强转（与函数实参/结构体构造器一致）。
                                    if let Some(want) = expected {
                                        self.coerce_ref_to_slice(arg, want);
                                        self.coerce_ref_string_to_str(arg, want);
                                        self.coerce_mut_ref_to_shared(arg, want);
                                    }
                                }
                                if fields.len() != args.len() {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::WRONG_ARITY,
                                            expr.span,
                                            format!(
                                                "这个变体有 {} 个字段，这里给了 {} 个",
                                                fields.len(),
                                                args.len()
                                            ),
                                        )
                                        .with_help("按变体声明顺序给全字段"),
                                    );
                                } else {
                                    for (arg, want) in args.iter().zip(fields.iter()) {
                                        if let Some(actual) = arg.ty {
                                            self.expect(actual, *want, arg.span, "变体字段");
                                        }
                                    }
                                }
                                Some(enum_ty)
                            }
                            None => None,
                        }
                    }

                    // L8b-3：原子内建（u32/u64 + 编译期常量内存序）。
                    Callee::Atomic(kind) => {
                        use crate::hir::AtomicOp;
                        let raw_bits = kind.bits();
                        let target_bits = self.types.target().pointer_bits;
                        let bits = if raw_bits == 0 { target_bits } else { raw_bits };
                        let atomic_ty = self.types.atomic(bits);
                        let ptr_ty = self.types.ptr(true, atomic_ty);
                        let int_ty = if raw_bits == 0 {
                            self.types.usize()
                        } else {
                            match bits {
                                8 => self.types.u8(),
                                16 => self.types.u16(),
                                32 => self.types.u32(),
                                _ => self.types.u64(),
                            }
                        };
                        let u32_ty = self.types.u32();
                        let unit = self.types.unit();
                        let op = kind.op();
                        let is_ptr = kind.is_ptr();
                        let want_len = match op {
                            AtomicOp::Load => 2usize,
                            AtomicOp::Store | AtomicOp::FetchAdd | AtomicOp::Xchg => 3usize,
                            AtomicOp::Cmpxchg => 4usize,
                        };
                        if args.len() != want_len {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::WRONG_ARITY,
                                    expr.span,
                                    format!("这个内建需要 {want_len} 个参数，这里给了 {}", args.len()),
                                )
                                .with_help("`atomic_load_u64(ptr, order)` / `atomic_store_u64(ptr, value, order)`；内存序用 `0u32..4u32`"),
                            );
                            return Some(unit);
                        }
                        let ptr_actual = self.infer(&mut args[0], Some(ptr_ty));
                        if let Some(t) = ptr_actual {
                            self.expect(t, ptr_ty, args[0].span, "第一个参数（原子指针）");
                        }
                        // 值参数：store/fetch_add/xchg 在 args[1]；cmpxchg 有 expected/new 两个。
                        // 2027-01-03 GL-11c R13：`AtomicPtr<T>` 操作的值/返回类型为 `*mut T`（load 由期望类型
                        // 推断 T；store/xchg/cmpxchg 由指针实参推断 T）；整数原子仍用 int_ty。
                        let mut value_ty = int_ty;
                        if is_ptr {
                            match op {
                                AtomicOp::Load => {
                                    match expected {
                                        Some(exp) => match self.types.data(exp).clone() {
                                            TyData::Ptr { mutable: true, .. } => value_ty = exp,
                                            _ => {
                                                self.diags.push(
                                Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    expr.span,
                                    format!(
                                        "`atomic_load_ptr` 的结果必须是 `*mut T`，这里是 `{}`",
                                        self.type_name(exp)
                                    ),
                                )
                                .with_help("写 `let p: *mut T = atomic_load_ptr(A, 4u32)`"),
                            );
                                                return Some(unit);
                                            }
                                        },
                                        None => {
                                            self.diags.push(
                            Diagnostic::error(
                                codes::INFER_AMBIGUOUS,
                                expr.span,
                                "无法推断 `atomic_load_ptr` 的指针类型：需要类型上下文",
                            )
                            .with_help("写 `let p: *mut T = atomic_load_ptr(A, 4u32)`"),
                        );
                                            return Some(unit);
                                        }
                                    }
                                }
                                AtomicOp::Store | AtomicOp::Xchg => {
                                    let actual = self.infer(&mut args[1], None);
                                    match actual.map(|t| (t, self.types.data(t).clone())) {
                                        Some((
                                            t,
                                            TyData::Ptr {
                                                mutable: true,
                                                inner,
                                            },
                                        )) => {
                                            let want = self.types.ptr(true, inner);
                                            self.expect(t, want, args[1].span, "原子指针值");
                                            value_ty = want;
                                        }
                                        Some((t, _)) => {
                                            self.diags.push(
                                                Diagnostic::error(
                                                    codes::TYPE_MISMATCH,
                                                    args[1].span,
                                                    format!(
                                        "原子指针操作的值必须是 `*mut T`，这里是 `{}`",
                                        self.type_name(t)
                                    ),
                                                )
                                                .with_help("用 `&mut x as *mut T` 或指针变量"),
                                            );
                                            return Some(unit);
                                        }
                                        None => return Some(unit),
                                    }
                                }
                                AtomicOp::Cmpxchg => {
                                    let actual = self.infer(&mut args[1], None);
                                    match actual.map(|t| (t, self.types.data(t).clone())) {
                                        Some((
                                            t,
                                            TyData::Ptr {
                                                mutable: true,
                                                inner,
                                            },
                                        )) => {
                                            let want = self.types.ptr(true, inner);
                                            self.expect(
                                                t,
                                                want,
                                                args[1].span,
                                                "原子 cmpxchg 的期望值",
                                            );
                                            let second = self.infer(&mut args[2], Some(want));
                                            if let Some(t2) = second {
                                                self.expect(
                                                    t2,
                                                    want,
                                                    args[2].span,
                                                    "原子 cmpxchg 的新值",
                                                );
                                            }
                                            value_ty = want;
                                        }
                                        Some((t, _)) => {
                                            self.diags.push(
                                                Diagnostic::error(
                                                    codes::TYPE_MISMATCH,
                                                    args[1].span,
                                                    format!(
                                        "原子指针操作的值必须是 `*mut T`，这里是 `{}`",
                                        self.type_name(t)
                                    ),
                                                )
                                                .with_help("用 `&mut x as *mut T` 或指针变量"),
                                            );
                                            return Some(unit);
                                        }
                                        None => return Some(unit),
                                    }
                                }
                                AtomicOp::FetchAdd => return Some(unit),
                            }
                        } else {
                            let value_idxs: &[usize] = match op {
                                AtomicOp::Load => &[],
                                AtomicOp::Store | AtomicOp::FetchAdd | AtomicOp::Xchg => &[1],
                                AtomicOp::Cmpxchg => &[1, 2],
                            };
                            for idx in value_idxs {
                                let v_actual = self.infer(&mut args[*idx], Some(int_ty));
                                if let Some(t) = v_actual {
                                    self.expect(t, int_ty, args[*idx].span, "原子操作的值");
                                }
                            }
                        }
                        let order_idx = want_len - 1;
                        let order_span = args[order_idx].span;
                        let ordering_variant = ordering_variant_value(self.types, &args[order_idx]);
                        let o_actual = if ordering_variant.is_some() {
                            self.infer(&mut args[order_idx], None)
                        } else {
                            self.infer(&mut args[order_idx], Some(u32_ty))
                        };
                        if ordering_variant.is_none() {
                            if let Some(t) = o_actual {
                                self.expect(t, u32_ty, order_span, "内存序参数");
                            }
                        }
                        let order_val = match &args[order_idx].kind {
                            HirExprKind::Int { value, .. } => Some(*value),
                            _ => ordering_variant_value(self.types, &args[order_idx]),
                        };
                        match order_val {
                            None => self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    order_span,
                                    "原子操作的内存序必须是编译期常量（u32 字面量或 Ordering 变体）",
                                )
                                .with_help("例如 `4u32` 或 `Ordering::SeqCst`；0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst"),
                            ),
                            Some(v) => {
                                let allowed: &[u64] = match op {
                                    AtomicOp::Load => &[0, 1, 4],
                                    AtomicOp::Store => &[0, 2, 4],
                                    // RMW / cmpxchg：5 种内存序都允许
                                    AtomicOp::FetchAdd | AtomicOp::Xchg | AtomicOp::Cmpxchg => {
                                        &[0, 1, 2, 3, 4]
                                    }
                                };
                                if v > 4 {
                                    self.diags.push(Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        order_span,
                                        format!("内存序常量 {v} 越界：只有 0..=4"),
                                    ));
                                } else if !allowed.contains(&v) {
                                    let what = match op {
                                        AtomicOp::Load => "原子 load",
                                        AtomicOp::Store => "原子 store",
                                        AtomicOp::FetchAdd => "原子 fetch_add",
                                        AtomicOp::Xchg => "原子 xchg",
                                        AtomicOp::Cmpxchg => "原子 cmpxchg",
                                    };
                                    self.diags.push(Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        order_span,
                                        format!("{what} 不接受这个内存序（load 只允许 0/1/4，store 只允许 0/2/4）"),
                                    ));
                                }
                            }
                        }
                        match op {
                            // 返回旧值（cmpxchg 也是旧值；旧值 == expected 即成功）
                            AtomicOp::Load
                            | AtomicOp::FetchAdd
                            | AtomicOp::Xchg
                            | AtomicOp::Cmpxchg => Some(value_ty),
                            AtomicOp::Store => Some(unit),
                        }
                    }
                    // L8c：Vec 内建（v1：new/len/free；push/get 在下一刀）
                    // L9a：间接调用 —— callee 表达式的类型必须是 fn(...) -> R
                    Callee::Indirect { callee } => {
                        let c_actual = self.infer(callee, None);
                        let (params, ret) = match c_actual.map(|t| self.types.data(t).clone()) {
                            Some(TyData::Fn {
                                params,
                                ret,
                                is_unsafe,
                            }) => {
                                if is_unsafe && self.unsafe_depth == 0 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSAFE_REQUIRED,
                                            expr.span,
                                            "安全上下文不能通过函数指针调用 `unsafe fn`；请包进 `unsafe { ... }`",
                                        )
                                        .with_help("把该间接调用放入 `unsafe { ... }`"),
                                    );
                                }
                                (params, ret)
                            }
                            // D67 S3：捕获闭包值也可以直接调用
                            Some(TyData::Closure { params, ret, .. }) => (params, ret),
                            // D67 S3c：`&dyn Fn(A) -> R` 可调用 trait object
                            Some(TyData::DynFnObject { params, ret }) => (params, ret),
                            Some(TyData::Ref { inner, .. }) => {
                                match self.types.data(inner).clone() {
                                    TyData::DynFnObject { params, ret } => (params, ret),
                                    _ => {
                                        self.diags.push(Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            expr.span,
                                            "间接调用的目标不是函数指针（需要 `fn(...) -> R` 类型）",
                                        ));
                                        return None;
                                    }
                                }
                            }
                            Some(_) | None => {
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    expr.span,
                                    "间接调用的目标不是函数指针（需要 `fn(...) -> R` 类型）",
                                ));
                                return None;
                            }
                        };
                        if params.len() != args.len() {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                format!(
                                    "函数指针需要 {} 个参数，这里给了 {}",
                                    params.len(),
                                    args.len()
                                ),
                            ));
                        }
                        for (index, arg) in args.iter_mut().enumerate() {
                            let expected = params.get(index).copied();
                            let _ = self.infer(arg, expected);
                            if let Some(want) = expected {
                                self.coerce_ref_to_slice(arg, want);
                                self.coerce_ref_string_to_str(arg, want);
                                self.coerce_mut_ref_to_shared(arg, want);
                            }
                            if let (Some(a), Some(w)) = (arg.ty, expected) {
                                self.expect(a, w, arg.span, "间接调用实参");
                            }
                        }
                        Some(ret)
                    }
                    // GAP-07 主线 R27：`UserPtr<T>` 构造/取地址（用户地址句柄；不能直接解引用/索引）
                    Callee::UserPtrFrom => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_ptr_from` 需要 1 个参数：`user_ptr_from(addr)`",
                            ));
                            return None;
                        }
                        let usz = self.types.usize();
                        let addr = self.infer(&mut args[0], Some(usz))?;
                        self.expect(addr, usz, args[0].span, "`user_ptr_from` 的地址");
                        match expected {
                            Some(t) if matches!(self.types.data(t), TyData::UserPtr(_)) => Some(t),
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::INFER_AMBIGUOUS,
                                        expr.span,
                                        "无法推断 `UserPtr<T>` 的元素类型：需要类型上下文",
                                    )
                                    .with_help("写 `let p: UserPtr<u8> = user_ptr_from(addr)`"),
                                );
                                None
                            }
                        }
                    }
                    Callee::UserPtrAddr => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_ptr_addr` 需要 1 个参数：`user_ptr_addr(p)`",
                            ));
                            return None;
                        }
                        let arg = self.infer(&mut args[0], None)?;
                        match self.types.data(arg).clone() {
                            TyData::UserPtr(_) => {
                                let usz = self.types.usize();
                                if let Some(exp) = expected {
                                    self.expect(usz, exp, expr.span, "`user_ptr_addr` 的结果");
                                }
                                Some(usz)
                            }
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        expr.span,
                                        format!(
                                            "`user_ptr_addr` 的参数必须是 `UserPtr<T>`，这里是 `{}`",
                                            self.type_name(arg)
                                        ),
                                    )
                                    .with_help(
                                        "写 `let p: UserPtr<u8> = user_ptr_from(addr); let a = user_ptr_addr(p)`",
                                    ),
                                );
                                None
                            }
                        }
                    }
                    // GAP-07 新一批 R13：`user_slice_addr(s)`——`UserSlice<T>` 基址 → `usize`（安全、纯地址读；
                    // 不验证映射/权限；与 `user_ptr_addr` 对称）。
                    Callee::UserSliceAddr => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_slice_addr` 需要 1 个参数：`user_slice_addr(s)`",
                            ));
                            return None;
                        }
                        let arg = self.infer(&mut args[0], None)?;
                        match self.types.data(arg).clone() {
                            TyData::UserSlice(_) => {
                                let usz = self.types.usize();
                                if let Some(exp) = expected {
                                    self.expect(usz, exp, expr.span, "`user_slice_addr` 的结果");
                                }
                                Some(usz)
                            }
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        expr.span,
                                        format!(
                                            "`user_slice_addr` 的参数必须是 `UserSlice<T>`，这里是 `{}`",
                                            self.type_name(arg)
                                        ),
                                    )
                                    .with_help(
                                        "写 `let s: UserSlice<u8> = user_slice_from(addr, len); let a = user_slice_addr(s)`",
                                    ),
                                );
                                None
                            }
                        }
                    }
                    Callee::UserSliceFrom => {
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_slice_from` 需要 2 个参数：`user_slice_from(addr, len)`",
                            ));
                            return None;
                        }
                        let usz = self.types.usize();
                        let addr = self.infer(&mut args[0], Some(usz))?;
                        self.expect(addr, usz, args[0].span, "`user_slice_from` 的地址");
                        let len = self.infer(&mut args[1], Some(usz))?;
                        self.expect(len, usz, args[1].span, "`user_slice_from` 的长度");
                        match expected {
                            Some(t) if matches!(self.types.data(t), TyData::UserSlice(_)) => {
                                Some(t)
                            }
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::INFER_AMBIGUOUS,
                                        expr.span,
                                        "无法推断 `UserSlice<T>` 的元素类型：需要类型上下文",
                                    )
                                    .with_help(
                                        "写 `let s: UserSlice<u8> = user_slice_from(addr, len)`",
                                    ),
                                );
                                None
                            }
                        }
                    }
                    // GAP-07 主线 R28：`user_copy_in(buf, user_slice) -> usize`——内核缓冲 ← 用户内存。
                    // 当前无页表/故障处理校验（地址合法性未验证）→ 必须 `unsafe`；长度按 min(用户, 缓冲) 夹取。
                    Callee::UserCopyIn => {
                        if self.unsafe_depth == 0 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSAFE_REQUIRED,
                                    expr.span,
                                    "`user_copy_in` 必须在 `unsafe` 块内调用（当前没有页表/故障处理校验，用户地址合法性未验证；GAP-07 后续轮补 validate）",
                                )
                                .with_help("写 `unsafe { let n = user_copy_in(&mut buf, s) }`"),
                            );
                        }
                        let usz = self.types.usize();
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_copy_in` 需要 2 个参数：`user_copy_in(buf, user_slice)`",
                            ));
                            return None;
                        }
                        let src_actual = self.infer(&mut args[1], None)?;
                        let elem = match self.types.data(src_actual).clone() {
                            TyData::UserSlice(e) => e,
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[1].span,
                                        format!(
                                            "`user_copy_in` 的第二个参数必须是 `UserSlice<T>`，这里是 `{}`",
                                            self.type_name(src_actual)
                                        ),
                                    )
                                    .with_help(
                                        "写 `let s: UserSlice<u8> = user_slice_from(addr, len); user_copy_in(&mut buf, s)`",
                                    ),
                                );
                                return None;
                            }
                        };
                        if !user_copy_elem_ok(self.types, elem, 0) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[1].span,
                                    format!(
                                        "`user_copy_in`/`user_copy_out` 的元素只支持可复制纯数据（不含 String/Vec/Box/UserPtr/引用/指针/函数指针/令牌）：这里是 `{}`",
                                        self.type_name(elem)
                                    ),
                                )
                                .with_help("用标量/纯数据 struct/enum/数组/元组（如 `[u8; N]`/`[i64; N]`）"),
                            );
                            return None;
                        }
                        let slice_ty = self.types.slice(elem);
                        let want = self.types.reference(true, slice_ty);
                        let dst_actual = self.infer(&mut args[0], Some(want));
                        if let Some(t) = dst_actual {
                            if t != want && !self.coerce_ref_to_slice(&mut args[0], want) {
                                self.expect(t, want, args[0].span, "`user_copy_in` 的缓冲区");
                            }
                        }
                        if let Some(exp) = expected {
                            self.expect(usz, exp, expr.span, "`user_copy_in` 的结果");
                        }
                        Some(usz)
                    }
                    // GAP-07 主线 R28：`user_copy_out(user_slice, src) -> usize`——用户内存 ← 内核缓冲。
                    Callee::UserCopyOut => {
                        if self.unsafe_depth == 0 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSAFE_REQUIRED,
                                    expr.span,
                                    "`user_copy_out` 必须在 `unsafe` 块内调用（当前没有页表/故障处理校验，用户地址合法性未验证；GAP-07 后续轮补 validate）",
                                )
                                .with_help("写 `unsafe { let n = user_copy_out(s, &src) }`"),
                            );
                        }
                        let usz = self.types.usize();
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_copy_out` 需要 2 个参数：`user_copy_out(user_slice, src)`",
                            ));
                            return None;
                        }
                        let dst_actual = self.infer(&mut args[0], None)?;
                        let elem = match self.types.data(dst_actual).clone() {
                            TyData::UserSlice(e) => e,
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!(
                                            "`user_copy_out` 的第一个参数必须是 `UserSlice<T>`，这里是 `{}`",
                                            self.type_name(dst_actual)
                                        ),
                                    )
                                    .with_help(
                                        "写 `let s: UserSlice<u8> = user_slice_from(addr, len); user_copy_out(s, &src)`",
                                    ),
                                );
                                return None;
                            }
                        };
                        if !user_copy_elem_ok(self.types, elem, 0) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[0].span,
                                    format!(
                                        "`user_copy_in`/`user_copy_out` 的元素只支持可复制纯数据（不含 String/Vec/Box/UserPtr/引用/指针/函数指针/令牌）：这里是 `{}`",
                                        self.type_name(elem)
                                    ),
                                )
                                .with_help("用标量/纯数据 struct/enum/数组/元组（如 `[u8; N]`/`[i64; N]`）"),
                            );
                            return None;
                        }
                        let slice_ty = self.types.slice(elem);
                        let want = self.types.reference(false, slice_ty);
                        let src_actual = self.infer(&mut args[1], Some(want));
                        if let Some(t) = src_actual {
                            if t != want && !self.coerce_ref_to_slice(&mut args[1], want) {
                                self.expect(t, want, args[1].span, "`user_copy_out` 的源");
                            }
                        }
                        if let Some(exp) = expected {
                            self.expect(usz, exp, expr.span, "`user_copy_out` 的结果");
                        }
                        Some(usz)
                    }
                    // GAP-07 主线 R37：`user_copy_in_checked`/`user_copy_out_checked`——i64 状态：
                    // `-1` = 算术范围非法/空指针（EFAULT 语义，不触碰内存）；`>= 0` = 实际拷贝元素数
                    // （0 = 空拷贝成功，与 EFAULT 可区分）；仍必须 `unsafe`（无页表/故障校验）。
                    Callee::UserCopyInChecked => {
                        self.check_user_copy_checked(expr.span, args, expected, false)
                    }
                    Callee::UserCopyOutChecked => {
                        self.check_user_copy_checked(expr.span, args, expected, true)
                    }
                    // GAP-07 新一批 R2：`user_read_checked`/`user_write_checked`——单元素 checked 读/写，
                    // i64 状态：0=成功、-1=算术非法/空指针/索引越界（不触碰内存）；仍必须 `unsafe`。
                    Callee::UserReadChecked => {
                        self.check_user_rw_checked(expr.span, args, expected, false)
                    }
                    Callee::UserWriteChecked => {
                        self.check_user_rw_checked(expr.span, args, expected, true)
                    }
                    // GAP-07 新一批 R14：字节级严格批量 checked 读/写（`UserSlice<u8>` + offset/len + 内核缓冲）
                    Callee::UserReadBytesChecked => {
                        self.check_user_bytes_checked(expr.span, args, expected, false)
                    }
                    Callee::UserWriteBytesChecked => {
                        self.check_user_bytes_checked(expr.span, args, expected, true)
                    }
                    // GAP-07 主线 R29：用户地址范围**算术**校验（非空/不溢出/≤ 用户半区上限）。
                    // 纯计算、不访问内存、不需要 `unsafe`；**不验证映射/权限/页表**（后续轮）。
                    Callee::UserPtrInRange => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_ptr_in_range` 需要 1 个参数：`user_ptr_in_range(p)`",
                            ));
                            return None;
                        }
                        let arg = self.infer(&mut args[0], None)?;
                        if !matches!(self.types.data(arg), TyData::UserPtr(_)) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    args[0].span,
                                    format!(
                                        "`user_ptr_in_range` 的参数必须是 `UserPtr<T>`，这里是 `{}`",
                                        self.type_name(arg)
                                    ),
                                )
                                .with_help(
                                    "写 `let p: UserPtr<u8> = user_ptr_from(addr); user_ptr_in_range(p)`",
                                ),
                            );
                            return None;
                        }
                        let b = self.types.bool();
                        if let Some(exp) = expected {
                            self.expect(b, exp, expr.span, "`user_ptr_in_range` 的结果");
                        }
                        Some(b)
                    }
                    Callee::UserSliceInRange => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`user_slice_in_range` 需要 1 个参数：`user_slice_in_range(s)`",
                            ));
                            return None;
                        }
                        let arg = self.infer(&mut args[0], None)?;
                        if !matches!(self.types.data(arg), TyData::UserSlice(_)) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    args[0].span,
                                    format!(
                                        "`user_slice_in_range` 的参数必须是 `UserSlice<T>`，这里是 `{}`",
                                        self.type_name(arg)
                                    ),
                                )
                                .with_help(
                                    "写 `let s: UserSlice<u8> = user_slice_from(addr, len); user_slice_in_range(s)`",
                                ),
                            );
                            return None;
                        }
                        let b = self.types.bool();
                        if let Some(exp) = expected {
                            self.expect(b, exp, expr.span, "`user_slice_in_range` 的结果");
                        }
                        Some(b)
                    }
                    // GL-11c 主线 R25/R26：`box_new(x) -> Box<T>`（堆上单值；T = 可拥有类型，
                    // 不含引用/指针/函数指针/切片/闭包/令牌/原子/共享单元；对齐 ≤16 才能用 malloc）。
                    Callee::BoxNew => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`box_new` 需要 1 个参数：`box_new(x)`",
                            ));
                            return None;
                        }
                        // B3-R4（GL-11c）：期望类型是 `Box<E>` 时把 E 传给实参 → `let b: Box<Vec<i64>> = box_new(vec_new())`、
                        // `box_new(hashmap_new())`、`box_new(box_new(vec_new()))` 都能推断（多层递归）。
                        let elem_expected = expected.and_then(|e| match self.types.data(e) {
                            TyData::Box(inner) => Some(*inner),
                            _ => None,
                        });
                        let elem = self.infer(&mut args[0], elem_expected)?;
                        if !box_elem_ok(self.types, elem, 0) {
                            let msg = format!(
                                "`Box<T>` 暂不支持元素 `{}`：元素不能含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元（生命周期与别名追踪后续轮）",
                                self.type_name(elem)
                            );
                            self.diags.push(
                                Diagnostic::error(codes::UNSUPPORTED, expr.span, msg).with_help(
                                    "用标量/纯数据/`String`/`Vec`/`Box` 或它们的 struct/enum/数组/元组；`let b: Box<i64> = box_new(42i64)`",
                                ),
                            );
                            return None;
                        }
                        let align = self.types.layout_of(elem).align;
                        if align > 16 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    format!(
                                        "`Box<T>` 暂不支持对齐 {} 的元素 `{}`（malloc 只保证 16 对齐）",
                                        align,
                                        self.type_name(elem)
                                    ),
                                )
                                .with_help("去掉 `#[repr(align(N))]`（N>16）或改用 `alloc`+`align` 手工分配"),
                            );
                            return None;
                        }
                        let boxed = self.types.box_ty(elem);
                        if let Some(exp) = expected {
                            self.expect(boxed, exp, expr.span, "`box_new` 的结果");
                        }
                        Some(boxed)
                    }
                    // 2027-01-02 GL-08/GL-11c：`box_try_new(x) -> Option<Box<T>>`（可失败装箱；
                    // malloc 失败返回 None 并析构已移入的值；`Box::try_new` 同义）。
                    Callee::BoxTryNew => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`box_try_new` 需要 1 个参数：`box_try_new(x)`",
                            ));
                            return None;
                        }
                        let elem_expected =
                            expected
                                .and_then(|e| self.option_payload(e))
                                .and_then(|inner| match self.types.data(inner) {
                                    TyData::Box(elem) => Some(*elem),
                                    _ => None,
                                });
                        let elem = self.infer(&mut args[0], elem_expected)?;
                        if !box_elem_ok(self.types, elem, 0) {
                            let msg = format!(
                                "`Box<T>` 暂不支持元素 `{}`：元素不能含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元（生命周期与别名追踪后续轮）",
                                self.type_name(elem)
                            );
                            self.diags.push(
                                Diagnostic::error(codes::UNSUPPORTED, expr.span, msg).with_help(
                                    "用标量/纯数据/`String`/`Vec`/`Box` 或它们的 struct/enum/数组/元组；`let b: Option<Box<i64>> = Box::try_new(42i64)`",
                                ),
                            );
                            return None;
                        }
                        let align = self.types.layout_of(elem).align;
                        if align > 16 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    format!(
                                        "`Box<T>` 暂不支持对齐 {} 的元素 `{}`（malloc 只保证 16 对齐）",
                                        align,
                                        self.type_name(elem)
                                    ),
                                )
                                .with_help("去掉 `#[repr(align(N))]`（N>16）或改用 `alloc`+`align` 手工分配"),
                            );
                            return None;
                        }
                        let boxed = self.types.box_ty(elem);
                        let opt = option_ty_for(self.types, boxed);
                        if let Some(exp) = expected {
                            if exp != opt {
                                self.expect(opt, exp, expr.span, "`box_try_new` 的结果");
                            }
                        }
                        Some(opt)
                    }
                    // GL-11c 主线 R26：`box_take(b) -> T`——把 Box 里的值移出来并释放 Box 外壳。
                    Callee::BoxTake => {
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`box_take` 需要 1 个参数：`box_take(b)`",
                            ));
                            return None;
                        }
                        let arg = self.infer(&mut args[0], None)?;
                        match self.types.data(arg).clone() {
                            TyData::Box(elem) => {
                                if let Some(exp) = expected {
                                    self.expect(elem, exp, expr.span, "`box_take` 的结果");
                                }
                                Some(elem)
                            }
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        expr.span,
                                        format!(
                                            "`box_take` 的参数必须是 `Box<T>`，这里是 `{}`",
                                            self.type_name(arg)
                                        ),
                                    )
                                    .with_help(
                                        "写 `let b: Box<i64> = box_new(1i64); let x = box_take(b)`",
                                    ),
                                );
                                None
                            }
                        }
                    }
                    Callee::Vec(kind) => {
                        use crate::hir::VecBuiltin;
                        // B3-R4（GL-11c）：`Box<Vec<T>>` 作接收者 → 自动 `*b`（与手写 `vec_push(*b, x)` 同路）。
                        self.box_deref_receiver(args);
                        let usize_ty = self.types.usize();
                        let unit = self.types.unit();
                        let bool_ty = self.types.bool();
                        match *kind {
                            VecBuiltin::New => {
                                if !args.is_empty() {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_new` 不需要参数",
                                    ));
                                    return None;
                                }
                                match expected {
                                    Some(t) if self.vec_elem(t).is_some() => Some(t),
                                    _ => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::INFER_AMBIGUOUS,
                                                expr.span,
                                                "无法推断 `Vec<T>` 的元素类型：需要类型上下文",
                                            )
                                            .with_help("写 `let v: Vec<i64> = vec_new()`"),
                                        );
                                        None
                                    }
                                }
                            }
                            // 第 236 轮：`vec_with_capacity(n) -> Vec<T>`——预分配容量 n；
                            // T 由期望类型决定；n 须 usize；n==0 不分配。
                            VecBuiltin::WithCapacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_with_capacity` 需要 1 个参数：`vec_with_capacity(n)`",
                                    ));
                                    return None;
                                }
                                let n = self.infer(&mut args[0], Some(usize_ty));
                                if let Some(t) = n {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[0].span,
                                        "vec_with_capacity 的容量",
                                    );
                                }
                                match expected {
                                    Some(t) if self.vec_elem(t).is_some() => Some(t),
                                    _ => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::INFER_AMBIGUOUS,
                                                expr.span,
                                                "无法推断 `Vec<T>` 的元素类型：需要类型上下文",
                                            )
                                            .with_help(
                                                "写 `let v: Vec<i64> = vec_with_capacity(8usize)`",
                                            ),
                                        );
                                        None
                                    }
                                }
                            }
                            // 2027-01-01 GL-11c：`vec_try_with_capacity(n) -> Option<Vec<T>>`——可失败
                            // 预分配：`Some(Vec)` 成功、`None` = 溢出/malloc 失败（不 panic）；n 须 `usize`；
                            // T 由 `Option<Vec<T>>` 上下文决定（`vec_new`/`vec_with_capacity` 同口径）。
                            VecBuiltin::TryWithCapacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_try_with_capacity` 需要 1 个参数：`vec_try_with_capacity(n)`",
                                    ));
                                    return None;
                                }
                                let n = self.infer(&mut args[0], Some(usize_ty));
                                if let Some(t) = n {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[0].span,
                                        "vec_try_with_capacity 的容量",
                                    );
                                }
                                match expected {
                                    Some(t)
                                        if self
                                            .option_payload(t)
                                            .and_then(|inner| self.vec_elem(inner))
                                            .is_some() =>
                                    {
                                        Some(t)
                                    }
                                    Some(_) => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::TYPE_MISMATCH,
                                                expr.span,
                                                "`vec_try_with_capacity` 返回 `Option<Vec<T>>`：期望类型不是 `Option<Vec<...>>`",
                                            )
                                            .with_help(
                                                "写 `let o: Option<Vec<i64>> = vec_try_with_capacity(8usize)`",
                                            ),
                                        );
                                        None
                                    }
                                    None => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::INFER_AMBIGUOUS,
                                                expr.span,
                                                "无法推断 `Vec<T>` 的元素类型：需要 `Option<Vec<T>>` 类型上下文",
                                            )
                                            .with_help(
                                                "写 `let o: Option<Vec<i64>> = vec_try_with_capacity(8usize)`",
                                            ),
                                        );
                                        None
                                    }
                                }
                            }
                            VecBuiltin::Len | VecBuiltin::Free => {
                                let want = if matches!(*kind, VecBuiltin::Len) {
                                    usize_ty
                                } else {
                                    unit
                                };
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "这个内建需要 1 个参数：`vec_len(v)` / `vec_free(v)`",
                                    ));
                                    return Some(want);
                                }
                                let actual = self.infer(&mut args[0], None);
                                let elem = actual.and_then(|t| self.vec_elem(t));
                                let typed = match actual {
                                    Some(_) if elem.is_some() => Some(want),
                                    Some(t) => {
                                        self.diags.push(Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            format!(
                                                "需要 `Vec<T>`，这里是 `{}`",
                                                self.type_name(t)
                                            ),
                                        ));
                                        None
                                    }
                                    None => None,
                                };
                                // D75：显式释放是手动内存管理，必须显式 `unsafe`；自动清理走作用域 Drop。
                                if matches!(*kind, VecBuiltin::Free) && self.unsafe_depth == 0 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSAFE_REQUIRED,
                                            expr.span,
                                            "`vec_free` 必须包在 `unsafe` 里",
                                        )
                                        .with_help(
                                            "写 `unsafe { vec_free(v) }`；不要手动释放时让作用域结束自动清理",
                                        ),
                                    );
                                }
                                // 第 225 轮曾拒绝非 Copy 元素的 `vec_free`（旧行为只 free 缓冲、不析构元素）；
                                // 第 226 轮起 MIR 携带元素类型，`vec_free` 先逐个析构 owned 元素再 free 缓冲。
                                typed
                            }
                            VecBuiltin::Pop => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_pop` 需要 1 个参数：`vec_pop(v)`",
                                    ));
                                    return None;
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_pop` 的参数必须是 `Vec<T>`",
                                    ));
                                    return None;
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`vec_pop` 要修改 Vec，参数必须是可变地点（`let mut`）",
                                        )
                                        .with_help("写 `let mut v: Vec<i64> = vec_new()`"),
                                    );
                                }
                                Some(elem)
                            }
                            VecBuiltin::Set => {
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_set` 需要 3 个参数：`vec_set(v, index, value)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_set` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return Some(unit);
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_set` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                let idx = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = idx {
                                    self.expect(t, usize_ty, args[1].span, "vec_set 的下标");
                                }
                                let v = self.infer(&mut args[2], Some(elem));
                                if v.is_some() {
                                    // 第 215 轮：`vec_set(v, i, &s)` 的值也做隐式强转。
                                    self.coerce_ref_to_slice(&mut args[2], elem);
                                    self.coerce_ref_string_to_str(&mut args[2], elem);
                                    if let Some(t) = args[2].ty {
                                        self.expect(t, elem, args[2].span, "vec_set 的值");
                                    }
                                }
                                Some(unit)
                            }
                            VecBuiltin::Clear => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_clear` 需要 1 个参数：`vec_clear(v)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                if elem.is_none() {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_clear` 的参数必须是 `Vec<T>`",
                                    ));
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_clear` 要修改 Vec，参数必须是可变地点（`let mut`）",
                                    ));
                                }
                                // 第 226 轮起 `vec_clear` 逐个析构 owned 元素后再把 len 归零
                                //（第 225 轮曾明确拒绝非 Copy 元素；现在已实现）。
                                Some(unit)
                            }
                            VecBuiltin::Insert => {
                                // 第 227 轮：`vec_insert(v, index, value)`——`0 <= index <= len` 可插到末尾；
                                // owned 元素由 codegen 用 memmove 移位（move 语义），value 是 move 进。
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_insert` 需要 3 个参数：`vec_insert(v, index, value)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_insert` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return Some(unit);
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_insert` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                let idx = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = idx {
                                    self.expect(t, usize_ty, args[1].span, "vec_insert 的下标");
                                }
                                let v = self.infer(&mut args[2], Some(elem));
                                if v.is_some() {
                                    // 与 vec_push/vec_set 一致：插入值也做 `&String`→`&str` 等隐式强转。
                                    self.coerce_ref_to_slice(&mut args[2], elem);
                                    self.coerce_ref_string_to_str(&mut args[2], elem);
                                    if let Some(t) = args[2].ty {
                                        self.expect(t, elem, args[2].span, "vec_insert 的值");
                                    }
                                }
                                Some(unit)
                            }
                            VecBuiltin::Remove => {
                                // 第 227 轮：`vec_remove(v, index) -> T`——`index < len`；返回被移除元素
                                //（owned 元素 = move 给调用方；其余元素 memmove 左移一位）。
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_remove` 需要 2 个参数：`vec_remove(v, index)`",
                                    ));
                                    return None;
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_remove` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return None;
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_remove` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                let i_actual = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = i_actual {
                                    self.expect(t, usize_ty, args[1].span, "vec_remove 的下标");
                                }
                                Some(elem)
                            }
                            // 第 258 轮：`vec_reverse(v)` / `vec_truncate(v, new_len)` /
                            // `vec_drain(v, start, end)`——原地改 Vec（不分配）；owned 元素
                            // 由 drain/truncate 析构（截断/移除区间）；`v` 须可变地点。
                            VecBuiltin::Reverse | VecBuiltin::Truncate | VecBuiltin::Drain => {
                                let (name, want_args, sig) = match kind {
                                    VecBuiltin::Reverse => {
                                        ("vec_reverse", 1usize, "`vec_reverse(v)`")
                                    }
                                    VecBuiltin::Truncate => {
                                        ("vec_truncate", 2usize, "`vec_truncate(v, new_len)`")
                                    }
                                    _ => ("vec_drain", 3usize, "`vec_drain(v, start, end)`"),
                                };
                                if args.len() != want_args {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        format!("`{name}` 需要 {want_args} 个参数：{sig}"),
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                if elem.is_none() {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!("`{name}` 的第一个参数必须是 `Vec<T>`"),
                                    ));
                                    return Some(unit);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            format!(
                                                "`{name}` 要修改 Vec，第一参必须是可变地点（`let mut`）"
                                            ),
                                        )
                                        .with_help("写 `let mut v: Vec<T> = vec_new()`"),
                                    );
                                }
                                match kind {
                                    VecBuiltin::Reverse => {}
                                    VecBuiltin::Truncate => {
                                        let nl = self.infer(&mut args[1], Some(usize_ty));
                                        if let Some(t) = nl {
                                            self.expect(
                                                t,
                                                usize_ty,
                                                args[1].span,
                                                "vec_truncate 的新长度",
                                            );
                                        }
                                    }
                                    _ => {
                                        let st = self.infer(&mut args[1], Some(usize_ty));
                                        if let Some(t) = st {
                                            self.expect(
                                                t,
                                                usize_ty,
                                                args[1].span,
                                                "vec_drain 的起始下标",
                                            );
                                        }
                                        let en = self.infer(&mut args[2], Some(usize_ty));
                                        if let Some(t) = en {
                                            self.expect(
                                                t,
                                                usize_ty,
                                                args[2].span,
                                                "vec_drain 的结束下标",
                                            );
                                        }
                                    }
                                }
                                Some(unit)
                            }
                            // 第 260 轮：`vec_swap_remove(v, index) -> T`——`index < len`；把最后一个
                            // 元素搬到 index 并返回被移除元素（owned 元素 move 给调用方）；不分配、不析构。
                            VecBuiltin::SwapRemove => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_swap_remove` 需要 2 个参数：`vec_swap_remove(v, index)`",
                                    ));
                                    return None;
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_swap_remove` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return None;
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_swap_remove` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                let i_actual = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = i_actual {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[1].span,
                                        "vec_swap_remove 的下标",
                                    );
                                }
                                Some(elem)
                            }
                            // 第 260 轮：`vec_retain(v, pred)`——`pred: fn(T) -> bool`（fn 指针，命名函数或
                            // fn 指针变量；闭包不隐式转 fn 指针）；保留 pred 为真的元素、保持顺序；仅 Copy
                            // 元素（owned 元素由 pred 按值读会复制语义，拒绝）；不分配。
                            VecBuiltin::Retain => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_retain` 需要 2 个参数：`vec_retain(v, pred)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_retain` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return Some(unit);
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_retain` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                if !element_copyable(self.types, elem, 0) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            args[0].span,
                                            format!(
                                                "`vec_retain` 只支持可复制纯数据元素（Copy 或纯数据枚举/结构体），`Vec<{}>` 的元素不是 Copy",
                                                self.type_name(elem)
                                            ),
                                        )
                                        .with_help(
                                            "owned 元素请用 `vec_drain`/`vec_truncate` 或新建 Vec 循环筛选；纯数据枚举/结构体可直接传 `fn(T) -> bool` 谓词（R18）",
                                        ),
                                    );
                                    return Some(unit);
                                }
                                let bool_ty = self.types.bool();
                                let fn_ty = self.types.intern(TyData::Fn {
                                    params: vec![elem],
                                    ret: bool_ty,
                                    is_unsafe: false,
                                });
                                let pty = self.infer(&mut args[1], Some(fn_ty));
                                if let Some(t) = pty {
                                    self.expect(t, fn_ty, args[1].span, "vec_retain 的谓词");
                                }
                                Some(unit)
                            }
                            // 第 261 轮：`vec_sort(v)`——原地升序（稳定插入排序）；仅整数/`char`/`&str`
                            //（`&str` 按内容）；不分配、不析构；其它类型报 `E-UNSUPPORTED`。
                            VecBuiltin::Sort => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_sort` 需要 1 个参数：`vec_sort(v)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_sort` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return Some(unit);
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_sort` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                let sortable = match self.types.data(elem) {
                                    // B6-R9（GL-11c）：`bool` 加入 `vec_sort`（false < true；1 字节 i8 0/1，codegen 按 ugt）。
                                    // B6-R10（GL-11c）：`String` 加入 `vec_sort`（按内容字节序；元素 24B {ptr,len,cap}，
                                    // helper 只移动元素、比较复用 `__man_str_cmp`；不分配/不析构）。
                                    // B6-R12（GL-11c）：浮点加入 `vec_sort`（NaN 排最后；-0.0/+0.0 视为相等；稳定）。
                                    TyData::Int { .. } | TyData::Char | TyData::Bool => true,
                                    TyData::String => true,
                                    TyData::Float { .. } => true,
                                    TyData::Ref { inner, .. } => {
                                        matches!(self.types.data(*inner), TyData::Str)
                                    }
                                    _ => false,
                                };
                                if !sortable {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            args[0].span,
                                            format!(
                                                "`vec_sort` 只支持整数/浮点/`bool`/`char`/`&str`/`String` 元素，`Vec<{}>` 不支持",
                                                self.type_name(elem)
                                            ),
                                        )
                                        .with_help(
                                            "结构体/枚举排序未实现；浮点 NaN 排最后（-0.0 与 +0.0 视为相等、稳定）；`bool` 按 false < true、`String` 按内容字节序",
                                        ),
                                    );
                                }
                                Some(unit)
                            }
                            // 第 263 轮：`vec_contains(v, x) -> bool` / `vec_position(v, x) -> i64`
                            //（首个匹配下标；未找到 -1）——线性查找；只读 Vec；元素仅支持
                            // 整数/`bool`/`char`/`&str`（`&str` 按内容；查找值 `&str`/`&mut str`/
                            // `&String`/`&mut String` 隐式转 `&str`）；其它类型 `E-UNSUPPORTED`。
                            VecBuiltin::Contains
                            | VecBuiltin::Position
                            | VecBuiltin::BinarySearch => {
                                let (name, ret) = match kind {
                                    VecBuiltin::Contains => ("vec_contains", bool_ty),
                                    VecBuiltin::BinarySearch => {
                                        ("vec_binary_search", self.types.i64())
                                    }
                                    _ => ("vec_position", self.types.i64()),
                                };
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        format!("`{name}` 需要 2 个参数：`{name}(v, x)`"),
                                    ));
                                    return Some(ret);
                                }
                                let t = self.infer(&mut args[0], None);
                                let elem = t.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!("`{name}` 的第一个参数必须是 `Vec<T>`"),
                                    ));
                                    return Some(ret);
                                };
                                let is_str_elem = matches!(
                                    self.types.data(elem),
                                    TyData::Ref { inner, .. }
                                        if matches!(self.types.data(*inner), TyData::Str)
                                );
                                // B6-R11（GL-11c）：`Vec<String>` 的查找（与 R10 排序配套；`String` 按内容比较，
                                // 查找值 `&str`/`&String` 隐式转 `&str`）。
                                let is_string_elem =
                                    matches!(self.types.data(elem), TyData::String);
                                // B6-R13（GL-11c）：浮点查找（与 R12 排序总序配套：NaN 最大、-0/+0 相等）。
                                let is_float_elem =
                                    matches!(self.types.data(elem), TyData::Float { .. });
                                let kind_ok = is_str_elem
                                    || is_string_elem
                                    || is_float_elem
                                    || matches!(
                                        self.types.data(elem),
                                        TyData::Int { .. } | TyData::Bool | TyData::Char
                                    );
                                if !kind_ok {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            args[0].span,
                                            format!(
                                                "`{name}` 只支持整数/浮点/`bool`/`char`/`&str`/`String` 元素，`Vec<{}>` 不支持",
                                                self.type_name(elem)
                                            ),
                                        )
                                        .with_help(
                                            "结构体/枚举查找未实现；浮点按 NaN 最大总序（`vec_contains`/`vec_position` 用 `fcmp oeq`，NaN 不相等；`vec_binary_search` 用同 `vec_sort` 总序：NaN 最大、-0/+0 相等）；`String`/`&str` 按内容比较",
                                        ),
                                    );
                                    return Some(ret);
                                }
                                if is_str_elem || is_string_elem {
                                    let str_inner = self.types.str_ty();
                                    let str_ref = self.types.reference(false, str_inner);
                                    let a = self.infer(&mut args[1], Some(str_ref));
                                    if a.is_some() {
                                        self.coerce_ref_string_to_str(&mut args[1], str_ref);
                                        if let Some(t) = args[1].ty {
                                            if !self.is_str_ref_like(t) {
                                                self.mismatch(
                                                    t,
                                                    str_ref,
                                                    args[1].span,
                                                    &format!("{name} 的查找值"),
                                                );
                                            }
                                        }
                                    }
                                } else {
                                    let a = self.infer(&mut args[1], Some(elem));
                                    if let Some(t) = a {
                                        self.expect(
                                            t,
                                            elem,
                                            args[1].span,
                                            &format!("{name} 的查找值"),
                                        );
                                    }
                                }
                                Some(ret)
                            }
                            // 第 234 轮：`vec_capacity(v) -> usize`（读容量；不改 Vec，可读不可变 Vec）。
                            VecBuiltin::Capacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_capacity` 需要 1 个参数：`vec_capacity(v)`",
                                    ));
                                    return Some(usize_ty);
                                }
                                let t = self.infer(&mut args[0], None);
                                if let Some(t) = t {
                                    if self.vec_elem(t).is_none() {
                                        self.diags.push(Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            format!(
                                                "`vec_capacity` 的参数必须是 `Vec<T>`，却得到 `{}`",
                                                self.type_name(t)
                                            ),
                                        ));
                                    }
                                }
                                Some(usize_ty)
                            }
                            // 第 234 轮：`vec_reserve(v, additional)`——确保 `cap >= len + additional`；
                            // 需要时倍增分配（可能 OOM panic）；`len + additional` 溢出 panic；改 Vec → 可变地点。
                            VecBuiltin::Reserve => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_reserve` 需要 2 个参数：`vec_reserve(v, additional)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                if t.and_then(|t| self.vec_elem(t)).is_none() {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_reserve` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_reserve` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                let add = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = add {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[1].span,
                                        "vec_reserve 的附加容量",
                                    );
                                }
                                Some(unit)
                            }
                            // 第 245 轮：`vec_try_reserve(v, additional) -> bool`——像 reserve 但**不 panic**：
                            // 溢出/分配失败返回 false（Vec 不变），成功 true；改 Vec → 可变地点。
                            VecBuiltin::TryReserve => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_try_reserve` 需要 2 个参数：`vec_try_reserve(v, additional)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                let t = self.infer(&mut args[0], None);
                                if t.and_then(|t| self.vec_elem(t)).is_none() {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_try_reserve` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_try_reserve` 要修改 Vec，第一参必须是可变地点（`let mut`）",
                                    ));
                                }
                                let add = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = add {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[1].span,
                                        "vec_try_reserve 的附加容量",
                                    );
                                }
                                Some(bool_ty)
                            }
                            // 第 234 轮：`vec_shrink_to_fit(v)`——`cap > len` 时缩到 `cap == len`
                            //（`len == 0` 释放缓冲 cap=0；`len > 0` 重新分配并拷贝）；改 Vec → 可变地点。
                            VecBuiltin::ShrinkToFit => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_shrink_to_fit` 需要 1 个参数：`vec_shrink_to_fit(v)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], None);
                                if t.and_then(|t| self.vec_elem(t)).is_none() {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_shrink_to_fit` 的参数必须是 `Vec<T>`",
                                    ));
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_shrink_to_fit` 要修改 Vec，参数必须是可变地点（`let mut`）",
                                    ));
                                }
                                Some(unit)
                            }
                            VecBuiltin::Push => {
                                // v1 借用是词法的，`vec_push(&mut v, ..)` 连续两次会冲突，
                                // 所以这里用**地点语义**：第一参直接写 `v`，由 checker 要求它可变。
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_push` 需要 2 个参数：`vec_push(v, value)`",
                                    ));
                                    return Some(unit);
                                }
                                let vec_ty_actual = self.infer(&mut args[0], None);
                                let elem = vec_ty_actual.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_push` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return Some(unit);
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`vec_push` 要修改这个 Vec，第一参必须是可变地点（`let mut v`）",
                                        )
                                        .with_help("写 `let mut v: Vec<i64> = vec_new()` 再 `vec_push(v, x)`"),
                                    );
                                }
                                let v_actual = self.infer(&mut args[1], Some(elem));
                                if v_actual.is_some() {
                                    // 第 215 轮：`vec_push(v, &s)` 的元素也做 `&String`→`&str` 等隐式强转。
                                    self.coerce_ref_to_slice(&mut args[1], elem);
                                    self.coerce_ref_string_to_str(&mut args[1], elem);
                                    if let Some(t) = args[1].ty {
                                        self.expect(t, elem, args[1].span, "vec_push 的元素");
                                    }
                                }
                                Some(unit)
                            }
                            // 2027-01-02 GL-11c/GL-08：`vec_try_push(v, x) -> bool`——可失败追加
                            // Copy/纯数据元素；溢出/分配失败返回 false 且 Vec 不变（不 panic）。
                            VecBuiltin::TryPush => {
                                let bool_ty = self.types.bool();
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_try_push` 需要 2 个参数：`vec_try_push(v, value)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                let vec_ty_actual = self.infer(&mut args[0], None);
                                let elem = vec_ty_actual.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_try_push` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return Some(bool_ty);
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`vec_try_push` 要修改这个 Vec，第一参必须是可变地点（`let mut v`）",
                                        )
                                        .with_help("写 `let mut v: Vec<i64> = vec_new()` 再 `vec_try_push(v, x)`"),
                                    );
                                }
                                if !element_copyable(self.types, elem, 0) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            args[1].span,
                                            "`vec_try_push` 目前只支持 Copy/纯数据元素（非 Copy 请用 vec_push 或先扩容）",
                                        )
                                        .with_help("例如 `let mut v: Vec<i64> = vec_new()`"),
                                    );
                                    return Some(bool_ty);
                                }
                                let v_actual = self.infer(&mut args[1], Some(elem));
                                if v_actual.is_some() {
                                    self.coerce_ref_to_slice(&mut args[1], elem);
                                    self.coerce_ref_string_to_str(&mut args[1], elem);
                                    if let Some(t) = args[1].ty {
                                        self.expect(t, elem, args[1].span, "vec_try_push 的元素");
                                    }
                                }
                                Some(bool_ty)
                            }
                            // B5-R16（GL-11c）：`vec_extend(v, xs)`——`v` 可变地点 Vec；`xs` 为 `&[T]`（`&Vec`/数组/切片/`&mut Vec`
                            // 经 `coerce_ref_to_slice` 强转）；元素须 Copy/纯数据（逐个 push 复制）；appended 数量 = xs.len。
                            VecBuiltin::Extend => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_extend` 需要 2 个参数：`vec_extend(v, xs)`",
                                    ));
                                    return Some(unit);
                                }
                                let vec_ty_actual = self.infer(&mut args[0], None);
                                let elem = vec_ty_actual.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_extend` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return Some(unit);
                                };
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`vec_extend` 要修改这个 Vec，第一参必须是可变地点（`let mut v`）",
                                        )
                                        .with_help("写 `let mut v: Vec<i64> = vec_new()` 再 `vec_extend(v, xs)`"),
                                    );
                                }
                                if !element_copyable(self.types, elem, 0) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            expr.span,
                                            "`vec_extend` 目前只支持 Copy/纯数据元素（非 Copy 元素的 clone/extend 语义未定）",
                                        )
                                        .with_help(
                                            "用 `vec_push` 逐个构造，或 `vec_remove` 把元素从另一个 Vec 搬过来",
                                        ),
                                    );
                                    return Some(unit);
                                }
                                let slice_ty = self.types.slice(elem);
                                let want = self.types.reference(false, slice_ty);
                                if self.infer(&mut args[1], Some(want)).is_some() {
                                    self.coerce_ref_to_slice(&mut args[1], want);
                                    self.coerce_ref_string_to_str(&mut args[1], want);
                                    if let Some(t) = args[1].ty {
                                        self.expect(t, want, args[1].span, "vec_extend 的源切片");
                                    }
                                }
                                Some(unit)
                            }
                            VecBuiltin::Get => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`vec_get` 需要 2 个参数：`vec_get(v, index)`",
                                    ));
                                    return None;
                                }
                                let vec_ty_actual = self.infer(&mut args[0], None);
                                let elem = vec_ty_actual.and_then(|t| self.vec_elem(t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`vec_get` 的第一个参数必须是 `Vec<T>`",
                                    ));
                                    return None;
                                };
                                let i_actual = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = i_actual {
                                    self.expect(t, usize_ty, args[1].span, "vec_get 的下标");
                                }
                                // 第 225 轮（安全修复）：`vec_get` 按值复制元素（`load T`）；
                                // 非 Copy 元素会被复制一份 owned 值，调用方与 Vec 析构双 free
                                //（2026-12-18 实测 `Vec<String>` + `vec_get` 退出码 116 堆损坏）。
                                if !element_copyable(self.types, elem, 0) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            expr.span,
                                            format!(
                                                "`Vec<{}>` 的元素不是 Copy（也不是无所有权的纯数据枚举/结构体），`vec_get` 会复制 owned 元素（双 free）",
                                                self.type_name(elem)
                                            ),
                                        )
                                        .with_help(
                                            "用 `vec_pop(v)` 取走末尾元素、`Vec<&T>` 下标/vec_get，或改 Copy 元素/纯数据枚举·结构体",
                                        ),
                                    );
                                    return None;
                                }
                                Some(elem)
                            }
                        }
                    }
                    // GL-11c R36：`HashMap<i64, i64>` 第一刀（键/值仅 i64；缺键 get = panic）
                    Callee::HashMap(kind) => {
                        use crate::hir::HashMapBuiltin;
                        // B3-R4（GL-11c）：`Box<HashMap<i64,i64>>` 作接收者 → 自动 `*b`。
                        self.box_deref_receiver(args);
                        let i64_ty = self.types.i64();
                        let usize_ty = self.types.usize();
                        let unit = self.types.unit();
                        let bool_ty = self.types.bool();
                        match *kind {
                            HashMapBuiltin::New => {
                                if !args.is_empty() {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_new` 不需要参数",
                                    ));
                                    return None;
                                }
                                match expected {
                                    Some(t) if self.hashmap_kv(t).is_some() => {
                                        self.check_hashmap_first_cut(t, expr.span);
                                        Some(t)
                                    }
                                    Some(t) => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::TYPE_MISMATCH,
                                                expr.span,
                                                format!(
                                                    "`hashmap_new` 的结果必须是 `HashMap<i64, i64>`，这里是 `{}`",
                                                    self.type_name(t)
                                                ),
                                            )
                                            .with_help(
                                                "写 `let mut m: HashMap<i64, i64> = hashmap_new()`",
                                            ),
                                        );
                                        None
                                    }
                                    None => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::INFER_AMBIGUOUS,
                                                expr.span,
                                                "无法推断 `HashMap` 的键/值类型：需要类型上下文",
                                            )
                                            .with_help(
                                                "写 `let mut m: HashMap<i64, i64> = hashmap_new()`",
                                            ),
                                        );
                                        None
                                    }
                                }
                            }
                            HashMapBuiltin::Insert => {
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_insert` 需要 3 个参数：`hashmap_insert(m, key, value)`",
                                    ));
                                    return Some(unit);
                                }
                                if self
                                    .hashmap_receiver(args, "hashmap_insert", true)
                                    .is_some()
                                {
                                    self.hashmap_key_arg(args, "hashmap_insert 的键");
                                    let v = self.infer(&mut args[2], Some(i64_ty));
                                    if let Some(t) = v {
                                        self.expect(t, i64_ty, args[2].span, "hashmap_insert 的值");
                                    }
                                }
                                Some(unit)
                            }
                            // 2027-01-02 GL-11c/GL-08：`hashmap_try_insert(m, key, value) -> bool`——
                            // 可失败插入；过大/分配失败返回 false 且表不变（不 panic）。
                            HashMapBuiltin::TryInsert => {
                                let bool_ty = self.types.bool();
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_try_insert` 需要 3 个参数：`hashmap_try_insert(m, key, value)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                if self
                                    .hashmap_receiver(args, "hashmap_try_insert", true)
                                    .is_some()
                                {
                                    self.hashmap_key_arg(args, "hashmap_try_insert 的键");
                                    let v = self.infer(&mut args[2], Some(i64_ty));
                                    if let Some(t) = v {
                                        self.expect(
                                            t,
                                            i64_ty,
                                            args[2].span,
                                            "hashmap_try_insert 的值",
                                        );
                                    }
                                }
                                Some(bool_ty)
                            }
                            HashMapBuiltin::Get => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_get` 需要 2 个参数：`hashmap_get(m, key)`",
                                    ));
                                    return Some(i64_ty);
                                }
                                if self.hashmap_receiver(args, "hashmap_get", false).is_some() {
                                    self.hashmap_key_arg(args, "hashmap_get 的键");
                                }
                                if let Some(exp) = expected {
                                    self.expect(i64_ty, exp, expr.span, "`hashmap_get` 的结果");
                                }
                                Some(i64_ty)
                            }
                            HashMapBuiltin::Contains => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_contains` 需要 2 个参数：`hashmap_contains(m, key)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                if self
                                    .hashmap_receiver(args, "hashmap_contains", false)
                                    .is_some()
                                {
                                    self.hashmap_key_arg(args, "hashmap_contains 的键");
                                }
                                if let Some(exp) = expected {
                                    self.expect(
                                        bool_ty,
                                        exp,
                                        expr.span,
                                        "`hashmap_contains` 的结果",
                                    );
                                }
                                Some(bool_ty)
                            }
                            HashMapBuiltin::Remove => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_remove` 需要 2 个参数：`hashmap_remove(m, key)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                if self
                                    .hashmap_receiver(args, "hashmap_remove", true)
                                    .is_some()
                                {
                                    self.hashmap_key_arg(args, "hashmap_remove 的键");
                                }
                                if let Some(exp) = expected {
                                    self.expect(bool_ty, exp, expr.span, "`hashmap_remove` 的结果");
                                }
                                Some(bool_ty)
                            }
                            HashMapBuiltin::Len => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_len` 需要 1 个参数：`hashmap_len(m)`",
                                    ));
                                    return Some(usize_ty);
                                }
                                self.hashmap_receiver(args, "hashmap_len", false);
                                if let Some(exp) = expected {
                                    self.expect(usize_ty, exp, expr.span, "`hashmap_len` 的结果");
                                }
                                Some(usize_ty)
                            }
                            HashMapBuiltin::Clear => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_clear` 需要 1 个参数：`hashmap_clear(m)`",
                                    ));
                                    return Some(unit);
                                }
                                self.hashmap_receiver(args, "hashmap_clear", true);
                                Some(unit)
                            }
                            // GL-11c R38：容量 API + keys/values 快照（迭代式消费）
                            HashMapBuiltin::WithCapacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_with_capacity` 需要 1 个参数：`hashmap_with_capacity(n)`",
                                    ));
                                    return None;
                                }
                                if let Some(t) = self.infer(&mut args[0], Some(usize_ty)) {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[0].span,
                                        "hashmap_with_capacity 的容量",
                                    );
                                }
                                match expected {
                                    Some(t) if self.hashmap_kv(t).is_some() => {
                                        self.check_hashmap_first_cut(t, expr.span);
                                        Some(t)
                                    }
                                    Some(t) => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::TYPE_MISMATCH,
                                                expr.span,
                                                format!(
                                                    "`hashmap_with_capacity` 的结果必须是 `HashMap<i64, i64>`，这里是 `{}`",
                                                    self.type_name(t)
                                                ),
                                            )
                                            .with_help(
                                                "写 `let mut m: HashMap<i64, i64> = hashmap_with_capacity(16usize)`",
                                            ),
                                        );
                                        None
                                    }
                                    None => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::INFER_AMBIGUOUS,
                                                expr.span,
                                                "无法推断 `HashMap` 的键/值类型：需要类型上下文",
                                            )
                                            .with_help(
                                                "写 `let mut m: HashMap<i64, i64> = hashmap_with_capacity(16usize)`",
                                            ),
                                        );
                                        None
                                    }
                                }
                            }
                            // 2027-01-01 GL-11c：`hashmap_try_with_capacity(n) -> Option<HashMap<i64,i64>>`
                            // ——可失败预分配：`Some` 成功、`None` = 过大/表容量溢出/malloc 失败（不 panic）；
                            // n 须 `usize`；结果须 `Option<HashMap<i64, i64>>` 上下文。
                            HashMapBuiltin::TryWithCapacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_try_with_capacity` 需要 1 个参数：`hashmap_try_with_capacity(n)`",
                                    ));
                                    return None;
                                }
                                if let Some(t) = self.infer(&mut args[0], Some(usize_ty)) {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[0].span,
                                        "hashmap_try_with_capacity 的容量",
                                    );
                                }
                                let opt_map = expected.and_then(|t| {
                                    let inner = self.option_payload(t)?;
                                    self.hashmap_kv(inner)?;
                                    Some((t, inner))
                                });
                                match opt_map {
                                    Some((t, inner)) => {
                                        self.check_hashmap_first_cut(inner, expr.span);
                                        Some(t)
                                    }
                                    None => {
                                        if let Some(t) = expected {
                                            self.diags.push(
                                                Diagnostic::error(
                                                    codes::TYPE_MISMATCH,
                                                    expr.span,
                                                    format!(
                                                        "`hashmap_try_with_capacity` 的结果必须是 `Option<HashMap<i64, i64>>`，这里是 `{}`",
                                                        self.type_name(t)
                                                    ),
                                                )
                                                .with_help(
                                                    "写 `let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(16usize)`",
                                                ),
                                            );
                                        } else {
                                            self.diags.push(
                                                Diagnostic::error(
                                                    codes::INFER_AMBIGUOUS,
                                                    expr.span,
                                                    "无法推断 `HashMap` 的键/值类型：需要 `Option<HashMap<i64, i64>>` 类型上下文",
                                                )
                                                .with_help(
                                                    "写 `let o: Option<HashMap<i64, i64>> = hashmap_try_with_capacity(16usize)`",
                                                ),
                                            );
                                        }
                                        None
                                    }
                                }
                            }
                            HashMapBuiltin::Capacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_capacity` 需要 1 个参数：`hashmap_capacity(m)`",
                                    ));
                                    return Some(usize_ty);
                                }
                                self.hashmap_receiver(args, "hashmap_capacity", false);
                                if let Some(exp) = expected {
                                    self.expect(
                                        usize_ty,
                                        exp,
                                        expr.span,
                                        "`hashmap_capacity` 的结果",
                                    );
                                }
                                Some(usize_ty)
                            }
                            HashMapBuiltin::Reserve => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_reserve` 需要 2 个参数：`hashmap_reserve(m, additional)`",
                                    ));
                                    return Some(unit);
                                }
                                if self
                                    .hashmap_receiver(args, "hashmap_reserve", true)
                                    .is_some()
                                {
                                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                                        self.expect(
                                            t,
                                            usize_ty,
                                            args[1].span,
                                            "hashmap_reserve 的 additional",
                                        );
                                    }
                                }
                                Some(unit)
                            }
                            HashMapBuiltin::Keys | HashMapBuiltin::Values => {
                                let is_keys = matches!(*kind, HashMapBuiltin::Keys);
                                let name = if is_keys {
                                    "hashmap_keys"
                                } else {
                                    "hashmap_values"
                                };
                                let want = self.types.vec_ty(i64_ty);
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        format!("`{name}` 需要 1 个参数：`{name}(m)`"),
                                    ));
                                    return Some(want);
                                }
                                self.hashmap_receiver(args, name, false);
                                if let Some(exp) = expected {
                                    self.expect(want, exp, expr.span, &format!("`{name}` 的结果"));
                                }
                                Some(want)
                            }
                            // B5-R15（GL-11c）：`hashmap_entries(m) -> Vec<(i64, i64)>`（键值对快照；只读；分配）。
                            HashMapBuiltin::Entries => {
                                let pair = self.types.tuple(vec![i64_ty, i64_ty]);
                                let want = self.types.vec_ty(pair);
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_entries` 需要 1 个参数：`hashmap_entries(m)`",
                                    ));
                                    return Some(want);
                                }
                                self.hashmap_receiver(args, "hashmap_entries", false);
                                if let Some(exp) = expected {
                                    self.expect(want, exp, expr.span, "`hashmap_entries` 的结果");
                                }
                                Some(want)
                            }
                            // B2-R2（GL-11c 第三刀）：Entry-lite + shrink_to_fit + try_reserve
                            HashMapBuiltin::GetOrInsert => {
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_get_or_insert` 需要 3 个参数：`hashmap_get_or_insert(m, key, default)`",
                                    ));
                                    return Some(i64_ty);
                                }
                                self.hashmap_receiver(args, "hashmap_get_or_insert", true);
                                self.hashmap_key_arg(args, "hashmap_get_or_insert 的键");
                                if let Some(t) = self.infer(&mut args[2], Some(i64_ty)) {
                                    self.expect(
                                        t,
                                        i64_ty,
                                        args[2].span,
                                        "hashmap_get_or_insert 的默认值",
                                    );
                                }
                                if let Some(exp) = expected {
                                    self.expect(
                                        i64_ty,
                                        exp,
                                        expr.span,
                                        "`hashmap_get_or_insert` 的结果",
                                    );
                                }
                                Some(i64_ty)
                            }
                            HashMapBuiltin::ShrinkToFit => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_shrink_to_fit` 需要 1 个参数：`hashmap_shrink_to_fit(m)`",
                                    ));
                                    return Some(unit);
                                }
                                self.hashmap_receiver(args, "hashmap_shrink_to_fit", true);
                                Some(unit)
                            }
                            HashMapBuiltin::TryReserve => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`hashmap_try_reserve` 需要 2 个参数：`hashmap_try_reserve(m, additional)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                if self
                                    .hashmap_receiver(args, "hashmap_try_reserve", true)
                                    .is_some()
                                {
                                    if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                                        self.expect(
                                            t,
                                            usize_ty,
                                            args[1].span,
                                            "hashmap_try_reserve 的 additional",
                                        );
                                    }
                                }
                                if let Some(exp) = expected {
                                    self.expect(
                                        bool_ty,
                                        exp,
                                        expr.span,
                                        "`hashmap_try_reserve` 的结果",
                                    );
                                }
                                Some(bool_ty)
                            }
                        }
                    }
                    // L5-format D：`print(fmt)` —— stdout sink，返回 unit
                    Callee::Print => {
                        let unit = self.types.unit();
                        let format_ty = self.types.format_ty();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`print` 需要 1 个参数：`print(\"x=@x\")`",
                            ));
                            return Some(unit);
                        }
                        let actual = self.infer(&mut args[0], Some(format_ty));
                        if let Some(t) = actual {
                            if !matches!(self.types.data(t), TyData::Format) {
                                self.diags.push(Diagnostic::error(
                                    codes::FORMAT_MISUSE,
                                    args[0].span,
                                    "`print` 的参数必须是含 `@` 的格式字面量",
                                ));
                            }
                        }
                        Some(unit)
                    }
                    // L5-format D：`format(fmt) -> String`
                    Callee::Format => {
                        let string_ty = self.types.string_ty();
                        let format_ty = self.types.format_ty();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`format` 需要 1 个参数：`format(\"x=@x\")`",
                            ));
                            return Some(string_ty);
                        }
                        let actual = self.infer(&mut args[0], Some(format_ty));
                        if let Some(t) = actual {
                            if !matches!(self.types.data(t), TyData::Format) {
                                self.diags.push(Diagnostic::error(
                                    codes::FORMAT_MISUSE,
                                    args[0].span,
                                    "`format` 的参数必须是含 `@` 的格式字面量",
                                ));
                            }
                        }
                        Some(string_ty)
                    }
                    // L5-format D 阶段 B：`format_into(buf, fmt) -> Result<usize, usize>`
                    Callee::FormatInto { result_ty } => {
                        let result_ty = *result_ty;
                        let format_ty = self.types.format_ty();
                        let u8_ty = self.types.u8();
                        let slice_ty = self.types.slice(u8_ty);
                        let buf_ty = self.types.reference(true, slice_ty);
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`format_into` 需要 2 个参数：`format_into(buf, \"x=@x\")`",
                            ));
                            return Some(result_ty);
                        }
                        let actual = self.infer(&mut args[0], Some(buf_ty));
                        if let Some(t) = actual {
                            if t != buf_ty && !self.coerce_ref_to_slice(&mut args[0], buf_ty) {
                                self.expect(t, buf_ty, args[0].span, "`format_into` 的缓冲区");
                            }
                        }
                        let fmt_actual = self.infer(&mut args[1], Some(format_ty));
                        if let Some(t) = fmt_actual {
                            if !matches!(self.types.data(t), TyData::Format) {
                                self.diags.push(Diagnostic::error(
                                    codes::FORMAT_MISUSE,
                                    args[1].span,
                                    "`format_into` 的第二个参数必须是含 `@` 的格式字面量",
                                ));
                            }
                        }
                        Some(result_ty)
                    }
                    // L5-format D 阶段 C：`kprint(fmt)` —— UART sink（x86 freestanding 专用）
                    Callee::Kprint => {
                        let unit = self.types.unit();
                        let target = self.types.target();
                        if target.arch != l_types::Arch::X86 || !target.freestanding {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    "`kprint` 只在 x86 的 `--freestanding` 目标可用（UART 端口 I/O）",
                                )
                                .with_help("宿主程序用 `print`；裸机内核调试用 `kprint`"),
                            );
                            return Some(unit);
                        }
                        let format_ty = self.types.format_ty();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`kprint` 需要 1 个参数：`kprint(\"x=@x\")`",
                            ));
                            return Some(unit);
                        }
                        let actual = self.infer(&mut args[0], Some(format_ty));
                        if let Some(t) = actual {
                            if !matches!(self.types.data(t), TyData::Format) {
                                self.diags.push(Diagnostic::error(
                                    codes::FORMAT_MISUSE,
                                    args[0].span,
                                    "`kprint` 的参数必须是含 `@` 的格式字面量",
                                ));
                            }
                        }
                        Some(unit)
                    }
                    // D57：Cap<Mmio<T>> —— 能力句柄上的 volatile 读写
                    Callee::CapMmio { op } => {
                        use crate::hir::CapMmioOp;
                        let usize_ty = self.types.usize();
                        let unit_ty = self.types.unit();
                        // Cap<Mmio<T>> → T
                        let cap_elem = |types: &TypeTable, ty: TyId| -> Option<TyId> {
                            match types.data(ty) {
                                TyData::Cap(inner) => match types.data(*inner) {
                                    TyData::Mmio(elem) => Some(*elem),
                                    _ => None,
                                },
                                _ => None,
                            }
                        };
                        let require_unsafe = |this: &mut Self| {
                            if this.unsafe_depth == 0 {
                                this.diags.push(
                                    Diagnostic::error(
                                        codes::UNSAFE_REQUIRED,
                                        expr.span,
                                        "MMIO 能力访问必须包在 `unsafe` 里",
                                    )
                                    .with_help(
                                        "写 `unsafe { cap_mmio_read(cap, i) }`；这是硬件 I/O",
                                    ),
                                );
                            }
                        };
                        // R34/OQ-U-10：`&Cap<Mmio<T>>` → Cap 类型
                        let ref_cap = |types: &TypeTable, ty: TyId| -> Option<TyId> {
                            match types.data(ty) {
                                TyData::Ref { inner, .. } => match types.data(*inner) {
                                    TyData::Cap(_) => Some(*inner),
                                    _ => None,
                                },
                                _ => None,
                            }
                        };
                        match *op {
                            CapMmioOp::FromRaw => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`cap_from_mmio` 需要 1 个参数：`cap_from_mmio(addr)`",
                                    ));
                                    return None;
                                }
                                require_unsafe(self);
                                let a = self.infer(&mut args[0], Some(usize_ty));
                                if let Some(t) = a {
                                    self.expect(t, usize_ty, args[0].span, "cap_from_mmio 的地址");
                                }
                                // 能力类型由期望类型决定（Cap<Mmio<T>>）
                                match expected {
                                    Some(t) if cap_elem(self.types, t).is_some() => Some(t),
                                    _ => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::INFER_AMBIGUOUS,
                                                expr.span,
                                                "无法推断 `Cap<Mmio<T>>` 的元素类型：需要类型上下文",
                                            )
                                            .with_help("写 `let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)`"),
                                        );
                                        None
                                    }
                                }
                            }
                            CapMmioOp::Read => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`cap_mmio_read` 需要 2 个参数：`cap_mmio_read(cap, index)`",
                                    ));
                                    return None;
                                }
                                require_unsafe(self);
                                let cap_ty = self.infer(&mut args[0], None);
                                let elem = cap_ty.and_then(|t| cap_elem(self.types, t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "第一参必须是 `Cap<Mmio<T>>`",
                                    ));
                                    return None;
                                };
                                let idx = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = idx {
                                    self.expect(t, usize_ty, args[1].span, "cap_mmio_read 的下标");
                                }
                                Some(elem)
                            }
                            CapMmioOp::Write => {
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`cap_mmio_write` 需要 3 个参数：`cap_mmio_write(cap, index, value)`",
                                    ));
                                    return Some(unit_ty);
                                }
                                require_unsafe(self);
                                let cap_ty = self.infer(&mut args[0], None);
                                let elem = cap_ty.and_then(|t| cap_elem(self.types, t));
                                let Some(elem) = elem else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "第一参必须是 `Cap<Mmio<T>>`",
                                    ));
                                    return Some(unit_ty);
                                };
                                let idx = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = idx {
                                    self.expect(t, usize_ty, args[1].span, "cap_mmio_write 的下标");
                                }
                                let v = self.infer(&mut args[2], Some(elem));
                                if let Some(t) = v {
                                    self.expect(t, elem, args[2].span, "cap_mmio_write 的值");
                                }
                                Some(unit_ty)
                            }
                            // OQ-U-10（R34）：Cap 生命周期——派生 / 显式撤销 / 有效性查询
                            CapMmioOp::Derive => {
                                if args.len() != 5 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`cap_derive` 需要 5 个参数：`cap_derive(&parent, read, write, off, len)`",
                                    ));
                                    return None;
                                }
                                if self.unsafe_depth == 0 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSAFE_REQUIRED,
                                            expr.span,
                                            "能力派生必须包在 `unsafe` 里",
                                        )
                                        .with_help(
                                            "写 `unsafe { cap_derive(&parent, true, false, 0usize, 4usize) }`；派生会铸造新能力句柄",
                                        ),
                                    );
                                }
                                let p_ty = self.infer(&mut args[0], None);
                                let cap_ty = p_ty.and_then(|t| ref_cap(self.types, t));
                                let Some(cap_ty) = cap_ty else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`cap_derive` 的第一参必须是 `&Cap<Mmio<T>>`",
                                    ));
                                    return None;
                                };
                                let bool_ty = self.types.bool();
                                for (i, what) in [
                                    (1, "cap_derive 的 read 标志"),
                                    (2, "cap_derive 的 write 标志"),
                                ] {
                                    let t = self.infer(&mut args[i], Some(bool_ty));
                                    if let Some(t) = t {
                                        self.expect(t, bool_ty, args[i].span, what);
                                    }
                                }
                                for (i, what) in
                                    [(3, "cap_derive 的偏移 off"), (4, "cap_derive 的长度 len")]
                                {
                                    let t = self.infer(&mut args[i], Some(usize_ty));
                                    if let Some(t) = t {
                                        self.expect(t, usize_ty, args[i].span, what);
                                    }
                                }
                                Some(cap_ty)
                            }
                            CapMmioOp::Revoke => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`cap_revoke` 需要 1 个参数：`cap_revoke(cap)`",
                                    ));
                                    return Some(unit_ty);
                                }
                                if self.unsafe_depth == 0 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSAFE_REQUIRED,
                                            expr.span,
                                            "能力撤销必须包在 `unsafe` 里",
                                        )
                                        .with_help(
                                            "写 `unsafe { cap_revoke(cap) }`；撤销会作废该能力及其全部派生句柄",
                                        ),
                                    );
                                }
                                let cap_ty = self.infer(&mut args[0], None);
                                let elem = cap_ty.and_then(|t| cap_elem(self.types, t));
                                if elem.is_none() {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`cap_revoke` 的第一参必须是 `Cap<Mmio<T>>`",
                                    ));
                                }
                                Some(unit_ty)
                            }
                            CapMmioOp::Valid => {
                                let bool_ty = self.types.bool();
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`cap_valid` 需要 1 个参数：`cap_valid(&cap)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                // 安全查询：不需要 unsafe（只读能力状态，供优雅处理）
                                let p_ty = self.infer(&mut args[0], None);
                                let ok = p_ty
                                    .and_then(|t| ref_cap(self.types, t))
                                    .and_then(|c| cap_elem(self.types, c))
                                    .is_some();
                                if !ok {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`cap_valid` 的第一参必须是 `&Cap<Mmio<T>>`",
                                    ));
                                }
                                Some(bool_ty)
                            }
                        }
                    }
                    // D57：Volatile<T>/Mmio<T> 构造与 volatile 访问
                    Callee::Volatile { mmio, op } => {
                        use crate::hir::VolatileOp;
                        let unit_ty = self.types.unit();
                        let wrap = |t: &mut TypeTable, inner: TyId| {
                            if *mmio {
                                t.mmio_ty(inner)
                            } else {
                                t.volatile_ty(inner)
                            }
                        };
                        // 从包装类型取内层
                        let unwrap = |types: &TypeTable, ty: TyId| -> Option<TyId> {
                            match types.data(ty) {
                                TyData::Volatile(i) | TyData::Mmio(i) => Some(*i),
                                _ => None,
                            }
                        };
                        match *op {
                            VolatileOp::New => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "这个内建需要 1 个参数：`volatile_new(v)` / `mmio_new(v)`",
                                    ));
                                    return None;
                                }
                                let inner = self.infer(&mut args[0], None)?;
                                // OQ-U-05：T 可含位域——整字 volatile 读/写；不提供 volatile 位域级 RMW。
                                Some(wrap(self.types, inner))
                            }
                            VolatileOp::Read => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "这个内建需要 1 个参数：`volatile_read(p)` / `mmio_read(p)`",
                                    ));
                                    return None;
                                }
                                if self.unsafe_depth == 0 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSAFE_REQUIRED,
                                            expr.span,
                                            "volatile/MMIO 访问必须包在 `unsafe` 里",
                                        )
                                        .with_help("写 `unsafe { volatile_read(p) }`；这是硬件 I/O，不是普通内存"),
                                    );
                                }
                                let actual = self.infer(&mut args[0], None)?;
                                match unwrap(self.types, actual) {
                                    Some(inner) => Some(inner),
                                    None => {
                                        self.diags.push(Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "volatile 读的第一参必须是 `Volatile<T>` / `Mmio<T>`",
                                        ));
                                        None
                                    }
                                }
                            }
                            VolatileOp::Write => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "这个内建需要 2 个参数：`volatile_write(p, v)` / `mmio_write(p, v)`",
                                    ));
                                    return Some(unit_ty);
                                }
                                if self.unsafe_depth == 0 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSAFE_REQUIRED,
                                            expr.span,
                                            "volatile/MMIO 写必须包在 `unsafe` 里",
                                        )
                                        .with_help("写 `unsafe { volatile_write(p, v) }`；这是硬件 I/O，不是普通内存"),
                                    );
                                }
                                let actual = self.infer(&mut args[0], None);
                                let inner = actual.and_then(|t| unwrap(self.types, t));
                                let Some(inner) = inner else {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "volatile 写的第一参必须是 `Volatile<T>` / `Mmio<T>` 地点",
                                    ));
                                    return Some(unit_ty);
                                };
                                // OQ-U-05：T 可含位域——整字 volatile 写；不提供 volatile 位域级 RMW。
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "volatile 写要修改它，第一参必须是可变地点（`let mut`）",
                                        )
                                        .with_help("写 `let mut reg = ...` 再 `unsafe { volatile_write(reg, v) }`"),
                                    );
                                }
                                let v_actual = self.infer(&mut args[1], Some(inner));
                                if let Some(t) = v_actual {
                                    self.expect(t, inner, args[1].span, "volatile 写的值");
                                }
                                Some(unit_ty)
                            }
                        }
                    }
                    // 23 章 SYN-2（第 150 轮）：`critical_section_enter()` —— 0 参数，
                    // 返回隐藏的 `CriticalSection` 令牌类型（非 Copy / 非 Send / 非 Sync，可析构）。
                    Callee::CriticalSectionEnter => {
                        if !args.is_empty() {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                format!(
                                    "`critical_section_enter` 不需要参数，这里给了 {} 个",
                                    args.len()
                                ),
                            ));
                        }
                        return Some(self.types.critical_section());
                    }
                    // 23 章 SYN-3（第 152 轮）：`Shared<T>` —— 只能凭 `CriticalSection` 令牌访问。
                    Callee::SharedNew => {
                        let unit_ty = self.types.unit();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`shared_new` 需要 1 个参数：`shared_new(v)`",
                            ));
                            return Some(unit_ty);
                        }
                        let inner = self.infer(&mut args[0], None)?;
                        if !shared_value_ok(self.types, inner, 0) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[0].span,
                                    format!(
                                        "`Shared<T>` v1 只支持纯数据 T（标量/裸指针/结构体/数组/元组/枚举；递归不含引用/String/Vec/Atomic/令牌），这里是 `{}`",
                                        self.type_name(inner)
                                    ),
                                )
                                .with_help(
                                    "把共享状态改成 `AtomicU32/U64`，或让 T 只含标量/裸指针/结构体/数组/元组/枚举（不能含引用/String/Vec/Atomic/令牌）",
                                ),
                            );
                            return None;
                        }
                        Some(self.types.shared_ty(inner))
                    }
                    Callee::SpinNew => {
                        let unit_ty = self.types.unit();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`spin_new` 需要 1 个参数：`spin_new(v)`",
                            ));
                            return Some(unit_ty);
                        }
                        let inner = self.infer(&mut args[0], None)?;
                        let (is_copy, is_send) = {
                            let d = self.types.data(inner);
                            (d.is_copy(self.types), d.is_send(self.types))
                        };
                        if !(is_copy && is_send && shared_value_ok(self.types, inner, 0)) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[0].span,
                                    format!(
                                        "`SpinLock<T>` 的 T 必须是 Shared R16 纯数据白名单 ∧ Copy ∧ Send；`{}` 不允许",
                                        self.type_name(inner)
                                    ),
                                )
                                .with_help("M1 仅允许标量/纯数据聚合/纯数据枚举；引用/String/Vec/Atomic/函数指针/裸指针等 → M2"),
                            );
                            return None;
                        }
                        Some(self.types.spinlock_ty(inner))
                    }
                    Callee::CallOnce => {
                        let unit_ty = self.types.unit();
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`call_once` 需要 2 个参数：`call_once(&once, init)`",
                            ));
                            return Some(unit_ty);
                        }
                        let at = self.infer(&mut args[0], None)?;
                        let inner = match self.types.data(at) {
                            TyData::Ref {
                                mutable: false,
                                inner,
                            } => match self.types.data(*inner) {
                                TyData::Once(t) => Some(*t),
                                _ => None,
                            },
                            _ => None,
                        };
                        let Some(t) = inner else {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[0].span,
                                    format!(
                                        "`call_once` 需要 `&Once<T>`（共享借用；static 用 `call_once(&*ONCE, init)`），这里是 `{}`",
                                        self.type_name(at)
                                    ),
                                )
                                .with_help("本地：`call_once(&o, init)`；static：`call_once(&*ONCE, init)`（`&ONCE` 是 `&*const Once<T>`，不接受）"),
                            );
                            return None;
                        };
                        let at1 = self.infer(&mut args[1], None)?;
                        let fn_id = match &args[1].kind {
                            HirExprKind::FnRef(id) => *id,
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        args[1].span,
                                        "`call_once` 的 init 必须是直接函数项（函数名；不得是闭包/fn 指针/变量/间接调用）",
                                    )
                                    .with_help(
                                        "写 `call_once(&*ONCE, init)`，其中 `init` 是本地定义的 `fn() -> T`（S1）",
                                    ),
                                );
                                return None;
                            }
                        };
                        let flags = self
                            .fn_flags
                            .get(fn_id.0 as usize)
                            .copied()
                            .unwrap_or((false, false, false));
                        if flags.0 {
                            self.diags.push(Diagnostic::error(
                                codes::UNSUPPORTED,
                                args[1].span,
                                "`call_once` 的 init 不能是 extern 声明函数（须本地定义；S1 `!is_decl`）",
                            ));
                            return None;
                        }
                        if flags.1 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[1].span,
                                    "`call_once` 的 init 不能是 `#[blocking]` 函数（init 内不得阻塞/自旋；OC/ISR 口径）",
                                )
                                .with_help(
                                    "init 应为纯计算/仅读 immutable static 的 `fn() -> T`；自旋/阻塞逻辑留在 init 之外",
                                ),
                            );
                            return None;
                        }
                        match self.fn_sigs.get(fn_id.0 as usize).cloned() {
                            Some((params, ret)) if params.is_empty() && ret == t => Some(t),
                            Some((params, ret)) => {
                                let pstr = params
                                    .iter()
                                    .map(|p| self.type_name(*p))
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    args[1].span,
                                    format!(
                                        "`call_once` 的 init 须为 `fn() -> {}`；这里是 `fn({}) -> {}`",
                                        self.type_name(t),
                                        pstr,
                                        self.type_name(ret)
                                    ),
                                ));
                                let _ = at1;
                                None
                            }
                            None => {
                                let _ = at1;
                                None
                            }
                        }
                    }
                    Callee::OnceGet => {
                        let unit_ty = self.types.unit();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`once_get` 需要 1 个参数：`once_get(&once)`",
                            ));
                            return Some(unit_ty);
                        }
                        let at = self.infer(&mut args[0], None)?;
                        let inner = match self.types.data(at) {
                            TyData::Ref {
                                mutable: false,
                                inner,
                            } => match self.types.data(*inner) {
                                TyData::Once(t) => Some(*t),
                                _ => None,
                            },
                            _ => None,
                        };
                        let Some(t) = inner else {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[0].span,
                                    format!(
                                        "`once_get` 需要 `&Once<T>`（共享借用；static 用 `once_get(&*ONCE)`），这里是 `{}`",
                                        self.type_name(at)
                                    ),
                                )
                                .with_help("本地：`once_get(&o)`；static：`once_get(&*ONCE)`（`&ONCE` 是 `&*const Once<T>`，不接受）"),
                            );
                            return None;
                        };
                        Some(option_ty_for(self.types, t))
                    }
                    Callee::SpinLock => {
                        let unit_ty = self.types.unit();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`spin_lock` 需要 1 个参数：`spin_lock(&lock)`",
                            ));
                            return Some(unit_ty);
                        }
                        let at = self.infer(&mut args[0], None)?;
                        let inner = match self.types.data(at) {
                            TyData::Ref {
                                mutable: false,
                                inner,
                            } => match self.types.data(*inner) {
                                TyData::SpinLock(t) => Some(*t),
                                _ => None,
                            },
                            _ => None,
                        };
                        match inner {
                            Some(t) => {
                                // GL-04c M1（B14-R23；SL-2）：`spin_lock(&l)` 的本地 lock → 记录（guard 存活期间不可再使用/移动）
                                if let HirExprKind::Unary {
                                    op: UnOp::Ref,
                                    expr: borrowed,
                                } = &args[0].kind
                                {
                                    if let HirExprKind::Local(lid) = &borrowed.kind {
                                        if !self.locked_locals.contains(&lid.0) {
                                            self.locked_locals.push(lid.0);
                                        }
                                    }
                                }
                                Some(self.types.spinguard_ty(t))
                            }
                            None => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        args[0].span,
                                        format!(
                                            "`spin_lock` 需要 `&SpinLock<T>`（共享借用；static 用 `spin_lock(&*LOCK)`），这里是 `{}`",
                                            self.type_name(at)
                                        ),
                                    )
                                    .with_help("本地：`spin_lock(&lock)`；static：`spin_lock(&*LOCK)`（`&LOCK` 当前是 `&*const SpinLock<T>`，不接受）"),
                                );
                                None
                            }
                        }
                    }
                    Callee::OnceNew => {
                        if !args.is_empty() {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`once_new` 不需要参数",
                            ));
                            return None;
                        }
                        match expected {
                            Some(t) if matches!(self.types.data(t), TyData::Once(_)) => Some(t),
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::INFER_AMBIGUOUS,
                                        expr.span,
                                        "无法推断 `Once<T>` 的 T：需要类型上下文",
                                    )
                                    .with_help("写 `let o: Once<u64> = once_new()` 或 `static O: Once<u64> = once_new()`"),
                                );
                                None
                            }
                        }
                    }
                    Callee::SharedRead => {
                        let unit_ty = self.types.unit();
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`shared_read` 需要 2 个参数：`shared_read(shared, &token)`",
                            ));
                            return Some(unit_ty);
                        }
                        let inner = self.shared_access_target(&mut args[0], "shared_read")?;
                        self.expect_shared_token(&mut args[1], "shared_read");
                        Some(inner)
                    }
                    Callee::SharedWrite => {
                        let unit_ty = self.types.unit();
                        if args.len() != 3 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`shared_write` 需要 3 个参数：`shared_write(shared, &token, value)`",
                            ));
                            return Some(unit_ty);
                        }
                        let inner = self.shared_access_target(&mut args[0], "shared_write")?;
                        self.expect_shared_token(&mut args[1], "shared_write");
                        let actual = self.infer(&mut args[2], Some(inner));
                        if let Some(t) = actual {
                            self.expect(t, inner, args[2].span, "shared_write 的值");
                        }
                        if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    args[0].span,
                                    "`shared_write` 要写 `Shared<T>`，第一参必须是可变地点（`let mut s = shared_new(...)`）",
                                )
                                .with_help("写 `let mut s = shared_new(0u64)` 再 `shared_write(s, &token, v)`"),
                            );
                        }
                        Some(unit_ty)
                    }
                    // D57：内存屏障 `fence(order)` —— 内存序与原子操作同一套 0..=4
                    Callee::Fence => {
                        let u32_ty = self.types.u32();
                        let unit_ty = self.types.unit();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`fence` 需要 1 个参数：`fence(4u32)`",
                            ));
                            return Some(unit_ty);
                        }
                        let ordering_variant = ordering_variant_value(self.types, &args[0]);
                        let actual = if ordering_variant.is_some() {
                            self.infer(&mut args[0], None)
                        } else {
                            self.infer(&mut args[0], Some(u32_ty))
                        };
                        if ordering_variant.is_none() {
                            if let Some(t) = actual {
                                self.expect(t, u32_ty, args[0].span, "fence 的内存序");
                            }
                        }
                        let order_val = match &args[0].kind {
                            HirExprKind::Int { value, .. } => Some(*value),
                            _ => ordering_variant_value(self.types, &args[0]),
                        };
                        match order_val {
                            None => self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[0].span,
                                    "`fence` 的内存序必须是编译期常量（u32 字面量或 Ordering 变体）",
                                )
                                .with_help("例如 `fence(4u32)` 或 `fence(Ordering::SeqCst)`；0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst"),
                            ),
                            Some(v) if v > 4 => self.diags.push(Diagnostic::error(
                                codes::UNSUPPORTED,
                                args[0].span,
                                format!("内存序常量 {v} 越界：只有 0..=4"),
                            )),
                            Some(_) => {}
                        }
                        Some(unit_ty)
                    }
                    // GAP-03 新批 R10：`mem_replace(&mut T, T) -> T` / `mem_swap(&mut T, &mut T)`——
                    // 不析构旧值的替换/交换原语（GL-04a/GL-11c）；B3-R2 起 T 可为 `&T`/`&mut T`（引用是 Copy：
                    // 旧引用返回、新引用写入；无析构）——**含引用类型的聚合**（元组/数组/切片）仍 E-UNSUPPORTED。
                    Callee::MemReplace => {
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`mem_replace` 需要 2 个参数：`mem_replace(&mut place, value)`",
                            ));
                            return None;
                        }
                        let rty = self.infer(&mut args[0], None)?;
                        let inner = match self.types.data(rty) {
                            TyData::Ref {
                                inner,
                                mutable: true,
                            } => *inner,
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!(
                                            "`mem_replace` 的第一个参数必须是 `&mut T`，这里是 `{}`",
                                            self.type_name(rty)
                                        ),
                                    )
                                    .with_help("用 `mem_replace(&mut x, new)` 替换 `x` 并取回旧值"),
                                );
                                return None;
                            }
                        };
                        if self.ty_contains_ref(inner)
                            && !matches!(self.types.data(inner), TyData::Ref { .. })
                        {
                            self.diags.push(Diagnostic::error(
                                codes::UNSUPPORTED,
                                expr.span,
                                "`mem_replace`/`mem_swap` 的 `T` 暂不支持含引用类型的聚合（元组/数组/切片）；`&T`/`&mut T` 本身已支持",
                            ));
                            return None;
                        }
                        // 自别名：`mem_replace(&mut x, x)`（owned）会让旧值与新值共享同一堆缓冲（drop 旧值后 x 悬垂）。
                        // 只判可静态看的 `&mut local/field` 与同路径的 Local/Field；`&mut *r`/下标等保守不判。
                        if self.types.data(inner).needs_drop(self.types) {
                            if let (Some(k0), Some(k1)) =
                                (ref_mut_place_key(&args[0]), simple_place_key(&args[1]))
                            {
                                if k0 == k1 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::BORROW_CONFLICT,
                                            expr.span,
                                            format!(
                                                "`mem_replace` 不能把{}自己换进同一地点：旧值与新值会共享同一堆缓冲",
                                                if k1.1.is_empty() {
                                                    "同一局部".to_string()
                                                } else {
                                                    format!("字段 `{}` ", k1.1.join("."))
                                                }
                                            ),
                                        )
                                        .with_help("用不同的源值/局部（如先 `let tmp = ...` 再替换）；或用 `mem_swap` 交换两处"),
                                    );
                                    return None;
                                }
                            }
                        }
                        let vty = self.infer(&mut args[1], Some(inner))?;
                        if vty != inner {
                            self.diags.push(Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                args[1].span,
                                format!(
                                    "`mem_replace` 的第二个参数需要 `{}`，这里是 `{}`",
                                    self.type_name(inner),
                                    self.type_name(vty)
                                ),
                            ));
                            return None;
                        }
                        if let Some(exp) = expected {
                            self.expect(inner, exp, expr.span, "`mem_replace` 的结果");
                        }
                        Some(inner)
                    }
                    Callee::MemSwap => {
                        let unit = self.types.unit();
                        if args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`mem_swap` 需要 2 个参数：`mem_swap(&mut a, &mut b)`",
                            ));
                            return Some(unit);
                        }
                        let rty = self.infer(&mut args[0], None)?;
                        let inner = match self.types.data(rty) {
                            TyData::Ref {
                                inner,
                                mutable: true,
                            } => *inner,
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!(
                                            "`mem_swap` 的第一个参数必须是 `&mut T`，这里是 `{}`",
                                            self.type_name(rty)
                                        ),
                                    )
                                    .with_help("用 `mem_swap(&mut a, &mut b)` 交换两处值"),
                                );
                                return Some(unit);
                            }
                        };
                        if self.ty_contains_ref(inner)
                            && !matches!(self.types.data(inner), TyData::Ref { .. })
                        {
                            self.diags.push(Diagnostic::error(
                                codes::UNSUPPORTED,
                                expr.span,
                                "`mem_replace`/`mem_swap` 的 `T` 暂不支持含引用类型的聚合（元组/数组/切片）；`&T`/`&mut T` 本身已支持",
                            ));
                            return Some(unit);
                        }
                        let sty = self.infer(&mut args[1], None)?;
                        let inner2 = match self.types.data(sty) {
                            TyData::Ref {
                                inner,
                                mutable: true,
                            } => *inner,
                            _ => {
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    args[1].span,
                                    format!(
                                        "`mem_swap` 的第二个参数必须是 `&mut T`，这里是 `{}`",
                                        self.type_name(sty)
                                    ),
                                ));
                                return Some(unit);
                            }
                        };
                        if inner2 != inner {
                            self.diags.push(Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                expr.span,
                                format!(
                                    "`mem_swap` 的两个参数必须是同一个 `T`：`{}` vs `{}`",
                                    self.type_name(inner),
                                    self.type_name(inner2)
                                ),
                            ));
                            return Some(unit);
                        }
                        // 同一地点两个 `&mut`（`mem_swap(&mut x, &mut x)`）：交换自身为 no-op，且同时两个 `&mut`
                        // 同址应拒绝（临时 `&mut` 实参的双借用冲突是既有借用检查边界；新原语显式拦）。
                        if let (Some(k0), Some(k1)) =
                            (ref_mut_place_key(&args[0]), ref_mut_place_key(&args[1]))
                        {
                            if k0 == k1 {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::BORROW_CONFLICT,
                                        expr.span,
                                        format!(
                                            "`mem_swap` 的两个参数不能是{}（交换自身为 no-op，且同址两个 `&mut`）",
                                            if k0.1.is_empty() {
                                                "同一局部".to_string()
                                            } else {
                                                format!("字段 `{}`", k0.1.join("."))
                                            }
                                        ),
                                    )
                                    .with_help("传两个不同的局部/字段：`mem_swap(&mut a, &mut b)`"),
                                );
                                return Some(unit);
                            }
                        }
                        if let Some(exp) = expected {
                            self.expect(unit, exp, expr.span, "`mem_swap` 的结果");
                        }
                        Some(unit)
                    }
                    // 2027-01-03 GL-11c R13：`zeroed() -> T` 零化内建（unsafe；类型由期望类型推断）。
                    Callee::Zeroed => {
                        if !args.is_empty() {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`zeroed` 不需要参数：类型由期望类型推断（`let x: T = zeroed()`）",
                            ));
                            return None;
                        }
                        if self.unsafe_depth == 0 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSAFE_REQUIRED,
                                    expr.span,
                                    "`zeroed` 必须在 `unsafe` 块内调用：它按位零初始化任意类型",
                                )
                                .with_help(
                                    "写 `let x: T = ...; unsafe { x = zeroed() }`；未初始化存储请用 `MaybeUninit`",
                                ),
                            );
                        }
                        let Some(want) = expected else {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::INFER_AMBIGUOUS,
                                    expr.span,
                                    "无法推断 `zeroed` 的结果类型",
                                )
                                .with_help(
                                    "写 `let x: T = ...; unsafe { x = zeroed() }`，或使用 `MaybeUninit::uninit()`",
                                ),
                            );
                            return None;
                        };
                        Some(want)
                    }
                    // GL-04a：`drop(v)`（内建，不是关键字）。v1 只接受直接局部；
                    // 移动后的不可用由 MIR 的 move 检查负责。
                    Callee::Drop => {
                        let unit = self.types.unit();
                        if args.len() != 1 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`drop(v)` 需要 1 个参数",
                            ));
                            return Some(unit);
                        }
                        let Some(t) = self.infer(&mut args[0], None) else {
                            return Some(unit);
                        };
                        let data = self.types.data(t).clone();
                        if matches!(
                            data,
                            TyData::Cap(_)
                                | TyData::Mmio(_)
                                | TyData::Volatile(_)
                                | TyData::Shared(_)
                        ) {
                            self.diags.push(Diagnostic::error(
                                codes::DROP_CAP,
                                args[0].span,
                                "`Cap`/`Mmio`/`Volatile`/`Shared` 不能按值 `drop`；用显式撤销/解映射/令牌访问",
                            ));
                            return Some(unit);
                        }
                        // B13-R9（R84；GAP-03 A68；FP 收窄；非新 IR/P0 族）：`drop(dive())`（实参类型 Never `!`）→ 允
                        // （Rust 同：`drop` 接受 `!`；`!` 无值/无堆资源）。`drop` 的「Copy 不能 drop」策略保持不变；
                        // 仅对永不存在值的 Never 放开——lower 侧只求值实参（发 call），不产生 Drop 语句。
                        if !data.needs_drop(self.types) && !matches!(data, TyData::Never) {
                            self.diags.push(Diagnostic::error(
                                codes::DROP_COPY,
                                args[0].span,
                                "这个类型不需要析构（`Copy`/无堆资源），不能 `drop`",
                            ));
                            return Some(unit);
                        }
                        // 2027-01-02 GL-11i：显式 drop 字段/元素同样属于“从用户 Drop 类型部分移出”
                        // （Rust E0509）；在 HIR 侧拒绝，避免触碰编译器为用户 Drop 部分初始化生成的字段 drop。
                        if self.drop_moves_out_of_user_drop(&args[0]) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    args[0].span,
                                    "不能从实现 `Drop` 的类型中移出字段/元素：Drop 类型的值必须整体 `drop`/整体析构",
                                )
                                .with_help(
                                    "先整体 `drop`/移动这个 Drop 值；不要 `drop(d.f)` 部分移出字段",
                                ),
                            );
                            return Some(unit);
                        }
                        // B10-R6（GL-04a Drop 全语义）：`drop(p.s)` / `drop(p.inner.s)`——**自有聚合的字段**可按值
                        // 移出并析构（Rust 允；lowering 已支持字段 place：标记 moved + Drop{place} + 作用域末仅析构
                        // 剩余字段）；2027-01-01 起**自有数组元素**（常量下标 `drop(a[0])`/`drop(a[0].s)`/嵌套
                        // `drop(a[0][1])`）亦按值移出并析构；仍拒临时（`drop(f().s)`）、Vec/切片/动态下标
                        // （`drop(v[0])`/`drop(a[i])`；Rust E0508）、解引用（`drop(*r)`；Rust E0507）与经引用字段
                        // （`drop(r.s)`；Rust E0507）。
                        if !self.is_drop_place(&args[0]) {
                            self.diags.push(Diagnostic::error(
                                codes::DROP_REF,
                                args[0].span,
                                "`drop(v)` 的实参必须是直接局部变量、自有聚合的字段或自有数组的常量下标元素（仅整数/带后缀字面量；`const` 名/动态下标/临时聚合/Vec/切片/解引用/经引用字段仍不支持）",
                            ));
                        }
                        Some(unit)
                    }
                    // 第 193 轮：`assert(cond)` —— 条件必须是 `bool`；假时走 panic（有定义失败）
                    // 第 230 轮：可选第 2 参 `&str` 消息（host 失败时打印 `assert 失败: <msg>`）。
                    Callee::Assert => {
                        let unit = self.types.unit();
                        if args.len() != 1 && args.len() != 2 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`assert(cond)` 需要 1 个参数（bool；可选第 2 个 `&str` 消息）",
                            ));
                            return Some(unit);
                        }
                        let bool_ty = self.types.bool();
                        let span = args[0].span;
                        let Some(t) = self.infer(&mut args[0], Some(bool_ty)) else {
                            return Some(unit);
                        };
                        self.expect(t, bool_ty, span, "`assert` 的条件");
                        if args.len() == 2 {
                            let str_inner = self.types.str_ty();
                            let str_ref = self.types.reference(false, str_inner);
                            let Some(_) = self.infer(&mut args[1], Some(str_ref)) else {
                                return Some(unit);
                            };
                            self.coerce_ref_string_to_str(&mut args[1], str_ref);
                            if let Some(t) = args[1].ty {
                                self.expect(t, str_ref, args[1].span, "`assert` 的消息");
                            }
                        }
                        Some(unit)
                    }
                    // 第 203 轮：`assert_eq(a, b)` —— 两侧同类型标量（整数/浮点/bool/char）；不等走 panic。
                    // 第 230 轮：可选第 3 参 `&str` 消息（host 失败时打印 `<msg>; left = …, right = …`）。
                    Callee::AssertEq => {
                        let unit = self.types.unit();
                        if args.len() != 2 && args.len() != 3 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`assert_eq(a, b)` 需要 2 个参数（同类型标量/`&str`/`String`；可选第 3 个 `&str` 消息）",
                            ));
                            return Some(unit);
                        }
                        let Some(t) = self.infer(&mut args[0], None) else {
                            return Some(unit);
                        };
                        let Some(t2) = self.infer(&mut args[1], Some(t)) else {
                            return Some(unit);
                        };
                        if t2 != t {
                            self.mismatch(t2, t, expr.span, "`assert_eq` 两侧");
                            return Some(unit);
                        }
                        // 第 240 轮：`&String`/`&mut String` 两侧隐式转 `&str`（按内容比较）；`String` 本身仍拒绝。
                        let mut t = t;
                        let is_string_ref = matches!(
                            self.types.data(t),
                            l_types::TyData::Ref { inner, .. }
                                if matches!(self.types.data(*inner), l_types::TyData::String)
                        );
                        if is_string_ref {
                            let str_inner = self.types.str_ty();
                            let str_ref = self.types.reference(false, str_inner);
                            self.coerce_ref_string_to_str(&mut args[0], str_ref);
                            self.coerce_ref_string_to_str(&mut args[1], str_ref);
                            t = str_ref;
                        } else if matches!(self.types.data(t), l_types::TyData::String) {
                            // 第 296 轮（A1）：`String` 值按内容比较（改写成 `&str` 视图，不 move）。
                            let string_ty = t;
                            let str_inner = self.types.str_ty();
                            let str_ref = self.types.reference(false, str_inner);
                            let ok0 = self.coerce_string_value_arg_to_str_ref(
                                &mut args[0],
                                string_ty,
                                str_ref,
                            );
                            let ok1 = self.coerce_string_value_arg_to_str_ref(
                                &mut args[1],
                                string_ty,
                                str_ref,
                            );
                            if ok0 && ok1 {
                                t = str_ref;
                            }
                        }
                        // 第 297 轮（A2）：标量元素数组/切片/Vec 断言（lower 按 arg_ty 走 AssertSeq）。
                        let seq_ok = self.assert_seq_info(t).is_some();
                        let scalar = self.types.is_integer(t)
                            || self.types.is_float(t)
                            || matches!(
                                self.types.data(t),
                                l_types::TyData::Bool | l_types::TyData::Char
                            );
                        let str_ref = matches!(
                            self.types.data(t),
                            l_types::TyData::Ref { inner, .. }
                                if matches!(self.types.data(*inner), l_types::TyData::Str)
                        );
                        let const_aggregate_ok =
                            self.static_ptr_coercion && self.const_eq_comparable(t, 0);
                        if !scalar && !str_ref && !seq_ok && !const_aggregate_ok {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    format!(
                                        "`assert_eq` 支持同类型标量（整数/浮点/bool/char）、`&str`/`&mut str`/`&String`、`String` 值，或标量元素（整数/bool/char）的 `[T;N]`/`&[T]`/`Vec<T>`，却得到 `{}`（常量上下文另支持元组/普通 struct（无位域）/固定数组聚合）",
                                        self.type_name(t)
                                    ),
                                )
                                .with_help(
                                    "`&str`/`String` 可直接 assert_eq（`String` 值按内容比较、不 move；两侧须同为 `String` 或同为 `&String`/`&str`，不混用）；数组/切片/Vec 仅支持标量元素（不含浮点/引用/聚合/`String`；`&[T;N]` 用数组值或 `a[..]` 切片）；聚合/枚举请用 `assert(cond)` 或逐字段 `assert_eq`",
                                ),
                            );
                        }
                        if args.len() == 3 {
                            let str_inner = self.types.str_ty();
                            let str_ref = self.types.reference(false, str_inner);
                            let Some(_) = self.infer(&mut args[2], Some(str_ref)) else {
                                return Some(unit);
                            };
                            self.coerce_ref_string_to_str(&mut args[2], str_ref);
                            if let Some(t) = args[2].ty {
                                self.expect(t, str_ref, args[2].span, "`assert_eq` 的消息");
                            }
                        }
                        Some(unit)
                    }
                    // 第 233 轮：`assert_ne(a, b)` —— 两侧同类型标量相等走 panic；可选第 3 参 `&str` 消息
                    // （host 失败打印 `assert_ne 失败: [<msg>; ]left = …, right = …`）。
                    Callee::AssertNe => {
                        let unit = self.types.unit();
                        if args.len() != 2 && args.len() != 3 {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                "`assert_ne(a, b)` 需要 2 个参数（同类型标量/`&str`/`String`；可选第 3 个 `&str` 消息）",
                            ));
                            return Some(unit);
                        }
                        let Some(t) = self.infer(&mut args[0], None) else {
                            return Some(unit);
                        };
                        let Some(t2) = self.infer(&mut args[1], Some(t)) else {
                            return Some(unit);
                        };
                        if t2 != t {
                            self.mismatch(t2, t, expr.span, "`assert_ne` 两侧");
                            return Some(unit);
                        }
                        // 第 240 轮：同 assert_eq——`&String`/`&mut String` 两侧隐式转 `&str`。
                        let mut t = t;
                        let is_string_ref = matches!(
                            self.types.data(t),
                            l_types::TyData::Ref { inner, .. }
                                if matches!(self.types.data(*inner), l_types::TyData::String)
                        );
                        if is_string_ref {
                            let str_inner = self.types.str_ty();
                            let str_ref = self.types.reference(false, str_inner);
                            self.coerce_ref_string_to_str(&mut args[0], str_ref);
                            self.coerce_ref_string_to_str(&mut args[1], str_ref);
                            t = str_ref;
                        } else if matches!(self.types.data(t), l_types::TyData::String) {
                            // 第 296 轮（A1）：同 assert_eq——`String` 值按内容比较（不改写 `==`）。
                            let string_ty = t;
                            let str_inner = self.types.str_ty();
                            let str_ref = self.types.reference(false, str_inner);
                            let ok0 = self.coerce_string_value_arg_to_str_ref(
                                &mut args[0],
                                string_ty,
                                str_ref,
                            );
                            let ok1 = self.coerce_string_value_arg_to_str_ref(
                                &mut args[1],
                                string_ty,
                                str_ref,
                            );
                            if ok0 && ok1 {
                                t = str_ref;
                            }
                        }
                        // 第 297 轮（A2）：标量元素数组/切片/Vec 断言（lower 按 arg_ty 走 AssertSeq）。
                        let seq_ok = self.assert_seq_info(t).is_some();
                        let scalar = self.types.is_integer(t)
                            || self.types.is_float(t)
                            || matches!(
                                self.types.data(t),
                                l_types::TyData::Bool | l_types::TyData::Char
                            );
                        let str_ref = matches!(
                            self.types.data(t),
                            l_types::TyData::Ref { inner, .. }
                                if matches!(self.types.data(*inner), l_types::TyData::Str)
                        );
                        let const_aggregate_ok =
                            self.static_ptr_coercion && self.const_eq_comparable(t, 0);
                        if !scalar && !str_ref && !seq_ok && !const_aggregate_ok {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    format!(
                                        "`assert_ne` 支持同类型标量（整数/浮点/bool/char）、`&str`/`&mut str`/`&String`、`String` 值，或标量元素（整数/bool/char）的 `[T;N]`/`&[T]`/`Vec<T>`，却得到 `{}`（常量上下文另支持元组/普通 struct（无位域）/固定数组聚合）",
                                        self.type_name(t)
                                    ),
                                )
                                .with_help(
                                    "`&str`/`String` 可直接 assert_ne（`String` 值按内容比较、不 move；两侧须同为 `String` 或同为 `&String`/`&str`，不混用）；数组/切片/Vec 仅支持标量元素（不含浮点/引用/聚合/`String`；`&[T;N]` 用数组值或 `a[..]` 切片）；聚合/枚举请用 `assert(cond)` 或逐字段 `assert_ne`",
                                ),
                            );
                        }
                        if args.len() == 3 {
                            let str_inner = self.types.str_ty();
                            let str_ref = self.types.reference(false, str_inner);
                            let Some(_) = self.infer(&mut args[2], Some(str_ref)) else {
                                return Some(unit);
                            };
                            self.coerce_ref_string_to_str(&mut args[2], str_ref);
                            if let Some(t) = args[2].ty {
                                self.expect(t, str_ref, args[2].span, "`assert_ne` 的消息");
                            }
                        }
                        Some(unit)
                    }
                    // L8b-6：堆上字符串内建
                    Callee::String(kind) => {
                        use crate::hir::StringBuiltin;
                        // B3-R4（GL-11c）：`Box<String>` 作接收者 → 自动 `*b`。
                        self.box_deref_receiver(args);
                        let string_ty = self.types.string_ty();
                        let str_inner = self.types.str_ty();
                        let str_ref = self.types.reference(false, str_inner);
                        let usize_ty = self.types.usize();
                        let unit = self.types.unit();
                        let bool_ty = self.types.bool();
                        match *kind {
                            StringBuiltin::New => {
                                if !args.is_empty() {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_new` 不需要参数",
                                    ));
                                }
                                Some(string_ty)
                            }
                            StringBuiltin::From => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_from` 需要 1 个参数：`string_from(s: &str)`",
                                    ));
                                    return Some(string_ty);
                                }
                                let t = self.infer(&mut args[0], Some(str_ref));
                                if t.is_some() {
                                    // 第 213 轮：内建 `&str` 实参也做 `&String`/`&mut String`→`&str` 隐式强转。
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(actual) = args[0].ty {
                                        self.expect(
                                            actual,
                                            str_ref,
                                            args[0].span,
                                            "string_from 的参数",
                                        );
                                    }
                                }
                                Some(string_ty)
                            }
                            // 2027-01-02 GL-08/GL-11c：`string_try_from(&str) -> Option<String>`——
                            // 可失败拷贝；失败返回 `None`（不 panic）。`String::try_from` 同义。
                            StringBuiltin::TryFrom => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_try_from` 需要 1 个参数：`string_try_from(s: &str)`",
                                    ));
                                    return Some(option_ty_for(self.types, string_ty));
                                }
                                let t = self.infer(&mut args[0], Some(str_ref));
                                if t.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(actual) = args[0].ty {
                                        self.expect(
                                            actual,
                                            str_ref,
                                            args[0].span,
                                            "string_try_from 的参数",
                                        );
                                    }
                                }
                                Some(option_ty_for(self.types, string_ty))
                            }
                            // 2027-01-02 GL-11c/GL-08：`string_from_utf8(Vec<u8>) -> Option<String>`——
                            // 校验 UTF-8；合法复制为 String（输入 Vec 缓冲被释放），非法/分配失败 None。
                            StringBuiltin::FromUtf8 => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_from_utf8` 需要 1 个参数：`string_from_utf8(bytes: Vec<u8>)`",
                                    ));
                                    return Some(option_ty_for(self.types, string_ty));
                                }
                                let u8_ty = self.types.u8();
                                let vec_u8 = self.types.vec_ty(u8_ty);
                                if let Some(t) = self.infer(&mut args[0], Some(vec_u8)) {
                                    self.expect(t, vec_u8, args[0].span, "string_from_utf8 的参数");
                                }
                                Some(option_ty_for(self.types, string_ty))
                            }
                            StringBuiltin::Len => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_len` 需要 1 个参数：`string_len(s: String)`",
                                    ));
                                    return Some(usize_ty);
                                }
                                let t = self.infer(&mut args[0], Some(string_ty));
                                if let Some(actual) = t {
                                    self.expect(
                                        actual,
                                        string_ty,
                                        args[0].span,
                                        "string_len 的参数",
                                    );
                                }
                                Some(usize_ty)
                            }
                            StringBuiltin::Capacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_capacity` 需要 1 个参数：`string_capacity(s: String)`",
                                    ));
                                    return Some(usize_ty);
                                }
                                let t = self.infer(&mut args[0], Some(string_ty));
                                if let Some(actual) = t {
                                    self.expect(
                                        actual,
                                        string_ty,
                                        args[0].span,
                                        "string_capacity 的参数",
                                    );
                                }
                                Some(usize_ty)
                            }
                            // 第 253 轮：`string_push_char(s, ch)` 追加 UTF-8 编码的 char；
                            // `string_truncate(s, new_len)` 截断（须 UTF-8 边界）；`string_shrink_to_fit(s)`
                            // 缩容。`s` 须可变 String 地点。
                            StringBuiltin::PushChar | StringBuiltin::Truncate => {
                                let is_trunc = matches!(kind, StringBuiltin::Truncate);
                                let name = if is_trunc {
                                    "string_truncate"
                                } else {
                                    "string_push_char"
                                };
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        format!(
                                            "`{name}` 需要 2 个参数：`{name}(s, {})`",
                                            if is_trunc { "new_len" } else { "ch" }
                                        ),
                                    ));
                                    return Some(unit);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!("`{name}` 的第一参必须是 `String`"),
                                    ));
                                    return Some(unit);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            format!(
                                                "`{name}` 要修改字符串，第一参必须是可变地点（`let mut s`）"
                                            ),
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                if is_trunc {
                                    let b = self.infer(&mut args[1], Some(usize_ty));
                                    if let Some(t) = b {
                                        self.expect(
                                            t,
                                            usize_ty,
                                            args[1].span,
                                            "string_truncate 的新长度",
                                        );
                                    }
                                } else {
                                    let char_ty = self.types.char();
                                    let b = self.infer(&mut args[1], Some(char_ty));
                                    if let Some(t) = b {
                                        self.expect(
                                            t,
                                            char_ty,
                                            args[1].span,
                                            "string_push_char 的字符",
                                        );
                                    }
                                }
                                Some(unit)
                            }
                            // 2027-01-02 GL-11c/GL-08：`string_try_push_char(s, ch) -> bool`——可失败追加
                            // 一个 UTF-8 字符；溢出/malloc 失败返回 false 且 String 不变（不 panic）。
                            StringBuiltin::TryPushChar => {
                                let bool_ty = self.types.bool();
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_try_push_char` 需要 2 个参数：`string_try_push_char(s, ch)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`string_try_push_char` 的第一参必须是 `String`",
                                    ));
                                    return Some(bool_ty);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`string_try_push_char` 要修改字符串，第一参必须是可变地点（`let mut s`）",
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                let char_ty = self.types.char();
                                let b = self.infer(&mut args[1], Some(char_ty));
                                if let Some(t) = b {
                                    self.expect(
                                        t,
                                        char_ty,
                                        args[1].span,
                                        "string_try_push_char 的字符",
                                    );
                                }
                                Some(bool_ty)
                            }
                            StringBuiltin::ShrinkToFit => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_shrink_to_fit` 需要 1 个参数：`string_shrink_to_fit(s)`",
                                    ));
                                    return Some(unit);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`string_shrink_to_fit` 的参数必须是 `String`",
                                    ));
                                    return Some(unit);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`string_shrink_to_fit` 要修改字符串，参数必须是可变地点（`let mut s`）",
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                Some(unit)
                            }
                            // 2027-01-02 GL-11c/GL-08：`string_try_truncate(s, new_len) -> bool`——可失败
                            // 截断；越界/非字符边界返回 false 且 String 不变；成功改 len 返回 true；不分配。
                            StringBuiltin::TryTruncate => {
                                let bool_ty = self.types.bool();
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_try_truncate` 需要 2 个参数：`string_try_truncate(s, new_len)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`string_try_truncate` 的第一参必须是 `String`",
                                    ));
                                    return Some(bool_ty);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`string_try_truncate` 要修改字符串，第一参必须是可变地点（`let mut s`）",
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                let b = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = b {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[1].span,
                                        "string_try_truncate 的新长度",
                                    );
                                }
                                Some(bool_ty)
                            }
                            // 第 257 轮：`string_pop(s) -> char`（移除末字符）、
                            // `string_remove(s, byte_idx) -> char`（移除 idx 起一个字符）、
                            // `string_insert(s, byte_idx, ch)`（idx 处插入字符，可能分配）。
                            // `s` 须可变 String 地点；`idx` 是字节下标且须 UTF-8 字符边界
                            // （remove: idx < len；insert: idx <= len；运行期越界/非边界 panic）。
                            StringBuiltin::Pop | StringBuiltin::Remove | StringBuiltin::Insert => {
                                let (name, want_args, want_str) = match kind {
                                    StringBuiltin::Pop => ("string_pop", 1usize, "`string_pop(s)`"),
                                    StringBuiltin::Remove => {
                                        ("string_remove", 2usize, "`string_remove(s, byte_idx)`")
                                    }
                                    _ => (
                                        "string_insert",
                                        3usize,
                                        "`string_insert(s, byte_idx, ch)`",
                                    ),
                                };
                                let ret_ty = if matches!(kind, StringBuiltin::Insert) {
                                    unit
                                } else {
                                    self.types.char()
                                };
                                if args.len() != want_args {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        format!("`{name}` 需要 {want_args} 个参数：{want_str}"),
                                    ));
                                    return Some(ret_ty);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!("`{name}` 的第一参必须是 `String`"),
                                    ));
                                    return Some(ret_ty);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            format!(
                                                "`{name}` 要修改字符串，第一参必须是可变地点（`let mut s`）"
                                            ),
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                if !matches!(kind, StringBuiltin::Pop) {
                                    let usize_ty = self.types.usize();
                                    let label = if matches!(kind, StringBuiltin::Insert) {
                                        "string_insert 的插入位置（字节下标）"
                                    } else {
                                        "string_remove 的删除位置（字节下标）"
                                    };
                                    let b = self.infer(&mut args[1], Some(usize_ty));
                                    if let Some(t) = b {
                                        self.expect(t, usize_ty, args[1].span, label);
                                    }
                                }
                                if matches!(kind, StringBuiltin::Insert) {
                                    let char_ty = self.types.char();
                                    let c = self.infer(&mut args[2], Some(char_ty));
                                    if let Some(t) = c {
                                        self.expect(
                                            t,
                                            char_ty,
                                            args[2].span,
                                            "string_insert 的字符",
                                        );
                                    }
                                }
                                Some(ret_ty)
                            }
                            StringBuiltin::PushStr => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_push_str` 需要 2 个参数：`string_push_str(s, &str)`",
                                    ));
                                    return Some(unit);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`string_push_str` 的第一参必须是 `String`",
                                    ));
                                    return Some(unit);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`string_push_str` 要修改字符串，第一参必须是可变地点（`let mut s`）",
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                let b = self.infer(&mut args[1], Some(str_ref));
                                if b.is_some() {
                                    // 第 213 轮：内建 `&str` 实参隐式强转（`string_push_str(m, &s)`）。
                                    self.coerce_ref_string_to_str(&mut args[1], str_ref);
                                    if let Some(t) = args[1].ty {
                                        self.expect(
                                            t,
                                            str_ref,
                                            args[1].span,
                                            "string_push_str 的第二参",
                                        );
                                    }
                                }
                                Some(unit)
                            }
                            // 2027-01-02 GL-11c/GL-08：`string_try_push_str(s, &str) -> bool`——可失败
                            // 追加字节串；溢出/malloc 失败返回 false 且 String 不变（不 panic）。
                            StringBuiltin::TryPushStr => {
                                let bool_ty = self.types.bool();
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_try_push_str` 需要 2 个参数：`string_try_push_str(s, &str)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`string_try_push_str` 的第一参必须是 `String`",
                                    ));
                                    return Some(bool_ty);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`string_try_push_str` 要修改字符串，第一参必须是可变地点（`let mut s`）",
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                let b = self.infer(&mut args[1], Some(str_ref));
                                if b.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[1], str_ref);
                                    if let Some(t) = args[1].ty {
                                        self.expect(
                                            t,
                                            str_ref,
                                            args[1].span,
                                            "string_try_push_str 的第二参",
                                        );
                                    }
                                }
                                Some(bool_ty)
                            }
                            // 2027-01-02 GL-11c/GL-08：`string_try_with_capacity(n) -> Option<String>`——
                            // 可失败预分配；`Some` 为空串且容量 n（n==0 不分配）；失败 `None` 不 panic。
                            StringBuiltin::TryWithCapacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_try_with_capacity` 需要 1 个参数：`string_try_with_capacity(n)`",
                                    ));
                                    return Some(option_ty_for(self.types, string_ty));
                                }
                                let n = self.infer(&mut args[0], Some(usize_ty));
                                if let Some(t) = n {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[0].span,
                                        "string_try_with_capacity 的容量",
                                    );
                                }
                                Some(option_ty_for(self.types, string_ty))
                            }
                            // 2027-01-02 GL-11c/GL-08：`string_with_capacity(n) -> String`——预分配 n
                            // 字节容量；n==0 不分配；malloc 失败 panic（与 alloc/vec_with_capacity 一致）。
                            StringBuiltin::WithCapacity => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_with_capacity` 需要 1 个参数：`string_with_capacity(n)`",
                                    ));
                                    return Some(string_ty);
                                }
                                let n = self.infer(&mut args[0], Some(usize_ty));
                                if let Some(t) = n {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[0].span,
                                        "string_with_capacity 的容量",
                                    );
                                }
                                Some(string_ty)
                            }
                            // 第 252 轮：`string_reserve(s, additional)`——保证 `cap >= len + additional`；
                            // 溢出/OOM panic；`s` 须可变 String 地点。`string_try_reserve` 返回 bool；
                            // `string_clear(s)` 置 len=0（保留容量、不分配）。
                            StringBuiltin::Reserve | StringBuiltin::TryReserve => {
                                let is_try = matches!(kind, StringBuiltin::TryReserve);
                                let name = if is_try {
                                    "string_try_reserve"
                                } else {
                                    "string_reserve"
                                };
                                let ret_ty = if is_try { bool_ty } else { unit };
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        format!("`{name}` 需要 2 个参数：`{name}(s, additional)`"),
                                    ));
                                    return Some(ret_ty);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        format!("`{name}` 的第一参必须是 `String`"),
                                    ));
                                    return Some(ret_ty);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            format!(
                                                "`{name}` 要修改字符串，第一参必须是可变地点（`let mut s`）"
                                            ),
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                let b = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = b {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[1].span,
                                        &format!("{name} 的附加容量"),
                                    );
                                }
                                Some(ret_ty)
                            }
                            StringBuiltin::Clear => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_clear` 需要 1 个参数：`string_clear(s)`",
                                    ));
                                    return Some(unit);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`string_clear` 的参数必须是 `String`",
                                    ));
                                    return Some(unit);
                                }
                                if !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            args[0].span,
                                            "`string_clear` 要修改字符串，参数必须是可变地点（`let mut s`）",
                                        )
                                        .with_help("写 `let mut s: String = string_new()`"),
                                    );
                                }
                                Some(unit)
                            }
                            StringBuiltin::Eq => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_eq` 需要 2 个参数：`string_eq(a, b)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                for arg in args.iter_mut() {
                                    let span = arg.span;
                                    let a = self.infer(arg, None);
                                    let is_string = a
                                        .map(|t| matches!(self.types.data(t), TyData::String))
                                        .unwrap_or(false);
                                    if !is_string {
                                        self.diags.push(Diagnostic::error(
                                            codes::TYPE_MISMATCH,
                                            span,
                                            "`string_eq` 的参数必须是 `String`",
                                        ));
                                    }
                                }
                                Some(bool_ty)
                            }
                            StringBuiltin::EqStr => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_eq_str` 需要 2 个参数：`string_eq_str(s, &str)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                let a = self.infer(&mut args[0], None);
                                let is_string = a
                                    .map(|t| matches!(self.types.data(t), TyData::String))
                                    .unwrap_or(false);
                                if !is_string {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        args[0].span,
                                        "`string_eq_str` 的第一参必须是 `String`",
                                    ));
                                }
                                let b = self.infer(&mut args[1], Some(str_ref));
                                if b.is_some() {
                                    // 第 213 轮：`string_eq_str(t, &s)` 的 `&String` 实参隐式强转。
                                    self.coerce_ref_string_to_str(&mut args[1], str_ref);
                                    if let Some(t) = args[1].ty {
                                        self.expect(
                                            t,
                                            str_ref,
                                            args[1].span,
                                            "string_eq_str 的第二参",
                                        );
                                    }
                                }
                                Some(bool_ty)
                            }
                            StringBuiltin::StrEq => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_eq` 需要 2 个参数：`str_eq(a, b)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                for arg in args.iter_mut() {
                                    let span = arg.span;
                                    let a = self.infer(arg, Some(str_ref));
                                    if a.is_some() {
                                        // 第 213 轮：`str_eq(&s, &t)` 的 `&String` 实参隐式强转。
                                        self.coerce_ref_string_to_str(arg, str_ref);
                                        if let Some(t) = arg.ty {
                                            // 第 259 轮：`&mut str` 可按只读 `&str` 重借。
                                            if !self.is_str_ref_like(t) {
                                                self.mismatch(t, str_ref, span, "str_eq 的参数");
                                            }
                                        }
                                    }
                                }
                                Some(bool_ty)
                            }
                            // 第 255 轮：`str_contains`/`str_starts_with`/`str_ends_with`/`str_find`
                            // 两个 `&str` 实参（`&String`/`&mut String` 隐式强转同 `str_eq`）；只读。
                            StringBuiltin::StrContains
                            | StringBuiltin::StrStartsWith
                            | StringBuiltin::StrEndsWith => {
                                let name = match kind {
                                    StringBuiltin::StrContains => "str_contains",
                                    StringBuiltin::StrStartsWith => "str_starts_with",
                                    _ => "str_ends_with",
                                };
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        format!("`{name}` 需要 2 个参数：`{name}(a, b)`"),
                                    ));
                                    return Some(bool_ty);
                                }
                                for arg in args.iter_mut() {
                                    let span = arg.span;
                                    let a = self.infer(arg, Some(str_ref));
                                    if a.is_some() {
                                        self.coerce_ref_string_to_str(arg, str_ref);
                                        if let Some(t) = arg.ty {
                                            // 第 259 轮：`&mut str` 可按只读 `&str` 重借。
                                            if !self.is_str_ref_like(t) {
                                                self.mismatch(
                                                    t,
                                                    str_ref,
                                                    span,
                                                    &format!("{name} 的参数"),
                                                );
                                            }
                                        }
                                    }
                                }
                                Some(bool_ty)
                            }
                            StringBuiltin::StrFind => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_find` 需要 2 个参数：`str_find(a, b)`",
                                    ));
                                    return Some(self.types.i64());
                                }
                                for arg in args.iter_mut() {
                                    let span = arg.span;
                                    let a = self.infer(arg, Some(str_ref));
                                    if a.is_some() {
                                        self.coerce_ref_string_to_str(arg, str_ref);
                                        if let Some(t) = arg.ty {
                                            if !self.is_str_ref_like(t) {
                                                self.mismatch(t, str_ref, span, "str_find 的参数");
                                            }
                                        }
                                    }
                                }
                                Some(self.types.i64())
                            }
                            // 第 259 轮：`str_rfind(a, b) -> i64`——最后一个匹配的字节下标；
                            // 未找到 -1；空 b 为 `a` 的长度（与 `str_find(a,"")==0` 对称）；
                            // 两个实参 `&str`/`&mut str` 读重借（`&String`/`&mut String` 隐式转 `&str`）。
                            StringBuiltin::StrRfind => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_rfind` 需要 2 个参数：`str_rfind(a, b)`",
                                    ));
                                    return Some(self.types.i64());
                                }
                                for arg in args.iter_mut() {
                                    let span = arg.span;
                                    let a = self.infer(arg, Some(str_ref));
                                    if a.is_some() {
                                        self.coerce_ref_string_to_str(arg, str_ref);
                                        if let Some(t) = arg.ty {
                                            if !self.is_str_ref_like(t) {
                                                self.mismatch(t, str_ref, span, "str_rfind 的参数");
                                            }
                                        }
                                    }
                                }
                                Some(self.types.i64())
                            }
                            // 第 259 轮：`str_trim(s) -> &str`——去掉两端 ASCII 空白
                            //（空格/TAB/LF/CR）；返回原串子视图（不分配、不改原串）；
                            // 实参 `&str`/`&mut str`/`&String`/`&mut String`（后两者隐式转 `&str`）。
                            StringBuiltin::StrTrim => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_trim` 需要 1 个参数：`str_trim(s)`",
                                    ));
                                    return Some(str_ref);
                                }
                                let span = args[0].span;
                                let a = self.infer(&mut args[0], Some(str_ref));
                                if a.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(t) = args[0].ty {
                                        if !self.is_str_ref_like(t) {
                                            self.mismatch(t, str_ref, span, "str_trim 的参数");
                                        }
                                    }
                                }
                                Some(str_ref)
                            }
                            // 2027-01-02 GL-11c/GL-08：`str_trim_start(s) -> &str`——只去开头 ASCII 空白
                            //（空格/TAB/LF/CR）；返回原串子视图（不分配、不改原串）。
                            StringBuiltin::StrTrimStart => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_trim_start` 需要 1 个参数：`str_trim_start(s)`",
                                    ));
                                    return Some(str_ref);
                                }
                                let span = args[0].span;
                                let a = self.infer(&mut args[0], Some(str_ref));
                                if a.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(t) = args[0].ty {
                                        if !self.is_str_ref_like(t) {
                                            self.mismatch(
                                                t,
                                                str_ref,
                                                span,
                                                "str_trim_start 的参数",
                                            );
                                        }
                                    }
                                }
                                Some(str_ref)
                            }
                            // 2027-01-02 GL-11c/GL-08：`str_trim_end(s) -> &str`——只去结尾 ASCII 空白
                            //（空格/TAB/LF/CR）；返回原串子视图（不分配、不改原串）。
                            StringBuiltin::StrTrimEnd => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_trim_end` 需要 1 个参数：`str_trim_end(s)`",
                                    ));
                                    return Some(str_ref);
                                }
                                let span = args[0].span;
                                let a = self.infer(&mut args[0], Some(str_ref));
                                if a.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(t) = args[0].ty {
                                        if !self.is_str_ref_like(t) {
                                            self.mismatch(t, str_ref, span, "str_trim_end 的参数");
                                        }
                                    }
                                }
                                Some(str_ref)
                            }
                            // 2027-01-02 GL-11c/GL-08：`str_is_char_boundary(s, i) -> bool`——
                            // i 为字节下标：i==len 或第 i 字节不是 UTF-8 续字节；i>len 为 false。
                            StringBuiltin::StrIsCharBoundary => {
                                if args.len() != 2 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_is_char_boundary` 需要 2 个参数：`str_is_char_boundary(s, i)`",
                                    ));
                                    return Some(bool_ty);
                                }
                                let span0 = args[0].span;
                                let a = self.infer(&mut args[0], Some(str_ref));
                                if a.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(t) = args[0].ty {
                                        if !self.is_str_ref_like(t) {
                                            self.mismatch(
                                                t,
                                                str_ref,
                                                span0,
                                                "str_is_char_boundary 的字符串参数",
                                            );
                                        }
                                    }
                                }
                                if let Some(t) = self.infer(&mut args[1], Some(usize_ty)) {
                                    self.expect(
                                        t,
                                        usize_ty,
                                        args[1].span,
                                        "str_is_char_boundary 的字节下标",
                                    );
                                }
                                Some(bool_ty)
                            }
                            // 2027-01-02 GL-11c/GL-08：`str_get(s, start, end) -> Option<&str>`；
                            // 字节范围 + 两端字符边界检查，失败 None（不 panic、不分配）。
                            StringBuiltin::StrFromUtf8 => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_from_utf8` 需要 1 个参数：`str_from_utf8(bytes: &[u8]) -> Option<&str>`",
                                    ));
                                    return Some(option_ty_for(self.types, str_ref));
                                }
                                let u8_ty = self.types.u8();
                                let slice_ty = self.types.slice(u8_ty);
                                let want = self.types.reference(false, slice_ty);
                                let span0 = args[0].span;
                                let a = self.infer(&mut args[0], Some(want));
                                if a.is_some() {
                                    self.coerce_ref_to_slice(&mut args[0], want);
                                    if let Some(t) = args[0].ty {
                                        self.expect(t, want, span0, "str_from_utf8 的字节参数");
                                    }
                                }
                                Some(option_ty_for(self.types, str_ref))
                            }
                            StringBuiltin::StrGet => {
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`str_get` 需要 3 个参数：`str_get(s, start, end)`",
                                    ));
                                    return Some(option_ty_for(self.types, str_ref));
                                }
                                let span0 = args[0].span;
                                let a = self.infer(&mut args[0], Some(str_ref));
                                if a.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(t) = args[0].ty {
                                        if !self.is_str_ref_like(t) {
                                            self.mismatch(
                                                t,
                                                str_ref,
                                                span0,
                                                "str_get 的字符串参数",
                                            );
                                        }
                                    }
                                }
                                for (i, what) in [(1, "起点"), (2, "终点")] {
                                    if let Some(t) = self.infer(&mut args[i], Some(usize_ty)) {
                                        self.expect(
                                            t,
                                            usize_ty,
                                            args[i].span,
                                            &format!("str_get 的{what}"),
                                        );
                                    }
                                }
                                Some(option_ty_for(self.types, str_ref))
                            }
                            // B5-R19（GL-11c）：`string_replace(s, from, to) -> String`——按字节全量替换（空 from → 拷贝）。
                            StringBuiltin::Replace => {
                                if args.len() != 3 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_replace` 需要 3 个参数：`string_replace(s, from, to)`",
                                    ));
                                    return Some(string_ty);
                                }
                                for (idx, arg) in args.iter_mut().enumerate() {
                                    let span = arg.span;
                                    let a = self.infer(arg, Some(str_ref));
                                    if a.is_some() {
                                        self.coerce_ref_string_to_str(arg, str_ref);
                                        if let Some(t) = arg.ty {
                                            if !self.is_str_ref_like(t) {
                                                let what = match idx {
                                                    0 => "string_replace 的 s 参数",
                                                    1 => "string_replace 的 from 参数",
                                                    _ => "string_replace 的 to 参数",
                                                };
                                                self.mismatch(t, str_ref, span, what);
                                            }
                                        }
                                    }
                                }
                                Some(string_ty)
                            }
                            // B5-R22（GL-11c）：`string_reverse(s) -> String`——按 UTF-8 码位反转（多字节不拆散；分配新 String）。
                            StringBuiltin::Reverse => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_reverse` 需要 1 个参数：`string_reverse(s)`",
                                    ));
                                    return Some(string_ty);
                                }
                                let t = self.infer(&mut args[0], Some(str_ref));
                                if t.is_some() {
                                    self.coerce_ref_string_to_str(&mut args[0], str_ref);
                                    if let Some(actual) = args[0].ty {
                                        if !self.is_str_ref_like(actual) {
                                            self.mismatch(
                                                actual,
                                                str_ref,
                                                args[0].span,
                                                "string_reverse 的参数",
                                            );
                                        }
                                    }
                                }
                                Some(string_ty)
                            }
                            StringBuiltin::Free => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`string_free` 需要 1 个参数：`string_free(s: String)`",
                                    ));
                                    return Some(unit);
                                }
                                let t = self.infer(&mut args[0], Some(string_ty));
                                if let Some(actual) = t {
                                    self.expect(
                                        actual,
                                        string_ty,
                                        args[0].span,
                                        "string_free 的参数",
                                    );
                                }
                                // D75：显式释放是手动内存管理，必须显式 `unsafe`；自动清理走作用域 Drop。
                                if self.unsafe_depth == 0 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSAFE_REQUIRED,
                                            expr.span,
                                            "`string_free` 必须包在 `unsafe` 里",
                                        )
                                        .with_help(
                                            "写 `unsafe { string_free(s) }`；不要手动释放时让作用域结束自动清理",
                                        ),
                                    );
                                }
                                Some(unit)
                            }
                        }
                    }
                    // L8b：分配器内建（host = CRT 的 malloc/free；freestanding 不做）
                    Callee::Alloc(kind) => {
                        use crate::hir::AllocBuiltin;
                        let usize_ty = self.types.usize();
                        let u8_ty = self.types.u8();
                        let ptr_u8 = self.types.ptr(true, u8_ty);
                        let unit = self.types.unit();
                        match *kind {
                            AllocBuiltin::Alloc => {
                                if args.len() != 2 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::WRONG_ARITY,
                                            expr.span,
                                            "`alloc` 需要 2 个参数：`alloc(size: usize, align: usize)`",
                                        )
                                        .with_help("例如 `alloc(64usize, 8usize)`"),
                                    );
                                    return Some(ptr_u8);
                                }
                                let a = self.infer(&mut args[0], Some(usize_ty));
                                if let Some(t) = a {
                                    self.expect(t, usize_ty, args[0].span, "alloc 的大小");
                                }
                                let al = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = al {
                                    self.expect(t, usize_ty, args[1].span, "alloc 的对齐");
                                }
                                // v1：对齐必须是编译期常量、2 的幂、<= 16（CRT malloc 保证 16 字节对齐）
                                let align_val = match &args[1].kind {
                                    HirExprKind::Int { value, .. } => Some(*value),
                                    // 2027-01-03 GL-11c R13：`alloc(size_of::<T>(), align_of::<T>())`
                                    // 允许编译期可求值的 `align_of::<T>()`（Rc 等泛型容器注入代码使用）。
                                    HirExprKind::Layout {
                                        kind: l_frontend::ast::LayoutKind::AlignOf,
                                        ty,
                                        ..
                                    } => Some(self.types.layout_of(*ty).align),
                                    _ => None,
                                };
                                match align_val {
                                    None => self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            args[1].span,
                                            "`alloc` 的对齐必须是编译期整数字面量",
                                        )
                                        .with_help("例如 `alloc(64usize, 8usize)`"),
                                    ),
                                    Some(v) => {
                                        if v == 0 || !v.is_power_of_two() {
                                            self.diags.push(Diagnostic::error(
                                                codes::UNSUPPORTED,
                                                args[1].span,
                                                format!("对齐 {v} 不是 2 的幂"),
                                            ));
                                        } else if v > 16 {
                                            self.diags.push(Diagnostic::error(
                                                codes::UNSUPPORTED,
                                                args[1].span,
                                                format!("v1 的 `alloc` 只支持 <=16 对齐（CRT malloc 保证 16），这里是 {v}"),
                                            ));
                                        }
                                    }
                                }
                                Some(ptr_u8)
                            }
                            // 2027-01-02 GL-08/GL-11c：`alloc_zeroed(size, align) -> *mut u8`——
                            // 零初始化分配；对齐规则/返回类型与 `alloc` 相同，OOM 同 alloc panic。
                            AllocBuiltin::AllocZeroed => {
                                if args.len() != 2 {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::WRONG_ARITY,
                                            expr.span,
                                            "`alloc_zeroed` 需要 2 个参数：`alloc_zeroed(size: usize, align: usize)`",
                                        )
                                        .with_help("例如 `alloc_zeroed(64usize, 8usize)`"),
                                    );
                                    return Some(ptr_u8);
                                }
                                let a = self.infer(&mut args[0], Some(usize_ty));
                                if let Some(t) = a {
                                    self.expect(t, usize_ty, args[0].span, "alloc_zeroed 的大小");
                                }
                                let al = self.infer(&mut args[1], Some(usize_ty));
                                if let Some(t) = al {
                                    self.expect(t, usize_ty, args[1].span, "alloc_zeroed 的对齐");
                                }
                                let align_val = match &args[1].kind {
                                    HirExprKind::Int { value, .. } => Some(*value),
                                    HirExprKind::Layout {
                                        kind: l_frontend::ast::LayoutKind::AlignOf,
                                        ty,
                                        ..
                                    } => Some(self.types.layout_of(*ty).align),
                                    _ => None,
                                };
                                match align_val {
                                    None => self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            args[1].span,
                                            "`alloc_zeroed` 的对齐必须是编译期整数字面量",
                                        )
                                        .with_help("例如 `alloc_zeroed(64usize, 8usize)`"),
                                    ),
                                    Some(v) => {
                                        if v == 0 || !v.is_power_of_two() {
                                            self.diags.push(Diagnostic::error(
                                                codes::UNSUPPORTED,
                                                args[1].span,
                                                format!("对齐 {v} 不是 2 的幂"),
                                            ));
                                        } else if v > 16 {
                                            self.diags.push(Diagnostic::error(
                                                codes::UNSUPPORTED,
                                                args[1].span,
                                                format!("v1 的 `alloc_zeroed` 只支持 <=16 对齐（CRT malloc 保证 16），这里是 {v}"),
                                            ));
                                        }
                                    }
                                }
                                Some(ptr_u8)
                            }
                            AllocBuiltin::Free => {
                                if args.len() != 1 {
                                    self.diags.push(Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        expr.span,
                                        "`free` 需要 1 个参数：`free(ptr: *mut u8)`",
                                    ));
                                    return Some(unit);
                                }
                                let a = self.infer(&mut args[0], Some(ptr_u8));
                                if let Some(t) = a {
                                    self.expect(t, ptr_u8, args[0].span, "free 的指针");
                                }
                                Some(unit)
                            }
                        }
                    }
                    Callee::Lib { lib, name } if lib == "std" => {
                        self.check_std_runtime_call(name, args, expr.span)
                    }
                    Callee::Lib { .. } => {
                        for arg in args.iter_mut() {
                            let _ = self.infer(arg, None);
                        }
                        None
                    }
                }
            }
            HirExprKind::Unary { op, expr: inner } => match op {
                UnOp::Not => {
                    let bool_ty = self.types.bool();
                    let t = self.infer(inner, Some(bool_ty))?;
                    self.expect(t, bool_ty, expr.span, "`!` 的操作数");
                    Some(bool_ty)
                }
                UnOp::Neg => {
                    let t = self.infer(inner, expected)?;
                    if self.types.is_numeric(t) {
                        Some(t)
                    } else {
                        None
                    }
                }
                UnOp::Deref => {
                    let t = self.infer(inner, None)?;
                    if self.in_user_domain {
                        if let TyData::Ptr { .. } = self.types.data(t) {
                            if self.unsafe_depth == 0 {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::DOMAIN_VIOLATION,
                                        expr.span,
                                        "user 域不能解引用裸指针",
                                    )
                                    .with_help("裸指针只能在内核/驱动域使用；user 域请用 `&T`"),
                                );
                            }
                        }
                    }
                    match self.types.data(t) {
                        TyData::Ptr { inner, .. }
                        | TyData::Ref { inner, .. }
                        | TyData::Box(inner) => Some(*inner),
                        // GL-04c M1：`*g` 读 guard 内 payload（T；写 `*g =` 尚未开放）
                        TyData::SpinGuard(inner) => Some(*inner),
                        // GAP-07 R27：用户地址句柄不能直接解引用（必须先 copy_in/validate / 页表映射）
                        TyData::UserPtr(_) | TyData::UserSlice(_) => {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    "`UserPtr`/`UserSlice` 不能直接解引用（内核侧用户地址必须先 copy_in/validate 或建立页表映射；GAP-07 后续轮）",
                                )
                                .with_help(
                                    "先取地址（`user_ptr_addr(p)`）或长度（`s.len`）；copy_in/out 与页表隔离待 GAP-07 后续轮",
                                ),
                            );
                            None
                        }
                        _ => {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    expr.span,
                                    "只能解引用指针、引用或 `Box<T>`",
                                )
                                .with_help("`*p` 里的 `p` 必须是 `*T` / `&T` / `Box<T>`"),
                            );
                            None
                        }
                    }
                }
                UnOp::Ref | UnOp::RefMut => {
                    // GL-04c M1（B14-R31；SL-3）：`&*g` / `&mut *g` 禁（guard 内仅 `*g` copy 读写；无引用/指针逃逸）
                    if let HirExprKind::Unary {
                        op: UnOp::Deref,
                        expr: d,
                    } = &inner.kind
                    {
                        // 注：此处尚未 infer(inner)，用局部表/已定型类型判断 `d` 的基是否为 SpinGuard。
                        // `*g` 的基（`d`）是 guard 本地（或已定型为 SpinGuard）
                        let guard = match &d.kind {
                            HirExprKind::Local(id) => self.locals.get(id).is_some_and(|t| {
                                matches!(self.types.data(*t), TyData::SpinGuard(_))
                            }),
                            _ => d.ty.is_some_and(|t| {
                                matches!(self.types.data(t), TyData::SpinGuard(_))
                            }),
                        };
                        if guard {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    "SL-3：不允许 `&*g` / `&mut *g`（SpinGuard 内仅 `*g` copy 读写；无引用/指针逃逸）",
                                )
                                .with_help(
                                    "直接读 `let v: T = *g` / 写 `*g = v`（需 `let mut g`）；引用/字段引用/指针逃逸留 M2",
                                ),
                            );
                            return None;
                        }
                    }
                    let mutable = *op == UnOp::RefMut;
                    // B2-R29（GAP-03/GAP-28）：`&mut (*X)` 的根是不可变 `static` → 拒绝。
                    // 只读全局写不进去（常量折叠后静默丢写）；可变全局须 `static mut` + unsafe。
                    if mutable {
                        if let Some(root_mut) = self.place_root_static_mut(inner) {
                            if !root_mut {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::ASSIGN_IMMUTABLE,
                                        expr.span,
                                        "不可变 `static` 不能取 `&mut`（只读全局，写入会丢失/UB）",
                                    )
                                    .with_help(
                                        "要写就声明 `static mut X` 并在 `unsafe` 里取 `&mut (*X)`；只读用 `&(*X)` / `*const T`",
                                    ),
                                );
                                return None;
                            }
                        }
                    }
                    // 第 251 轮：`&mut base[a..b]` → `&mut [T]`（可变切片视图）。Slice 自己推断出
                    // `&[T]`；这里把外层 `&mut` 转成对切片本身的 `&mut [T]`，并要求基是可写地点
                    // （`&str`/`String` 切片只读，报 `E-TYPE-MISMATCH`）。
                    // 第 251 轮：切片表达式本身已是 `&[T]`/`&str`；`a[a..b]` 与 `&a[a..b]` 同义
                    // （不再套成 `&&[T]`）；`&mut a[a..b]` 给 `&mut [T]`，并要求基是可写地点
                    // （`&str`/`String` 切片只读，报 `E-TYPE-MISMATCH`）。
                    if let HirExprKind::Slice { base, .. } = &inner.kind {
                        let base_span = base.span;
                        let t = self.infer(inner, None)?;
                        let slice_inner = match self.types.data(t) {
                            TyData::Ref {
                                inner: inner_ty, ..
                            } => Some(*inner_ty),
                            _ => None,
                        };
                        let is_slice = slice_inner
                            .is_some_and(|s| matches!(self.types.data(s), TyData::Slice(_)));
                        let is_str =
                            slice_inner.is_some_and(|s| matches!(self.types.data(s), TyData::Str));
                        if is_slice {
                            if mutable {
                                // 基的可变性要在 infer 之后再取（`r: &mut [T]` 的节点类型此时才写入）。
                                let base_mut = match &inner.kind {
                                    HirExprKind::Slice { base, .. } => self.place_mutability(base),
                                    _ => PlaceMut::NotAPlace,
                                };
                                if !matches!(base_mut, PlaceMut::Yes) {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::ASSIGN_IMMUTABLE,
                                            base_span,
                                            "`&mut a[a..b]` 的基必须是可变地点（`let mut` 或 `&mut`）",
                                        )
                                        .with_help(
                                            "写 `let mut a: [i64; 3] = ...` 或 `let mut v: Vec<i64> = ...`；`&[T]`/`&Vec` 只读",
                                        ),
                                    );
                                    return None;
                                }
                                return Some(self.types.reference(true, slice_inner?));
                            }
                            return Some(t);
                        }
                        if is_str {
                            if mutable {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        expr.span,
                                        "只有数组、`Vec` 或切片能取 `&mut` 切片（`&str`/`String` 切片是只读的）",
                                    )
                                    .with_help(
                                        "写 `&mut a[a..b]`（`a` 为 `[T; N]`/`Vec<T>`/`&mut [T]`）；字符串用 `string_push_str` 等",
                                    ),
                                );
                                return None;
                            }
                            return Some(t);
                        }
                    }
                    // B5-R5（GAP-03）：`&v[i]`/`&mut v[i]` 等取引用操作数按地点上下文（非 Copy Vec 元素可借）。
                    let t = self.infer_place(inner)?;
                    // OQ-U-05：位域没有独立地址 → `&s.f` / `&mut s.f`（含自动解引用链/嵌套/索引）显式拒绝。
                    // 借用检查不会看到“位域可独立借用”的假象（这里直接报错，不产生引用）。
                    if let HirExprKind::Field { base, name } = &inner.kind {
                        if let Some(bt) = base.ty {
                            if let Some((_, _, pos)) = self.bitfield_field_of(bt, name) {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        expr.span,
                                        format!(
                                            "不能对位域 `{name}` 取地址/借用（位域没有独立地址；位宽 {} 位）",
                                            pos.width
                                        ),
                                    )
                                    .with_help(
                                        "先读出到局部变量（`let v = s.f`），要写回就 `s.f = v`；或改用普通字段/手工掩码",
                                    ),
                                );
                                return None;
                            }
                        }
                    }
                    // B2-R30（GAP-03）：`&mut` 的基必须是可写地点——`let mut` 局部/`&mut T`/`*mut T`
                    // 解引用及其字段/下标；不可变局部/参数（`let x = …`）、`&T`/`*const T` 解引用、
                    // 不可变聚合字段 → `E-ASSIGN-IMMUTABLE`（此前 `let x: i64 = 5; let p: &mut i64 =
                    // &mut x; *p = 9` 静默改写不可变绑定）。`&mut` 切片已在上面单独处理；
                    // 不可写地点为 `NotAPlace`（临时值等）时保持旧行为。
                    if mutable {
                        // 裸局部（`r`/`x`/`self`）取 `&mut r` 借的是**绑定本身**，可变性看 `let mut`
                        // （与赋值左值同口径：`let mut r: &String = &s; &mut r` 合法；占位；
                        // 经 `&T` 写仍是 `&mut (*r)` 的事）。`assign_target_mutability` 对
                        // Local 特判、其余走 `place_mutability`。
                        if let PlaceMut::No(reason) = self.assign_target_mutability(inner) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::ASSIGN_IMMUTABLE,
                                    expr.span,
                                    format!("不能对不可写地点取 `&mut`：{reason}"),
                                )
                                .with_help(
                                    "要修改就用 `let mut` 声明；或经 `&mut T`/`*mut T` 写（`static mut` 还须 `unsafe`）",
                                ),
                            );
                            return None;
                        }
                    }
                    // B2-R26：static 初值（含聚合内）里 `&T` 可被期望 `*const T` 吸收。
                    if !mutable && self.static_ptr_coercion {
                        if let Some(exp) = expected {
                            if let TyData::Ptr {
                                mutable: false,
                                inner: want,
                            } = *self.types.data(exp)
                            {
                                if want == t {
                                    return Some(exp);
                                }
                            }
                        }
                    }
                    // B2-R29：`&mut (*X)` → `*mut T`（仅 static 初值；目标须为 `static mut`，由
                    // resolve/lower 把关；普通 `let p: *mut T = &mut x` 不自动强转）。
                    if mutable && self.static_ptr_coercion {
                        if let Some(exp) = expected {
                            if let TyData::Ptr {
                                mutable: true,
                                inner: want,
                            } = *self.types.data(exp)
                            {
                                if want == t {
                                    return Some(exp);
                                }
                            }
                        }
                    }
                    Some(self.types.reference(mutable, t))
                }
            },

            HirExprKind::Binary { op, lhs, rhs } => {
                // 第 266 轮（待修 GL-11a 遗留）：期望类型传播给“纯字面量”二元表达式。
                // `let x: i64 = 2 + 3`、`const N: i64 = 2 + 3`、`let x: i64 = -1 + 2`、
                // `let f: f32 = 1.0 + 2.0`：两侧都没有变量/后缀可定类型，按期望类型落位；
                // 此前 `2`/`3` 先落 i32 → 误报 E-TYPE-MISMATCH。
                if let Some(exp) = expected {
                    let int_ok =
                        self.types.is_integer(exp) && is_int_lit_expr(lhs) && is_int_lit_expr(rhs);
                    let float_ok = self.types.is_float(exp)
                        && is_float_lit_expr(lhs)
                        && is_float_lit_expr(rhs);
                    if int_ok || float_ok {
                        let l = self.infer(lhs, Some(exp));
                        let r = self.infer(rhs, Some(exp));
                        return match (l, r) {
                            (Some(l), Some(r)) => self.binary(*op, l, r, expr.span),
                            _ => None,
                        };
                    }
                }
                // 字面量是"落位型"：谁不是字面量，就以谁的类型为准。
                // 之前只把左边推给右边，于是 `2 + n`（n: usize）会把 `2` 定成 i32
                // 再报类型不匹配——而 `n + 2` 是对的。同一个表达式换个顺序结果不同，
                // 这是推断的 bug，不是"用户该写对顺序"。
                let lhs_lit = matches!(lhs.kind, HirExprKind::Int { .. });
                let rhs_lit = matches!(rhs.kind, HirExprKind::Int { .. });
                if lhs_lit && !rhs_lit {
                    let r = self.infer(rhs, None);
                    // 只有右边是"字面量能落的类型"（数值）时才交换顺序。
                    // 否则退回原顺序：`infer(Int, expected = 非整数)` 会静默返回 None，
                    // 于是整个表达式没有类型、只报一句"缺类型"，真正的不匹配被吃掉。
                    if r.is_some_and(|t| self.types.is_numeric(t)) {
                        let l = self.infer(lhs, r);
                        return match (l, r) {
                            (Some(l), Some(r)) => self.binary(*op, l, r, expr.span),
                            _ => None,
                        };
                    }
                    let l = self.infer(lhs, None);
                    return match (l, r) {
                        (Some(l), Some(r)) => self.binary(*op, l, r, expr.span),
                        _ => None,
                    };
                }
                let l = self.infer(lhs, None);
                // 指针算术：`p + n` / `p - n`，右边必须是整数，结果还是指针。
                //
                // **引用不算指针**（GAP-01）：`&T ± int` 曾按指针算术放行，实测
                // `let q = p + 1; *q` 会读到栈邻居（静默 UB）。引用是受限指针，
                // 要做地址运算必须显式 `as` 成 `*const/*mut`（unsafe）或 `usize`。
                if let Some(lt) = l {
                    if matches!(
                        *op,
                        l_frontend::ast::BinOp::Add | l_frontend::ast::BinOp::Sub
                    ) {
                        match self.types.data(lt) {
                            TyData::Ptr { .. } => {
                                let r = self.infer(rhs, None);
                                return match r {
                                    Some(rt) if self.types.is_integer(rt) => Some(lt),
                                    Some(_) => {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::TYPE_MISMATCH,
                                                rhs.span,
                                                "指针只能加减整数",
                                            )
                                            .with_help("`p + n` 的 n 必须是整数（按元素大小偏移）"),
                                        );
                                        None
                                    }
                                    None => None,
                                };
                            }
                            TyData::Ref { .. } => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::REF_ARITH,
                                        lhs.span,
                                        "引用不支持算术运算",
                                    )
                                    .with_help(
                                        "引用是受限指针；需要地址运算时先 `as` 成 `*const/*mut`（在 `unsafe` 里）或 `as usize`",
                                    ),
                                );
                                return None;
                            }
                            _ => {}
                        }
                    }
                }
                let r = self.infer(rhs, l);
                match (l, r) {
                    (Some(l), Some(r)) => self.binary(*op, l, r, expr.span),
                    _ => None,
                }
            }

            HirExprKind::Cast { expr: inner, ty } => {
                let target = *ty;
                let from = self.infer(inner, None)?;
                // 第 202 轮：`&[T; N] as &[T]` / `&mut [T; N] as &mut [T]` 显式切片强转，
                // 与函数实参同一 `SliceFromArray` 路径（`{ptr,len}` 胖指针）；否则会落到
                // 通用 Ref→Ref bitcast，生成非法 IR（clang: invalid cast from ptr to { ptr, i64 }）。
                if self.coerce_ref_to_slice(inner, target) {
                    return Some(target);
                }
                // 第 207 轮：`&String`/`&mut String as &str` 显式 unsizing 强转（读 ptr/len 构造 `{ptr,len}`；
                // 不分配）。第 232 轮起目标也支持 `&mut str`（仅 `&mut String as &mut str`；`&String as &mut str` 仍拒绝）。
                if self.coerce_ref_string_to_str(inner, target) {
                    return Some(target);
                }
                // D67 S3c：`&closure as &dyn Fn(A) -> R`（签名必须匹配、env 对齐不能超过指针宽）
                if let l_types::TyData::Ref {
                    inner: to_inner,
                    mutable: to_mut,
                } = self.types.data(target).clone()
                {
                    if let l_types::TyData::DynFnObject {
                        params: dyn_params,
                        ret: dyn_ret,
                    } = self.types.data(to_inner).clone()
                    {
                        let src = self.types.data(from).clone();
                        let (src_inner, src_mut) = match src {
                            l_types::TyData::Ref { inner, mutable } => (Some(inner), mutable),
                            _ => (None, false),
                        };
                        match src_inner.map(|t| (t, self.types.data(t).clone())) {
                            Some((_, l_types::TyData::Closure { params, ret, env }))
                                if !to_mut && !src_mut =>
                            {
                                if params != dyn_params || ret != dyn_ret {
                                    self.diags.push(Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        expr.span,
                                        format!(
                                            "闭包签名 `{}` 和 `{}` 不一致",
                                            self.type_name(from),
                                            self.type_name(target)
                                        ),
                                    ));
                                    return None;
                                }
                                // B3-R7/R8（GAP-03 FnMut）：env 含 `&mut` 捕获（FnMut 状态）的闭包不能转
                                // `&dyn Fn`——共享引用下经 thunk 调用的可变捕获会与自身/重入别名（应直接调用或传 &mut）。
                                let env_has_mut_ref = match self.types.data(env) {
                                    TyData::Tuple(items) => items.iter().any(|t| {
                                        matches!(
                                            self.types.data(*t),
                                            TyData::Ref { mutable: true, .. }
                                        )
                                    }),
                                    _ => false,
                                };
                                if env_has_mut_ref {
                                    self.diags.push(Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        expr.span,
                                        "含可变捕获（`&mut`）的闭包不能转成 `&dyn Fn`：共享引用下调用会写外层局部（FnMut 状态）；请直接调用闭包，或把 `&mut` 引用/状态放进结构体传参",
                                    ));
                                    return None;
                                }
                                let ptr = self.types.target().pointer_bytes();
                                if self.types.layout_of(env).align > ptr {
                                    self.diags.push(Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        expr.span,
                                        "捕获项对齐超过指针宽度，`&closure as &dyn Fn` 暂不支持（先包一层结构体对齐 ≤ 8）",
                                    ));
                                    return None;
                                }
                                return Some(target);
                            }
                            Some((_, l_types::TyData::Fn { .. })) => {
                                self.diags.push(Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    "`&fn_ptr as &dyn Fn(...)` 还没实现（函数指针没有 env；先用 `Message` 枚举 + 函数指针）",
                                ));
                                return None;
                            }
                            _ => {
                                self.diags.push(Diagnostic::error(
                                    codes::CAST_INVALID,
                                    expr.span,
                                    format!(
                                        "`{}` 不能 `as` 成 `{}`（`&dyn Fn` 只能从捕获闭包转）",
                                        self.type_name(from),
                                        self.type_name(target)
                                    ),
                                ));
                                return None;
                            }
                        }
                    }
                }
                // 规划 06 章 §3.6.1（D29）：`as` 只允许白名单里的格，
                // 否则报 `E-CAST-INVALID`。以前这里直接 `Some(target)`，
                // 于是 `Point as i64` 语义层通过、codegen 才被 llvm-as 拒绝（P0-20）。
                if !self.cast_allowed(from, target) {
                    self.diags.push(
                        Diagnostic::error(
                            codes::CAST_INVALID,
                            expr.span,
                            format!(
                                "`{}` 不能 `as` 成 `{}`",
                                self.type_name(from),
                                self.type_name(target)
                            ),
                        )
                        .with_help(
                            "`as` 只允许：整数↔整数、整数↔浮点、浮点↔浮点、整数→char、指针↔整数、指针↔指针、bool/char→整数",
                        ),
                    );
                    return None;
                }
                Some(target)
            }

            HirExprKind::MethodCall {
                recv,
                method,
                args,
                target,
            } => {
                // GL-04c M1（B14-R19；SL-3）：SpinGuard 存活期间禁止方法调用（同 Call 禁令）
                if self.guard_depth > 0 {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            expr.span,
                            "SpinGuard 存活期间禁止调用（SL-3：guard 内禁调用/分配/嵌套锁/CS）",
                        )
                        .with_help(
                            "guard 作用域内只做 `*g` 读/写与局部运算；调用/分配/加锁放到 guard 作用域之外",
                        ),
                    );
                    return None;
                }
                // D65 S2b：静态分派——按接收者的**具体类型**找 trait impl 方法。
                // B5-R5（GAP-03）：接收者按地点上下文（`v[i].method()` 允许非 Copy 元素；`&mut self` 需基可写）。
                let recv_ty = self.infer_place(recv);
                let Some(recv_ty) = recv_ty else {
                    for a in args.iter_mut() {
                        let _ = self.infer(a, None);
                    }
                    return None;
                };
                // D67：`&dyn Trait` / `&mut dyn Trait` 的方法调用 → 查 trait 方法表，
                // 记下发散目标（vtable 槽位按声明顺序），MIR 走间接调用。
                if let l_types::TyData::Ref { inner, .. } = self.types.data(recv_ty).clone() {
                    if let l_types::TyData::TraitObject { trait_id } =
                        self.types.data(inner).clone()
                    {
                        let trait_def = self.traits.get(trait_id as usize).cloned();
                        let Some(t) = trait_def else {
                            for a in args.iter_mut() {
                                let _ = self.infer(a, None);
                            }
                            return None;
                        };
                        let hit = t
                            .methods
                            .iter()
                            .enumerate()
                            .find(|(_, m)| m.name == *method)
                            .map(|(i, m)| (i, m.clone()));
                        let Some((slot, tm)) = hit else {
                            for a in args.iter_mut() {
                                let _ = self.infer(a, None);
                            }
                            self.diags.push(
                                Diagnostic::error(
                                    codes::METHOD_NOT_FOUND,
                                    expr.span,
                                    format!("trait `{}` 没有方法 `{method}`", t.name),
                                )
                                .with_help("`dyn` 调用只能调用该 trait 声明过的方法"),
                            );
                            return None;
                        };
                        if tm.is_unsafe && self.unsafe_depth == 0 {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSAFE_REQUIRED,
                                    expr.span,
                                    format!(
                                        "安全上下文不能调用 trait 的 `unsafe fn {method}`；请包进 `unsafe {{ ... }}`"
                                    ),
                                )
                                .with_help("把该 dyn 方法调用放入 `unsafe { ... }`"),
                            );
                        }
                        if tm.receiver == Some(HirReceiver::RefMut) {
                            if let l_types::TyData::Ref { mutable: false, .. } =
                                self.types.data(recv_ty).clone()
                            {
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    expr.span,
                                    format!(
                                        "不能通过 `&dyn {}` 调用 `&mut self` 方法 `{method}`",
                                        t.name
                                    ),
                                )
                                .with_help("需要 `&mut dyn Trait` 接收者（`&mut x as &mut dyn Trait`）"));
                            }
                        }
                        if tm.params.len() != args.len() {
                            self.diags.push(Diagnostic::error(
                                codes::WRONG_ARITY,
                                expr.span,
                                format!(
                                    "`{method}` 需要 {} 个参数，却给了 {} 个",
                                    tm.params.len(),
                                    args.len()
                                ),
                            ));
                        }
                        for (arg, want) in args.iter_mut().zip(tm.params.iter()) {
                            let _ = self.infer(arg, Some(*want));
                            // 第 210 轮：`&[T;N]`→`&[T]`、`&String`→`&str` 实参隐式强转。
                            self.coerce_ref_to_slice(arg, *want);
                            self.coerce_ref_string_to_str(arg, *want);
                            self.coerce_mut_ref_to_shared(arg, *want);
                            if let Some(actual) = arg.ty {
                                self.expect(actual, *want, arg.span, "实参");
                            }
                        }
                        let ret = tm.ret;
                        *target = Some(MethodTarget::Dyn {
                            trait_id,
                            slot: slot as u32,
                            ret,
                        });
                        return Some(ret);
                    }
                }
                // D65 S3：先按接收者类型精确找；找不到再剥一层引用
                // （`self` / `r` 是 `&T` 时，方法按 `T` 的 impl 解析）
                //
                // B3-R21（GAP-03/GL-11c）：**`Box` 自动解引用方法调用**——`b.m()`（`b: Box<T>`/`Box<Box<T>>`）、
                // `(&b).m()`、`(&mut b).m()` 按最内层 `T` 找方法（`Box` 链任意层）；`Ref` 仍**只剥一层**
                // （嵌套 `&mut &mut T` 仍 `E-METHOD-NOT-FOUND`，R13 边界不变）。lowering 对应做
                // `Ref`/`Box` 解引用链（见 `lower.rs` 方法调用 Static 分支）。
                let mut dispatch_ty = recv_ty;
                let mut found = self.find_method(recv_ty, method);
                if found.is_none() {
                    // B5-R2（GAP-03）：**任意层 `Ref`/`Box` 链**自动解引用（旧：一层 `Ref` + `Box` 链；
                    // 嵌套 `&mut &mut T`/`&&T`/`&mut Box<T>` 曾 `E-METHOD-NOT-FOUND`）。逐层剥并查更内层
                    // impl；找不到时 `dispatch_ty` 保持原接收者类型（诊断显示用户写的类型）。
                    let mut probe = recv_ty;
                    loop {
                        probe = match self.types.data(probe).clone() {
                            l_types::TyData::Ref { inner, .. } => inner,
                            l_types::TyData::Box(inner) => inner,
                            _ => break,
                        };
                        if let Some(m) = self.find_method(probe, method) {
                            found = Some(m);
                            dispatch_ty = probe;
                            break;
                        }
                    }
                }
                if method == "drop"
                    && self
                        .impls
                        .iter()
                        .any(|imp| imp.trait_name == "Drop" && imp.self_ty == dispatch_ty)
                {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSUPPORTED,
                            expr.span,
                            "不能直接调用 `Drop::drop`：用户析构只由 `drop(v)` 或作用域末自动执行（D68-R8）",
                        )
                        .with_help("删除直接调用；让值在作用域末自动析构，或用 `drop(v)` 显式消费"),
                    );
                    return None;
                }
                let Some(m) = found else {
                    for a in args.iter_mut() {
                        let _ = self.infer(a, None);
                    }
                    let mut available: Vec<String> = Vec::new();
                    for imp in &self.inherent_impls {
                        if imp.self_ty == dispatch_ty {
                            available.extend(imp.methods.iter().map(|m| m.name.clone()));
                        }
                    }
                    for imp in &self.impls {
                        if imp.self_ty == dispatch_ty {
                            available.extend(imp.methods.iter().map(|m| m.name.clone()));
                        }
                    }
                    let help = if available.is_empty() {
                        "这个类型没有对应的 trait impl；先写 `impl Trait for 类型 { fn ... }`"
                            .to_string()
                    } else {
                        format!("这个类型可用的方法：{}", available.join("、"))
                    };
                    self.diags.push(
                        Diagnostic::error(
                            codes::METHOD_NOT_FOUND,
                            expr.span,
                            format!(
                                "类型 `{}` 没有方法 `{method}`（只有 trait impl 的方法能这样调用）",
                                self.type_name(dispatch_ty)
                            ),
                        )
                        .with_help(help),
                    );
                    return None;
                };
                if self.unsafe_depth == 0
                    && self
                        .fn_unsafe
                        .get(m.fn_id.0 as usize)
                        .copied()
                        .unwrap_or(false)
                {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSAFE_REQUIRED,
                            expr.span,
                            format!(
                                "安全上下文不能调用 `unsafe fn {method}`；请包进 `unsafe {{ ... }}`"
                            ),
                        )
                        .with_help("把该方法调用放入 `unsafe { ... }`"),
                    );
                }
                // 方法必须有接收者（v1 的 trait 方法都带 receiver）
                let Some(receiver) = m.receiver else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::METHOD_NOT_FOUND,
                            expr.span,
                            format!("方法 `{method}` 没有接收者，不能这样调用"),
                        )
                        .with_help("v1 只支持 `self` / `&self` / `&mut self` 方法"),
                    );
                    return None;
                };
                // `&mut self`：接收者要么本来就是 `&mut T`，要么必须是可变地点
                // （和普通 `&mut x` 一样的要求；D65 S3 自动解引用后要区分这两种）
                //
                // B5-R2（GAP-03）：沿 `Ref`/`Box` 接收者链检查**任意层**共享 `&T`——旧只看最外层，
                // 嵌套 `&mut &T`/`&mut &mut &T` 会漏判“经共享引用调 `&mut self`”。链上全为可变引用（或
                // Box）时再按地点可写性判定（`&mut &mut C` 非 `let mut` 局部：经 `&mut` 写允许 → Yes）。
                // B9-R5：接收者表达式位于**共享引用**之后（`let s: &W = &w; s.r.bump(1)`——`s.r` 类型已是
                // `&mut Pair`，旧 `recv_ty == m.recv_ty` 直接跳过检查 → 允 = FN；Rust E0596）→ 一律拒；即使
                // recv 类型已是 `&mut T`。`w.r.bump`（w owned）/`m.r.bump`（m:&mut W）/`v[0].r.bump`（mut v）/
                // 数组 `a[0].r.bump` 不在共享引用之后 → 仍允。
                if receiver == HirReceiver::RefMut {
                    let mut shared_ref = self.behind_shared_ref(recv);
                    if !shared_ref && recv_ty != m.recv_ty {
                        let mut chain_ty = recv_ty;
                        loop {
                            match self.types.data(chain_ty).clone() {
                                l_types::TyData::Ref { mutable: false, .. } => {
                                    shared_ref = true;
                                    break;
                                }
                                l_types::TyData::Ref { inner, .. } => chain_ty = inner,
                                l_types::TyData::Box(inner) => chain_ty = inner,
                                _ => break,
                            }
                        }
                    }
                    if shared_ref {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                recv.span,
                                format!("不能通过 `&T` 调用 `&mut self` 方法 `{method}`"),
                            )
                            .with_help("需要 `&mut T` 接收者（可变地点或 `&mut` 引用）"),
                        );
                    } else if self.vec_index_immutable(recv)
                        || (recv_ty != m.recv_ty
                            && !matches!(self.place_mutability(recv), PlaceMut::Yes))
                    {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                recv.span,
                                format!("`&mut self` 方法 `{method}` 要求接收者可写（`let mut`）"),
                            )
                            .with_help("把接收者变量声明成 `let mut`，或改用 `&self` 方法"),
                        );
                    }
                }
                if args.len() != m.params.len() {
                    self.diags.push(Diagnostic::error(
                        codes::WRONG_ARITY,
                        expr.span,
                        format!(
                            "方法 `{method}` 需要 {} 个参数，却传了 {} 个",
                            m.params.len(),
                            args.len()
                        ),
                    ));
                }
                for (arg, expected) in args.iter_mut().zip(m.params.iter().copied()) {
                    if self.infer(arg, Some(expected)).is_some() {
                        // 第 210 轮：`&[T;N]`→`&[T]`、`&String`→`&str` 实参隐式强转。
                        self.coerce_ref_to_slice(arg, expected);
                        self.coerce_ref_string_to_str(arg, expected);
                        self.coerce_mut_ref_to_shared(arg, expected);
                        if let Some(actual) = arg.ty {
                            self.expect(actual, expected, arg.span, "方法实参");
                        }
                    }
                }
                for extra in args.iter_mut().skip(m.params.len()) {
                    let _ = self.infer(extra, None);
                }
                *target = Some(MethodTarget::Static {
                    fn_id: m.fn_id,
                    receiver,
                    recv_ty: m.recv_ty,
                });
                Some(m.ret)
            }

            HirExprKind::Field { base, name } => {
                // B5-R5（GAP-03）：字段基按地点上下文（`v[i].field`/`&v[i].t` 允许非 Copy 元素；值位置搬 owned 由
                // move_check 报 `E-MOVE-OUT-OF-REF`）。
                let base_ty = self.infer_place(base)?;
                // L8 C3b3：切片的 `len` 是**内建字段读**（不引入 trait）。
                // 切片与 `str` 都是内建胖指针：`.len` 读第 2 字段
                let is_slice = match self.types.data(base_ty) {
                    l_types::TyData::Slice(_)
                    | l_types::TyData::Str
                    | l_types::TyData::UserSlice(_) => true,
                    l_types::TyData::Ref { inner, .. } => matches!(
                        self.types.data(*inner),
                        l_types::TyData::Slice(_)
                            | l_types::TyData::Str
                            | l_types::TyData::UserSlice(_)
                    ),
                    _ => false,
                };
                if is_slice {
                    if name == "len" {
                        return Some(self.types.usize());
                    }
                    self.diags.push(Diagnostic::error(
                        codes::UNSUPPORTED,
                        expr.span,
                        format!("切片没有字段 `{name}`；只有内建的 `len`"),
                    ));
                    return Some(self.types.never());
                }
                match self.types.data(base_ty).clone() {
                    // B2-R5：元组字段 `t.0`/`t.1`…（数字下标）
                    TyData::Tuple(items) => {
                        tuple_field_access(&mut self.diags, &items, name, expr.span)
                    }
                    TyData::Struct(_) => match self.types.field_by_name(base_ty, name) {
                        Some((_, _, ty)) => Some(ty),
                        None => {
                            let list = match self.types.data(base_ty) {
                                TyData::Struct(id) => self
                                    .types
                                    .struct_def(*id)
                                    .map(|def| {
                                        def.fields
                                            .iter()
                                            .map(|f| f.name.clone())
                                            .collect::<Vec<_>>()
                                            .join("、")
                                    })
                                    .unwrap_or_default(),
                                _ => String::new(),
                            };
                            self.diags.push(
                                Diagnostic::error(
                                    codes::FIELD_UNKNOWN,
                                    expr.span,
                                    format!("这个结构体没有字段 `{name}`"),
                                )
                                .with_help(format!("可用字段：{list}")),
                            );
                            None
                        }
                    },

                    // D65 S3 / GL-11c R26 / B2-R14：引用与 `Box` 自动解引用链（任意层 Ref/Box）——
                    // `p.x`（p: `&T`/`&mut T`）= `(*p).x`；`b.x`（b: `Box<T>`/`Box<Box<T>>`…）逐层 `*`；
                    // 终点为元组（`Box<(T, U)>`/`Box<Box<(T, U)>>`）时走元组数字字段。
                    TyData::Ref { .. } | TyData::Box(_) => {
                        let mut t = base_ty;
                        loop {
                            match *self.types.data(t) {
                                l_types::TyData::Ref { inner, .. } => t = inner,
                                l_types::TyData::Box(inner) => t = inner,
                                _ => break,
                            }
                        }
                        if let l_types::TyData::Tuple(items) = self.types.data(t).clone() {
                            tuple_field_access(&mut self.diags, &items, name, expr.span)
                        } else {
                            match self.types.field_by_name(t, name) {
                                Some((_, _, ty)) => Some(ty),
                                None => {
                                    let is_ref = matches!(
                                        self.types.data(base_ty),
                                        l_types::TyData::Ref { .. }
                                    );
                                    let msg = if is_ref {
                                        format!("引用指向的类型没有字段 `{name}`")
                                    } else {
                                        format!("`Box` 指向的类型没有字段 `{name}`")
                                    };
                                    let help = if is_ref {
                                        "只有结构体值/结构体引用支持字段访问"
                                    } else {
                                        "只有结构体值/`Box<结构体>`（可多级 `Box`）支持字段访问"
                                    };
                                    self.diags.push(
                                        Diagnostic::error(codes::FIELD_UNKNOWN, expr.span, msg)
                                            .with_help(help),
                                    );
                                    None
                                }
                            }
                        }
                    }
                    // GAP-07 R27：`UserPtr<T>` 是用户地址句柄，不能直接取字段
                    TyData::UserPtr(_) => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                expr.span,
                                "`UserPtr<T>` 没有字段；用户地址不能直接取字段",
                            )
                            .with_help(
                                "先 `user_ptr_addr(p)` 取地址，或经 copy_in/validate（GAP-07 后续轮）",
                            ),
                        );
                        None
                    }
                    // 裸指针不做隐式解引用（要先 `(*p)`，且在 unsafe 上下文里）
                    TyData::Ptr { .. } => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                expr.span,
                                "不能直接透过裸指针访问字段",
                            )
                            .with_help("先解引用：`(*p).字段`（并且要在 unsafe 上下文）"),
                        );
                        None
                    }

                    _ => {
                        self.diags.push(
                            Diagnostic::error(codes::TYPE_MISMATCH, expr.span, "这个类型没有字段")
                                .with_help("只有 struct 值可以 `x.field`"),
                        );
                        None
                    }
                }
            }

            // 全局地址：类型在 resolve 阶段就算好了
            HirExprKind::GlobalAddr { ty, .. } => Some(*ty),
            // L8：内部强转节点（checker 自己插入，用户写不出）。`array` 必须是 `&[T; N]`。
            HirExprKind::SliceFromArray {
                array, ty, len_ty, ..
            } => {
                let arr_ty = self.infer(array, None)?;
                match self.types.data(arr_ty) {
                    l_types::TyData::Ref { inner, .. } => match self.types.data(*inner) {
                        l_types::TyData::Array { elem, .. } => {
                            let slice = self.types.slice(*elem);
                            *ty = self.types.reference(false, slice);
                            *len_ty = self.types.usize();
                            Some(*ty)
                        }
                        _ => None,
                    },
                    _ => None,
                }
            }
            // B5-R13：内部强转节点（checker 自己插入）。`vec` 应为 `&Vec<T>`/`&mut Vec<T>`；目标 `ty` 已由
            // `coerce_ref_to_slice` 填好（`&[T]`/`&mut [T]`）。
            HirExprKind::SliceFromVec { vec, ty, len_ty } => {
                let vty = self.infer(vec, None)?;
                let ok = match self.types.data(vty) {
                    l_types::TyData::Ref { inner, .. } => {
                        matches!(self.types.data(*inner), l_types::TyData::Vec(_))
                    }
                    _ => false,
                };
                if !ok {
                    return None;
                }
                *len_ty = self.types.usize();
                Some(*ty)
            }
            // 第 207 轮：内部强转节点（checker 自己插入）。`string` 应为 `&String`/`&mut String`。
            HirExprKind::StrFromString { string, ty } => {
                let src = self.infer(string, None)?;
                let is_str_ref = matches!(
                    self.types.data(*ty),
                    l_types::TyData::Ref { inner, .. }
                        if matches!(self.types.data(*inner), l_types::TyData::Str)
                );
                let is_string_ref = matches!(
                    self.types.data(src),
                    l_types::TyData::Ref { inner, .. }
                        if matches!(self.types.data(*inner), l_types::TyData::String)
                );
                if is_str_ref && is_string_ref {
                    Some(*ty)
                } else {
                    None
                }
            }
            HirExprKind::Repeat { value, count, ty } => {
                // GL-11a：有期望数组类型 `[T; N]` 且长度吻合时，按元素类型 `T` 推断重复值
                // （如 `static A: [u8; 8] = [0; 8]` 的 `0` 落位成 `u8`，不再默认 `i32`）。
                let want = match expected {
                    Some(exp) => match self.types.data(exp) {
                        l_types::TyData::Array { elem, len } if *len == *count => Some(*elem),
                        _ => None,
                    },
                    None => None,
                };
                let elem = self.infer(value, want);
                match elem {
                    Some(et) => {
                        let arr = self.types.array(et, *count);
                        *ty = arr;
                        Some(arr)
                    }
                    None => None,
                }
            }
            HirExprKind::ArrayLit { elems, ty } => {
                // 空数组字面量 `[]` 没有元素可推断：只能从期望类型 `[T; 0]` 定型
                // （否则 MIR 里 Aggregate 的 ty 会是占位 0，导致 E-MIR-MISMATCH）。
                if elems.is_empty() {
                    if let Some(exp) = expected {
                        match self.types.data(exp) {
                            l_types::TyData::Array { len: 0, .. } => {
                                *ty = exp;
                                return Some(exp);
                            }
                            l_types::TyData::Array { .. } => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        expr.span,
                                        "空数组字面量 `[]` 的长度是 0，与期望的数组长度不符",
                                    )
                                    .with_help("要么用 `[v; N]` 给长度，要么把类型写成 `[T; 0]`"),
                                );
                                return Some(exp);
                            }
                            _ => {}
                        }
                    }
                }
                // 第 214 轮：有期望数组类型 `[T; N]` 且长度吻合时，按元素类型 `T` 推断每个元素，
                // 并做 `&String`/`&mut String`→`&str` 与 `&[T;N]`→`&[T]` 隐式强转
                // （如 `[&s, &t]` → `[&str; 2]`；元素类型由期望给定，不再只看第一个元素）。
                if let Some(exp) = expected {
                    if let l_types::TyData::Array {
                        elem: want_elem,
                        len,
                    } = self.types.data(exp).clone()
                    {
                        if len == elems.len() as u64 {
                            for e in elems.iter_mut() {
                                if self.infer(e, Some(want_elem)).is_some() {
                                    self.coerce_ref_to_slice(e, want_elem);
                                    self.coerce_ref_string_to_str(e, want_elem);
                                    self.coerce_mut_ref_to_shared(e, want_elem);
                                    if let Some(actual) = e.ty {
                                        self.expect(actual, want_elem, e.span, "数组元素");
                                    }
                                }
                            }
                            *ty = exp;
                            return Some(exp);
                        }
                    }
                }
                // 每个元素按"第一个元素的类型"落位；定出数组类型
                let elem_ty = if let Some(first) = elems.first_mut() {
                    self.infer(first, None)
                } else {
                    None
                };
                for e in elems.iter_mut().skip(1) {
                    if let Some(t) = elem_ty {
                        let _ = self.infer(e, Some(t));
                    }
                }
                match elem_ty {
                    Some(et) => {
                        let arr = self.types.array(et, elems.len() as u64);
                        *ty = arr;
                        Some(arr)
                    }
                    None => None,
                }
            }

            HirExprKind::Index { base, index } => {
                // B5-R5（GAP-03）：基按地点上下文推断——`v[i][j]`（`Vec<Vec<T>>`）等嵌套下标/借用不搬出内层容器；
                // 值位置的非 Copy 元素仍由下方 `place_ctx` 判定拒绝（`let x = v[i]` E-UNSUPPORTED）。
                let base_ty = self.infer_place(base)?;
                // B2-R14：`Box<[T;N]>` / `Box<Vec<T>>` 下标——先剥 `Box` 链；引用链按下方既有规则。
                let mut idx_base = base_ty;
                while let l_types::TyData::Box(inner) = self.types.data(idx_base) {
                    idx_base = *inner;
                }
                // L8：切片下标期望 `usize`，这样字面量 `xs[0]` 会落成 usize 而不是 i32。
                let base_slice_for_idx = match self.types.data(idx_base) {
                    // 第 223 轮：`Vec<T>` 下标 `v[i]` 与切片同规则，下标期望 `usize`。
                    // 第 224 轮：`&Vec<T>` / `&mut Vec<T>` 下标同样期望 `usize`。
                    TyData::Slice(_) | TyData::Vec(_) => true,
                    TyData::Ref { inner, .. } => {
                        matches!(self.types.data(*inner), TyData::Slice(_) | TyData::Vec(_))
                    }
                    _ => false,
                };
                let idx_ty = if base_slice_for_idx {
                    let usize_ty = self.types.usize();
                    self.infer(index, Some(usize_ty))
                } else {
                    self.infer(index, None)
                };
                let base_is_slice = match self.types.data(idx_base) {
                    TyData::Slice(_) | TyData::Vec(_) => true,
                    TyData::Ref { inner, .. } => {
                        matches!(self.types.data(*inner), TyData::Slice(_) | TyData::Vec(_))
                    }
                    _ => false,
                };
                if let Some(t) = idx_ty {
                    if !self.types.is_integer(t) {
                        self.diags.push(
                            Diagnostic::error(codes::TYPE_MISMATCH, index.span, "下标必须是整数")
                                .with_help("用 `usize` 或整数类型"),
                        );
                    } else if base_is_slice && t != self.types.usize() {
                        // L8 v1：切片下标必须正好是 usize（长度字段就是 usize，
                        // 先不做整数提升，避免悄悄截断/比较错宽）。
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                index.span,
                                "切片/Vec 下标必须是 `usize`（v1 先不做整数提升）",
                            )
                            .with_help("写 `xs[i]` / `v[i]` 时把 i 定义成 usize，或先 `as usize`"),
                        );
                    }
                }
                // P0-14：**常量下标越界在编译期就报**（不留给运行期 UB）。
                if let (TyData::Array { len, .. }, HirExprKind::Int { value, .. }) =
                    (self.types.data(idx_base).clone(), &index.kind)
                {
                    if *value >= len {
                        self.diags.push(
                            Diagnostic::error(
                                codes::INDEX_OUT_OF_BOUNDS,
                                index.span,
                                format!("下标 {value} 越界：数组长度是 {len}"),
                            )
                            .with_help("下标必须小于数组长度；运行期越界会 panic"),
                        );
                    }
                }
                // 2027-01-02 GL-11a：引用到固定数组的常量下标同样在编译期查越界。
                if let HirExprKind::Int { value, .. } = &index.kind {
                    let mut t = idx_base;
                    let mut through_ref = false;
                    while let TyData::Ref { inner, .. } = self.types.data(t) {
                        through_ref = true;
                        t = *inner;
                    }
                    if through_ref {
                        if let TyData::Array { len, .. } = self.types.data(t) {
                            if *value >= *len {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::INDEX_OUT_OF_BOUNDS,
                                        index.span,
                                        format!("下标 {value} 越界：数组长度是 {len}"),
                                    )
                                    .with_help("下标必须小于数组长度；运行期越界会 panic"),
                                );
                            }
                        }
                    }
                }
                match self.types.data(idx_base).clone() {
                    TyData::Array { elem, .. } => Some(elem),
                    // L8：切片索引返回元素类型（运行期查边界，见 MIR 降级）
                    TyData::Slice(elem) => Some(elem),
                    // 第 223 轮：`Vec<T>` 下标返回 T（运行期查 len，越界 trap）。
                    // 只允许 Copy 元素：`v[i]` 是复制；非 Copy 元素（String/Vec/带 String 的
                    // 结构体/枚举）搬出会与 Vec 自身析构双 free，v1 明确拒绝（用 vec_get/vec_set）。
                    TyData::Vec(elem) => {
                        if element_copyable(self.types, elem, 0) || self.place_ctx {
                            Some(elem)
                        } else {
                            // 2027-01-02 OQ-U-09：值位置 `v[i]` 的 owned 元素 move-out（墓碑）。
                            // 移出会修改 Vec 的存活位 → 需要可写地点；不可变绑定/临时值拒绝。
                            match self.place_mutability(base) {
                                PlaceMut::Yes => Some(elem),
                                PlaceMut::No(msg) => {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::ASSIGN_IMMUTABLE,
                                            expr.span,
                                            format!(
                                                "不能移出 `v[i]` 的 owned 元素：{msg}（移出会把该槽位标为墓碑）"
                                            ),
                                        )
                                        .with_help(
                                            "把 Vec 绑定声明成 `let mut v`（或经 `&mut Vec` 访问）后再 `let x = v[i]` 移出；也可用 `vec_pop(v)`/`vec_remove(v, i)`",
                                        ),
                                    );
                                    Some(elem)
                                }
                                PlaceMut::NotAPlace => {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            expr.span,
                                            "`v[i]` 的 owned 元素 move-out 需要可写地点（不能对临时 Vec 值下标移出）",
                                        )
                                        .with_help(
                                            "先把 Vec 绑定到 `let mut v` 再 `let x = v[i]`；或使用 `vec_pop`/`vec_remove`",
                                        ),
                                    );
                                    Some(elem)
                                }
                            }
                        }
                    }
                    TyData::Ref { inner, .. }
                        if matches!(self.types.data(inner), TyData::Slice(_)) =>
                    {
                        match self.types.data(inner) {
                            TyData::Slice(elem) => Some(*elem),
                            _ => None,
                        }
                    }
                    // 第 224/241 轮：`&Vec<T>` / `&mut Vec<T>` / `&&Vec<T>`… 引用链下标
                    // （终点是 Vec；与 `Vec<T>` 同规则：仅 Copy 元素）。
                    TyData::Ref { .. } => {
                        let mut t = idx_base;
                        while let TyData::Ref { inner, .. } = self.types.data(t) {
                            t = *inner;
                        }
                        match self.types.data(t).clone() {
                            // 2027-01-02 GL-11a：引用到固定数组（`&[T; N]`/`&&[T; N]`…）的
                            // 下标自动逐层解引用到数组（与 Rust 一致；数组不要求元素 Copy）。
                            TyData::Array { elem, .. } => Some(elem),
                            // 2027-01-02 GL-11a：多层引用到切片（`&&[T]`…）同样自动解引用。
                            TyData::Slice(elem) => Some(elem),
                            TyData::Vec(elem) => {
                                if element_copyable(self.types, elem, 0) || self.place_ctx {
                                    Some(elem)
                                } else {
                                    // 2027-01-02 OQ-U-09：经全 `&mut` 引用链到 Vec 的 owned 元素 move-out。
                                    let mut t = idx_base;
                                    let mut all_mut = true;
                                    while let TyData::Ref { inner, mutable } =
                                        self.types.data(t).clone()
                                    {
                                        if !mutable {
                                            all_mut = false;
                                        }
                                        t = inner;
                                    }
                                    if all_mut
                                        && matches!(self.place_mutability(base), PlaceMut::Yes)
                                    {
                                        Some(elem)
                                    } else {
                                        self.diags.push(
                                            Diagnostic::error(
                                                codes::UNSUPPORTED,
                                                expr.span,
                                                format!(
                                                    "`Vec<{}>` 的元素不是 Copy（也不是无所有权的纯数据枚举/结构体），经共享引用不能移出 owned 元素",
                                                    self.type_name(elem)
                                                ),
                                            )
                                            .with_help(
                                                "用 `&mut Vec` 绑定后 `let x = v[i]` 移出（墓碑）；或 `vec_pop`/`vec_remove`/`&v[i]` 借用",
                                            ),
                                        );
                                        None
                                    }
                                }
                            }
                            _ => {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::TYPE_MISMATCH,
                                        expr.span,
                                        "只有数组、切片和 `Vec` 能下标访问",
                                    )
                                    .with_help(
                                        "`a[i]` 里的 `a` 必须是 `[T; N]`、`&[T]`、`Vec<T>` 或引用链指向 `Vec<T>`/数组",
                                    ),
                                );
                                None
                            }
                        }
                    }
                    _ => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                expr.span,
                                "只有数组、切片和 `Vec` 能下标访问",
                            )
                            .with_help(
                                "`a[i]` 里的 `a` 必须是 `[T; N]`、`&[T]`、`Vec<T>` 或 `&Vec<T>`",
                            ),
                        );
                        None
                    }
                }
            }

            // 第 237 轮：`v[a..b]` —— `Vec<T>` 切片（`&[T]` 视图；`a/b` 须 usize；运行期 `a <= b <= len`，越界 trap；
            // 基须是 `Vec<T>` 地点（局部/字段））；B5-R6 起**非 Copy 元素**也可切（视图不搬元素；元素搬出由 move_check 拒）。
            HirExprKind::Slice { base, start, end } => {
                let base_ty = self.infer(base, None);
                let usize_ty = self.types.usize();
                let mut bounds = vec![(self.infer(start, Some(usize_ty)), start.span)];
                if let Some(end) = end {
                    bounds.push((self.infer(end, Some(usize_ty)), end.span));
                }
                for (t, sp) in bounds {
                    if let Some(t) = t {
                        if t != usize_ty {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    sp,
                                    "切片下标必须是 `usize`（v1 先不做整数提升）",
                                )
                                .with_help(
                                    "写 `v[a..b]`/`v[a..]`/`v[..b]` 时把下标定义成 usize，或先 `as usize`",
                                ),
                            );
                        }
                    }
                }
                // 第 241/243 轮：基可以是 `Vec<T>`、数组 `[T; N]`、切片 `&[T]`/`&mut [T]`
                // 或指向它们的引用链（`&Vec`/`&&Vec`/`&[T; N]`/`&&[T]`…）；仍须是可寻址地点；
                // B5-R6 起非 Copy 元素也可切（`&[S]`/`&mut [S]` 视图；不搬元素）。
                let base_info = base_ty.map(|t| {
                    let mut core = t;
                    while let TyData::Ref { inner, .. } = self.types.data(core) {
                        core = *inner;
                    }
                    (t, core, self.types.data(core).clone())
                });
                match base_info {
                    Some((
                        _,
                        _,
                        TyData::Vec(elem) | TyData::Array { elem, .. } | TyData::Slice(elem),
                    )) => {
                        // B5-R6（GAP-03）：切片视图（`&v[a..b]`/`v[a..b]`/`&mut v[a..b]`/`&a[..]`/`&[T]` 再切）
                        // **不搬元素**，是 `&[T]`/`&mut [T]` 视图 → 放开非 Copy 元素（旧「仅 Copy」限制）。
                        // 元素按值搬出仍由 move_check 拒绝（`let x = s[0]` → E-MOVE-OUT-OF-REF；读 Copy 字段/方法/
                        // 借用可用）；`for x in v`/`for x in arr`（值遍历）仍仅 Copy（ForEach 规则）；`for x in s`
                        // （`s: &[T]`）是借用遍历 → `&T`。
                        if matches!(self.place_mutability(base), PlaceMut::NotAPlace) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    base.span,
                                    "`v[a..b]` 的基必须是可寻址地点（局部变量或字段）",
                                )
                                .with_help("写 `let v: Vec<i64> = ...; v[a..b]`、`let a: [i64; 3] = ...; a[a..b]` 或先绑定到局部"),
                            );
                            return None;
                        }
                        let slice = self.types.slice(elem);
                        Some(self.types.reference(false, slice))
                    }
                    // 第 244 轮：`&str`/`&mut str`/`&&str` 切片 → `&str`（字节偏移；不查 UTF-8 字符边界）。
                    Some((_, _, TyData::Str)) => {
                        if matches!(self.place_mutability(base), PlaceMut::NotAPlace) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    base.span,
                                    "`s[a..b]` 的基必须是可寻址地点（局部变量或字段）",
                                )
                                .with_help(
                                    "先 `let s = \"hello\"; s[a..b]`，或把 `&str` 绑定到局部",
                                ),
                            );
                            return None;
                        }
                        let str_inner = self.types.str_ty();
                        Some(self.types.reference(false, str_inner))
                    }
                    // 第 250 轮：`String` 直接切片 `s[a..b]` → `&str`（`&String`/`&mut String`/引用链
                    // 亦可）。`String` 布局 `{ptr@0, len@8, cap@16}` 前两字段与 `&str` 胖指针一致，
                    // 复用 `@__man_str_slice_<u8>` 只读 ptr/len；UTF-8 边界/越界检查同 `&str` 切片；
                    // 读取借用 String 地点（活着时改/移/析构 String 会报借用冲突）。
                    Some((_, _, TyData::String)) => {
                        if matches!(self.place_mutability(base), PlaceMut::NotAPlace) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    base.span,
                                    "`s[a..b]` 的基必须是可寻址地点（局部变量或字段）",
                                )
                                .with_help(
                                    "先 `let s = string_from(\"hello\"); s[a..b]`，或把 `&String` 绑定到局部",
                                ),
                            );
                            return None;
                        }
                        let str_inner = self.types.str_ty();
                        Some(self.types.reference(false, str_inner))
                    }
                    Some((t, _, _)) => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                expr.span,
                                format!(
                                    "`v[a..b]` 切片只支持 `Vec<T>`/`[T; N]`/`&[T]`/`String` 基或 `&str`（含引用链），这里是 `{}`",
                                    self.type_name(t)
                                ),
                            )
                            .with_help(
                                "支持的基：`Vec<T>`/`&Vec<T>`、`[T; N]`/`&[T; N]`、`&[T]`/`&mut [T]`、`&str`/`&mut str`、`String`/`&String`/`&mut String`（及多层引用）； `&str`，结构体等请逐元素循环",
                            ),
                        );
                        None
                    }
                    None => None,
                }
            }

            HirExprKind::Asm {
                inputs, outputs, ..
            } => {
                if self.in_user_domain {
                    self.diags.push(
                        Diagnostic::error(
                            codes::DOMAIN_VIOLATION,
                            expr.span,
                            "user 域不能使用 `asm!`",
                        )
                        .with_help("内联汇编只能在内核/驱动域使用"),
                    );
                }
                // P0-15 / D40：`asm!` 是 unsafe 操作，必须写在 unsafe 上下文里。
                // 天然上下文：`unsafe {}` 块、`unsafe fn`、`#[naked]`、`#[interrupt]`。
                if self.unsafe_depth == 0 && !self.asm_allowed_without_unsafe {
                    self.diags.push(
                        Diagnostic::error(
                            codes::UNSAFE_REQUIRED,
                            expr.span,
                            "`asm!` 必须写在 `unsafe` 块里",
                        )
                        .with_help("包成 `unsafe { asm!(...) }`；`unsafe fn` / `#[naked]` / `#[interrupt]` 里的 asm 不用再包"),
                    );
                }
                // 操作数也要推导类型：否则它们的 `ty` 一直是 None，
                // 降级阶段 `lower_expr` 一进门 `expr.ty?` 就失败（见测试 I-18）。
                for (_, e) in inputs.iter_mut() {
                    let _ = self.infer(e, None);
                }
                for (_, p) in outputs.iter_mut() {
                    let _ = self.infer(p, None);
                }
                // D40：普通函数不得出现 RSP/RBP 约束；`#[naked]` 白名单放行。
                // 以前 `in("rsp")` 会被原样发成 LLVM 的 `{rsp}` 约束，语义层放行、
                // 汇编期才报错——又是"语义接受、codegen 拒绝"。
                if !self.asm_rsp_allowed {
                    for (reg, _) in inputs.iter().chain(outputs.iter()) {
                        let name = reg.trim_start_matches('%');
                        if is_stack_or_frame_pointer(name) {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    expr.span,
                                    format!("`asm!` 不能用栈/帧指针寄存器 `{reg}`"),
                                )
                                .with_help(
                                    "换一个通用寄存器；栈/帧指针由编译器管理（只有 `#[naked]` 函数例外）",
                                ),
                            );
                        }
                    }
                }
                Some(self.types.unit())
            }

            // L8c G3：prelude 无载荷变体值（`Option::None`），实例由期望类型决定
            HirExprKind::PreludeVariant {
                enum_name,
                variant,
                enum_ty,
                index,
            } => {
                let want = match expected {
                    Some(t) if self.prelude_instance_of(t, enum_name) => t,
                    _ => {
                        self.diags.push(
                            Diagnostic::error(
                                codes::INFER_AMBIGUOUS,
                                expr.span,
                                format!("无法推断 `{enum_name}::{variant}` 的实例：需要类型上下文"),
                            )
                            .with_help("给 let/返回类型写实参：`let x: Option<u8> = Option::None`"),
                        );
                        return None;
                    }
                };
                let Some(idx) = self.types.variant_index(want, variant) else {
                    self.diags.push(Diagnostic::error(
                        codes::VARIANT_UNKNOWN,
                        expr.span,
                        format!("`{enum_name}` 没有变体 `{variant}`"),
                    ));
                    return None;
                };
                let payload = self.variant_payload(want, idx as u32).unwrap_or_default();
                if !payload.is_empty() {
                    self.diags.push(
                        Diagnostic::error(
                            codes::WRONG_ARITY,
                            expr.span,
                            format!("`{enum_name}::{variant}` 带 payload，要写成 `{enum_name}::{variant}(值)`"),
                        )
                        .with_help("无载荷变体才直接写名字"),
                    );
                    return None;
                }
                *enum_ty = want;
                *index = idx as u32;
                Some(want)
            }
            HirExprKind::Variant { enum_ty, index } => {
                let enum_ty = *enum_ty;
                let index = *index;
                let payload = self.variant_payload(enum_ty, index).unwrap_or_default();
                if !payload.is_empty() {
                    self.diags.push(
                        Diagnostic::error(
                            codes::WRONG_ARITY,
                            expr.span,
                            "这个变体有字段，要写成 `枚举::变体(...)`",
                        )
                        .with_help("补上字段值，或用单元变体"),
                    );
                }
                Some(enum_ty)
            }

            // L9a：函数名当值 → 函数指针类型（签名来自 fn_sigs）
            HirExprKind::FnRef(id) => {
                let (params, ret) = self.fn_sigs.get(id.0 as usize).cloned()?;
                let is_unsafe = self.fn_unsafe.get(id.0 as usize).copied().unwrap_or(false);
                Some(if is_unsafe {
                    self.types.unsafe_fn_ty(params, ret)
                } else {
                    self.types.fn_ty(params, ret)
                })
            }
            // D67 S3：捕获闭包值 `{ code, env }`——env 是捕获项组成的 tuple。
            // GAP-03 新批 R5：Copy 捕获 = 创建时快照复制（旧语义）；**owned 捕获** = move 进 env
            // （源变量移走、不可再用），闭包体只见 `&T`（Fn 只读借用）；独占句柄（Cap/Shared/CS 等）仍拒绝。
            HirExprKind::Closure {
                fn_id,
                env,
                params,
                ret,
            } => {
                let mut env_tys = Vec::new();
                let mut cap_tys = Vec::new();
                for e in env.iter_mut() {
                    let t = self.infer(e, None)?;
                    if self.types.data(t).is_copy(self.types) {
                        env_tys.push(t);
                        cap_tys.push(t);
                    } else if capture_move_ok(self.types, t, 0) {
                        env_tys.push(t);
                        cap_tys.push(self.types.reference(false, t));
                    } else if matches!(self.types.data(t), TyData::Ref { mutable: true, .. }) {
                        // B3-R7/R8（GAP-03 FnMut）：`&mut T` 借入捕获（closure 内按 `*nl` 读写，写回外层局部）。
                        // 由 resolve 对「闭包体内被写 + 直接外层函数」的捕获生成（Copy 标量与非 Copy owned 值均可）；
                        // 闭包值非 Copy（env 含 `&mut`），`&closure as &dyn Fn` 在下方强转处拒绝（共享引用下可变捕获会别名）。
                        env_tys.push(t);
                        cap_tys.push(t);
                    } else {
                        self.diags.push(
                            Diagnostic::error(
                                codes::CAP_COPY,
                                e.span,
                                "闭包捕获项必须可复制，或可移动的 owned 值（`Cap<T>`/`Shared`/`CriticalSection` 等独占句柄不能捕获）",
                            )
                            .with_help("owned 值（String/Vec/Box/纯数据聚合）会被 move 进闭包 env、闭包体只读借用；独占句柄请改用 `&T` 传参或留在外部"),
                        );
                        env_tys.push(t);
                        cap_tys.push(t);
                    }
                }
                let env_ty = self.types.tuple(env_tys.clone());
                let closure_ty = self.types.closure(params.clone(), *ret, env_ty);
                let unit = self.types.unit();
                let env_ptr = self.types.ptr(false, unit);
                self.pending_closures
                    .push((fn_id.0, env_ty, cap_tys, env_ptr));
                Some(closure_ty)
            }
            // L8c G3：`expr?` —— 所在函数必须返回 `Result<_, E>`，且 T/E 与表达式一致
            HirExprKind::Try { expr: inner } => {
                let inner_ty = self.infer(inner, None)?;
                let ret = self.current_ret;
                if !self.prelude_instance_of(ret, "Result") {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            expr.span,
                            "`?` 只能用在返回 `Result<_, E>` 的函数里",
                        )
                        .with_help("把函数返回类型改成 `Result<T, E>`，或不要用 `?`"),
                    );
                    return None;
                }
                if !self.prelude_instance_of(inner_ty, "Result") {
                    self.diags.push(Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        expr.span,
                        format!(
                            "`?` 的操作数必须是 `Result<_, E>`，这里是 `{}`",
                            self.type_name(inner_ty)
                        ),
                    ));
                    return None;
                }
                let ok_idx = self.types.variant_index(inner_ty, "Ok")? as u32;
                let err_idx = self.types.variant_index(inner_ty, "Err")? as u32;
                let ret_ok_idx = self.types.variant_index(ret, "Ok")? as u32;
                let ret_err_idx = self.types.variant_index(ret, "Err")? as u32;
                let inner_ok = self.variant_payload(inner_ty, ok_idx).unwrap_or_default();
                let inner_err = self.variant_payload(inner_ty, err_idx).unwrap_or_default();
                let ret_ok = self.variant_payload(ret, ret_ok_idx).unwrap_or_default();
                let ret_err = self.variant_payload(ret, ret_err_idx).unwrap_or_default();
                if let (Some(a), Some(b)) = (inner_ok.first(), ret_ok.first()) {
                    self.expect(*a, *b, expr.span, "`?` 的成功值类型");
                }
                if let (Some(a), Some(b)) = (inner_err.first(), ret_err.first()) {
                    self.expect(*a, *b, expr.span, "`?` 的错误类型");
                }
                inner_ok.first().copied()
            }
            // B2-R5：元组字面量 `(a, b, ...)`——有期望元组类型时按位置传期望；否则各自推断；
            // 结果类型 = `tuple(elem_tys)`；与期望不符由 `expect` 报 E-TYPE-MISMATCH（含元数不符）。
            HirExprKind::Tuple { elems } => {
                let want_items: Option<Vec<TyId>> =
                    expected.and_then(|exp| match self.types.data(exp) {
                        TyData::Tuple(items) => Some(items.clone()),
                        _ => None,
                    });
                let mut tys = Vec::with_capacity(elems.len());
                let mut all_ok = true;
                for (i, e) in elems.iter_mut().enumerate() {
                    let want_i = want_items.as_ref().and_then(|v| v.get(i).copied());
                    let t = self.infer(e, want_i);
                    if let (Some(actual), Some(want)) = (t, want_i) {
                        self.expect(actual, want, e.span, "元组元素");
                    }
                    // B13-R6（R81；GAP-03 A66；FP 收窄；非新 IR/P0 族）：元组元素 Never（`!`，如 `(1i64, dive())`）
                    // → 期望元素类型（Rust 同：`let x: (i64, bool) = (1i64, dive())` 允）。R67 前该表达式类型被记为
                    // `(i64, !)`，外层 `expect(tup, exp)` 报「元组需要 (i64, bool)，却得到 (i64, !)」。
                    // 此处把元素类型/类型记为期望类型（`dive()` 不返回；MIR 的 Never→T 赋值由 A60 放行、emit 跳过 store）。
                    let t = match (t, want_i) {
                        (Some(actual), Some(want))
                            if matches!(self.types.data(actual), TyData::Never) =>
                        {
                            e.ty = Some(want);
                            Some(want)
                        }
                        (x, _) => x,
                    };
                    match t {
                        Some(t) => tys.push(t),
                        None => all_ok = false,
                    }
                }
                let tup = self.types.tuple(tys);
                if let Some(exp) = expected {
                    self.expect(tup, exp, expr.span, "元组");
                }
                if all_ok {
                    Some(tup)
                } else {
                    None
                }
            }
            HirExprKind::Match { scrutinee, arms } => {
                let scrutinee_raw = self.infer(scrutinee, None)?;
                // B5-R10/R11（GAP-03）：`match &e` / `match &mut e` / `match &&e` 等**任意层引用**（enum 或
                // `&i64`/`&bool`/`&char` 标量）自动逐层解引用读 tag/值（≤8 层）；`ref_match=true`。
                // R11：引用 scrutinee 的**载荷绑定**：Copy/纯数据载荷按值拷贝允许（`E::B(v) => v`）；
                // 2027-01-03 GL-11c R12：若所有引用层都是共享 `&`，owned 载荷绑定为 `&T`（不搬原 enum）；
                // 含 `&mut` 层的引用 scrutinee 仍 `E-UNSUPPORTED`。
                let (scrutinee_ty, ref_match, ref_shared) = {
                    let mut t = scrutinee_raw;
                    let mut peeled = 0u32;
                    let mut all_shared = true;
                    while let TyData::Ref { inner, mutable } = self.types.data(t).clone() {
                        if mutable {
                            all_shared = false;
                        }
                        t = inner;
                        peeled += 1;
                        if peeled >= 8 {
                            break;
                        }
                    }
                    let ok = peeled > 0
                        && (matches!(self.types.data(t), TyData::Enum(_))
                            || self.types.is_integer(t)
                            || matches!(self.types.data(t), TyData::Bool | TyData::Char));
                    if ok {
                        (t, true, all_shared)
                    } else {
                        (scrutinee_raw, false, false)
                    }
                };

                let enum_eid = match self.types.data(scrutinee_ty).clone() {
                    TyData::Enum(eid) => Some(eid),
                    _ => None,
                };
                // 第 256 轮：非枚举标量（整数/bool/char）走字面量模式。
                let scalar_match = enum_eid.is_none()
                    && (self.types.is_integer(scrutinee_ty)
                        || matches!(self.types.data(scrutinee_ty), TyData::Bool | TyData::Char));
                // B13-R8（R83；GAP-03 A67；FP 收窄；非新 IR/P0 族）：`match` 对象为 Never（`!`，如
                // `match dive() { _ => 1i64 }`）→ 允（Rust 同：`!` 可匹配任意模式；Man 保守只允 `_` 通配臂）。
                // 语义：被匹配值求值即发散（call 后永不返回）→ MIR 发 `Unreachable`、不降级臂。
                let never_match = matches!(self.types.data(scrutinee_ty), TyData::Never);
                if enum_eid.is_none() && !scalar_match && !never_match {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            scrutinee.span,
                            "`match` 的对象必须是枚举，或整数/`bool`/`char`（字面量模式）",
                        )
                        .with_help(
                            "枚举用 `Variant`/`_` 模式；整数/`bool`/`char` 用字面量模式（`1i64`/`true`/`'a'`）并带 `_ => ...` 兜底",
                        ),
                    );
                    return None;
                }

                let variants: Vec<(String, Vec<TyId>)> = enum_eid
                    .and_then(|eid| self.types.enum_def(eid))
                    .map(|def| {
                        def.variants
                            .iter()
                            .map(|v| (v.name.clone(), v.fields.clone()))
                            .collect()
                    })
                    .unwrap_or_default();

                let mut covered = vec![false; variants.len()];
                let mut has_wild = false;
                // 2027-01-02 GL-04f：局部含堆枚举的守卫放宽——仅当所有分支都不绑定 owned 载荷；
                // 任何 owned 绑定仍让被匹配值可能被消费，暂不允许守卫（显式拒绝）。
                let any_owned_binding = arms.iter().any(|arm| {
                    let (fields, bindings) = match &arm.pat {
                        HirArmPat::Variant {
                            index, bindings, ..
                        } => (variants.get(*index as usize).map(|(_, f)| f), bindings),
                        HirArmPat::PreludeVariant {
                            variant, bindings, ..
                        } => (
                            variants
                                .iter()
                                .find(|(name, _)| name == variant)
                                .map(|(_, f)| f),
                            bindings,
                        ),
                        _ => return false,
                    };
                    let Some(fields) = fields else {
                        return false;
                    };
                    bindings.iter().enumerate().any(|(i, b)| {
                        b.is_some()
                            && fields
                                .get(i)
                                .is_some_and(|t| self.types.data(*t).needs_drop(self.types))
                    })
                });
                // 外层期望的类型就是结果的期望类型：让首个分支的字面量能落位
                let mut result_ty: Option<TyId> = expected;

                for arm in arms.iter_mut() {
                    // L8c G3：prelude 模式先按 scrutinee 的实例解析成普通变体模式
                    let resolved = if let HirArmPat::PreludeVariant {
                        enum_name,
                        variant,
                        bindings,
                        ..
                    } = &arm.pat
                    {
                        Some((enum_name.clone(), variant.clone(), bindings.clone()))
                    } else {
                        None
                    };
                    if let Some((enum_name, variant, bindings)) = resolved {
                        if !self.prelude_instance_of(scrutinee_ty, &enum_name) {
                            self.diags.push(Diagnostic::error(
                                codes::TYPE_MISMATCH,
                                arm.span,
                                format!("模式 `{enum_name}::…` 与实际被 match 的类型不符"),
                            ));
                        } else if let Some(idx) = self.types.variant_index(scrutinee_ty, &variant) {
                            arm.pat = HirArmPat::Variant {
                                enum_ty: scrutinee_ty,
                                index: idx as u32,
                                bindings,
                            };
                        } else {
                            self.diags.push(Diagnostic::error(
                                codes::VARIANT_UNKNOWN,
                                arm.span,
                                format!("`{enum_name}` 没有变体 `{variant}`"),
                            ));
                        }
                    }

                    match &mut arm.pat {
                        HirArmPat::Wild => {
                            // 2027-01-02 GL-04f：带守卫的 `_` 不等于兜底（守卫可能失败后继续匹配后续分支）。
                            if arm.guard.is_none() {
                                has_wild = true;
                            }
                        }
                        // 上面已经解析掉；走到这里是错误路径（已报诊断）
                        HirArmPat::PreludeVariant { .. } => {}
                        HirArmPat::Variant {
                            enum_ty,
                            index,
                            bindings,
                        } => {
                            if enum_eid.is_none() {
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    arm.span,
                                    "枚举变体模式只能用于枚举类型的 `match`",
                                ));
                                continue;
                            }
                            let (enum_ty, index) = (*enum_ty, *index);
                            if enum_ty != scrutinee_ty {
                                self.mismatch(enum_ty, scrutinee_ty, arm.span, "模式里的枚举");
                            }
                            if arm.guard.is_none() {
                                if let Some(slot) = covered.get_mut(index as usize) {
                                    *slot = true;
                                }
                            }
                            let fields = variants
                                .get(index as usize)
                                .map(|(_, f)| f.clone())
                                .unwrap_or_default();

                            if bindings.len() != fields.len() {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::WRONG_ARITY,
                                        arm.span,
                                        format!(
                                            "这个变体有 {} 个字段，模式里绑定了 {} 个",
                                            fields.len(),
                                            bindings.len()
                                        ),
                                    )
                                    .with_help("单元变体不用写括号"),
                                );
                            }

                            // B5-R11：引用 scrutinee 的载荷绑定——Copy/纯数据载荷按值拷贝允许。
                            // 2027-01-03 GL-11c R12：全共享引用层允许 owned 载荷绑定为 `&T`；含 `&mut` 层仍拒。
                            if ref_match && !ref_shared {
                                let non_copy = bindings.iter().zip(fields.iter()).any(|(b, ty)| {
                                    b.is_some() && !element_copyable(self.types, *ty, 0)
                                });
                                if non_copy {
                                    self.diags.push(
                                        Diagnostic::error(
                                            codes::UNSUPPORTED,
                                            arm.span,
                                            "引用 `match` 的 owned 载荷绑定暂不支持（Copy/纯数据载荷按值拷贝可绑定）",
                                        )
                                        .with_help(
                                            "owned 载荷：`match m` 按值匹配（搬走）或用 `match *m`；引用绑定（`v: &T`/`&mut T`）后续轮",
                                        ),
                                    );
                                }
                            }
                            for (local, ty) in bindings.iter().zip(fields.iter()) {
                                if let Some(local) = local {
                                    // 2027-01-03 GL-11c R12：全共享引用 scrutinee 的 owned 载荷绑定为 `&T`（只读，不搬原 enum）。
                                    let bind_ty = if ref_match
                                        && ref_shared
                                        && !element_copyable(self.types, *ty, 0)
                                    {
                                        self.types.reference(false, *ty)
                                    } else {
                                        *ty
                                    };
                                    self.locals.insert(*local, bind_ty);
                                    self.muts.insert(*local, false);
                                }
                            }
                        }
                        // 第 256 轮：字面量模式（整数/bool/char）。
                        HirArmPat::Lit {
                            kind,
                            ty: pat_ty,
                            value,
                        } => {
                            if enum_eid.is_some() {
                                self.diags.push(Diagnostic::error(
                                    codes::TYPE_MISMATCH,
                                    arm.span,
                                    "枚举 `match` 里不能用字面量模式（用变体名或 `_`）",
                                ));
                                continue;
                            }
                            match kind {
                                crate::hir::HirArmLit::Int {
                                    value: raw,
                                    suffix,
                                    negative,
                                } => {
                                    // 无后缀：落位到 scrutinee 的整数类型；有后缀：须与 scrutinee 相同。
                                    let target = match suffix.as_deref() {
                                        Some(sfx) => self.scalar_from_suffix(sfx),
                                        None => scrutinee_ty,
                                    };
                                    if target != scrutinee_ty {
                                        self.mismatch(
                                            target,
                                            scrutinee_ty,
                                            arm.span,
                                            "模式里的整数字面量",
                                        );
                                        continue;
                                    }
                                    if let TyData::Int { signed, bits } =
                                        *self.types.data(scrutinee_ty)
                                    {
                                        let tname = self.type_name(scrutinee_ty);
                                        if *negative && !signed {
                                            self.diags.push(
                                                Diagnostic::error(
                                                    codes::LITERAL_RANGE,
                                                    arm.span,
                                                    format!(
                                                        "负数字面量 `-{raw}` 不能匹配无符号类型 `{tname}`"
                                                    ),
                                                )
                                                .with_help(
                                                    "改用无符号字面量，或把 `match` 的对象换成有符号整数",
                                                ),
                                            );
                                        } else if *negative {
                                            let limit = 1u64 << (bits - 1);
                                            if *raw > limit {
                                                self.diags.push(
                                                    Diagnostic::error(
                                                        codes::LITERAL_RANGE,
                                                        arm.span,
                                                        format!(
                                                            "字面量 `-{raw}` 超出 `{tname}` 的范围"
                                                        ),
                                                    )
                                                    .with_help("改小这个值，或用更宽的类型"),
                                                );
                                            }
                                        } else {
                                            self.check_literal_range(
                                                *raw,
                                                scrutinee_ty,
                                                arm.span,
                                                false,
                                            );
                                        }
                                        let mask = if bits >= 64 {
                                            u64::MAX
                                        } else {
                                            (1u64 << bits) - 1
                                        };
                                        *pat_ty = scrutinee_ty;
                                        *value = if *negative {
                                            (0u64.wrapping_sub(*raw)) & mask
                                        } else {
                                            *raw & mask
                                        };
                                    }
                                }
                                crate::hir::HirArmLit::Bool(b) => {
                                    let want = self.types.bool();
                                    if scrutinee_ty != want {
                                        self.mismatch(
                                            want,
                                            scrutinee_ty,
                                            arm.span,
                                            "模式里的 `bool` 字面量",
                                        );
                                    } else {
                                        *pat_ty = want;
                                        *value = u64::from(*b);
                                    }
                                }
                                crate::hir::HirArmLit::Char(c) => {
                                    let want = self.types.char();
                                    if scrutinee_ty != want {
                                        self.mismatch(
                                            want,
                                            scrutinee_ty,
                                            arm.span,
                                            "模式里的 `char` 字面量",
                                        );
                                    } else {
                                        *pat_ty = want;
                                        *value = *c as u32 as u64;
                                    }
                                }
                            }
                        }
                    }

                    // 2027-01-02 GL-04f：`match` 守卫——标量字面量/`_` 与**枚举变体（Copy/no-drop）**；
                    // 需要析构的被匹配值或非 Copy 载荷绑定暂不支持（显式拒绝，不静默忽略）。
                    if let Some(guard) = &mut arm.guard {
                        let is_enum_pat = matches!(
                            &arm.pat,
                            HirArmPat::Variant { .. } | HirArmPat::PreludeVariant { .. }
                        );
                        let supported = matches!(&arm.pat, HirArmPat::Wild | HirArmPat::Lit { .. })
                            || is_enum_pat;
                        if !supported {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::UNSUPPORTED,
                                    arm.span,
                                    "带守卫的 `match` v1 仅支持标量字面量（整数/bool/char）、`_` 与 Copy/no-drop 枚举变体分支；当前模式不支持守卫",
                                )
                                .with_help(
                                    "改写为普通 `match` 分支，在分支体内用 `if` 语句处理条件；或先把值投影为标量后再 match",
                                ),
                            );
                        }
                        if is_enum_pat {
                            let scrutinee_is_local =
                                matches!(scrutinee.kind, HirExprKind::Local(_));
                            if !ref_match
                                && self.types.data(scrutinee_ty).needs_drop(self.types)
                                && !(scrutinee_is_local && !any_owned_binding)
                            {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        arm.span,
                                        "带守卫的枚举 `match` 暂不支持需要析构的临时被匹配值或含 owned 载荷绑定（String/Vec/Box/含堆枚举）；局部变量且只用 `_`/Copy 载荷时可用，或先 `match &e`",
                                    )
                                    .with_help(
                                        "改用 `match &e`（只读）并把载荷按 Copy 绑定；或在分支体内用 `if` 语句处理条件",
                                    ),
                                );
                            }
                            let (index, bindings) = match &arm.pat {
                                HirArmPat::Variant {
                                    index, bindings, ..
                                }
                                | HirArmPat::PreludeVariant {
                                    index, bindings, ..
                                } => (*index, bindings.clone()),
                                _ => (u32::MAX, Vec::new()),
                            };
                            let fields = variants
                                .get(index as usize)
                                .map(|(_, f)| f.clone())
                                .unwrap_or_default();
                            let non_copy = bindings.iter().enumerate().any(|(i, b)| {
                                b.is_some()
                                    && fields
                                        .get(i)
                                        .is_some_and(|t| !element_copyable(self.types, *t, 0))
                            });
                            if non_copy {
                                self.diags.push(
                                    Diagnostic::error(
                                        codes::UNSUPPORTED,
                                        arm.span,
                                        "带守卫的枚举 `match` 暂不支持绑定 owned/非 Copy 载荷；用 `_` 或纯数据 Copy 载荷",
                                    )
                                    .with_help(
                                        "枚举守卫 v1 仅支持 Copy/no-drop 载荷绑定；owned 载荷改用分支体内 `if` 或先 match 后判断",
                                    ),
                                );
                            }
                        }
                        let bool_ty = self.types.bool();
                        if let Some(got) = self.infer(guard, Some(bool_ty)) {
                            if got != bool_ty {
                                self.mismatch(got, bool_ty, guard.span, "match 守卫");
                            }
                        }
                    }
                    let want_arm = result_ty.or(expected);
                    let mut body_ty = self.infer(&mut arm.body, want_arm);
                    // B5-R12：match 分支的 unsized/重借用强转（`match c { true => &a, _ => &b }` → `&[T]`；
                    // `&String`→`&str`；`&mut T`→`&T`）与实参/let/赋值一致。
                    if let Some(want) = want_arm {
                        let mut coerced = self.coerce_ref_to_slice(&mut arm.body, want);
                        coerced |= self.coerce_ref_string_to_str(&mut arm.body, want);
                        coerced |= self.coerce_mut_ref_to_shared(&mut arm.body, want);
                        if coerced {
                            body_ty = Some(want);
                        }
                    }
                    match (result_ty, body_ty) {
                        (None, Some(t)) => result_ty = Some(t),
                        (Some(want), Some(got)) => {
                            // B10-R27（R67；GAP-03 A60）：Never（`!`）→ 任意分支结果类型（Rust 同）。
                            // 首个分支为 `diverge()`（`!`）时，后续 arm 的类型即整个 match 的类型；
                            // 后续 arm 为 `!` 时强转到已有结果类型。此前首个 `!` arm 会把 result_ty 固定为 `!`
                            // 并报 "match 分支的返回值需要 `!`，却得到 i64"。
                            if matches!(self.types.data(got), TyData::Never) {
                                // got 是 `!`：强转到 want，result_ty 不变
                            } else if matches!(self.types.data(want), TyData::Never) {
                                result_ty = Some(got);
                            } else {
                                self.expect(got, want, arm.body.span, "match 分支的返回值");
                            }
                        }
                        _ => {}
                    }
                }

                // 穷尽性：枚举要求覆盖所有变体；字面量模式统一要求 `_` 兜底。
                if !has_wild {
                    if enum_eid.is_some() {
                        let missing: Vec<String> = variants
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| !covered.get(*i).copied().unwrap_or(false))
                            .map(|(_, (name, _))| name.clone())
                            .collect();

                        if !missing.is_empty() {
                            self.diags.push(
                                Diagnostic::error(
                                    codes::MATCH_NON_EXHAUSTIVE,
                                    expr.span,
                                    format!("`match` 没有覆盖：{}", missing.join("、")),
                                )
                                .with_help("补上缺少的分支，或加一条 `_ => ...`"),
                            );
                        }
                    } else {
                        self.diags.push(
                            Diagnostic::error(
                                codes::MATCH_NON_EXHAUSTIVE,
                                expr.span,
                                "`match` 的字面量模式必须带 `_ => ...` 兜底（整数/`char` 无法静态穷尽；`bool` 也先要求 `_`）",
                            )
                            .with_help("补一条 `_ => ...` 分支"),
                        );
                    }
                }

                result_ty
            }

            // GL-04f：块表达式（`if let` 去糖的分支体）——按语句块检查（块尾值规则照常生效）；
            // 值 = 块尾类型（无尾表达式 = `()`）。
            HirExprKind::Block(block) => {
                self.check_block(block);
                // 2027-01-02 GL-04f：块内所有路径都通过 `return`/`!` 尾发散时类型为 `!`，
                // 让 `match` 分支体 `pat => { return ... }` 能作为函数尾表达式/值位置使用。
                // 仅直接 Return/`!` 尾（不把 break/continue 型块一概当 `!`，避免影响去糖循环）。
                let return_diverges = matches!(block.stmts.last(), Some(HirStmt::Return(_)))
                    || block.tail.as_ref().is_some_and(|t| {
                        matches!(t.ty, Some(ty) if matches!(self.types.data(ty), TyData::Never))
                    });
                if return_diverges {
                    Some(self.types.never())
                } else {
                    match &block.tail {
                        Some(t) => t.ty,
                        None => Some(self.types.unit()),
                    }
                }
            }

            // GL-04f（2027-01-02）：内部值块（`match` 解构模式去糖）——先检查语句（绑定/临时局部），
            // 再把 `tail` 的值作为整个表达式的值（`tail` 是值位置，不受块尾值规则约束）。
            HirExprKind::LetBlock {
                stmts,
                tail,
                guard_retry,
            } => {
                let saved_guard = self.guard_depth;
                let saved_locked = self.locked_locals.len();
                let saved_cs = self.cs_depth;
                for stmt in stmts.iter_mut() {
                    self.check_stmt(stmt);
                }
                if *guard_retry {
                    // 带守卫分支回落：绑定值在守卫失败后会被后续分支重新读取 → 只允许
                    // Copy/纯数据绑定（不移动）；否则显式 `E-UNSUPPORTED`。
                    let mut bad: Option<TyId> = None;
                    for stmt in stmts.iter() {
                        if let HirStmt::Let { local, .. } = stmt {
                            if let Some(&ty) = self.locals.get(local) {
                                if !element_copyable(self.types, ty, 0) {
                                    bad = Some(ty);
                                    break;
                                }
                            }
                        }
                    }
                    if let Some(ty) = bad {
                        let tname = display_type(self.types, ty);
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                expr.span,
                                format!(
                                    "带守卫的解构 `match` 分支暂不支持绑定 owned/非 Copy 值（`{tname}`）；守卫失败后后续分支会重新读取被匹配值"
                                ),
                            )
                            .with_help(
                                "改用 `_`/Copy 字段绑定；或在无守卫的解构分支体内用 `if` 处理条件",
                            ),
                        );
                    }
                }
                let ty = self.infer(tail, expected);
                self.guard_depth = saved_guard;
                self.locked_locals.truncate(saved_locked);
                self.cs_depth = saved_cs;
                ty
            }

            HirExprKind::Error => None,
        };

        expr.ty = ty;
        ty
    }

    fn binary(&mut self, op: BinOp, l: TyId, r: TyId, span: Span) -> Option<TyId> {
        use BinOp::*;

        match op {
            Add | Sub | Mul | Div | Rem => {
                if self.types.is_numeric(l) && l == r {
                    Some(l)
                } else {
                    self.mismatch(l, r, span, "算术运算两侧");
                    None
                }
            }

            BitAnd | BitOr | BitXor | Shl | Shr => {
                if self.types.is_integer(l) && l == r {
                    Some(l)
                } else {
                    self.mismatch(l, r, span, "位运算两侧");
                    None
                }
            }

            Eq | Ne => {
                // 第 259 轮：`&str` 与 `&mut str` 混合比较按内容（两边都按只读胖引用读）。
                if l != r && !(self.is_str_ref_like(l) && self.is_str_ref_like(r)) {
                    self.mismatch(l, r, span, "比较两侧");
                    return None;
                }
                // 第 208 轮：codegen 的 `==`/`!=` 只生成 `icmp`/`fcmp`；聚合/字符串/枚举/切片等
                // 若放行会生成非法 IR（clang: `icmp requires integer operands`）——语义层必须拒绝。
                // 第 239 轮：
                //   - `&str`/`&mut str`（16 字节胖指针）：按**内容**比较（lower 复用 `str_eq` 的字节比较）；
                //   - 其它胖引用（`&[T]`/`&[T]` 可变/`&dyn Trait`/`&dyn Fn`）不能 `icmp`（非法 IR）→ 拒绝；
                //   - 薄引用（`&i64`/`&Point`/`&String`/`&[T;N]`）仍按地址比较（既有语义）。
                let fat_ref_kind = match self.types.data(l) {
                    l_types::TyData::Ref { inner, .. } => match self.types.data(*inner) {
                        l_types::TyData::Str => None, // 内容比较
                        l_types::TyData::Slice(_)
                        | l_types::TyData::TraitObject { .. }
                        | l_types::TyData::DynFnObject { .. } => Some("胖引用"),
                        _ => None,
                    },
                    _ => None,
                };
                if fat_ref_kind.is_some() {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            span,
                            format!(
                                "`==`/`!=` 不支持胖引用类型 `{}`（`&[T]`/`&dyn` 不能直接按整体比较）",
                                self.type_name(l)
                            ),
                        )
                        .with_help(
                            "`&str` 可直接 `==`（按内容）；切片/`dyn` 请逐元素比较或先用 `str_eq`/string_eq",
                        ),
                    );
                    return None;
                }
                let comparable = matches!(
                    self.types.data(l),
                    l_types::TyData::Int { .. }
                        | l_types::TyData::Float { .. }
                        | l_types::TyData::Bool
                        | l_types::TyData::Char
                        | l_types::TyData::Ptr { .. }
                        | l_types::TyData::Ref { .. }
                        | l_types::TyData::Fn { .. }
                        | l_types::TyData::Never
                );
                if comparable {
                    Some(self.types.bool())
                } else if matches!(self.types.data(l), l_types::TyData::Enum(_)) {
                    if self.enum_eq_allowed(l) {
                        Some(self.types.bool())
                    } else {
                        self.diags.push(
                            Diagnostic::error(
                                codes::UNSUPPORTED,
                                span,
                                format!(
                                    "`==`/`!=` 比较枚举 `{}` 只支持无载荷或标量载荷（整数/`bool`/`char`）；含 `String`/`Vec`/结构体/引用/嵌套枚举等载荷的枚举暂不支持聚合相等",
                                    self.type_name(l)
                                ),
                            )
                            .with_help("用 `match` 逐变体/字段比较，或让载荷保持标量"),
                        );
                        None
                    }
                } else {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            span,
                            format!(
                                "`==`/`!=` 不支持类型 `{}`（只支持标量、裸指针、引用、函数指针、无载荷/标量载荷枚举）",
                                self.type_name(l)
                            ),
                        )
                        .with_help(
                            "`&str` 可用 `==`（按内容）；`String` 用 string_eq/string_eq_str；标量载荷枚举可用 `==`/`!=`；结构体/数组/含 owned 载荷的枚举请逐字段比较；聚合相等尚未实现",
                        ),
                    );
                    None
                }
            }

            Lt | Le | Gt | Ge => {
                // 第 259 轮：`&str` 与 `&mut str` 混合排序比较按内容字典序。
                if l != r && !(self.is_str_ref_like(l) && self.is_str_ref_like(r)) {
                    self.mismatch(l, r, span, "比较两侧");
                    return None;
                }
                // 第 246 轮：`&str`/`&mut str` 按**内容字典序**比较（`<`/`<=`/`>`/`>=`）；
                // 与 `==` 一样，胖指针不能落到 `icmp`——lower 走 `@__man_str_cmp`。
                let str_ref = matches!(
                    self.types.data(l),
                    l_types::TyData::Ref { inner, .. }
                        if matches!(self.types.data(*inner), l_types::TyData::Str)
                );
                if str_ref {
                    return Some(self.types.bool());
                }
                // 第 248 轮：`char` 也支持排序比较（按码点无符号；codegen 对 Char 走
                // `signedness=None → 无符号` 的 `icmp ult/ule/ugt/uge`）。`bool` 仍拒绝。
                if self.types.is_integer(l)
                    || self.types.is_float(l)
                    || matches!(self.types.data(l), l_types::TyData::Char)
                {
                    return Some(self.types.bool());
                }
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!(
                            "`<`/`>` 比较不支持类型 `{}`（只支持整数、浮点与 `&str`/`&mut str` 按内容比较，以及 `char`）",
                            self.type_name(l)
                        ),
                    )
                    .with_help(
                        "`&str` 可直接 `<`/`<=`/`>`/`>=`（按字节字典序）；`char` 按码点无符号比较；`String` 先转 `&str`；结构体/枚举/切片请逐字段/逐元素比较",
                    ),
                );
                None
            }

            And | Or => {
                let b = self.types.bool();
                let _ = &b;
                // B10-R28（R68；GAP-03 A61）：`&&`/`||` 操作数中的 Never（`!`）→ bool 强制转换（Rust 同：
                // `c || diverge()` / `c && diverge()`）。lower_short_circuit 仍短路；Never 侧赋值经 R27
                // 的 verify/emit 放行（RHS llty=void 不 store），该路径不可达。
                let l_ok = l == b || matches!(self.types.data(l), TyData::Never);
                let r_ok = r == b || matches!(self.types.data(r), TyData::Never);
                if l_ok && r_ok {
                    Some(b)
                } else {
                    self.mismatch(l, r, span, "逻辑运算两侧");
                    None
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // 辅助
    // ------------------------------------------------------------------

    /// 第 266 轮（待修 GL-11a 遗留）：初始化表达式 `infer(Some(declared))` 返回 `None` 时的兜底。
    /// `infer` 对“字面量落位失败”返回 `None` 而不报错（设计上交给调用方 `expect`），但调用方拿到
    /// `None` 若静默跳过，就会出现 `static B: bool = 0` 在 check 放过、lower 才报 `E-UNSUPPORTED`
    /// 的 P0 形状。这里：若 infer 期间没有新增诊断（不是“前面已经报错”），按字面量默认类型补一条
    /// `E-TYPE-MISMATCH`；无法判定类型的表达式给通用不匹配错误。
    fn fallback_init_mismatch(
        &mut self,
        init: &HirExpr,
        declared: TyId,
        what: &str,
        diags_before: usize,
    ) {
        if self.diags.len() > diags_before {
            return;
        }
        // 兼容 `static mut P: *mut u8 = 0` / `AtomicU64 = 0` / `f64 = 0`：整数 0 对指针/原子/浮点是
        // 合法零初始化（lower 的 `eval_const_expr` 允许；既有内核/测试用例依赖），不能按 i32 报错。
        if let HirExprKind::Int {
            value: 0,
            suffix: None,
        } = &init.kind
        {
            if matches!(
                self.types.data(declared),
                TyData::Ptr { .. } | TyData::Atomic { .. } | TyData::Float { .. }
            ) {
                return;
            }
        }
        let span = init.span;
        let actual = match &init.kind {
            HirExprKind::Int { suffix: None, .. } => Some(self.default_int()),
            HirExprKind::Float { suffix: None, .. } => Some(self.types.f64()),
            _ => None,
        };
        match actual {
            Some(t) => self.expect(t, declared, span, what),
            None => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        span,
                        format!(
                            "{what}需要 `{}`，但这个表达式无法落位成该类型",
                            self.type_name(declared)
                        ),
                    )
                    .with_help("检查初始值的类型；整数字面量默认 `i32`，需要时写后缀或显式转换"),
                );
            }
        }
    }

    /// B2-R25：`&T → *const T` 的静态初值专用强转判定（`&mut T → *mut T` 非零仍不支持）。
    fn ptr_from_ref_coercion(&self, actual: TyId, expected: TyId) -> bool {
        let TyData::Ptr {
            mutable: false,
            inner: want,
        } = self.types.data(expected)
        else {
            return false;
        };
        let TyData::Ref {
            mutable: false,
            inner: got,
        } = self.types.data(actual)
        else {
            return false;
        };
        want == got
    }

    fn expect(&mut self, actual: TyId, expected: TyId, span: Span, what: &str) {
        if actual == expected {
            return;
        }
        // `!` 可以当任何类型用（表达式永不返回）
        if matches!(self.types.data(actual), TyData::Never) {
            return;
        }
        self.mismatch(actual, expected, span, what);
    }

    fn mismatch(&mut self, actual: TyId, expected: TyId, span: Span, what: &str) {
        let a = self.type_name(actual);
        let e = self.type_name(expected);
        self.diags.push(
            Diagnostic::error(
                codes::TYPE_MISMATCH,
                span,
                format!("{what}需要 `{e}`，却得到 `{a}`"),
            )
            .with_help("Man 不做隐式转换；需要时用 `as` 显式转换"),
        );
    }

    /// 取某个变体的 payload 字段类型。
    fn variant_payload(&self, enum_ty: TyId, index: u32) -> Option<Vec<TyId>> {
        let TyData::Enum(id) = self.types.data(enum_ty) else {
            return None;
        };
        let def = self.types.enum_def(*id)?;
        def.variants.get(index as usize).map(|v| v.fields.clone())
    }

    /// `Vec<T>` 的元素类型（不是 Vec 就 None）。
    fn vec_elem(&self, ty: TyId) -> Option<TyId> {
        match self.types.data(ty) {
            TyData::Vec(e) => Some(*e),
            _ => None,
        }
    }

    /// 2027-01-01 GL-11a：枚举 `==`/`!=` v1 可比较判据——无载荷或载荷全为标量（整数/`bool`/`char`）。
    /// 含 `String`/`Vec`/结构体/引用/嵌套枚举等载荷的枚举仍不支持聚合相等（`E-UNSUPPORTED`）。
    fn enum_eq_allowed(&self, ty: TyId) -> bool {
        let TyData::Enum(id) = self.types.data(ty) else {
            return false;
        };
        let Some(def) = self.types.enum_def(*id) else {
            return false;
        };
        def.variants.iter().all(|v| {
            v.fields.iter().all(|f| {
                matches!(
                    self.types.data(*f),
                    TyData::Int { .. } | TyData::Bool | TyData::Char
                )
            })
        })
    }

    /// prelude `Option<T>` 实例的载荷类型（按 `option_ty_for` 同源命名判定；不是 canonical Option 就 None）。
    fn option_payload(&self, ty: TyId) -> Option<TyId> {
        let TyData::Enum(id) = self.types.data(ty) else {
            return None;
        };
        let def = self.types.enum_def(*id)?;
        let some = self.types.variant_index(ty, "Some")?;
        let none = self.types.variant_index(ty, "None")?;
        let fields = &def.variants.get(some)?.fields;
        if fields.len() != 1 || !def.variants.get(none)?.fields.is_empty() {
            return None;
        }
        let inner = fields[0];
        if def.name == format!("Option<{}>", display_type(self.types, inner)) {
            Some(inner)
        } else {
            None
        }
    }

    /// GL-11c R36：`HashMap<K, V>` 的键/值类型（不是 HashMap 就 None）。
    fn hashmap_kv(&self, ty: TyId) -> Option<(TyId, TyId)> {
        match self.types.data(ty) {
            TyData::HashMap { key, value } => Some((*key, *value)),
            _ => None,
        }
    }

    /// GL-11c R36：第一刀只接受 `HashMap<i64, i64>`；其他键/值类型报 `E-UNSUPPORTED`
    /// （不静默放宽哈希/相等语义；通用键值、String 键、迭代、Entry API 后续轮）。
    fn check_hashmap_first_cut(&mut self, map_ty: TyId, span: Span) -> bool {
        let Some((k, v)) = self.hashmap_kv(map_ty) else {
            return false;
        };
        let i64_ty = self.types.i64();
        if k == i64_ty && v == i64_ty {
            return true;
        }
        self.diags.push(
            Diagnostic::error(
                codes::UNSUPPORTED,
                span,
                format!(
                    "HashMap 第一刀只支持 `HashMap<i64, i64>`（当前键 `{}`、值 `{}`）；其他键/值类型、迭代与 Entry API 后续轮",
                    self.type_name(k),
                    self.type_name(v)
                ),
            )
            .with_help("写 `HashMap<i64, i64>`；String 键/owned 值/迭代/Entry API 后续轮"),
        );
        false
    }

    /// GL-11c R36：校验 HashMap 接收者（第一参）：必须是 `HashMap<i64, i64>`；需要写时须可变地点。
    fn hashmap_receiver(
        &mut self,
        args: &mut [HirExpr],
        what: &str,
        need_mut: bool,
    ) -> Option<TyId> {
        let t = self.infer(&mut args[0], None)?;
        if self.hashmap_kv(t).is_none() {
            self.diags.push(Diagnostic::error(
                codes::TYPE_MISMATCH,
                args[0].span,
                format!(
                    "`{what}` 的第一个参数必须是 `HashMap<i64, i64>`，这里是 `{}`",
                    self.type_name(t)
                ),
            ));
            return None;
        }
        self.check_hashmap_first_cut(t, args[0].span);
        if need_mut && !matches!(self.place_mutability(&args[0]), PlaceMut::Yes) {
            self.diags.push(
                Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    args[0].span,
                    format!("`{what}` 要修改 HashMap，第一参必须是可变地点（`let mut`）"),
                )
                .with_help("写 `let mut m: HashMap<i64, i64> = hashmap_new()`"),
            );
        }
        Some(t)
    }

    /// GL-11c R36：校验键（第一刀仅 i64）。
    fn hashmap_key_arg(&mut self, args: &mut [HirExpr], what: &str) {
        let i64_ty = self.types.i64();
        let k = self.infer(&mut args[1], Some(i64_ty));
        if let Some(t) = k {
            self.expect(t, i64_ty, args[1].span, what);
        }
    }

    /// GAP-07 新一批 R2：`user_read_checked(s, index, out)` / `user_write_checked(s, index, value)` 检查。
    /// 与 user_copy 相同的元素判据（可复制纯数据、非零大小）、必须 `unsafe`、`#[no_alloc]` 允许；
    /// 返回 i64：`0` = 成功、`-1` = 算术范围非法/空指针/`index >= s.len`（fail-closed、不触碰内存）。
    /// **仍无页表/映射/硬件故障校验**：算术合法范围内的坏地址仍 UB（GAP-07 后续轮）。
    fn check_user_rw_checked(
        &mut self,
        span: Span,
        args: &mut [HirExpr],
        expected: Option<TyId>,
        is_write: bool,
    ) -> Option<TyId> {
        let name = if is_write {
            "user_write_checked"
        } else {
            "user_read_checked"
        };
        let i64_ty = self.types.i64();
        let usz = self.types.usize();
        if self.unsafe_depth == 0 {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSAFE_REQUIRED,
                    span,
                    format!(
                        "`{name}` 必须在 `unsafe` 块内调用（当前没有页表/故障/映射校验：`-1` 只表示算术范围非法/空指针/索引越界，不是硬件 EFAULT；GAP-07 后续轮补页表与 validate）"
                    ),
                )
                .with_help(format!(
                    "写 `let mut st: i64 = 0i64; unsafe {{ st = {name}(...) }}`；`0`=成功、`-1`=非法/越界"
                )),
            );
        }
        if args.len() != 3 {
            self.diags.push(Diagnostic::error(
                codes::WRONG_ARITY,
                span,
                if is_write {
                    format!("`{name}` 需要 3 个参数：`{name}(user_slice, index, value)`")
                } else {
                    format!("`{name}` 需要 3 个参数：`{name}(user_slice, index, out)`")
                },
            ));
            return None;
        }
        let slice_actual = self.infer(&mut args[0], None)?;
        let elem = match self.types.data(slice_actual).clone() {
            TyData::UserSlice(e) => e,
            _ => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        args[0].span,
                        format!(
                            "`{name}` 的第一个参数必须是 `UserSlice<T>`，这里是 `{}`",
                            self.type_name(slice_actual)
                        ),
                    )
                    .with_help(format!(
                        "写 `let s: UserSlice<i64> = user_slice_from(addr, n); let mut st: i64 = 0i64; unsafe {{ st = {name}(s, 0usize, ...) }}`"
                    )),
                );
                return None;
            }
        };
        if !user_copy_elem_ok(self.types, elem, 0) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    args[0].span,
                    format!(
                        "`{name}` 的元素只支持可复制纯数据（不含 String/Vec/Box/UserPtr/引用/指针/函数指针/令牌）：这里是 `{}`",
                        self.type_name(elem)
                    ),
                )
                .with_help("用标量/纯数据 struct/enum/数组/元组（如 `u8`/`i64`/`[i64; 2]`）"),
            );
            return None;
        }
        let esz = self.types.layout_of(elem).size;
        if esz == 0 {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    args[0].span,
                    format!(
                        "`{name}` 的元素大小必须大于 0（不支持零大小类型）：这里是 `{}`",
                        self.type_name(elem)
                    ),
                )
                .with_help("用有字节布局的纯数据类型（标量/数组/纯数据 struct）"),
            );
            return None;
        }
        if let Some(t) = self.infer(&mut args[1], Some(usz)) {
            self.expect(t, usz, args[1].span, &format!("`{name}` 的索引"));
        }
        if is_write {
            if let Some(t) = self.infer(&mut args[2], Some(elem)) {
                self.expect(t, elem, args[2].span, &format!("`{name}` 的值"));
            }
        } else {
            let want_out = self.types.reference(true, elem);
            if let Some(t) = self.infer(&mut args[2], Some(want_out)) {
                if t != want_out {
                    self.expect(t, want_out, args[2].span, &format!("`{name}` 的输出"));
                }
            }
        }
        if let Some(exp) = expected {
            self.expect(i64_ty, exp, span, &format!("`{name}` 的结果"));
        }
        Some(i64_ty)
    }

    /// GAP-07 主线 R37：`user_copy_in_checked`/`user_copy_out_checked` 的检查（与 `user_copy_in/out`
    /// 同样的两端类型/元素判据/`unsafe` 要求；结果改 `i64`：`-1` = 算术范围非法或空指针（EFAULT
    /// 语义、不触碰内存）、`>= 0` = 实际拷贝元素数（0 = 空拷贝成功，与 EFAULT 可区分））。
    /// **仍无页表/映射/硬件故障校验**：`-1` 只表示算术非法；范围内的坏地址仍 UB（GAP-07 后续轮）。
    /// GAP-07 新一批 R14：字节级严格批量 checked 读写校验。
    ///
    /// - `user_read_bytes_checked(s: UserSlice<u8>, offset: usize, len: usize, out: &mut [u8]) -> i64`
    /// - `user_write_bytes_checked(s: UserSlice<u8>, offset: usize, len: usize, src: &[u8]) -> i64`
    ///
    /// 返回 `0`=成功、`-1`=算术非法/空指针/越界/重叠（失败不触碰内存）；必须 `unsafe`；`#[no_alloc]` 允许；
    /// 计入 `lanc audit unsafe` 的「用户拷贝」账本。**严格**：`offset+len <= s.len` 且 `len <= 缓冲.len`
    /// （不夹取；与 R37 `user_copy_*_checked` 的 `min` 夹取语义不同，越界直接 `-1`）。
    fn check_user_bytes_checked(
        &mut self,
        span: Span,
        args: &mut [HirExpr],
        expected: Option<TyId>,
        is_write: bool,
    ) -> Option<TyId> {
        let name = if is_write {
            "user_write_bytes_checked"
        } else {
            "user_read_bytes_checked"
        };
        let i64_ty = self.types.i64();
        let usz = self.types.usize();
        let u8_ty = self.types.u8();
        if self.unsafe_depth == 0 {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSAFE_REQUIRED,
                    span,
                    format!(
                        "`{name}` 必须在 `unsafe` 块内调用（当前没有页表/故障/映射校验：`-1` 只表示算术范围非法/空指针/越界/重叠，不是硬件 EFAULT；GAP-07 后续轮补页表与 validate）"
                    ),
                )
                .with_help(format!(
                    "写 `let mut st: i64 = 0i64; unsafe {{ st = {name}(s, offset, len, buf) }}`；`0`=成功、`-1`=非法"
                )),
            );
        }
        if args.len() != 4 {
            self.diags.push(Diagnostic::error(
                codes::WRONG_ARITY,
                span,
                if is_write {
                    format!(
                        "`{name}` 需要 4 个参数：`{name}(user_slice, offset, len, src)`（offset/len 为字节数）"
                    )
                } else {
                    format!(
                        "`{name}` 需要 4 个参数：`{name}(user_slice, offset, len, out)`（offset/len 为字节数）"
                    )
                },
            ));
            return None;
        }
        let slice_actual = self.infer(&mut args[0], None)?;
        match self.types.data(slice_actual).clone() {
            TyData::UserSlice(e) => {
                if e != u8_ty {
                    self.diags.push(
                        Diagnostic::error(
                            codes::TYPE_MISMATCH,
                            args[0].span,
                            format!(
                                "`{name}` 的第一参数必须是 `UserSlice<u8>`（字节级），这里是 `{}`",
                                self.type_name(slice_actual)
                            ),
                        )
                        .with_help(format!(
                            "写 `let s: UserSlice<u8> = user_slice_from(addr, n); unsafe {{ {name}(s, 0usize, 4usize, buf) }}`"
                        )),
                    );
                    return None;
                }
            }
            _ => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        args[0].span,
                        format!(
                            "`{name}` 的第一参数必须是 `UserSlice<u8>`（字节级），这里是 `{}`",
                            self.type_name(slice_actual)
                        ),
                    )
                    .with_help(format!(
                        "写 `let s: UserSlice<u8> = user_slice_from(addr, n); unsafe {{ {name}(s, 0usize, 4usize, buf) }}`"
                    )),
                );
                return None;
            }
        }
        let off = self.infer(&mut args[1], None)?;
        if off != usz {
            self.expect(
                off,
                usz,
                args[1].span,
                &format!("`{name}` 的 offset（字节偏移）"),
            );
        }
        let len = self.infer(&mut args[2], None)?;
        if len != usz {
            self.expect(
                len,
                usz,
                args[2].span,
                &format!("`{name}` 的 len（字节数）"),
            );
        }
        let slice_u8 = self.types.slice(u8_ty);
        let want = if is_write {
            self.types.reference(false, slice_u8)
        } else {
            self.types.reference(true, slice_u8)
        };
        let buf_actual = self.infer(&mut args[3], Some(want));
        if let Some(t) = buf_actual {
            if t != want && !self.coerce_ref_to_slice(&mut args[3], want) {
                self.expect(
                    t,
                    want,
                    args[3].span,
                    if is_write {
                        "`user_write_bytes_checked` 的源缓冲"
                    } else {
                        "`user_read_bytes_checked` 的输出缓冲"
                    },
                );
            }
        }
        if let Some(exp) = expected {
            self.expect(i64_ty, exp, span, &format!("`{name}` 的结果"));
        }
        Some(i64_ty)
    }

    fn check_user_copy_checked(
        &mut self,
        span: Span,
        args: &mut [HirExpr],
        expected: Option<TyId>,
        is_out: bool,
    ) -> Option<TyId> {
        let name = if is_out {
            "user_copy_out_checked"
        } else {
            "user_copy_in_checked"
        };
        let i64_ty = self.types.i64();
        if self.unsafe_depth == 0 {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSAFE_REQUIRED,
                    span,
                    format!(
                        "`{name}` 必须在 `unsafe` 块内调用（当前没有页表/故障/映射校验：`-1` 只表示算术范围非法/空指针，不是硬件 EFAULT；GAP-07 后续轮补页表与 validate）"
                    ),
                )
                .with_help(format!(
                    "写 `unsafe {{ let st: i64 = {name}(...) }}`；`-1` 只代表算术非法、`>= 0` 是元素数"
                )),
            );
        }
        if args.len() != 2 {
            self.diags.push(Diagnostic::error(
                codes::WRONG_ARITY,
                span,
                if is_out {
                    format!("`{name}` 需要 2 个参数：`{name}(user_slice, src)`")
                } else {
                    format!("`{name}` 需要 2 个参数：`{name}(buf, user_slice)`")
                },
            ));
            return None;
        }
        let slice_idx = if is_out { 0usize } else { 1usize };
        let buf_idx = 1usize - slice_idx;
        let slice_actual = self.infer(&mut args[slice_idx], None)?;
        let elem = match self.types.data(slice_actual).clone() {
            TyData::UserSlice(e) => e,
            _ => {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        args[slice_idx].span,
                        format!(
                            "`{name}` 的{}个参数必须是 `UserSlice<T>`，这里是 `{}`",
                            if is_out { "第一" } else { "第二" },
                            self.type_name(slice_actual)
                        ),
                    )
                    .with_help(format!(
                        "写 `let s: UserSlice<u8> = user_slice_from(addr, len); let st = unsafe {{ {name}(...) }}`"
                    )),
                );
                return None;
            }
        };
        if !user_copy_elem_ok(self.types, elem, 0) {
            self.diags.push(
                Diagnostic::error(
                    codes::UNSUPPORTED,
                    args[slice_idx].span,
                    format!(
                        "`{name}` 的元素只支持可复制纯数据（不含 String/Vec/Box/UserPtr/引用/指针/函数指针/令牌）：这里是 `{}`",
                        self.type_name(elem)
                    ),
                )
                .with_help("用标量/纯数据 struct/enum/数组/元组（如 `[u8; N]`/`[i64; N]`）"),
            );
            return None;
        }
        let slice_ty = self.types.slice(elem);
        let want = if is_out {
            self.types.reference(false, slice_ty)
        } else {
            self.types.reference(true, slice_ty)
        };
        let buf_actual = self.infer(&mut args[buf_idx], Some(want));
        if let Some(t) = buf_actual {
            if t != want && !self.coerce_ref_to_slice(&mut args[buf_idx], want) {
                self.expect(
                    t,
                    want,
                    args[buf_idx].span,
                    if is_out {
                        "`user_copy_out_checked` 的源"
                    } else {
                        "`user_copy_in_checked` 的缓冲区"
                    },
                );
            }
        }
        if let Some(exp) = expected {
            self.expect(i64_ty, exp, span, &format!("`{name}` 的结果"));
        }
        Some(i64_ty)
    }

    /// 返回类型是否含引用（GAP-01：v1 无生命周期，返回引用一律拒绝）。
    /// GAP-03 新批 R6：递归覆盖 struct/enum/Vec/Box/闭包 env/HashMap 里的引用——此前只查
    /// Ref/Slice/Array/Tuple/Volatile/Mmio/Shared，`fn mk() R { let s=..; return R(&s) }`
    /// （R 含 `&String` 字段）能返回悬垂引用（旧代码 `--check` 0、`--run` 0）。
    fn ty_contains_ref(&self, ty: TyId) -> bool {
        self.ty_contains_ref_depth(ty, 0)
    }

    fn ty_contains_ref_depth(&self, ty: TyId, depth: u32) -> bool {
        if depth > 32 {
            return false;
        }
        match self.types.data(ty) {
            TyData::Ref { .. } | TyData::Slice(_) => true,
            TyData::Array { elem, .. }
            | TyData::Volatile(elem)
            | TyData::Mmio(elem)
            | TyData::Shared(elem)
            | TyData::Vec(elem)
            | TyData::Box(elem) => self.ty_contains_ref_depth(*elem, depth + 1),
            TyData::Tuple(items) => items
                .iter()
                .any(|t| self.ty_contains_ref_depth(*t, depth + 1)),
            TyData::Struct(id) => self
                .types
                .struct_def(*id)
                .map(|d| {
                    d.fields
                        .iter()
                        .any(|f| self.ty_contains_ref_depth(f.ty, depth + 1))
                })
                .unwrap_or(false),
            TyData::Enum(id) => self
                .types
                .enum_def(*id)
                .map(|d| {
                    d.variants.iter().any(|v| {
                        v.fields
                            .iter()
                            .any(|t| self.ty_contains_ref_depth(*t, depth + 1))
                    })
                })
                .unwrap_or(false),
            TyData::Closure { env, .. } => self.ty_contains_ref_depth(*env, depth + 1),
            TyData::HashMap { key, value } => {
                self.ty_contains_ref_depth(*key, depth + 1)
                    || self.ty_contains_ref_depth(*value, depth + 1)
            }
            _ => false,
        }
    }

    /// 第 259 轮：`&str` 或 `&mut str`（读重借：`&mut str` 可按只读 `&str` 用在 `str_*` 内建与
    /// `==`/排序里；不产生新借用事实，只按读取操作数登记）。
    fn is_str_ref_like(&mut self, t: TyId) -> bool {
        matches!(
            self.types.data(t),
            TyData::Ref { inner, .. } if matches!(self.types.data(*inner), TyData::Str)
        )
    }

    /// 这个类型是不是 prelude 泛型（`Result`/`Option`）的某个实例。
    fn prelude_instance_of(&self, ty: TyId, prelude: &str) -> bool {
        match self.types.data(ty) {
            TyData::Enum(id) => self
                .types
                .enum_def(*id)
                .map(|d| d.name.starts_with(prelude))
                .unwrap_or(false),
            _ => false,
        }
    }

    fn type_name(&self, id: TyId) -> String {
        display_type(self.types, id)
    }

    /// L8 C3b2：`&[T; N]` 实参 → `&[T]` / `&mut [T]` 形参的 unsizing 强转。
    ///
    /// 成功时把实参替换成 `SliceFromArray`（按两字段胖指针 `{ptr,len}` 构造），
    /// 并把 `arg.ty` 改成目标切片引用类型；返回是否发生强转。
    /// `&mut [T]` 目标要求实参本身也是可变借用（`&mut 数组`）。
    fn coerce_ref_to_slice(&mut self, arg: &mut HirExpr, want: TyId) -> bool {
        let want_info = match self.types.data(want) {
            l_types::TyData::Ref { mutable, inner } => match self.types.data(*inner) {
                l_types::TyData::Slice(e) => Some((*e, *mutable)),
                _ => None,
            },
            _ => None,
        };
        let Some((we, want_mut)) = want_info else {
            return false;
        };
        let Some(actual) = arg.ty else {
            return false;
        };
        // B5-R12/R13：源为 `&[T; N]`（SliceFromArray，带长度）或 `&Vec<T>`（SliceFromVec，全区间）。
        let (ae, al) = match self.types.data(actual) {
            l_types::TyData::Ref { mutable, inner } => match self.types.data(*inner) {
                l_types::TyData::Array { elem, len } => (*elem, Some((*len, *mutable))),
                l_types::TyData::Vec(e) => (*e, None),
                _ => return false,
            },
            _ => return false,
        };
        let is_vec = matches!(
            self.types.data(actual),
            l_types::TyData::Ref { inner, .. } if matches!(self.types.data(*inner), l_types::TyData::Vec(_))
        );
        let actual_mut = match self.types.data(actual) {
            l_types::TyData::Ref { mutable, .. } => *mutable,
            _ => false,
        };
        if ae != we || (want_mut && !actual_mut) {
            return false;
        }
        let span = arg.span;
        let inner = std::mem::replace(arg, HirExpr::new(HirExprKind::Bool(false), span));
        let slice = self.types.slice(we);
        let ty = self.types.reference(want_mut, slice);
        let len_ty = self.types.usize();
        *arg = if is_vec {
            HirExpr {
                kind: HirExprKind::SliceFromVec {
                    vec: Box::new(inner),
                    ty,
                    len_ty,
                },
                ty: Some(ty),
                span,
            }
        } else {
            let len = al.map(|(l, _)| l).unwrap_or(0);
            HirExpr {
                kind: HirExprKind::SliceFromArray {
                    array: Box::new(inner),
                    len,
                    ty,
                    len_ty,
                },
                ty: Some(ty),
                span,
            }
        };
        true
    }

    /// 第 207 轮：`&String`/`&mut String` → `&str` 的显式 unsizing 强转。
    /// 第 232 轮：目标也支持 `&mut str`（仅当源是 `&mut String`；`&String as &mut str` 仍拒绝）。
    ///
    /// 成功时把实参替换成 `StrFromString`（lowering 读 String 的 ptr/len 构造 `{ptr,len}`），
    /// 并把 `arg.ty` 改成目标引用类型；返回是否发生强转。
    fn coerce_ref_string_to_str(&mut self, arg: &mut HirExpr, want: TyId) -> bool {
        let (want_str, want_mut) = match self.types.data(want) {
            l_types::TyData::Ref { mutable, inner } => (
                matches!(self.types.data(*inner), l_types::TyData::Str),
                *mutable,
            ),
            _ => (false, false),
        };
        if !want_str {
            return false;
        }
        let Some(actual) = arg.ty else {
            return false;
        };
        let (is_string_ref, src_mut) = match self.types.data(actual) {
            l_types::TyData::Ref { inner, mutable } => (
                matches!(self.types.data(*inner), l_types::TyData::String),
                *mutable,
            ),
            _ => (false, false),
        };
        if !is_string_ref {
            return false;
        }
        // `&mut str` 只能从 `&mut String` 来；`&String` 没有可变权限。
        if want_mut && !src_mut {
            return false;
        }
        let span = arg.span;
        let inner = std::mem::replace(arg, HirExpr::new(HirExprKind::Bool(false), span));
        *arg = HirExpr {
            kind: HirExprKind::StrFromString {
                string: Box::new(inner),
                ty: want,
            },
            ty: Some(want),
            span,
        };
        true
    }

    /// B5-R3（GAP-03 P0）：**`&mut T` 实参 → `&T` 形参的共享重借用**（m5 边界「不隐式强转」补齐；
    /// Rust 式 `&mut T` 可传给 `&T`）。成功时把实参改写成 `&*arg`（HIR `Unary{Ref, Unary{Deref, expr}}`，
    /// 类型 `&T`）；lowering 生成 MIR `ref _n.*`（与 `r.get()` 接收者重借用同形，零运行时变化）。
    /// **只做共享重借用**：`&T`→`&mut T` 仍拒绝；B5-R4 起 `let` 初值/赋值/数组元素位置也走同一强转；
    /// 返回位置不适用（GAP-01：v1 函数不能返回引用）；结构体/枚举构造器与实参已覆盖。
    fn coerce_mut_ref_to_shared(&mut self, arg: &mut HirExpr, want: TyId) -> bool {
        let want_inner = match self.types.data(want) {
            l_types::TyData::Ref {
                mutable: false,
                inner,
            } => *inner,
            _ => return false,
        };
        let Some(actual) = arg.ty else {
            return false;
        };
        let actual_inner = match self.types.data(actual) {
            l_types::TyData::Ref {
                mutable: true,
                inner,
            } => *inner,
            _ => return false,
        };
        if actual_inner != want_inner {
            return false;
        }
        // B5-R14：**unsized 胖指针共享重借用**——`&mut [T]`→`&[T]`、`&mut str`→`&str` 走与显式 `as`
        // 相同的 Ref→Ref bitcast（`ms as &[T]`/`mstr as &str` 既有可用；`{ptr,len}` 表示不变），不再走
        // `&*arg`（R4 发现胖指针地点 `ref _n.*` 的 len 语义会错）。`&mut dyn Trait`→`&dyn Trait` 仍不作隐式
        // （保持旧边界；显式 `as` 另论）；`&mut String`→`&str` 由既有 coerce_ref_string_to_str 处理。
        if matches!(
            self.types.data(want_inner),
            l_types::TyData::Slice(_) | l_types::TyData::Str
        ) {
            let span = arg.span;
            let inner = std::mem::replace(arg, HirExpr::new(HirExprKind::Bool(false), span));
            *arg = HirExpr {
                kind: HirExprKind::Cast {
                    expr: Box::new(inner),
                    ty: want,
                },
                ty: Some(want),
                span,
            };
            return true;
        }
        if matches!(
            self.types.data(want_inner),
            l_types::TyData::TraitObject { .. }
        ) {
            return false;
        }
        let span = arg.span;
        let inner = std::mem::replace(arg, HirExpr::new(HirExprKind::Bool(false), span));
        let deref = HirExpr {
            kind: HirExprKind::Unary {
                op: UnOp::Deref,
                expr: Box::new(inner),
            },
            ty: Some(want_inner),
            span,
        };
        *arg = HirExpr {
            kind: HirExprKind::Unary {
                op: UnOp::Ref,
                expr: Box::new(deref),
            },
            ty: Some(want),
            span,
        };
        true
    }

    /// 第 296 轮（294 设计门 A1，用户/Lead 批准）：`assert_eq`/`assert_ne` 的 **`String` 值**实参——
    /// 改写成 `StrFromString(Ref(arg))`（`&str` 视图，按内容比较、引号打印；不 move `String`；
    /// **不扩展 `==` 运算符 / OQ-22 不变**）。借用只覆盖断言语句（临时引用按语句释放），
    /// 断言后 `String` 仍可使用/移动。调用前 `arg.ty` 必须是 `String` 值。
    fn coerce_string_value_arg_to_str_ref(
        &mut self,
        arg: &mut HirExpr,
        string_ty: TyId,
        str_ref: TyId,
    ) -> bool {
        if !matches!(self.types.data(string_ty), l_types::TyData::String) {
            return false;
        }
        let span = arg.span;
        let inner = std::mem::replace(arg, HirExpr::new(HirExprKind::Bool(false), span));
        let string_ref = self.types.reference(false, string_ty);
        *arg = HirExpr {
            kind: HirExprKind::Unary {
                op: UnOp::Ref,
                expr: Box::new(inner),
            },
            ty: Some(string_ref),
            span,
        };
        self.coerce_ref_string_to_str(arg, str_ref)
    }

    /// 第 297 轮（294 设计门 A2，用户/Lead 批准）：`assert_eq`/`assert_ne` 的**标量元素数组/切片/`Vec`**
    /// 判定——`Some((elem, array_len, is_vec))`：`[T;N]` 值 → `(T, Some(N), false)`；`Vec<T>` →
    /// `(T, None, true)`；`&[T]`/`&mut [T]` → `(T, None, false)`。元素限标量（整数/bool/char；
    /// 不含浮点/引用/指针/聚合/`String`；`&[T;N]` 不在支持列表，可用数组值或 `a[..]` 切片）。
    fn assert_seq_info(&self, t: TyId) -> Option<(TyId, Option<u64>, bool)> {
        let scalar_elem = |e: TyId| -> bool {
            self.types.is_integer(e)
                || matches!(
                    self.types.data(e),
                    l_types::TyData::Bool | l_types::TyData::Char
                )
        };
        match self.types.data(t) {
            l_types::TyData::Array { elem, len } if scalar_elem(*elem) => {
                Some((*elem, Some(*len), false))
            }
            l_types::TyData::Vec(elem) if scalar_elem(*elem) => Some((*elem, None, true)),
            l_types::TyData::Ref { inner, .. } => match self.types.data(*inner) {
                l_types::TyData::Slice(e) if scalar_elem(*e) => Some((*e, None, false)),
                _ => None,
            },
            _ => None,
        }
    }

    /// 2027-01-02 GL-11a：常量 `assert_eq`/`assert_ne` 可比较的聚合类型——标量、`&str`、
    /// 固定数组、元组与普通 struct（无位域）递归组合；String/切片/Vec/枚举/引用非 str 拒绝。
    fn const_eq_comparable(&self, t: TyId, depth: u8) -> bool {
        if depth > 32 {
            return false;
        }
        match self.types.data(t) {
            l_types::TyData::Int { .. }
            | l_types::TyData::Float { .. }
            | l_types::TyData::Bool
            | l_types::TyData::Char
            | l_types::TyData::Str => true,
            l_types::TyData::Ref { inner, .. }
                if matches!(self.types.data(*inner), l_types::TyData::Str) =>
            {
                true
            }
            l_types::TyData::Array { elem, .. } => self.const_eq_comparable(*elem, depth + 1),
            l_types::TyData::Tuple(items) => items
                .iter()
                .all(|item| self.const_eq_comparable(*item, depth + 1)),
            l_types::TyData::Struct(id) => {
                let Some(def) = self.types.struct_def(*id) else {
                    return false;
                };
                if def.bit_fields.iter().any(|b| b.is_some()) {
                    // 2027-01-02 GL-11a R4：位域 struct 按物理成员（普通字段 + 位域存储单元）可比较。
                    let Some(members) = self.types.struct_physical_members(t) else {
                        return false;
                    };
                    return members
                        .iter()
                        .all(|(mty, _)| self.const_eq_comparable(*mty, depth + 1));
                }
                def.fields
                    .iter()
                    .all(|f| self.const_eq_comparable(f.ty, depth + 1))
            }
            // 2027-01-02 GL-11a R4：枚举常量 assert_eq/ne——标签 + 载荷字段递归可比较。
            l_types::TyData::Enum(id) => {
                let Some(def) = self.types.enum_def(*id) else {
                    return false;
                };
                def.variants.iter().all(|v| {
                    v.fields
                        .iter()
                        .all(|fty| self.const_eq_comparable(*fty, depth + 1))
                })
            }
            _ => false,
        }
    }

    /// 字面量落位后检查范围（超范围是**报错**，不是截断）。
    fn check_literal_range(&mut self, value: u64, ty: TyId, span: Span, from_default: bool) {
        let TyData::Int { signed, bits } = *self.types.data(ty) else {
            return;
        };
        let max: u64 = if bits >= 64 {
            if signed {
                i64::MAX as u64
            } else {
                u64::MAX
            }
        } else if signed {
            (1u64 << (bits - 1)) - 1
        } else {
            (1u64 << bits) - 1
        };

        if value > max {
            // 两种情况给不同的修法：
            // - 用户写了注解/后缀 → 换类型或改值；
            // - 这是**默认** i32（没注解）→ 必须写注解，别指望编译器替你升宽。
            let help = if from_default {
                "这是默认类型 `i32`；要更大的值请写注解，例如 `let x: u64 = ...`（不隐式拓宽）"
            } else {
                "换个更宽的类型，或改小这个值"
            };
            self.diags.push(
                Diagnostic::error(
                    codes::LITERAL_RANGE,
                    span,
                    format!("字面量 {value} 超出 `{}` 的范围", self.type_name(ty)),
                )
                .with_help(help),
            );
        }
    }

    fn default_int(&mut self) -> TyId {
        self.types.i32()
    }

    /// 字面量没有上下文时的默认类型（L0-3 §4：整数 i32，浮点 f64）。
    fn default_type(&mut self, ty: TyId) -> TyId {
        ty
    }

    fn scalar_from_suffix(&mut self, suffix: &str) -> TyId {
        match suffix {
            "i8" => self.types.i8(),
            "i16" => self.types.i16(),
            "i32" => self.types.i32(),
            "i64" => self.types.i64(),
            "isize" => self.types.isize(),
            "u8" => self.types.u8(),
            "u16" => self.types.intern(TyData::Int {
                signed: false,
                bits: 16,
            }),
            "u32" => self.types.u32(),
            "u64" => self.types.u64(),
            "usize" => self.types.usize(),
            _ => self.types.i64(),
        }
    }

    /// 规划 D1 / INV-06：`Cap<T>` **不可复制**。
    ///
    /// 从**已有 place**（局部变量/字段/下标）读出来交给一个新主人 = 复制能力 = 伪造权限。
    /// 允许的形态：`let c = make_cap()`（工厂产出的 rvalue）、`&cap` 借用。
    fn forbid_cap_copy(&mut self, expr: &HirExpr, what: &str) {
        let Some(t) = expr.ty else { return };
        if !matches!(self.types.data(t), TyData::Cap(_)) {
            return;
        }
        // 只有"从已有位置读"才是复制；调用/构造/借用都不是
        let from_place = matches!(
            expr.kind,
            HirExprKind::Local(_) | HirExprKind::Field { .. } | HirExprKind::Index { .. }
        );
        if !from_place {
            return;
        }
        self.diags.push(
            Diagnostic::error(
                codes::CAP_COPY,
                expr.span,
                format!("`Cap` 不能复制（{what}）"),
            )
            .with_help("能力不可复制；要传给别人请用 `&cap` 借用，或让工厂再造一个"),
        );
    }

    /// 规划 06 章 §3.6.1（D29）：`as` 的白名单。
    ///
    /// 允许的格：整数↔整数、整数↔浮点、浮点↔浮点、整数→`char`（运行期校验合法标量值）、
    /// 指针↔整数、指针↔指针、`bool`/`char` → 整数。**其余一律禁止**（struct/enum/array/`Cap`/`()`/`!`），
    /// 否则会走到 codegen 才被 `llvm-as` 拒绝（P0-20）。
    fn cast_allowed(&self, from: TyId, to: TyId) -> bool {
        use l_types::TyData;
        // D67：`&T as &dyn Trait` / `&mut T as &mut dyn Trait`（T 必须 impl 了该 trait）
        if let (TyData::Ref { inner: fi, .. }, TyData::Ref { inner: ti, .. }) =
            (self.types.data(from), self.types.data(to))
        {
            if let TyData::TraitObject { trait_id } = self.types.data(*ti) {
                let tname = self.traits.get(*trait_id as usize).map(|t| t.name.clone());
                return match tname {
                    Some(tname) => self
                        .impls
                        .iter()
                        .any(|imp| imp.self_ty == *fi && imp.trait_name == tname),
                    None => false,
                };
            }
            // 第 202 轮：非 trait-object 的胖引用（切片/str/`dyn Fn`）不能与任意引用互 bitcast；
            // 数组引用→切片引用已在 Cast 分支先走 `SliceFromArray` 强转，这里只允许同类型
            // （防止 `&i64 as &[i64]`、`&[i64] as &[u8]` 等生成非法 IR；改成明确 `E-CAST-INVALID`）。
            let source_fat = matches!(
                self.types.data(*fi),
                TyData::Slice(_)
                    | TyData::Str
                    | TyData::TraitObject { .. }
                    | TyData::DynFnObject { .. }
            );
            let target_fat = matches!(
                self.types.data(*ti),
                TyData::Slice(_) | TyData::Str | TyData::DynFnObject { .. }
            );
            if source_fat || target_fat {
                return *fi == *ti;
            }
        }
        let from_int = self.types.is_integer(from);
        let to_int = self.types.is_integer(to);
        let from_float = self.types.is_float(from);
        let to_float = self.types.is_float(to);
        let from_ptr = matches!(
            self.types.data(from),
            TyData::Ptr { .. } | TyData::Ref { .. }
        );
        let to_ptr = matches!(self.types.data(to), TyData::Ptr { .. } | TyData::Ref { .. });
        let from_bytes = matches!(self.types.data(from), TyData::Bool | TyData::Char);
        let to_char = matches!(self.types.data(to), TyData::Char);

        (from_int && to_int)
            || (from_int && to_float)
            || (from_float && to_float)
            || (from_float && to_int)
            || (from_int && to_char)
            || (from_ptr && to_int)
            || (from_int && to_ptr)
            || (from_ptr && to_ptr)
            || (from_bytes && to_int)
    }
    /// 浮点后缀 → 类型（`f32`/`f64`，未知后缀按 f64——后缀合法性由词法先筛过）
    fn float_from_suffix(&mut self, suffix: &str) -> TyId {
        match suffix {
            "f32" => self.types.f32(),
            _ => self.types.f64(),
        }
    }
}

/// 一个表达式能不能被赋值。
enum PlaceMut {
    /// 可写且可变
    Yes,
    /// 是位置，但不可变
    No(String),
    /// 根本不是位置
    NotAPlace,
}

impl Checker<'_> {
    /// 判断赋值左边的可变性。
    ///
    /// 规则（规划 §5.1 词法借用 + §7.1 无隐式）：
    /// - 局部变量：必须 `let mut`
    /// - `*p`：`p` 必须是 `*mut T` / `&mut T`
    /// - `x.field` / `x[i]`：继承 `x` 的可变性
    // D65：在 impl 表里按（self 类型, 方法名）找方法；固有 impl 优先。
    fn find_method(&self, self_ty: TyId, name: &str) -> Option<HirImplMethod> {
        for imp in &self.inherent_impls {
            if imp.self_ty == self_ty {
                if let Some(m) = imp.methods.iter().find(|m| m.name == name) {
                    return Some(m.clone());
                }
            }
        }
        for imp in &self.impls {
            if imp.self_ty == self_ty {
                if let Some(m) = imp.methods.iter().find(|m| m.name == name) {
                    return Some(m.clone());
                }
            }
        }
        None
    }

    /// 23 章 SYN-3（第 152 轮）：`shared_read`/`shared_write` 的第一参必须是 `Shared<T>`。
    fn shared_access_target(&mut self, arg: &mut HirExpr, what: &str) -> Option<TyId> {
        let ty = self.infer(arg, None)?;
        let data = self.types.data(ty).clone();
        match data {
            TyData::Shared(inner) => Some(inner),
            _ => {
                self.diags.push(Diagnostic::error(
                    codes::TYPE_MISMATCH,
                    arg.span,
                    format!(
                        "`{what}` 的第一参必须是 `Shared<T>`，这里是 `{}`",
                        self.type_name(ty)
                    ),
                ));
                None
            }
        }
    }

    /// 23 章 SYN-3（第 152 轮）：访问 `Shared<T>` 的令牌参数必须是 `&CriticalSection`
    /// —— 这是"无令牌无法访问"的编译期证明；令牌只能来自 `critical_section_enter()`。
    fn expect_shared_token(&mut self, arg: &mut HirExpr, what: &str) {
        let cs = self.types.critical_section();
        let cs_ref = self.types.reference(false, cs);
        let actual = self.infer(arg, Some(cs_ref));
        if let Some(t) = actual {
            if t != cs_ref {
                self.diags.push(
                    Diagnostic::error(
                        codes::TYPE_MISMATCH,
                        arg.span,
                        format!(
                            "`{what}` 的第二参必须是 `&CriticalSection` 令牌（`critical_section_enter()` 返回值的借用）；无令牌不能访问 `Shared<T>`（SYN-3，23 章）"
                        ),
                    )
                    .with_help(
                        "写 `let cs = critical_section_enter()` 再 `shared_read(s, &cs)`；令牌不可复制、不可跨上下文/跨函数传出",
                    ),
                );
            }
        }
    }

    /// GL-11b 主线 R24（2026-12-19）：**赋值目标的写权限**（`x = …` / `x += …`）。
    ///
    /// 与 `place_mutability` 的区别只在**裸局部**：`r = &y` 写的是绑定 `r` 本身，可变性看
    /// `let mut r`（R23 前 `let mut r: &i64 = &x; r = &y` 被 `place_mutability` 的
    /// 「`&T` 类型只能经它写」规则误报 `E-ASSIGN-IMMUTABLE`）。经引用/投影写（`*r = …`、`r[0] = …`、
    /// `r.a = …`、`s[0] = …`）仍走 `place_mutability`：`&mut T` 可写、`&T` 不可写。
    /// B2-R29：地点表达式的根若为 `static`（`X` / `(*X)` / `(*X).f` / `(*B)[i]` 链），返回它是否
    /// `static mut`；根不是 static（局部/指针局部等）→ `None`。
    fn place_root_static_mut(&self, expr: &HirExpr) -> Option<bool> {
        match &expr.kind {
            HirExprKind::GlobalAddr { index, .. } => self.static_muts.get(*index as usize).copied(),
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            }
            | HirExprKind::Field { base: inner, .. }
            | HirExprKind::Index { base: inner, .. } => self.place_root_static_mut(inner),
            _ => None,
        }
    }

    fn assign_target_mutability(&self, expr: &HirExpr) -> PlaceMut {
        if let HirExprKind::Local(id) = &expr.kind {
            return match self.muts.get(id) {
                Some(true) => PlaceMut::Yes,
                Some(false) => PlaceMut::No("这个变量没有用 `let mut` 声明".to_string()),
                None => PlaceMut::NotAPlace,
            };
        }
        self.place_mutability(expr)
    }

    /// OQ-U-05：字段访问 `base.name` 是否落在位域上（自动剥 `&`/`&mut`/`Box` 链）。
    /// 返回 (结构体类型, 字段下标, 位域落位)；非位域/未知字段返回 None。
    fn bitfield_field_of(
        &self,
        base_ty: TyId,
        name: &str,
    ) -> Option<(TyId, usize, l_types::BitFieldPos)> {
        let mut cur = base_ty;
        let mut depth = 0;
        while let TyData::Ref { inner, .. } | TyData::Box(inner) = *self.types.data(cur) {
            cur = inner;
            depth += 1;
            if depth > 8 {
                return None;
            }
        }
        let TyData::Struct(id) = *self.types.data(cur) else {
            return None;
        };
        let def = self.types.struct_def(id)?;
        let index = def.fields.iter().position(|f| f.name == name)?;
        let pos = def.bit_fields.get(index).copied().flatten()?;
        Some((cur, index, pos))
    }

    /// B3-R4（GL-11c）：`Box<Vec<T>>` / `Box<String>` / `Box<HashMap<i64,i64>>` 作内建接收者时**自动解引用**——
    /// 仅当实参是地点表达式且类型为 `Box<容器>`：就地包一层 `(*arg)`（`Unary{Deref}`，类型留待既有 infer 填）。
    /// 之后所有既有检查/降级/借用/可变性判定与「手写 `*b`」完全相同（`let mut b` 才可写、只读 `vec_len(b)` 不要求 mut）。
    /// B3-R4（GL-11c）：`Box<Vec<T>>`/`Box<String>`/`Box<HashMap>` 作内建接收者 → 自动 `*b`。
    /// B5-R9（GL-11c/GAP-03）：**`&`/`&mut`（含任意层 `Box`/`Ref` 链）** 作 Vec/String/HashMap 内建接收者 →
    /// 自动逐层解引用（`r: &mut Vec<T>` → `(*r)`；`rr: &mut &mut Vec<T>` → `(**rr)`；`r: &mut Box<Vec<T>>` → `(**r)`），
    /// 与显式 `vec_push(*r, x)` 同形（checker/lowering 均走 `*r` 既有路径；`&Vec` 写由 `place_mutability` 拒）。
    fn box_deref_receiver(&mut self, args: &mut [HirExpr]) {
        let Some(first) = args.first_mut() else {
            return;
        };
        let is_place = matches!(
            first.kind,
            HirExprKind::Local(_)
                | HirExprKind::Unary {
                    op: UnOp::Deref,
                    ..
                }
                | HirExprKind::Field { .. }
                | HirExprKind::Index { .. }
        );
        if !is_place {
            return;
        }
        let Some(t) = self.infer(first, None) else {
            return;
        };
        // 逐层剥 `Box`/`Ref` 到 Vec/String/HashMap；最多 8 层。
        let mut cur = t;
        let mut layers: Vec<TyId> = Vec::new();
        loop {
            let inner = match self.types.data(cur) {
                TyData::Box(inner) => *inner,
                TyData::Ref { inner, .. } => *inner,
                _ => break,
            };
            layers.push(inner);
            cur = inner;
            if matches!(
                self.types.data(cur),
                TyData::Vec(_) | TyData::String | TyData::HashMap { .. }
            ) {
                break;
            }
            if layers.len() >= 8 {
                return;
            }
        }
        if layers.is_empty() {
            return;
        }
        if !matches!(
            self.types.data(cur),
            TyData::Vec(_) | TyData::String | TyData::HashMap { .. }
        ) {
            return;
        }
        let old_ty = first.ty;
        let old_span = first.span;
        let mut node = HirExpr {
            kind: std::mem::replace(&mut first.kind, HirExprKind::Local(LocalId(0))),
            ty: old_ty,
            span: old_span,
        };
        for layer in layers {
            node = HirExpr {
                kind: HirExprKind::Unary {
                    op: UnOp::Deref,
                    expr: Box::new(node),
                },
                ty: Some(layer),
                span: old_span,
            };
        }
        *first = node;
    }

    /// B9-R4：表达式是否位于**共享引用**之后（`s: &W` → `s.r.a` 不可写，Rust E0594；`w: W`/`r: &mut W`
    /// → `w.r.a` 可写）。用于 `&mut` 引用字段自动解引用的写权限判定：`w.r.a = 9` 只需可读 `w.r`（&mut 字段），
    /// 不要求 `let mut w`；`s.r.a = 9`（s: &W）仍拒。`Index` 保守视为共享屏障（`v[0].r.a` 仍要求 mut v）。
    /// B9-R5：类型链（`&`/`&mut`/`Box`）中是否含**共享引用** `&T`——`&mut &W` 的 `rr.r.a`/`rr.r.bump()`
    /// 仍位于共享引用之后（Rust E0594/E0596）；`&mut W` 只有可变引用 → false。
    fn type_behind_shared(&self, ty: Option<l_types::TyId>) -> bool {
        let mut cur = ty;
        while let Some(t) = cur {
            match self.types.data(t) {
                TyData::Ref { mutable: false, .. } => return true,
                TyData::Ref { inner, .. } | TyData::Box(inner) => cur = Some(*inner),
                _ => return false,
            }
        }
        false
    }

    /// 共享引用屏障（不含 Vec 下标的 mut 要求）：`s:&W` 的 `s.r`、`rr:&mut &W` 的 `rr.r`、`vr:&Vec<W>` 的
    /// `vr[0].r` → true；`w`/`m:&mut W`/`v:Vec<W>`（可写）→ false。
    fn behind_shared_ref(&self, expr: &HirExpr) -> bool {
        match &expr.kind {
            HirExprKind::Local(_) => self.type_behind_shared(expr.ty),
            HirExprKind::Field { base, .. } => {
                self.behind_shared_ref(base) || self.type_behind_shared(base.ty)
            }
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            } => self.behind_shared_ref(inner) || self.type_behind_shared(inner.ty),
            HirExprKind::Index { base, .. } => {
                self.behind_shared_ref(base) || self.type_behind_shared(base.ty)
            }
            _ => false,
        }
    }

    fn behind_shared(&self, expr: &HirExpr) -> bool {
        match &expr.kind {
            HirExprKind::Local(_) => self.type_behind_shared(expr.ty),
            HirExprKind::Field { base, .. } => {
                self.behind_shared(base) || self.type_behind_shared(base.ty)
            }
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            } => self.behind_shared(inner) || self.type_behind_shared(inner.ty),
            // B9-R4：Vec 下标共享访问视为屏障（`v[0].r.a` 仍要求 mut v 并经 IndexMut；`&Vec`/`&mut Vec` 依
            // base 判定）；数组下标是 place 不视为屏障（B9-R4）。
            HirExprKind::Index { base, .. } => {
                self.behind_shared(base)
                    || self.type_behind_shared(base.ty)
                    || matches!(base.ty.map(|t| self.types.data(t)), Some(TyData::Vec(_)))
            }
            _ => false,
        }
    }

    /// B9-R5：接收者地点链是否经**不可写 Vec 下标**（`fn f(v: Vec<W>) { v[0].r.bump(1) }`——Rust E0596：
    /// 需 `mut v` / `&mut Vec`）；数组下标（place）不要求 mut。`v` 可写 / `mr: &mut Vec` / `a[0].r` → false。
    fn vec_index_immutable(&self, expr: &HirExpr) -> bool {
        match &expr.kind {
            HirExprKind::Field { base, .. } => self.vec_index_immutable(base),
            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            } => self.vec_index_immutable(inner),
            HirExprKind::Index { base, .. } => {
                if matches!(base.ty.map(|t| self.types.data(t)), Some(TyData::Vec(_)))
                    && !matches!(self.place_mutability(base), PlaceMut::Yes)
                {
                    true
                } else {
                    self.vec_index_immutable(base)
                }
            }
            _ => false,
        }
    }

    /// B9-R6：`*inner` 写/取 `&mut` 时，`inner` 这个 `&mut`/`*mut` 引用是否经共享引用取得——
    /// `s:&W` 的 `s.r`、`rr:&mut &W` 的 `rr.r`、`vr:&Vec<W>` 的 `vr[0].r` → true（`*s.r = …`/`&mut *s.r`
    /// 位于 `&` 之后，Rust E0594/E0596）；本地 `sr:&mut &Pair` 的 `*sr = &q`（写引用槽本身）→ false（Rust 允）。
    fn deref_behind_shared(&self, inner: &HirExpr) -> bool {
        !matches!(inner.kind, HirExprKind::Local(_)) && self.behind_shared_ref(inner)
    }

    fn place_mutability(&self, expr: &HirExpr) -> PlaceMut {
        match &expr.kind {
            HirExprKind::Local(id) => {
                // 类型是 `&mut T` 的局部/参数：**经它写是允许的**（可变性来自借用的类型，
                // 与绑定是否 `let mut` 无关；`let r = &mut x; *r = 5` 合法）。
                if let Some(t) = expr.ty {
                    match self.types.data(t) {
                        TyData::Ref { mutable: true, .. } => return PlaceMut::Yes,
                        TyData::Ref { mutable: false, .. } => {
                            return PlaceMut::No("不能通过 `&T` 写".to_string())
                        }
                        _ => {}
                    }
                }
                match self.muts.get(id) {
                    Some(true) => PlaceMut::Yes,
                    Some(false) => PlaceMut::No("这个变量没有用 `let mut` 声明".to_string()),
                    None => PlaceMut::NotAPlace,
                }
            }

            HirExprKind::Unary {
                op: UnOp::Deref,
                expr: inner,
            } => match inner.ty.map(|t| self.types.data(t)) {
                Some(TyData::Ptr { mutable: true, .. })
                | Some(TyData::Ref { mutable: true, .. }) => {
                    // B9-R6：`*s.r = …`/`&mut *s.r`（shared 之后）→ 拒（E0594/E0596）；`&mut *v[0].r`
                    // 需 mut v（E0596）；`*w.r`/`*m.r`/`*a[0].r`/`*t.0.r`/`*r`/`*sr`（引用槽）→ 允。
                    if self.deref_behind_shared(inner) {
                        PlaceMut::No("不能通过 `&T` 写".to_string())
                    } else if self.vec_index_immutable(inner) {
                        PlaceMut::No("这个变量没有用 `let mut` 声明".to_string())
                    } else {
                        PlaceMut::Yes
                    }
                }
                Some(TyData::Ptr { .. }) | Some(TyData::Ref { .. }) => {
                    PlaceMut::No("不能通过 `*const T` / `&T` 写".to_string())
                }
                // GL-11c R25/R26：`*b = …` 需要 `let mut b`；R26 起非 Copy 有析构元素（String/Vec/Box/含堆聚合）
                // 不能直接写回（旧值需要先析构；第一刀用 `box_take` 取回后重新 `box_new`）。
                Some(TyData::Box(_elem)) => {
                    // B3-R21（GAP-03/GL-11c）：`Box` 链/引用上的可写性递归——`(*b)`/`(**b)`（`let mut b`）、
                    // `*r`/`**r`（`r: &mut Box<…>`）都按内部地点可写判定（旧实现只认「`*b` 的 `b` 是
                    // `let mut` 局部」→ `(**b).bump()`/`b.bump()`（`Box<Box<S>>`）误报「要求接收者可写」）。
                    let bind_mut = match &inner.kind {
                        HirExprKind::Local(id) => match self.muts.get(id) {
                            Some(true) => Ok(true),
                            Some(false) => Ok(false),
                            None => Err(PlaceMut::NotAPlace),
                        },
                        _ => match self.place_mutability(inner) {
                            PlaceMut::Yes => Ok(true),
                            PlaceMut::No(m) => {
                                Err(PlaceMut::No(format!("Box 元素写需要内部地点可写（{m}）")))
                            }
                            PlaceMut::NotAPlace => Err(PlaceMut::NotAPlace),
                        },
                    };
                    match bind_mut {
                        Ok(false) => PlaceMut::No(
                            "Box 绑定没有用 `let mut` 声明（写 `*b` 需要 `let mut b`）".to_string(),
                        ),
                        // GAP-03 新批 R7（GL-04a/GL-11c）：`*b = …` 写回对非 Copy 有析构元素也放开——
                        // lowering 先析构旧 `*b`（drop glue）再存入新值（复用 box 分配；不泄漏、不双析构）；
                        // `box_take` 仍是「取回所有权并释放 Box」的显式出口。
                        Ok(true) => PlaceMut::Yes,
                        Err(pm) => pm,
                    }
                }
                // GL-04c M1（task-147）：`*g = v` 写 guard 内 payload —— 仅 `let mut g` 的 guard 可写（SL-3 `*g` copy 写）
                Some(TyData::SpinGuard(_)) => match &inner.kind {
                    HirExprKind::Local(id) => match self.muts.get(id) {
                        Some(true) => PlaceMut::Yes,
                        Some(false) => PlaceMut::No("这个变量没有用 `let mut` 声明".to_string()),
                        None => PlaceMut::NotAPlace,
                    },
                    _ => {
                        PlaceMut::No("guard 不可写（需 `let mut g = spin_lock(...)`）".to_string())
                    }
                },
                _ => PlaceMut::NotAPlace,
            },

            HirExprKind::Field { base, .. } | HirExprKind::Index { base, .. } => {
                // B9-R4：`w.r.a = 9`/`w.r.a += 1`（w: W，字段 r: &mut Pair）——自动经 `&mut` 字段写；只需可读 `w.r`
                //（`w` 不必 `let mut`；Rust 允）；`s.r.a = 9`（s: &W）在共享引用之后 → 仍拒（Rust E0594）。
                if let Some(bt) = base.ty.map(|t| self.types.data(t)) {
                    match bt {
                        TyData::Ref { mutable: true, .. } => {
                            // B9-R5：`&mut &W`/`&mut &Vec` 链内含共享引用（`sr.r.a = 9`；Rust E0594）→ 拒；
                            // Vec 下标屏障（`v[0].r.a` 需 mut v）→ 落到递归按 mut v 判；其余 → 可写。
                            if self.behind_shared_ref(base) {
                                return PlaceMut::No("不能通过 `&T` 写".to_string());
                            }
                            if !self.behind_shared(base) {
                                return PlaceMut::Yes;
                            }
                        }
                        TyData::Ref { mutable: false, .. } => {
                            return PlaceMut::No("不能通过 `&T` 写".to_string());
                        }
                        _ => {}
                    }
                }
                self.place_mutability(base)
            }

            _ => PlaceMut::NotAPlace,
        }
    }
}

/// 块里是否有显式 `return`（保守：只看顶层语句）。
fn block_returns(block: &HirBlock) -> bool {
    // 2027-01-02 GL-04f：块表达式（`match` 分支体 `pat => { ... }`）里的显式 `return`
    // 也属于本函数；块尾/表达式语句同样参与（此前只看 Semi，会误报 E-MISSING-RETURN）。
    if block.tail.as_ref().map_or(false, |t| expr_returns(t)) {
        return true;
    }
    block.stmts.iter().any(|s| match s {
        HirStmt::Return(_) => true,
        HirStmt::While { body, .. }
        | HirStmt::Loop { body }
        | HirStmt::For { body, .. }
        | HirStmt::ForEach { body, .. } => block_returns(body),
        // `unsafe { }` 只是放开域检查，**不改变控制流**：
        // 里面的 `return` 依然是本函数的返回（见测试 I-02）。
        HirStmt::Unsafe { body } => block_returns(body),
        HirStmt::Unchecked { body } => block_returns(body),
        // GL-04f：`if let`/`while let` 去糖后的 `Semi(Block/Match)`（分支体是 Block）——
        // 保守地看任一分支里有没有 `return`（与 While/Loop/For 的保守口径一致）。
        HirStmt::Semi(e) => expr_returns(e),
        _ => false,
    })
}

/// GL-04f：表达式里（去糖生成的 Block/Match 分支体）是否有显式 `return`。
fn expr_returns(e: &HirExpr) -> bool {
    match &e.kind {
        HirExprKind::Block(b) => block_returns(b),
        HirExprKind::Match { arms, .. } => arms.iter().any(|a| expr_returns(&a.body)),
        HirExprKind::LetBlock { tail, .. } => expr_returns(tail),
        _ => false,
    }
}

/// R17（2026-12-19）：元素复制语义的「可复制纯数据」判据。用于 for-each、`Vec` 下标读取/写入、
/// `v[a..b]` 切片与 `vec_get`：这些路径按值复制元素，只有 `Copy` 类型与**无所有权的纯数据聚合**
/// 复制后不会多出第二个所有者。纯数据聚合 = 枚举/结构体/数组/元组，逐字段递归全部可复制纯数据；
/// `String`/`Vec`/`Shared`/`Cap`/`Atomic`/`Volatile`/`Mmio`/`CriticalSection` 以及含它们的聚合
/// 一律 false；引用/裸指针/函数指针本是 `Copy`，提前返回 true。枚举整体 `is_copy=false` 只为防
/// 复制丢变体信息，不影响按值复制安全（R16 的 `Shared<T>` 纯数据枚举同理）。
/// GL-11c 主线 R25/R26：`Box<T>` 的元素判据——**可拥有（owned）类型**：
/// 标量/`Unit`/`String`/`Vec<owned>`/`Box<owned>`/纯数据或含堆资源的 struct·enum·数组·元组（递归）。
///
/// 仍然**拒绝**：引用/裸指针/函数指针/切片/`str`/`Format`/闭包/`dyn`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio`
/// 以及 `CriticalSection` 令牌——这些会把借用生命周期/别名/令牌藏进堆里（`Box<&i64>` 逃过借用检查 → 悬垂）。
/// R25 第一刀只放行可复制纯数据；R26 起允许 `String`/`Vec`/`Box`/含它们的聚合（元素 drop glue + move）。
/// 对齐限制（≤16，malloc）在调用点另查。
fn box_elem_ok(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 16 {
        return false;
    }
    match types.data(ty) {
        TyData::Int { .. }
        | TyData::Float { .. }
        | TyData::Bool
        | TyData::Char
        | TyData::Unit
        | TyData::String => true,
        TyData::Vec(inner) | TyData::Box(inner) => box_elem_ok(types, *inner, depth + 1),
        // B3-R4（GL-11c）：`HashMap` 是**拥有堆表**的值（布局 {ptr,len,cap}；first cut 键/值 i64）——可放进 Box：
        // `Box<HashMap<i64,i64>>` 的 drop glue = 先 `@__man_drop_hashmap`（free 表缓冲）再 free 外壳；`box_take` 取回 Map。
        // 不是"含裸指针的借用"：表指针由 Map 独占拥有，不藏借用生命周期。
        TyData::HashMap { key, value } => {
            box_elem_ok(types, *key, depth + 1) && box_elem_ok(types, *value, depth + 1)
        }
        TyData::Array { elem, .. } => box_elem_ok(types, *elem, depth + 1),
        TyData::Tuple(items) => items.iter().all(|t| box_elem_ok(types, *t, depth + 1)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| {
                def.name != l_types::CRITICAL_SECTION_TYPE
                    && def
                        .fields
                        .iter()
                        .all(|f| box_elem_ok(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|def| {
                def.variants
                    .iter()
                    .all(|v| v.fields.iter().all(|t| box_elem_ok(types, *t, depth + 1)))
            })
            .unwrap_or(false),
        _ => false,
    }
}

/// GAP-07 主线 R28：`user_copy_in`/`user_copy_out` 的元素判据——**可复制纯数据**：
/// 标量/`Unit`/数组/元组/纯数据 struct·enum（递归）；**拒绝** `String`/`Vec`/`Box`/`UserPtr`/`UserSlice`/
/// 引用/裸指针/函数指针/切片/`str`/`Format`/闭包/`dyn`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio` 与
/// `CriticalSection` 令牌——不能把堆资源/能力/借用从用户内存“搬”进内核。
/// GAP-03 新批 R5：owned 闭包捕获可移动判据——String/Vec/Box/HashMap 及由可复制/可移动值组成的聚合
/// （数组/元组/纯数据 struct·enum，`CriticalSection` 令牌除外）；`Cap`/`Shared`/`Mmio`/引用/裸指针/闭包等
/// 独占句柄或不拥有值不搬进 env（仍 `E-CAP-COPY`）。
fn capture_move_ok(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 32 {
        return false;
    }
    match types.data(ty) {
        TyData::String | TyData::Vec(_) | TyData::Box(_) | TyData::HashMap { .. } => true,
        TyData::Array { elem, .. } => {
            types.data(*elem).is_copy(types) || capture_move_ok(types, *elem, depth + 1)
        }
        TyData::Tuple(items) => items
            .iter()
            .all(|t| types.data(*t).is_copy(types) || capture_move_ok(types, *t, depth + 1)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|d| {
                d.name != l_types::CRITICAL_SECTION_TYPE
                    && d.fields.iter().all(|f| {
                        types.data(f.ty).is_copy(types) || capture_move_ok(types, f.ty, depth + 1)
                    })
            })
            .unwrap_or(false),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|d| {
                d.variants.iter().all(|v| {
                    v.fields.iter().all(|t| {
                        types.data(*t).is_copy(types) || capture_move_ok(types, *t, depth + 1)
                    })
                })
            })
            .unwrap_or(false),
        _ => false,
    }
}

fn user_copy_elem_ok(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 16 {
        return false;
    }
    match types.data(ty) {
        TyData::Int { .. } | TyData::Float { .. } | TyData::Bool | TyData::Char | TyData::Unit => {
            true
        }
        TyData::Array { elem, .. } => user_copy_elem_ok(types, *elem, depth + 1),
        TyData::Tuple(items) => items
            .iter()
            .all(|t| user_copy_elem_ok(types, *t, depth + 1)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| {
                def.name != l_types::CRITICAL_SECTION_TYPE
                    && def
                        .fields
                        .iter()
                        .all(|f| user_copy_elem_ok(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|def| {
                def.variants.iter().all(|v| {
                    v.fields
                        .iter()
                        .all(|t| user_copy_elem_ok(types, *t, depth + 1))
                })
            })
            .unwrap_or(false),
        _ => false,
    }
}

/// 2027-01-03 GL-11c R12：`pub` 供 MIR lower 判断引用 match 的载荷绑定是否按 `&T`（与 checker 同判据）。
pub fn element_copyable(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 16 {
        return false;
    }
    // 2027-01-02 GL-04a：有用户 `Drop` 的类型非 Copy（即使字段全可复制；D68-R8）。
    if types.has_user_drop(ty) {
        return false;
    }
    if types.data(ty).is_copy(types) {
        return true;
    }
    match types.data(ty) {
        TyData::Array { elem, .. } => element_copyable(types, *elem, depth + 1),
        TyData::Tuple(items) => items.iter().all(|t| element_copyable(types, *t, depth + 1)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| {
                def.name != l_types::CRITICAL_SECTION_TYPE
                    && def
                        .fields
                        .iter()
                        .all(|f| element_copyable(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|def| {
                def.variants.iter().all(|v| {
                    v.fields
                        .iter()
                        .all(|t| element_copyable(types, *t, depth + 1))
                })
            })
            .unwrap_or(false),
        _ => false,
    }
}

/// 2027-01-02 GL-04a：类型（递归）是否含用户 `Drop` 类型（no_alloc 规则用）。
fn type_has_user_drop(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 16 {
        return false;
    }
    if types.has_user_drop(ty) {
        return true;
    }
    match types.data(ty) {
        TyData::Array { elem, .. } => type_has_user_drop(types, *elem, depth + 1),
        TyData::Tuple(items) => items
            .iter()
            .any(|t| type_has_user_drop(types, *t, depth + 1)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| {
                def.fields
                    .iter()
                    .any(|f| type_has_user_drop(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|def| {
                def.variants.iter().any(|v| {
                    v.fields
                        .iter()
                        .any(|t| type_has_user_drop(types, *t, depth + 1))
                })
            })
            .unwrap_or(false),
        TyData::Closure { env, .. } => type_has_user_drop(types, *env, depth + 1),
        _ => false,
    }
}

/// 23 章 SYN-3：`Shared<T>` 的 T 必须是**纯数据**（第 155 轮放宽到 Copy 聚合；**R16 再加
/// 纯数据枚举**——`Color`/`Msg`/`Option<i64>`/`Result<i64, u8>`/用户带纯数据载荷枚举，可嵌套在
/// 结构体/数组/元组/枚举里）：
///
/// - 标量（整数/浮点/bool/char）、裸指针；
/// - 结构体（字段全部是纯数据；不能是 `CriticalSection` 令牌、不能含引用/String/Vec/
///   Atomic/`Volatile`/`Mmio`/`Cap`/`Shared`）；
/// - **枚举（所有变体的载荷字段全部是纯数据；空载荷 unit 变体亦可）**；
/// - 数组/元组（元素全是纯数据）。
///
/// 为什么可以放宽到枚举：读是 `T` 的**整值拷贝**、写是整值替换（volatile load/store，布局同 T，
/// 枚举=tag+payload 的 LLVM 结构体）；空/纯数据枚举没有堆所有权（非 Copy 只是避免 tag 复制丢
/// 变体信息），整值 volatile load/store 不复制所有权 → 安全。含 String/Vec/引用/Atomic/
/// `Volatile`/`Mmio`/`Cap`/`Shared`/令牌载荷的枚举仍**一律拒绝**（`_ => false` 递归）。
/// 递归有深度上限（正常不会触发）。枚举值在 `Shared` 之外仍非 Copy（`is_copy(Enum)=false`）；
/// `shared_read` 返回整值，写回 `shared_write` 是整值替换。
pub(crate) fn shared_value_ok(types: &TypeTable, ty: TyId, depth: u32) -> bool {
    if depth > 16 {
        return false;
    }
    match types.data(ty) {
        TyData::Int { .. }
        | TyData::Float { .. }
        | TyData::Bool
        | TyData::Char
        | TyData::Ptr { .. } => true,
        TyData::Array { elem, .. } => shared_value_ok(types, *elem, depth + 1),
        TyData::Tuple(items) => items.iter().all(|t| shared_value_ok(types, *t, depth + 1)),
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| {
                def.name != l_types::CRITICAL_SECTION_TYPE
                    && def
                        .fields
                        .iter()
                        .all(|f| shared_value_ok(types, f.ty, depth + 1))
            })
            .unwrap_or(false),
        // R16：纯数据枚举——所有变体的载荷字段递归检查（空载荷变体自然通过）。
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|def| {
                def.variants.iter().all(|v| {
                    v.fields
                        .iter()
                        .all(|t| shared_value_ok(types, *t, depth + 1))
                })
            })
            .unwrap_or(false),
        // 引用/String/Vec/Atomic/`Volatile`/`Mmio`/`Cap`/`Shared`/闭包/dyn/Str/Format/never 等一律不共享。
        _ => false,
    }
}

/// 把类型渲染成源码里能写的形状。诊断（`Checker::type_name`）与 LSP hover 共用这一份。
/// GL-04c M1（B14-R33）：`Option<T>` 的 TyId——与 resolver `lower_generic_type` 同一（按名复用已存在；否则同形 `Some(T)/None` 定义）。
fn option_ty_for(types: &mut TypeTable, inner: TyId) -> TyId {
    let name = format!("Option<{}>", display_type(types, inner));
    if let Some(t) = types.enum_named(&name) {
        return t;
    }
    types.define_enum(
        name,
        vec![
            ("Some".to_string(), vec![inner]),
            ("None".to_string(), vec![]),
        ],
    )
}

/// 2027-01-02 GL-08：内建 `std::fs::Metadata` 结构体（复用同一 TyId）。
fn metadata_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::fs::Metadata";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let i64_ty = types.i64();
    let bool_ty = types.bool();
    types.define_struct(
        name,
        vec![
            ("len".to_string(), i64_ty),
            ("is_dir".to_string(), bool_ty),
            ("is_symlink".to_string(), bool_ty),
        ],
    )
}

/// 2027-01-02 GL-08：内建 `std::fs::OpenMode`（复用同一 TyId；Read/Write/Append/ReadWrite）。
fn open_mode_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::fs::OpenMode";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    types.define_enum(
        name,
        vec![
            ("Read".to_string(), vec![]),
            ("Write".to_string(), vec![]),
            ("Append".to_string(), vec![]),
            ("ReadWrite".to_string(), vec![]),
        ],
    )
}

/// 2027-01-02 GL-08/GL-11c：内建 `std::alloc::Region`（固定预算 bump 分配器状态）。
fn region_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::Region";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let u8_ty = types.u8();
    let base_ty = types.ptr(true, u8_ty);
    let usize_ty = types.usize();
    types.define_struct(
        name,
        vec![
            ("base".to_string(), base_ty),
            ("len".to_string(), usize_ty),
            ("cursor".to_string(), usize_ty),
        ],
    )
}

/// GL-11c R8/R12（2027-01-02）：`std::alloc::AllocError`（`OutOfMemory` / `InvalidLayout`）。
fn alloc_error_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::AllocError";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    types.define_enum(
        name,
        vec![
            ("OutOfMemory".to_string(), Vec::new()),
            ("InvalidLayout".to_string(), Vec::new()),
        ],
    )
}

/// GL-11c R12（2027-01-02）：`std::alloc::Layout { size: usize, align: usize }`。
fn layout_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::Layout";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let usize_ty = types.usize();
    types.define_struct(
        name,
        vec![
            ("size".to_string(), usize_ty),
            ("align".to_string(), usize_ty),
        ],
    )
}

/// GL-11c R13（2027-01-02）：`std::sync::MutexGuard { handle: i64 }`（非 Copy、!Send/!Sync，drop 解锁）。
fn mutex_guard_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::sync::MutexGuard";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let handle_ty = types.i64();
    types.define_struct(name, vec![("handle".to_string(), handle_ty)])
}

/// GL-11c R8（2027-01-02）：`std::alloc::Pool`（固定槽 + 空闲链表；64 位）。
fn pool_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::alloc::Pool";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let u8_ty = types.u8();
    let base_ty = types.ptr(true, u8_ty);
    let usize_ty = types.usize();
    types.define_struct(
        name,
        vec![
            ("base".to_string(), base_ty),
            ("len".to_string(), usize_ty),
            ("slot_size".to_string(), usize_ty),
            ("free_head".to_string(), usize_ty),
        ],
    )
}

/// GL-08/GL-11i（2027-01-02）：内建 `std::fs::File { handle: i64 }`（非 Copy、RAII）。
fn file_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::fs::File";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let handle_ty = types.i64();
    types.define_struct(name, vec![("handle".to_string(), handle_ty)])
}

/// 2027-01-02 GL-08：内建 `std::io::ErrorKind`（无载荷、稳定错误类别子集）。
fn error_kind_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::io::ErrorKind";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    let variants = [
        "NotFound",
        "PermissionDenied",
        "AlreadyExists",
        "InvalidInput",
        "InvalidData",
        "TimedOut",
        "Interrupted",
        "UnexpectedEof",
        "WriteZero",
        "Unsupported",
        "OutOfMemory",
        "Other",
    ];
    types.define_enum(
        name,
        variants
            .iter()
            .map(|v| ((*v).to_string(), Vec::new()))
            .collect(),
    )
}

/// GL-11h R11（2027-01-02）：内建 `std::ffi::AbiError`（版本化 ABI 接收错误）。
fn abi_error_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::ffi::AbiError";
    if let Some(t) = types.enum_named(name) {
        return t;
    }
    types.define_enum(name, vec![("UnsupportedVersion".to_string(), Vec::new())])
}

/// 2027-01-02 GL-08：内建 `std::io::Error = {kind: ErrorKind, code: u32}`（无堆、可比较）。
fn io_error_ty_for(types: &mut TypeTable) -> TyId {
    let name = "std::io::Error";
    if let Some(t) = types.struct_named(name) {
        return t;
    }
    let kind_ty = error_kind_ty_for(types);
    let code_ty = types.u32();
    types.define_struct(
        name,
        vec![("kind".to_string(), kind_ty), ("code".to_string(), code_ty)],
    )
}

/// 2027-01-02 GL-08：按既有 Result<T,E> 泛型实例的显示名复用同一 TyId（HIR 内建返回类型用）。
fn result_ty_for(types: &mut TypeTable, ok: TyId, err: TyId) -> TyId {
    let name = format!(
        "Result<{}, {}>",
        display_type(types, ok),
        display_type(types, err)
    );
    if let Some(t) = types.enum_named(&name) {
        return t;
    }
    types.define_enum(
        name,
        vec![("Ok".to_string(), vec![ok]), ("Err".to_string(), vec![err])],
    )
}

/// 2027-01-03 GL-11c R13：识别 `Ordering::Variant` 并将其枚举序号映射为原子序 0..4。
fn ordering_variant_value(types: &TypeTable, e: &HirExpr) -> Option<u64> {
    match &e.kind {
        HirExprKind::Variant { enum_ty, index } => {
            let is_ordering = match types.data(*enum_ty) {
                TyData::Enum(eid) => types
                    .enum_def(*eid)
                    .map(|d| {
                        d.name == "Ordering"
                            && d.variants.len() == 5
                            && d.variants[0].name == "Relaxed"
                            && d.variants[1].name == "Acquire"
                            && d.variants[2].name == "Release"
                            && d.variants[3].name == "AcqRel"
                            && d.variants[4].name == "SeqCst"
                    })
                    .unwrap_or(false),
                _ => false,
            };
            if is_ordering {
                Some(*index as u64)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn display_type(types: &TypeTable, id: TyId) -> String {
    match types.data(id) {
        TyData::Int { signed, bits } => {
            format!("{}{}", if *signed { 'i' } else { 'u' }, bits)
        }
        TyData::Float { bits } => format!("f{bits}"),
        TyData::Bool => "bool".to_string(),
        TyData::Char => "char".to_string(),
        TyData::Never => "!".to_string(),
        TyData::Unit => "()".to_string(),
        TyData::Str => "str".to_string(),
        TyData::Format => "Format".to_string(),
        TyData::Ptr { mutable, inner } => format!(
            "*{}{}",
            if *mutable { "mut " } else { "const " },
            display_type(types, *inner)
        ),
        TyData::Ref { mutable, inner } => format!(
            "&{}{}",
            if *mutable { "mut " } else { "" },
            display_type(types, *inner)
        ),
        TyData::Array { elem, len } => format!("[{}; {len}]", display_type(types, *elem)),
        TyData::Slice(elem) => format!("[{}]", display_type(types, *elem)),
        TyData::Atomic { bits } => format!("Atomic{bits}"),
        TyData::String => "String".to_string(),
        TyData::Fn {
            params,
            ret,
            is_unsafe,
        } => format!(
            "{}fn({}) -> {}",
            if *is_unsafe { "unsafe " } else { "" },
            params
                .iter()
                .map(|t| display_type(types, *t))
                .collect::<Vec<_>>()
                .join(", "),
            display_type(types, *ret)
        ),
        TyData::Vec(elem) => format!("Vec<{}>", display_type(types, *elem)),
        TyData::Box(elem) => format!("Box<{}>", display_type(types, *elem)),
        TyData::HashMap { key, value } => format!(
            "HashMap<{}, {}>",
            display_type(types, *key),
            display_type(types, *value)
        ),
        TyData::UserPtr(elem) => format!("UserPtr<{}>", display_type(types, *elem)),
        TyData::SpinLock(inner) => format!("SpinLock<{}>", display_type(types, *inner)),
        TyData::Once(inner) => format!("Once<{}>", display_type(types, *inner)),
        TyData::SpinGuard(inner) => format!("SpinGuard<{}>", display_type(types, *inner)),

        TyData::UserSlice(elem) => format!("UserSlice<{}>", display_type(types, *elem)),
        TyData::Volatile(inner) => format!("Volatile<{}>", display_type(types, *inner)),
        TyData::Mmio(inner) => format!("Mmio<{}>", display_type(types, *inner)),
        TyData::Shared(inner) => format!("Shared<{}>", display_type(types, *inner)),
        TyData::Tuple(items) => {
            let parts: Vec<String> = items.iter().map(|t| display_type(types, *t)).collect();
            // B2-R15：单元素元组显示 `(T,)`；空元组 `()`。
            if parts.len() == 1 {
                format!("({},)", parts[0])
            } else {
                format!("({})", parts.join(", "))
            }
        }
        TyData::Struct(id) => types
            .struct_def(*id)
            .map(|def| def.name.clone())
            .unwrap_or_else(|| "<struct>".to_string()),
        TyData::Enum(id) => types
            .enum_def(*id)
            .map(|def| def.name.clone())
            .unwrap_or_else(|| "<enum>".to_string()),
        TyData::Cap(inner) => format!("Cap<{}>", display_type(types, *inner)),
        TyData::TraitObject { trait_id } => match types.trait_name(*trait_id) {
            Some(name) => format!("dyn {name}"),
            None => "dyn Trait".to_string(),
        },
        TyData::Closure { .. } => "closure".to_string(),
        TyData::DynFnObject { params, ret } => format!(
            "dyn Fn({}) -> {}",
            params
                .iter()
                .map(|p| display_type(types, *p))
                .collect::<Vec<_>>()
                .join(", "),
            display_type(types, *ret)
        ),
    }
}

/// D40：`asm!` 约束里不允许普通函数碰栈/帧指针。
/// 覆盖 x86（rsp/esp/rbp/ebp）、aarch64（sp/x29/fp）、riscv（sp/s0/fp）。
fn is_stack_or_frame_pointer(reg: &str) -> bool {
    matches!(
        reg.to_ascii_lowercase().as_str(),
        "rsp" | "esp" | "rbp" | "ebp" | "sp" | "x29" | "w29" | "fp" | "s0"
    )
}

/// GAP-03 新批 R10：`mem_replace`/`mem_swap` 自别名判定的简单地点路径（Local / 结构体 Field 链；其它→None 保守不判）。
fn simple_place_key(e: &HirExpr) -> Option<(u32, Vec<String>)> {
    match &e.kind {
        HirExprKind::Local(id) => Some((id.0, Vec::new())),
        HirExprKind::Field { base, name } => {
            let (root, mut path) = simple_place_key(base)?;
            path.push(name.clone());
            Some((root, path))
        }
        _ => None,
    }
}

/// 取 `&mut <简单地点>` 的地点点；不是 `&mut` 或不是简单地点 → None。
fn ref_mut_place_key(e: &HirExpr) -> Option<(u32, Vec<String>)> {
    if let HirExprKind::Unary {
        op: UnOp::RefMut,
        expr: inner,
    } = &e.kind
    {
        simple_place_key(inner)
    } else {
        None
    }
}

/// B2-R8：可解构为元组的值——`Tuple`、元组结构体（字段名恰为 `"0"`..`"n-1"`）、或一层 `&`/`Box` 包裹；
/// 返回按位置排列的字段类型。命名结构体/其他类型 → None。
fn tuple_like_items(types: &TypeTable, t: TyId) -> Option<Vec<TyId>> {
    let base = match types.data(t) {
        TyData::Ref { inner, .. } | TyData::Box(inner) => *inner,
        _ => t,
    };
    match types.data(base) {
        TyData::Tuple(items) => Some(items.clone()),
        TyData::Struct(sid) => {
            let d = types.struct_def(*sid)?;
            if d.fields.is_empty()
                || !d
                    .fields
                    .iter()
                    .enumerate()
                    .all(|(i, f)| f.name == i.to_string())
            {
                return None;
            }
            Some(d.fields.iter().map(|f| f.ty).collect())
        }
        _ => None,
    }
}

// ======================= B2-R5：元组字段访问辅助 =======================
/// 元组字段名 → 下标（`.0`/`.1`…）；非数字或越界 → None（调用方报 `E-FIELD-UNKNOWN`）。
fn tuple_field_ty(items: &[TyId], name: &str) -> Option<TyId> {
    name.parse::<usize>()
        .ok()
        .and_then(|i| items.get(i).copied())
}

fn tuple_field_access(
    diags: &mut Vec<Diagnostic>,
    items: &[TyId],
    name: &str,
    span: Span,
) -> Option<TyId> {
    match tuple_field_ty(items, name) {
        Some(t) => Some(t),
        None => {
            diags.push(
                Diagnostic::error(
                    codes::FIELD_UNKNOWN,
                    span,
                    format!(
                        "元组没有字段 `{name}`（元组字段用 `.0`/`.1`… 数字下标；共 {} 项）",
                        items.len()
                    ),
                )
                .with_help("例：`t.0`、`t.1`"),
            );
            None
        }
    }
}
